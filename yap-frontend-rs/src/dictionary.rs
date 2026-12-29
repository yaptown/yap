use language_utils::features::WordPrefix;
use language_utils::text_cleanup::remove_accents_lowercase;
use language_utils::{GramDefinition, Language, SpurGram, TaggedGram};
use rustc_hash::{FxHashMap, FxHashSet};
use yap_frontend_reducers::{DefinitionView, definition_view};

use crate::{
    AudioRequest, CardData, CardIndicator, Deck, DeckEvent, LanguageEvent, LanguageEventContent,
};
use language_utils::{TtsProvider, TtsRequest};

/// Get dictionary words ordered by frequency (most common first).
/// Optionally filters by search query (accent-insensitive) and limits results.
#[bridgerton::bridge]
impl Deck {
    pub fn get_gram_dictionary_entries(
        &self,
        search_query: Option<String>,
        limit: usize,
    ) -> Vec<DictionaryWord> {
        self.get_gram_dictionary_page(search_query, 0, limit)
    }

    /// A bounded page in the same relevance/frequency order as dictionary search.
    /// Native callers must not transfer the whole dictionary through the bridge.
    pub fn get_gram_dictionary_page(
        &self,
        search_query: Option<String>,
        offset: usize,
        limit: usize,
    ) -> Vec<DictionaryWord> {
        let language_pack = &self.context.language_pack;
        let target_language = self.context.course.target_language;

        let query = search_query
            .filter(|q| !q.trim().is_empty())
            .map(|q| remove_accents_lowercase(&q));

        // Preserve the primary index even when only a later sense matches.
        let mut words = FxHashMap::default();
        for (frequency_index, (spur_gram, _)) in language_pack.sense_frequencies.iter().enumerate()
        {
            let Some(gram_def) = language_pack.definition_metadata(spur_gram) else {
                continue;
            };
            if !language_pack.is_visible(*spur_gram, target_language) {
                continue;
            }
            let word = words
                .entry(spur_gram.gram)
                .or_insert((frequency_index, None));
            // All matching senses have the same display-based relevance.
            if word.1.is_some() {
                continue;
            }
            let relevance = if let Some(q) = &query {
                let display_text = language_pack
                    .resolve_gram(&spur_gram.gram)
                    .to_display_string(target_language);
                let normalized_display = remove_accents_lowercase(&display_text);
                let definition_contains = match gram_def {
                    GramDefinition::Dictionary(dict_def) => dict_def.definitions.iter().any(|d| {
                        remove_accents_lowercase(&language_pack.definition_text(&d.native))
                            .contains(q.as_str())
                    }),
                    GramDefinition::Phrasebook(pb_def) => {
                        remove_accents_lowercase(&language_pack.definition_text(&pb_def.meaning))
                            .contains(q.as_str())
                    }
                };
                if !normalized_display.contains(q.as_str()) && !definition_contains {
                    continue;
                }
                // Exact match, starts-with, then contains (including definition-only).
                if normalized_display == *q {
                    0
                } else if normalized_display.starts_with(q.as_str()) {
                    1
                } else {
                    2
                }
            } else {
                0
            };
            word.1 = Some(relevance);
        }
        let mut entries: Vec<(u8, usize)> = words
            .into_values()
            .filter_map(|(index, relevance)| relevance.map(|relevance| (relevance, index)))
            .collect();

        let end = offset.saturating_add(limit).min(entries.len());
        if end < entries.len() {
            entries.select_nth_unstable(end);
            entries.truncate(end);
        }
        entries.sort_unstable();
        entries
            .into_iter()
            .skip(offset)
            .filter_map(|(_, index)| self.gram_dictionary_entry(index))
            .collect()
    }

    /// Build the whole word containing any member sense's frequency index.
    /// Returns None for an invalid index or a word with no defined senses.
    pub fn gram_dictionary_entry(&self, frequency_index: usize) -> Option<DictionaryWord> {
        let language_pack = &self.context.language_pack;
        let target_language = self.context.course.target_language;
        let (spur_gram, _) = language_pack.sense_frequencies.get_index(frequency_index)?;
        let mut senses: Vec<_> = language_pack
            .visible_senses(spur_gram.gram, target_language)
            .iter()
            .filter_map(|sense_gram| {
                let definition = definition_view(language_pack.gram_definition(sense_gram)?);
                let frequency_index = language_pack.sense_frequencies.get_index_of(sense_gram)?;
                Some(DictionarySense {
                    frequency_index,
                    is_in_deck: self.sense_in_deck(*sense_gram),
                    gloss: definition
                        .senses
                        .iter()
                        .take(2)
                        .map(|sense| sense.meaning.as_str())
                        .collect::<Vec<_>>()
                        .join("; "),
                    definition,
                })
            })
            .collect();
        senses.sort_unstable_by_key(|sense| sense.frequency_index);
        let primary = senses.first()?;
        let resolved_gram = language_pack.resolve_gram(&spur_gram.gram);
        let display_text = resolved_gram.to_display_string(target_language);
        let primary_gram = *language_pack
            .sense_frequencies
            .get_index(primary.frequency_index)?
            .0;
        let ruby = crate::ruby::word_ruby(
            &display_text,
            language_pack.readings_for_sense(primary_gram).next(),
            target_language,
            &language_pack.sentences.ruby_segmentations,
        );
        Some(DictionaryWord {
            ruby,
            display_text,
            frequency_index: primary.frequency_index,
            prefix: language_pack.word_prefix(spur_gram.gram, target_language),
            is_phrase: primary.definition.is_phrase,
            target_language,
            senses,
        })
    }

