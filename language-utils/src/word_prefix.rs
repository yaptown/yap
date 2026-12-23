use crate::features::{Case, Morphology, WordPrefix};
use crate::{Atom, Gram, GramDefinition, Language, PartOfSpeech, WordType};

/// Grammatical context displayed before a written gram.
pub fn compute_word_prefix(
    gram: &Gram<String>,
    morphology: &[Morphology],
    language: Language,
) -> Option<WordPrefix> {
    match gram.atoms() {
        [Atom::Tok(word)] => {
            let WordType::Heteronym(h) = &word.word_type else {
                return None;
            };
            let readings = Morphology::ordinary_readings(morphology);
            let nominative = readings.iter().find(|reading| {
                h.pos == PartOfSpeech::Noun && reading.case == Some(Case::Nominative)
            });
            nominative
                .or(readings.first())
                .copied()
                // An all-unknown noun still gets its language's default article.
                .or((!morphology.is_empty()).then(Morphology::default))?
                .get_prefix(&h.word, h.pos, language)
        }
        [] | [_] => None,
        _ => Morphology::get_multiword_prefix(gram, language),
    }
}

/// Exact written front; callers supply the most frequent sense's definition.
pub fn prefixed_text(
    gram: &Gram<String>,
    definition: &GramDefinition,
    language: Language,
) -> String {
    let display = gram.to_display_string(language);
    let morphology = match definition {
        GramDefinition::Dictionary(entry) => entry.morphology.as_slice(),
        GramDefinition::Phrasebook(_) => &[],
    };
    match compute_word_prefix(gram, morphology, language) {
        Some(prefix) => format!("{}{}{display}", prefix.prefix, prefix.separator),
        None => display,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{Number, Person};
    use crate::{DictionaryEntry, Heteronym, Word};

    #[test]
    fn french_third_person_est_has_same_front_as_il_est() {
        let gram = |words: &[(&str, PartOfSpeech)]| {
            Gram(
                words
                    .iter()
                    .map(|(text, pos)| {
                        Atom::Tok(Word {
                            text: (*text).into(),
                            word_type: WordType::Heteronym(Heteronym {
                                word: (*text).into(),
                                lemma: (*text).into(),
                                pos: *pos,
                            }),
                        })
                    })
                    .collect(),
            )
        };
        let est = gram(&[("est", PartOfSpeech::Verb)]);
        let phrase = gram(&[("il", PartOfSpeech::Pron), ("est", PartOfSpeech::Verb)]);
        let definition = GramDefinition::Dictionary(DictionaryEntry {
            target_language_word: "est".into(),
            definitions: vec![],
            segments: vec![],
            morphology: vec![Morphology {
                person: Some(Person::Third),
                number: Some(Number::Singular),
                ..Default::default()
            }],
        });
        assert_eq!(prefixed_text(&est, &definition, Language::French), "il est");
        assert_eq!(
            prefixed_text(&est, &definition, Language::French),
            prefixed_text(&phrase, &definition, Language::French)
        );
    }

    #[test]
    fn prefix_follows_the_most_ordinary_reading() {
        use crate::features::{Mood, Tense, VerbForm};
        let front = |word: &str, pos, language, readings: &[Morphology]| {
            let gram = Gram(vec![Atom::Tok(Word {
                text: word.into(),
                word_type: WordType::Heteronym(Heteronym {
                    word: word.into(),
                    lemma: word.into(),
                    pos,
                }),
            })]);
            compute_word_prefix(&gram, readings, language)
                .map(|prefix| prefix.prefix)
                .unwrap_or_default()
        };
        let finite = |person, mood| Morphology {
            person: Some(person),
            number: Some(Number::Singular),
            mood: Some(mood),
            ..Default::default()
        };
        let infinitive = Morphology {
            verb_form: Some(VerbForm::Infinitive),
            ..Default::default()
        };
        let past = Morphology {
            tense: Some(Tense::Past),
            ..Default::default()
        };
        use Language::{English, French, German, PortugueseBrazilian, SpanishLatinAmerican};
        use PartOfSpeech::{Noun, Verb};
        assert_eq!(front("said", Verb, English, &[past]), "");
        assert_eq!(front("come", Verb, English, &[infinitive, past]), "to");
        let venha = [
            finite(Person::First, Mood::Subjunctive),
            finite(Person::Third, Mood::Imperative),
        ];
        assert_eq!(front("venha", Verb, PortugueseBrazilian, &venha), "");
        let reste = [
            finite(Person::Second, Mood::Imperative),
            finite(Person::First, Mood::Indicative),
        ];
        assert_eq!(front("reste", Verb, French, &reste), "je");
        let waere = [finite(Person::First, Mood::Subjunctive)];
        assert_eq!(front("wäre", Verb, German, &waere), "ich");
        let feminine = Morphology {
            gender: Some(crate::features::Gender::Feminine),
            ..Default::default()
        };
        for (article, nouns) in [
            ("el", "agua acta aura asma álgebra águila hambre haya alza"),
            ("la", "casa abuela aguja amistad actriz alianza anchoa app"),
        ] {
            for noun in nouns.split(' ') {
                assert_eq!(
                    front(noun, Noun, SpanishLatinAmerican, &[feminine]),
                    article,
                    "{noun}"
                );
            }
        }
        let plural_only = Morphology {
            number: Some(Number::PluraleTantum),
            ..Default::default()
        };
        assert_eq!(front("Eltern", Noun, German, &[plural_only]), "die");
        assert_eq!(front("chat", Noun, French, &[Morphology::default()]), "le");
    }
}
