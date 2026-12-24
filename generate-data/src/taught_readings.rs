//! Which of a spelling's readings each entry teaches. A spelling often has
//! several ("écoute" is "I listen", "he listens" and "listen!"), and the card's
//! label and prefix should describe the one its meaning is about.
use anyhow::Result;
use language_utils::features::{Mood, Morphology, Number, Person, Polite, Tense, VerbForm};
use language_utils::{
    Course, DictionaryEntry, Gram, Heteronym, Language, PartOfSpeech, TaggedGram,
};
use std::collections::BTreeMap;

const SYSTEM_PROMPT: &str = "You help a language-learning app label its word cards. The word on each card is spelled the same as a command (an imperative, such as \"listen!\") and as some other form of the verb (such as \"he listens\", \"to listen\" or \"that he listen\"). You get the word and the meanings its card shows, each with an example.\n\nSay which use the card teaches:\n- command: the meanings and examples are about telling, asking or inviting someone to do something, including set expressions that began as commands, like \"excuse me\" or \"look, ...\".\n- other: they are about the other form, such as a wish or doubt about what someone else does (\"I hope he listens\").\n- both: the card clearly shows both uses, for example with one meaning or example for each.\n\nA short gloss like \"wait\" could be either, so let the examples decide.";

#[derive(serde::Serialize)]
struct Meaning<'a> {
    meaning: &'a str,
    example: &'a str,
    translation: &'a str,
}

#[derive(serde::Serialize)]
struct Request<'a> {
    #[serde(skip)]
    gram: &'a TaggedGram<Gram<String>>,
    language: String,
    word: &'a str,
    dictionary_form: &'a str,
    meanings: Vec<Meaning<'a>>,
}

#[derive(Clone, Copy, PartialEq, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Use {
    Command,
    Other,
    Both,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Answer {
    card_teaches: Use,
}

/// An entry's readings, with the gaps in Wiktionary's tables filled where the
/// missing reading is an everyday one.
fn all_readings(
    heteronym: &Heteronym<String>,
    entry: &DictionaryEntry,
    language: Language,
) -> Vec<Morphology> {
    let mut readings = entry.morphology.clone();
    if !matches!(heteronym.pos, PartOfSpeech::Verb | PartOfSpeech::Aux) {
        return readings;
    }
    // "pedírtelo" (to ask you for it) comes out as a command.
    if is_infinitive_with_pronouns(heteronym, language) {
        return vec![Morphology {
            verb_form: Some(VerbForm::Infinitive),
            ..Default::default()
        }];
    }
    match language {
        // The tables give "wart!" but not the equally ordinary "warte!".
        Language::German
            if heteronym.word.ends_with('e')
                && !readings.iter().any(is_command)
                && readings.iter().any(|reading| {
                    reading.person == Some(Person::First) && reading.tense == Some(Tense::Present)
                }) =>
        {
            readings.push(Morphology {
                person: Some(Person::Second),
                number: Some(Number::Singular),
                mood: Some(Mood::Imperative),
                ..Default::default()
            });
        }
        // The usted and nosotros commands are borrowed from the subjunctive:
        // "¡No rompa eso!", "espero que no lo rompa".
        Language::SpanishLatinAmerican | Language::SpanishPeninsular
            if readings.iter().all(is_command) =>
        {
            let subjunctives: Vec<_> = readings
                .iter()
                .filter(|reading| matches!(reading.person, Some(Person::First | Person::Third)))
                .map(|reading| Morphology {
                    person: reading.person,
                    number: reading.number,
                    tense: Some(Tense::Present),
                    mood: Some(Mood::Subjunctive),
                    ..Default::default()
                })
                .collect();
            readings.extend(subjunctives);
        }
        _ => {}
    }
    readings
}

/// "pedírtelo", "sederti".
fn is_infinitive_with_pronouns(heteronym: &Heteronym<String>, language: Language) -> bool {
    let (infinitive, pronouns): (&str, &[&str]) = match language {
        Language::SpanishLatinAmerican | Language::SpanishPeninsular => (
            &heteronym.lemma,
            &[
                "me", "te", "se", "nos", "os", "los", "las", "les", "lo", "la", "le",
            ],
        ),
        Language::Italian => (
            heteronym
                .lemma
                .strip_suffix('e')
                .unwrap_or(&heteronym.lemma),
            &[
                "glie", "gli", "mi", "ti", "si", "ci", "vi", "me", "te", "se", "ce", "ve", "lo",
                "la", "li", "le", "ne",
            ],
        ),
        _ => return false,
    };
    let word: String = heteronym
        .word
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            c => c,
        })
        .collect();
    let Some(mut rest) = word
        .strip_prefix(infinitive)
        .filter(|rest| infinitive.ends_with('r') && !rest.is_empty())
    else {
        return false;
    };
    while let Some(shorter) = pronouns
        .iter()
        .find_map(|pronoun| rest.strip_prefix(pronoun))
    {
        rest = shorter;
    }
    rest.is_empty()
}