    /// Count distinct words with at least one defined sense.
    pub fn get_gram_dictionary_count(&self) -> usize {
        let language_pack = &self.context.language_pack;
        language_pack
            .sense_frequencies
            .iter()
            .filter(|(spur_gram, _)| {
                language_pack.gram_definitions.contains_key(spur_gram)
                    && language_pack.is_visible(**spur_gram, self.context.course.target_language)
            })
            .map(|(spur_gram, _)| spur_gram.gram)
            .collect::<FxHashSet<_>>()
            .len()
    }

    /// Create a DeckEvent for adding a gram/phrase by its frequency index
    pub fn add_gram_by_frequency_index(&self, frequency_index: usize) -> Option<DeckEvent> {
        let language_pack = &self.context.language_pack;
        let (spur_gram, _freq) = language_pack.sense_frequencies.get_index(frequency_index)?;

        let card = CardIndicator::WrittenGram { gram: *spur_gram };
        let resolved_card = card.resolve(&language_pack.string_rodeo, &language_pack.gram_rodeo);

        Some(DeckEvent::Language(LanguageEvent {
            target_language: self.context.course.target_language,
            native_language: self.context.course.native_language,
            content: LanguageEventContent::AddCards {
                cards: vec![resolved_card],
                sentence_list: None,
            },
        }))
    }
}

impl Deck {
    /// Whether the learner added this sense, or a same-text member of its
    /// redundancy set.
    pub(crate) fn sense_in_deck(&self, sense: TaggedGram<SpurGram>) -> bool {
        let language_pack = &self.context.language_pack;
        let display = |gram: &TaggedGram<SpurGram>| {
            language_pack
                .resolve_gram(&gram.gram)
                .to_display_string(self.context.course.target_language)
        };
        language_pack
            .redundant_with(sense)
            .iter()
            .filter(|member| display(member) == display(&sense))
            .any(|gram| {
                let card = CardIndicator::WrittenGram { gram: *gram };
                matches!(self.cards.get(&card), Some(CardData::Added { .. }))
            })
    }
}

pub(crate) fn word_audio_request(text: &str, language: Language) -> AudioRequest {
    AudioRequest {
        request: TtsRequest {
            text: text.to_string(),
            language,
            is_ssml: false,
            instructions: None,
            speed: 1.0,
            verification_hints: Vec::new(),
            voice: None,
        },
        provider: TtsProvider::Google,
    }
}

#[derive(Debug, Clone)]
#[bridgerton::bridge(opaque)]
pub struct DictionaryWord {
    display_text: String,
    ruby: Vec<language_utils::readings::RubySegment>,
    frequency_index: usize,
    prefix: Option<WordPrefix>,
    is_phrase: bool,
    target_language: Language,
    senses: Vec<DictionarySense>,
}

#[bridgerton::bridge(transparent)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DictionarySense {
    pub frequency_index: usize,
    pub is_in_deck: bool,
    pub gloss: String,
    pub definition: DefinitionView,
}

#[bridgerton::bridge]
impl DictionaryWord {
    #[bridge(getter)]
    pub fn ruby(&self) -> Vec<language_utils::readings::RubySegment> {
        self.ruby.clone()
    }

    #[bridge(getter)]
    pub fn display_text(&self) -> String {
        self.display_text.clone()
    }

    #[bridge(getter)]
    pub fn frequency_index(&self) -> usize {
        self.frequency_index
    }

    #[bridge(getter)]
    pub fn is_phrase(&self) -> bool {
        self.is_phrase
    }

    #[bridge(getter)]
    pub fn target_language(&self) -> Language {
        self.target_language
    }

    #[bridge(getter)]
    pub fn prefix(&self) -> Option<WordPrefix> {
        self.prefix.clone()
    }

    #[bridge(getter)]
    pub fn senses(&self) -> Vec<DictionarySense> {
        self.senses.clone()
    }

