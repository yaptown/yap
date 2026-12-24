use crate::features::{Case, Mood, Morphology, WordPrefix};
use crate::{
    Atom, Gram, GramDefinition, Language, Literal, OtherWord, OtherWordType, PartOfSpeech,
    Whitespace, Word, WordType, atoms_to_literals, literals_to_text,
};

/// Phrases whose words a sentence nearly always keeps apart ("não vi
/// ninguém"). Side by side they read as a mistake, so the front shows the gap.
fn split_phrases(language: Language) -> &'static [&'static str] {
    match language {
        Language::French => &[
            "ne … aucun",
            "ne … guère",
            "ne … jamais",
            "ne … nulle part",
            "ne … pas",
            "ne … personne",
            "ne … plus",
            "ne … point",
            "ne … que",
            "ne … rien",
        ],
        Language::SpanishLatinAmerican | Language::SpanishPeninsular => &[
            "ni … ni",
            "no … más que",
            "no … nada",
            "no … nadie",
            "no … ninguna",
            "no … ninguno",
            "no … nunca",
            "no … sino",
            "no solo … sino también",
            "no sólo … sino también",
        ],
        Language::PortugueseBrazilian | Language::PortugueseEuropean => &[
            "não … jamais",
            "não … mais",
            "não … nada",
            "não … nenhum",
            "não … nenhuma",
            "não … ninguém",
            "não … nunca",
            "não … senão",
            "não só … mas também",
            "nem … nem",
        ],
        Language::German => &[
            "entweder … oder",
            "je … desto",
            "je … umso",
            "nicht … sondern",
            "nicht nur … sondern auch",
            "sowohl … als auch",
            "weder … noch",
        ],
        Language::Italian => &[
            "non … che",
            "non … mai",
            "non … nessuno",
            "non … niente",
            "non … nulla",
            "non … più",
            "non solo … ma anche",
            "né … né",
        ],
        Language::Korean => &[
            "도 … 도",
            "든 … 든",
            "아무 … 나",
            "아무 … 도",
            "아무 … 이나",
        ],
        Language::English
        | Language::Russian
        | Language::Hindi
        | Language::Thai
        | Language::Japanese
        | Language::ChineseSimplified
        | Language::ChineseTraditional => &[],
    }
}

/// The words on a written card's front, after any prefix.
pub fn front_literals(gram: &Gram<String>, language: Language) -> Vec<Literal<String>> {
    let mut literals = atoms_to_literals(gram.atoms(), language);
    let text = literals_to_text(&literals);
    if let Some(split) = split_phrases(language)
        .iter()
        .find(|split| split.replace(" … ", " ") == text)
    {
        let gap = split.split(' ').position(|word| word == "…").unwrap();
        literals.insert(
            gap,
            Literal {
                word: Word {
                    text: "…".to_string(),
                    word_type: WordType::Other(OtherWord {
                        other_tag: OtherWordType::Punct,
                    }),
                },
                whitespace: Whitespace::Space,
            },
        );
    }
    literals
}

/// Grammatical context displayed before a written gram. A spelling taught as a
/// command takes none: "écoute" (listen!) is not "j'écoute".
pub fn compute_word_prefix(
    gram: &Gram<String>,
    taught_readings: &[Morphology],
    language: Language,
) -> Option<WordPrefix> {
    match gram.atoms() {
        [Atom::Tok(word)] => {
            let WordType::Heteronym(h) = &word.word_type else {
                return None;
            };
            if taught_readings
                .iter()
                .any(|reading| reading.mood == Some(Mood::Imperative))
            {
                return None;
            }
            let nominative = taught_readings.iter().find(|reading| {
                h.pos == PartOfSpeech::Noun && reading.case == Some(Case::Nominative)
            });
            nominative
                .or(taught_readings.first())?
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
    let display = literals_to_text(&front_literals(gram, language));
    let readings = match definition {
        GramDefinition::Dictionary(entry) => entry.taught_readings.as_slice(),
        GramDefinition::Phrasebook(_) => &[],
    };
    match compute_word_prefix(gram, readings, language) {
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
            morphology: vec![],
            taught_readings: vec![Morphology {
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
    fn split_phrases_show_their_gap() {
        let gram = |words: &[&str]| {
            Gram(
                words
                    .iter()
                    .map(|word| {
                        Atom::Tok(Word {
                            text: word.to_string(),
                            word_type: WordType::Heteronym(Heteronym {
                                word: word.to_string(),
                                lemma: word.to_string(),
                                pos: PartOfSpeech::Adv,
                            }),
                        })
                    })
                    .collect(),
            )
        };
        let front = |words, language| literals_to_text(&front_literals(&gram(words), language));
        assert_eq!(
            front(&["não", "ninguém"], Language::PortugueseBrazilian),
            "não … ninguém"
        );
        assert_eq!(
            front(&["ne", "nulle", "part"], Language::French),
            "ne … nulle part"
        );
        assert_eq!(
            front(&["ne", "pas", "avoir"], Language::French),
            "ne pas avoir"
        );
    }

    #[test]
    fn prefix_follows_the_taught_reading() {
        use crate::features::{Tense, VerbForm};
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
        let command = finite(Person::Second, Mood::Imperative);
        let indicative = finite(Person::First, Mood::Indicative);
        let subjunctive = finite(Person::First, Mood::Subjunctive);
        assert_eq!(front("reste", Verb, French, &[indicative]), "je");
        assert_eq!(front("reste", Verb, French, &[command]), "");
        assert_eq!(front("reste", Verb, French, &[indicative, command]), "");
        assert_eq!(
            front("venha", Verb, PortugueseBrazilian, &[subjunctive]),
            ""
        );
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