fn is_command(reading: &Morphology) -> bool {
    reading.mood == Some(Mood::Imperative)
}

/// Fill in every entry's `taught_readings`.
pub async fn choose(
    course: Course,
    dictionary: &mut BTreeMap<TaggedGram<Gram<String>>, DictionaryEntry>,
) -> Result<()> {
    let requests: Vec<_> = dictionary
        .iter()
        .filter(|(gram, entry)| {
            let heteronym = gram.gram.heteronym().unwrap();
            let readings = all_readings(heteronym, entry, course.target_language);
            readings.iter().any(is_command)
                && readings
                    .iter()
                    .any(|reading| !is_command(reading) && *reading != Morphology::default())
        })
        .map(|(gram, entry)| Request {
            gram,
            language: format!("{:?}", course.target_language),
            word: &entry.target_language_word,
            dictionary_form: &gram.gram.heteronym().unwrap().lemma,
            meanings: entry
                .definitions
                .iter()
                .map(|definition| Meaning {
                    meaning: &definition.native,
                    example: &definition.example_sentence_target_language,
                    translation: &definition.example_sentence_native_language,
                })
                .collect(),
        })
        .collect();
    let client = crate::apply_cache_only(
        crate::base_chat_client("gpt-6-luna").with_reasoning_effort("medium"),
    );
    let uses: BTreeMap<_, _> =
        crate::readings::batch::<_, Answer>(&client, SYSTEM_PROMPT, &requests, |request| {
            serde_json::to_string(request).unwrap()
        })
        .await?
        .into_iter()
        .filter_map(|(request, answer)| Some((request.gram.clone(), answer.ok()?.card_teaches)))
        .collect();
    let count = |wanted| uses.values().filter(|answer| **answer == wanted).count();
    println!(
        "taught-readings[{}]: {} spellings are also commands: {} taught as one, {} not, {} both",
        course.target_language.code(),
        requests.len(),
        count(Use::Command),
        count(Use::Other),
        count(Use::Both),
    );
    for (gram, entry) in dictionary {
        let taught = uses.get(gram).copied().unwrap_or(Use::Other);
        let heteronym = gram.gram.heteronym().unwrap();
        entry.taught_readings = taught_readings(
            heteronym,
            &all_readings(heteronym, entry, course.target_language),
            taught,
            course.target_language,
        );
    }
    Ok(())
}

/// The readings to show, in data order. Subjunctives count only when there is
/// nothing more ordinary: Portuguese "falar" is the infinitive, and only
/// incidentally a future subjunctive.
fn taught_readings(
    heteronym: &Heteronym<String>,
    readings: &[Morphology],
    taught: Use,
    language: Language,
) -> Vec<Morphology> {
    let (commands, others): (Vec<_>, Vec<_>) = readings
        .iter()
        .filter(|reading| **reading != Morphology::default())
        .partition(|reading| is_command(reading));
    let is_subjunctive = |reading: &Morphology| reading.mood == Some(Mood::Subjunctive);
    let only_subjunctive = others.iter().all(is_subjunctive);
    let mut shown: Vec<_> = readings
        .iter()
        .filter(|reading| {
            if commands.contains(reading) {
                taught != Use::Other || others.is_empty()
            } else {
                others.contains(reading)
                    && (taught != Use::Command || commands.is_empty())
                    && is_subjunctive(reading) == only_subjunctive
            }
        })
        .map(|reading| for_learners(*reading, heteronym, language))
        .collect();
    // Wiktionary gives every Russian present form a future reading as well,
    // but only perfective verbs have one, and those have no present.
    if language == Language::Russian
        && shown
            .iter()
            .any(|reading| reading.tense == Some(Tense::Present))
    {
        shown.retain(|reading| reading.tense != Some(Tense::Future));
    }
    // An all-unknown noun still gets its language's default article.
    if shown.is_empty() && !readings.is_empty() {
        shown.push(Morphology::default());
    }
    shown
}