    /// A short word-level summary, taking the first meaning of up to two senses.
    #[bridge(getter)]
    pub fn gloss(&self) -> String {
        self.senses
            .iter()
            .filter_map(|sense| sense.definition.senses.first())
            .take(2)
            .map(|sense| sense.meaning.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    }

    #[bridge(getter)]
    pub fn audio_request(&self) -> AudioRequest {
        word_audio_request(&self.display_text, self.target_language)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Context, DeckState};
    use language_utils::{Atom, Gram, WordType};
    use language_utils::{
        Course, DictionaryEntry, GramVocabEntry, Heteronym, PartOfSpeech, PronunciationData,
        ReadingGramFrequencyEntry as GramFrequencyEntry, TaggedGram, TargetToNativeWord, Word,
    };
    use pack_builder::{ConsolidatedLanguageData, GramFrequencyList};
    use std::{collections::BTreeMap, num::NonZeroU32, sync::Arc};

    // Entirely synthetic: these tests must never load the regenerating packs on disk.
    fn deck() -> Deck {
        deck_with_redundancies(BTreeMap::new())
    }

    fn deck_with_redundancies(
        redundant_senses: BTreeMap<String, Vec<Vec<TaggedGram<Gram<String>>>>>,
    ) -> Deck {
        let rows: &[(&str, u32, &[&str])] = &[
            ("bank", 3, &[]),
            ("bank", 2, &["finance", "credit", "lender"]),
            ("river", 0, &["water beside a bank"]),
            ("bank", 1, &["shore", "slope"]),
            ("banked", 0, &["deposited"]),
            ("embankment", 0, &["wall"]),
            ("missing", 0, &[]),
        ];
        let gram = |word: &str| {
            Gram(vec![Atom::Tok(Word {
                text: word.into(),
                word_type: WordType::Heteronym(Heteronym {
                    word: word.into(),
                    lemma: word.into(),
                    pos: PartOfSpeech::Noun,
                }),
            })])
        };
        let tagged = |word: &str, sense| TaggedGram {
            gram: gram(word),
            sense: NonZeroU32::new(sense),
        };
        let course = Course {
            target_language: Language::English,
            native_language: Language::French,
        };
        let pack = pack_builder::build(
            ConsolidatedLanguageData {
                redundant_senses,
                breakdown_glosses: Default::default(),
                strokes: Default::default(),
                target_language_sentences: vec![],
                translations: vec![],
                nlp_sentences: vec![],
                phrasebook: BTreeMap::new(),
                proper_noun_definitions: BTreeMap::new(),
                source_gram_frequencies: FxHashMap::default(),
                word_to_pronunciation: vec![],
                pronunciation_to_words: vec![],
                minimal_pairs: vec![],
                pronunciation_data: PronunciationData {
                    sounds: vec![],
                    guides: vec![],
                    pattern_frequencies: vec![],
                },
                homophone_practice: BTreeMap::new(),
                movies: FxHashMap::default(),
                books: FxHashMap::default(),
                stories: vec![],
                sentence_sources: vec![],
                gram_vocabulary: ["bank", "river", "banked", "embankment", "missing"]
                    .into_iter()
                    .map(|word| GramVocabEntry {
                        atoms: gram(word),
                        frequency: 10,
                    })
                    .collect(),
                gram_frequencies: GramFrequencyList {
                    entries: rows
                        .iter()
                        .map(|(word, sense, _)| GramFrequencyEntry {
                            count: 10,
                            direct_count: 10,
                            disambiguation_key: 0,
                            gram: language_utils::ReadingTaggedGram::without_reading(tagged(
                                word, *sense,
                            )),
                        })
                        .collect(),
                    total_count: 70,
                },
                encoded_sentences: vec![],
                sentence_phonemes: Default::default(),
                gram_dictionary: rows
                    .iter()
                    .filter(|(_, _, meanings)| !meanings.is_empty())
                    .map(|(word, sense, meanings)| {
                        (
                            tagged(word, *sense),
                            DictionaryEntry {
                                target_language_word: (*word).into(),
                                definitions: meanings
                                    .iter()
                                    .map(|meaning| TargetToNativeWord {
                                        native: (*meaning).into(),
                                        note: None,
                                        note_is_curated: false,
                                        example_sentence_target_language: String::new(),
                                        example_sentence_native_language: String::new(),
                                        cognate: false,
                                        false_cognate: false,
                                    })
                                    .collect(),
                                morphology: vec![],
                                taught_readings: vec![],
                                segments: vec![],
                            },
                        )
                    })
                    .collect(),
                morphemes: BTreeMap::new(),
                human_audio: FxHashMap::default(),
                pronunciation_audio: FxHashMap::default(),
            },
            course,
            None,
        );
        let context = Context {
            study_goal: None,
            language_pack: Arc::new(pack),
            course,
            timezone: chrono::FixedOffset::east_opt(0).unwrap(),
        };
        <Deck as weapon::AppState>::finalize(DeckState::new(), &context)
    }

    #[test]
    fn pages_and_lookup_group_defined_senses_by_word() {
        let deck = deck();
        assert_eq!(deck.get_gram_dictionary_count(), 4);
        let indices = |entries: Vec<DictionaryWord>| {
            entries
                .iter()
                .map(DictionaryWord::frequency_index)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            indices(deck.get_gram_dictionary_entries(None, 100)),
            [1, 2, 4, 5]
        );
        assert_eq!(indices(deck.get_gram_dictionary_page(None, 1, 2)), [2, 4]);
        assert!(
            deck.get_gram_dictionary_page(None, usize::MAX, 1)
                .is_empty()
        );
        assert!(deck.get_gram_dictionary_page(None, 0, 0).is_empty());
        for index in [0, 1, 3] {
            let word = deck.gram_dictionary_entry(index).unwrap();
            assert_eq!(word.frequency_index(), 1);
            assert_eq!(word.display_text(), "bank");
            assert_eq!(
                word.senses
                    .iter()
                    .map(|sense| sense.frequency_index)
                    .collect::<Vec<_>>(),
                [1, 3]
            );
            assert_eq!(word.senses[0].gloss, "finance; credit");
            assert_eq!(word.gloss(), "finance; shore");
        }
        assert!(deck.gram_dictionary_entry(6).is_none());
        assert!(deck.gram_dictionary_entry(usize::MAX).is_none());
    }

    #[test]
    fn search_matches_any_sense_but_keeps_the_primary_index() {
        let deck = deck();
        let words = deck.get_gram_dictionary_entries(Some("SHÔRE".into()), 10);
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].frequency_index(), 1);
        assert_eq!(words[0].senses.len(), 2);
        let words = deck.get_gram_dictionary_entries(Some("bank".into()), 10);
        assert_eq!(
            words
                .iter()
                .map(DictionaryWord::frequency_index)
                .collect::<Vec<_>>(),
            [1, 4, 2, 5]
        );
        assert!(
            deck.get_gram_dictionary_entries(Some("absent".into()), 10)
                .is_empty()
        );
    }

    #[test]
    fn redundancy_filters_search_and_credits_hidden_cards() {
        let mut deck = deck();
        let pack = &deck.context.language_pack;
        let bare = pack.sense_frequencies.get_index(1).unwrap().0.gram;
        let members = pack
            .senses_of(bare)
            .iter()
            .copied()
            .filter(|sense| sense.sense.is_some_and(|id| id.get() <= 2))
            .map(|sense| sense.map(|gram| pack.resolve_gram(&gram)))
            .collect();
        let text = pack
            .string_rodeo
            .resolve(&pack.sentences.prefixed_text[&bare])
            .to_string();
        deck = deck_with_redundancies(BTreeMap::from([(text, vec![members])]));
        assert!(
            deck.get_gram_dictionary_entries(Some("shore".into()), 10)
                .is_empty()
        );
        let word = deck.gram_dictionary_entry(3).unwrap();
        assert_eq!(word.senses.len(), 1);
        assert_eq!(word.senses[0].frequency_index, 1);
        assert!(!word.senses[0].is_in_deck);
        let event = deck.add_gram_by_frequency_index(3).unwrap();
        let context = deck.context.clone();
        let event = weapon::data_model::Timestamped {
            timestamp: chrono::Utc::now(),
            within_device_events_index: 0,
            timezone: context.timezone,
            event,
        };
        let state =
            <Deck as weapon::AppState>::process_event(DeckState::from(deck), &context, &event);
        let deck = <Deck as weapon::AppState>::finalize(state, &context);
        let word = deck.gram_dictionary_entry(1).unwrap();
        assert!(word.senses[0].is_in_deck);
        let pack = &deck.context.language_pack;
        let shown = *pack.sense_frequencies.get_index(1).unwrap().0;
        let hidden = *pack.sense_frequencies.get_index(3).unwrap().0;
        assert!(!matches!(
            deck.cards.get(&CardIndicator::WrittenGram { gram: shown }),
            Some(CardData::Added { .. })
        ));
        assert!(matches!(
            deck.cards.get(&CardIndicator::WrittenGram { gram: hidden }),
            Some(CardData::Added { .. })
        ));
    }

    #[test]
    fn adding_a_sense_leaves_its_siblings_unadded() {
        let deck = deck();
        let event = deck.add_gram_by_frequency_index(3).unwrap();
        let context = deck.context.clone();
        let event = weapon::data_model::Timestamped {
            timestamp: chrono::Utc::now(),
            within_device_events_index: 0,
            timezone: context.timezone,
            event,
        };
        let state =
            <Deck as weapon::AppState>::process_event(DeckState::from(deck), &context, &event);
        let deck = <Deck as weapon::AppState>::finalize(state, &context);
        let word = deck.gram_dictionary_entry(1).unwrap();
        assert!(!word.senses[0].is_in_deck);
        assert!(word.senses[1].is_in_deck);
    }
}