/// Drop features that are true in the data's terms but would mislead a learner.
fn for_learners(
    mut reading: Morphology,
    heteronym: &Heteronym<String>,
    language: Language,
) -> Morphology {
    // None of our languages has a dual: два and beide are marked as one
    // because they mean two.
    if reading.number == Some(Number::Dual) {
        reading.number = None;
    }
    // Possessives have an owner and a thing owned, but one label. The form
    // follows the thing owned, and the meaning already says whose it is.
    if heteronym.pos == PartOfSpeech::Det || is_possessive(&heteronym.lemma, language) {
        reading.person = None;
        reading.politeness = None;
    }
    // A command to usted, Lei or você borrows its form from the third person,
    // but it still says "you".
    if is_command(&reading) && reading.person == Some(Person::Third) {
        match language {
            Language::SpanishLatinAmerican | Language::SpanishPeninsular | Language::Italian => {
                reading.person = Some(Person::Second);
                if reading.number != Some(Number::Plural) {
                    reading.politeness = Some(Polite::Formal);
                }
            }
            Language::PortugueseBrazilian | Language::PortugueseEuropean => {
                reading.person = Some(Person::Second);
            }
            _ => {}
        }
    }
    if reading.person == Some(Person::Zeroth) {
        reading.number = None;
    }
    // Only "you" forms are formal or informal in these languages.
    if matches!(
        language,
        Language::German | Language::Italian | Language::Russian | Language::French
    ) && matches!(heteronym.pos, PartOfSpeech::Verb | PartOfSpeech::Aux)
        && reading.person != Some(Person::Second)
    {
        reading.politeness = None;
    }
    reading
}

/// Possessives that are also tagged as pronouns or adjectives ("ours").
fn is_possessive(lemma: &str, language: Language) -> bool {
    let lemmas = match language {
        Language::SpanishLatinAmerican | Language::SpanishPeninsular => {
            "mi mío tu tuyo su suyo nuestro vuestro"
        }
        Language::PortugueseBrazilian | Language::PortugueseEuropean => "meu teu seu nosso vosso",
        Language::Italian => "mio tuo suo nostro vostro",
        Language::French => "mon mien ton tien son sien notre nôtre votre vôtre",
        Language::German => "mein dein sein unser euer",
        Language::Russian => "мой твой свой наш ваш",
        _ => "",
    };
    lemmas.split(' ').any(|possessive| possessive == lemma)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_follow_what_the_entry_teaches() {
        let heteronym = |lemma: &str, pos| Heteronym {
            word: lemma.to_string(),
            lemma: lemma.to_string(),
            pos,
        };
        let finite = |person, mood| Morphology {
            person: Some(person),
            number: Some(Number::Singular),
            mood: Some(mood),
            ..Default::default()
        };
        let listens = finite(Person::Third, Mood::Indicative);
        let may_listen = finite(Person::Third, Mood::Subjunctive);
        let listen = finite(Person::Second, Mood::Imperative);
        let all = [listens, may_listen, listen];
        let verb = heteronym("écouter", PartOfSpeech::Verb);
        let shown = |readings: &[Morphology], taught| {
            taught_readings(&verb, readings, taught, Language::French)
        };
        assert_eq!(shown(&all, Use::Command), [listen]);
        assert_eq!(shown(&all, Use::Other), [listens]);
        assert_eq!(shown(&all, Use::Both), [listens, listen]);
        assert_eq!(shown(&[may_listen, listen], Use::Other), [may_listen]);
        assert_eq!(shown(&[listen], Use::Other), [listen]);
        assert_eq!(shown(&[may_listen], Use::Other), [may_listen]);
        assert_eq!(
            shown(&[Morphology::default()], Use::Other),
            [Morphology::default()]
        );

        for (word, lemma, language, expected) in [
            ("pedírtelo", "pedir", Language::SpanishLatinAmerican, true),
            ("pediremos", "pedir", Language::SpanishLatinAmerican, false),
            ("pídeselo", "pedir", Language::SpanishLatinAmerican, false),
            ("sederti", "sedere", Language::Italian, true),
            ("sedersene", "sedere", Language::Italian, true),
            ("siediti", "sedere", Language::Italian, false),
        ] {
            let heteronym = Heteronym {
                word: word.to_string(),
                ..heteronym(lemma, PartOfSpeech::Verb)
            };
            assert_eq!(
                is_infinitive_with_pronouns(&heteronym, language),
                expected,
                "{word}"
            );
        }

        let ours = Morphology {
            person: Some(Person::First),
            number: Some(Number::Singular),
            ..Default::default()
        };
        assert_eq!(
            taught_readings(
                &heteronym("nuestro", PartOfSpeech::Pron),
                &[ours],
                Use::Other,
                Language::SpanishLatinAmerican
            ),
            [Morphology {
                person: None,
                ..ours
            }]
        );
    }
}