#[cfg(test)]
mod translation_sense_tests {
    use super::*;
    use crate::{CardData, Context, DeckEvent, DeckState};
    use language_utils::{Atom, Gram, WordType};
    use language_utils::{
        Course, DictionaryEntry, GramVocabEntry, Heteronym, MultiwordTermMatch, OtherWord,
        OtherWordType, PartOfSpeech, ReadingGramFrequencyEntry as GramFrequencyEntry, SentenceGram,
        SentenceGrams, TaggedGram, TargetToNativeWord, Word,
        autograde::{LiteralGrades, Remembered},
    };
    use pack_builder::{ConsolidatedLanguageData, GramFrequencyList};
    use std::{collections::BTreeMap, num::NonZeroU32, sync::Arc};

    fn gram(text: &str, sense: u32) -> TaggedGram<Gram<String>> {
        TaggedGram {
            gram: Gram(
                text.split_whitespace()
                    .map(|word| {
                        Atom::Tok(Word {
                            text: word.into(),
                            word_type: if word == "-" {
                                WordType::Other(OtherWord {
                                    other_tag: OtherWordType::Punct,
                                })
                            } else {
                                WordType::Heteronym(Heteronym {
                                    word: word.into(),
                                    lemma: word.into(),
                                    pos: PartOfSpeech::Noun,
                                })
                            },
                        })
                    })
                    .collect(),
            ),
            sense: NonZeroU32::new(sense),
        }
    }

    fn deck() -> Deck {
        deck_with_redundancies(BTreeMap::new())
    }

    fn deck_with_redundancies(
        redundant_senses: BTreeMap<String, Vec<Vec<TaggedGram<Gram<String>>>>>,
    ) -> Deck {
        // Sense 1 is deliberately first in the inventory; sense 2 must never
        // silently become sense 1 when grading an occurrence or an inner word.
        let entries = [
            gram("bank", 1),
            gram("bank", 2),
            gram("river", 0),
            gram("river bank", 0),
            gram("river - bank", 0),
        ];
        deck_with_entries_and_redundancies(&entries, redundant_senses)
    }

    fn deck_with_entries_and_redundancies(
        entries: &[TaggedGram<Gram<String>>],
        redundant_senses: BTreeMap<String, Vec<Vec<TaggedGram<Gram<String>>>>>,
    ) -> Deck {
        let encoded = |grams, multiword_terms| SentenceGrams {
            grams,
            capitalize_first: true,
            multiword_terms,
            low_confidence_multiword_terms: vec![],
        };
        let sentences: Vec<(String, SentenceGrams<TaggedGram<Gram<String>>>)> = vec![
            (
                "Bank".into(),
                encoded(vec![SentenceGram::Learnable(gram("bank", 2))], vec![]),
            ),
            (
                "Bank bank".into(),
                encoded(
                    vec![
                        SentenceGram::Learnable(gram("bank", 1)),
                        SentenceGram::Learnable(gram("bank", 2)),
                    ],
                    vec![],
                ),
            ),
            (
                "River bank".into(),
                encoded(vec![SentenceGram::Learnable(gram("river bank", 0))], vec![]),
            ),
            (
                "River-bank".into(),
                encoded(
                    vec![SentenceGram::Learnable(gram("river - bank", 0))],
                    vec![],
                ),
            ),
            (
                "Bank river bank".into(),
                encoded(
                    vec![
                        SentenceGram::Learnable(gram("bank", 1)),
                        SentenceGram::Learnable(gram("river", 0)),
                        SentenceGram::Learnable(gram("bank", 2)),
                    ],
                    vec![MultiwordTermMatch {
                        gram: gram("river bank", 0),
                        matched_word_indices: vec![1, 2],
                    }],
                ),
            ),
        ];
        // Like the generator, ship only sentences and phrase matches whose senses are ranked.
        let sentences: Vec<_> = sentences
            .into_iter()
            .filter(|(_, s)| {
                s.grams
                    .iter()
                    .filter_map(SentenceGram::learnable)
                    .all(|g| entries.contains(g))
            })
            .map(|(text, mut s)| {
                s.multiword_terms
                    .retain(|term| entries.contains(&term.gram));
                (text, s)
            })
            .collect();
        let course = Course {
            target_language: Language::English,
            native_language: Language::French,
        };
        let data = ConsolidatedLanguageData {
            redundant_senses,
            target_language_sentences: sentences.iter().map(|(text, _)| text.clone()).collect(),
            translations: sentences
                .iter()
                .map(|(text, _)| (text.clone(), vec!["Une traduction".into()]))
                .collect(),
            encoded_sentences: sentences
                .into_iter()
                .map(|(text, sentence)| {
                    (
                        text,
                        sentence.map(language_utils::ReadingTaggedGram::without_reading),
                    )
                })
                .collect(),
            gram_vocabulary: entries
                .iter()
                .map(|g| GramVocabEntry {
                    atoms: g.gram.clone(),
                    frequency: 10,
                })
                .collect(),
            gram_frequencies: GramFrequencyList {
                entries: entries
                    .iter()
                    .map(|g| GramFrequencyEntry {
                        gram: language_utils::ReadingTaggedGram::without_reading(g.clone()),
                        count: if *g == gram("bank", 1) { 30 } else { 10 },
                        direct_count: if *g == gram("bank", 1) { 30 } else { 10 },
                        disambiguation_key: 0,
                    })
                    .collect(),
                total_count: 60,
            },
            gram_dictionary: entries
                .iter()
                .map(|g| {
                    (
                        g.clone(),
                        DictionaryEntry {
                            target_language_word: g.to_display_string(Language::English),
                            definitions: vec![TargetToNativeWord {
                                native: "meaning".into(),
                                note: None,
                                note_is_curated: false,
                                example_sentence_target_language: String::new(),
                                example_sentence_native_language: String::new(),
                                cognate: false,
                                false_cognate: false,
                            }],
                            morphology: vec![],
                            taught_readings: vec![],
                            segments: vec![],
                        },
                    )
                })
                .collect(),
            ..Default::default()
        };
        let context = Context {
            study_goal: None,
            language_pack: Arc::new(pack_builder::build(data, course, None)),
            course,
            timezone: chrono::FixedOffset::east_opt(0).unwrap(),
        };
        <Deck as weapon::AppState>::finalize(DeckState::new(), &context)
    }

    fn replay(deck: Deck, event: DeckEvent) -> Deck {
        let context = deck.context.clone();
        let event = weapon::data_model::Timestamped {
            timestamp: chrono::Utc::now(),
            within_device_events_index: 0,
            timezone: context.timezone,
            event,
        };
        let state =
            <Deck as weapon::AppState>::process_event(DeckState::from(deck), &context, &event);
        <Deck as weapon::AppState>::finalize(state, &context)
    }

    fn indicator(
        deck: &Deck,
        text: &str,
        sense: u32,
    ) -> CardIndicator<language_utils::SpurGram, lasso::Spur> {
        CardIndicator::WrittenGram {
            gram: deck
                .context
                .language_pack
                .resolve_entry(&gram(text, sense))
                .unwrap(),
        }
    }

    fn hold(mut deck: Deck, text: &str, sense: u32) -> Deck {
        let CardIndicator::WrittenGram { gram: entry } = indicator(&deck, text, sense) else {
            unreachable!()
        };
        let index = deck
            .context
            .language_pack
            .sense_frequencies
            .get_index_of(&entry)
            .unwrap();
        let event = deck.add_gram_by_frequency_index(index).unwrap();
        deck = replay(deck, event);
        let event = deck
            .review_cards(vec![crate::CardReview {
                card: CardIndicator::WrittenGram {
                    gram: gram(text, sense),
                },
                rating: crate::Rating::Remembered,
            }])
            .unwrap();
        replay(deck, event)
    }

    fn card(deck: &Deck, text: &str, sense: u32) -> rs_fsrs::Card {
        match &deck.cards[&indicator(deck, text, sense)] {
            CardData::Added { fsrs_card } | CardData::Ghost { fsrs_card } => fsrs_card.clone(),
        }
    }

    fn grade(deck: Deck, sentence: &str, hints: Vec<usize>) -> Deck {
        let literals = deck
            .context
            .language_pack
            .sentence_to_literals(
                &deck.context.language_pack.sentence_key(sentence).unwrap(),
                Language::English,
            )
            .unwrap();
        let event = deck
            .translate_sentence_wrong(
                sentence.into(),
                "translation".into(),
                LiteralGrades(vec![Some(Remembered::Remembered); literals.len()]),
                hints,
                vec![],
                vec![],
            )
            .unwrap();
        replay(deck, event)
    }

    #[test]
    fn exact_sentence_sense_updates_only_its_card() {
        let deck = hold(hold(deck(), "bank", 1), "bank", 2);
        assert_eq!(
            deck.context.language_pack.resolve_entry(&gram("bank", 0)),
            deck.context.language_pack.resolve_entry(&gram("bank", 1))
        );
        let before = [card(&deck, "bank", 1), card(&deck, "bank", 2)];
        let deck = grade(deck, "Bank", vec![]);
        assert_eq!(card(&deck, "bank", 1).reps, before[0].reps);
        assert_eq!(card(&deck, "bank", 2).reps, before[1].reps + 1);
    }

    #[test]
    fn inner_word_uses_unique_held_sense_but_skips_ambiguity() {
        for held_senses in [vec![], vec![2], vec![1, 2]] {
            let mut deck = deck();
            for &sense in &held_senses {
                deck = hold(deck, "bank", sense);
            }
            deck = hold(deck, "river bank", 0);
            let before_unit = card(&deck, "river bank", 0).reps;
            let before: Vec<_> = held_senses
                .iter()
                .map(|&sense| card(&deck, "bank", sense).reps)
                .collect();
            let deck = grade(deck, "River bank", vec![]);
            assert_eq!(card(&deck, "river bank", 0).reps, before_unit + 1);
            // The single-sense inventory is safe even without an Added card.
            assert_eq!(card(&deck, "river", 0).reps, 1);
            for (&sense, reps) in held_senses.iter().zip(before) {
                assert_eq!(
                    card(&deck, "bank", sense).reps,
                    reps + i32::from(held_senses.len() == 1)
                );
            }
            if held_senses.len() < 2 {
                assert!(!deck.cards.contains_key(&indicator(&deck, "bank", 1)));
            }
            if held_senses.is_empty() {
                assert!(!deck.cards.contains_key(&indicator(&deck, "bank", 2)));
            }
        }
    }

    #[test]
    fn punctuation_inside_a_unit_does_not_block_its_review() {
        // "est-ce" is one unit whose "-" never gets a grade. Offline grading is
        // never Perfect, so requiring a grade on the "-" left such cards due forever.
        let deck = hold(deck(), "river - bank", 0);
        let before = card(&deck, "river - bank", 0).reps;
        let deck = grade(deck, "River-bank", vec![]);
        assert_eq!(card(&deck, "river - bank", 0).reps, before + 1);
    }

    #[test]
    fn repeated_word_hint_only_fails_the_tapped_sense() {
        for perfect in [false, true] {
            let deck = hold(hold(deck(), "bank", 1), "bank", 2);
            let before = [card(&deck, "bank", 1), card(&deck, "bank", 2)];
            let deck = if perfect {
                let event = deck
                    .translate_sentence_perfect(vec![0], "Bank bank".into())
                    .unwrap();
                replay(deck, event)
            } else {
                grade(deck, "Bank bank", vec![0])
            };
            assert_eq!(card(&deck, "bank", 1).lapses, before[0].lapses + 1);
            assert_eq!(card(&deck, "bank", 2).lapses, before[1].lapses);
            assert_eq!(card(&deck, "bank", 2).reps, before[1].reps + 1);
        }
    }

    #[test]
    fn written_front_newness_and_meaning_rows_include_trigger_not_ghosts() {
        let mut deck = deck();
        let first = indicator(&deck, "bank", 1);
        let second = indicator(&deck, "bank", 2);
        assert!(
            crate::challenge::CardContext::new(&deck, second)
                .unwrap()
                .is_new
        );
        let CardIndicator::WrittenGram { gram: trigger } = second else {
            unreachable!()
        };
        let flash = deck
            .get_review_info(vec![], 0.0)
            .written_gram_flashcard(&deck, trigger);
        let crate::CardContent::Gram { meanings, .. } = flash.content else {
            unreachable!()
        };
        assert_eq!(meanings.len(), 1);
        assert_eq!(
            meanings[0].cards,
            vec![CardIndicator::WrittenGram {
                gram: gram("bank", 2)
            }]
        );
        assert!(meanings[0].is_new);

        // A sentence review creates a reviewed Ghost for the other sense.
        deck = replay(
            deck,
            DeckEvent::Language(LanguageEvent {
                target_language: Language::English,
                native_language: Language::French,
                content: LanguageEventContent::ReviewCards {
                    reviews: vec![crate::CardReview {
                        card: CardIndicator::WrittenGram {
                            gram: gram("bank", 1),
                        },
                        rating: crate::Rating::Again,
                    }],
                },
            }),
        );
        assert!(matches!(
            deck.cards.get(&first),
            Some(CardData::Ghost { .. })
        ));
        assert!(
            !crate::challenge::CardContext::new(&deck, second)
                .unwrap()
                .is_new
        );
        assert!(
            crate::challenge::CardContext::new(
                &deck,
                CardIndicator::ListeningGram { gram: trigger.gram }
            )
            .is_none()
        );
        let event = deck.add_gram_by_frequency_index(1).unwrap();
        deck = replay(deck, event);
        assert!(
            !crate::challenge::CardContext::new(&deck, second)
                .unwrap()
                .is_new
        );
        let flash = deck
            .get_review_info(vec![], 0.0)
            .written_gram_flashcard(&deck, trigger);
        let crate::CardContent::Gram { meanings, .. } = flash.content else {
            unreachable!()
        };
        assert_eq!(meanings.len(), 1); // Ghost is not a row.
        assert!(meanings[0].is_new); // The newly added sense itself is still New.

        let event = deck.add_gram_by_frequency_index(0).unwrap();
        deck = replay(deck, event);
        let flash = deck
            .get_review_info(vec![], 0.0)
            .written_gram_flashcard(&deck, trigger);
        let crate::CardContent::Gram { meanings, .. } = flash.content else {
            unreachable!()
        };
        assert_eq!(meanings.len(), 2);
        assert!(!meanings[0].is_new);
        assert!(meanings[1].is_new);
        deck.context.language_pack = deck_with_redundancies(BTreeMap::from([(
            "bank".into(),
            vec![vec![gram("bank", 2), gram("bank", 1)]],
        )]))
        .context
        .language_pack;
        let flash = deck
            .get_review_info(vec![], 0.0)
            .written_gram_flashcard(&deck, trigger);
        let crate::CardContent::Gram { meanings, .. } = flash.content else {
            unreachable!()
        };
        assert_eq!(meanings.len(), 1);
        assert_eq!(meanings[0].cards.len(), 2);
        assert!(!meanings[0].is_new);
    }

    #[test]
    fn cross_pos_front_collapses_only_eligible_members_in_frequency_order() {
        let noun = gram("bank", 1);
        let mut verb = gram("bank", 1);
        let Atom::Tok(word) = &mut verb.gram.0[0] else {
            unreachable!()
        };
        let WordType::Heteronym(h) = &mut word.word_type else {
            unreachable!()
        };
        h.pos = PartOfSpeech::Verb;
        let mut deck = deck_with_entries_and_redundancies(
            &[noun.clone(), verb.clone()],
            BTreeMap::from([("bank".into(), vec![vec![verb.clone(), noun.clone()]])]),
        );
        let pack = &deck.context.language_pack;
        let first = pack.resolve_entry(&noun).unwrap();
        let second = pack.resolve_entry(&verb).unwrap();
        assert_ne!(first.gram, second.gram);
        assert_eq!(
            pack.sentences.prefixed_text[&first.gram],
            pack.sentences.prefixed_text[&second.gram]
        );
        let event = deck.add_gram_by_frequency_index(0).unwrap();
        deck = replay(deck, event);
        // The unadded trigger joins the eligible Added member before collapsing.
        let flash = deck
            .get_review_info(vec![], 0.0)
            .written_gram_flashcard(&deck, second);
        let crate::CardContent::Gram { meanings, .. } = flash.content else {
            unreachable!()
        };
        assert_eq!(meanings.len(), 1);
        assert_eq!(meanings[0].label.as_deref(), Some("Noun"));
        assert_eq!(
            meanings[0].cards,
            vec![
                CardIndicator::WrittenGram { gram: noun },
                CardIndicator::WrittenGram { gram: verb }
            ]
        );
        let event = deck
            .review_cards(
                meanings[0]
                    .cards
                    .iter()
                    .rev()
                    .cloned()
                    .map(|card| crate::CardReview {
                        card,
                        rating: crate::Rating::Again,
                    })
                    .collect(),
            )
            .unwrap();
        let DeckEvent::Language(LanguageEvent {
            content: LanguageEventContent::ReviewCards { reviews },
            ..
        }) = &event
        else {
            unreachable!()
        };
        assert_eq!(reviews.len(), 1); // The unadded trigger is not persisted.
        let deck = replay(deck, event);
        assert!(
            deck.cards
                .get(&CardIndicator::WrittenGram { gram: second })
                .is_none()
        ); // Replay never expands the redundancy set.
        assert!(
            !crate::challenge::CardContext::new(&deck, CardIndicator::WrittenGram { gram: second })
                .unwrap()
                .is_new
        );
    }

    #[test]
    fn bulk_review_folds_explicit_cards_and_counts_one_review() {
        let deck = deck();
        let reviews = vec![
            crate::CardReview {
                card: CardIndicator::ListeningGram {
                    gram: gram("absent", 0).gram,
                },
                rating: crate::Rating::Again,
            },
            crate::CardReview {
                card: CardIndicator::WrittenGram {
                    gram: gram("bank", 1),
                },
                rating: crate::Rating::Again,
            },
            crate::CardReview {
                card: CardIndicator::WrittenGram {
                    gram: gram("bank", 2),
                },
                rating: crate::Rating::Good,
            },
        ];
        assert!(deck.review_cards(reviews.clone()).is_none()); // not added or ghost yet
        let before = deck.stats.total_reviews;
        let deck = replay(
            deck,
            DeckEvent::Language(LanguageEvent {
                target_language: Language::English,
                native_language: Language::French,
                content: LanguageEventContent::ReviewCards { reviews },
            }),
        );
        assert!(!deck.cards[&indicator(&deck, "bank", 1)].is_new());
        assert!(!deck.cards[&indicator(&deck, "bank", 2)].is_new());
        assert_eq!(deck.stats.total_reviews, before + 1);
        // Like single-card reviews, flashcards aren't sentence challenges.
        assert_eq!(deck.stats.past_week_challenges.values().sum::<u32>(), 0);
        assert_eq!(
            deck.stats
                .flashcard_type_seen_count
                .get(&crate::FlashcardType::WrittenGram),
            Some(&1)
        );
        assert_eq!(
            deck.stats.flashcard_type_seen_count.values().sum::<u32>(),
            1
        );
    }

    #[test]
    fn primary_positions_use_tagged_occurrences_and_phrase_matches() {
        let deck = deck();
        for (sentence, text, sense, indices) in [
            ("Bank bank", "bank", 2, vec![1]),
            ("River bank", "river bank", 0, vec![0, 1]),
            ("Bank river bank", "river bank", 0, vec![1, 2]),
        ] {
            let pack = &deck.context.language_pack;
            let challenge = deck
                .translation_challenge_for_sentence(
                    pack.resolve_entry(&gram(text, sense)).unwrap(),
                    pack.sentence_key(sentence).unwrap(),
                )
                .unwrap();
            assert_eq!(challenge.primary_literal_indices, indices);
        }
    }
}
