use std::sync::Arc;
use yap_frontend_reducers::{DefinitionView, definition_view};

use language_utils::{
    Atom, Gram, GramDefinition, Heteronym, Literal, PatternPosition, SentenceGram, SpurGram,
    TaggedGram, TtsProvider, TtsRequest, WordType, atoms_to_literals, language_pack::LanguagePack,
    literals_to_text, transcription_challenge,
};
use lasso::Spur;

use crate::{
    AudioRequest, CardContent, CardIndicator, Challenge, ComprehensibleSentence, Deck, FlashCard,
    ReviewInfo, SentenceChallengeType, TranscribeComprehensibleSentence,
    TranslateComprehensibleSentence,
};

/// The proper nouns from a sentence, in the shape [`TtsRequest`] wants for its
/// ASR gate. Both sentence challenges already compute this list to render
/// name tooltips, so verification rides along on data we have anyway.
fn verification_hints(
    proper_noun_definitions: &[(String, language_utils::ProperNounDefinition)],
) -> Vec<String> {
    proper_noun_definitions
        .iter()
        .map(|(text, _)| text.clone())
        .collect()
}

pub struct CardContext {
    pub indicator: CardIndicator<SpurGram, Spur>,
    /// Written cards introduce a prefixed text once, across all its meanings.
    /// Other card types use their own FSRS state.
    pub is_new: bool,
    pub times_type_seen: u32,
}

impl CardContext {
    pub fn new(deck: &Deck, indicator: CardIndicator<SpurGram, Spur>) -> Option<Self> {
        let is_new = if let CardIndicator::WrittenGram { gram } = indicator {
            let pack = &deck.context.language_pack;
            pack.gram_definitions.get(&gram)?;
            if let Some(text) = pack.sentences.prefixed_text.get(&gram.gram)
                && let Some(members) = pack.sentences.grams_with_prefixed_text.get(text)
            {
                members.iter().all(|gram| {
                    deck.cards
                        .get(&CardIndicator::WrittenGram { gram: *gram })
                        .is_none_or(|card| card.is_new())
                })
            } else {
                deck.cards.get(&indicator).is_none_or(|card| card.is_new())
            }
        } else {
            deck.cards.get(&indicator)?.is_new()
        };
        let times_type_seen = indicator
            .get_flashcard_type()
            .and_then(|ft| deck.stats.flashcard_type_seen_count.get(&ft).copied())
            .unwrap_or(0);
        Some(CardContext {
            indicator,
            is_new,
            times_type_seen,
        })
    }

    pub fn wrap_flashcard(&self, deck: &Deck, flashcard: FlashCard) -> Challenge<Gram<String>> {
        let language_pack = &deck.context.language_pack;
        Challenge::FlashCardReview {
            indicator: self
                .indicator
                .resolve(&language_pack.string_rodeo, &language_pack.gram_rodeo),
            flashcard,
            is_new: self.is_new,
            times_type_seen: self.times_type_seen,
        }
    }
}

struct ListeningCandidate {
    known: bool,
    is_target: bool,
    frequency: u64,
    literals: Vec<Literal<String>>,
    definitions: Vec<DefinitionView>,
}

fn group_listening_candidates(
    candidates: impl IntoIterator<Item = ListeningCandidate>,
) -> Vec<(bool, Vec<Literal<String>>, Vec<DefinitionView>)> {
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut groups: Vec<ListeningCandidate> = Vec::new();
    for candidate in candidates {
        let key = literals_to_text(&candidate.literals)
            .to_lowercase()
            .replace(['’', '‘', 'ʼ', '＇'], "'");
        if let Some(&index) = seen.get(&key) {
            let group = &mut groups[index];
            // Target spelling wins; otherwise use corpus frequency, not spur order.
            if (candidate.is_target, candidate.frequency) > (group.is_target, group.frequency) {
                group.literals = candidate.literals;
                group.frequency = candidate.frequency;
            }
            group.known |= candidate.known;
            group.is_target |= candidate.is_target;
            group.definitions.extend(candidate.definitions);
        } else {
            seen.insert(key, groups.len());
            groups.push(candidate);
        }
    }
    groups
        .into_iter()
        .filter(|group| group.known || group.is_target)
        .map(|mut group| {
            let mut meanings = std::collections::HashSet::new();
            for definition in &mut group.definitions {
                definition
                    .senses
                    .retain(|sense| meanings.insert(sense.meaning.clone()));
            }
            group
                .definitions
                .retain(|definition| !definition.senses.is_empty());
            (group.known, group.literals, group.definitions)
        })
        .collect()
}

impl ReviewInfo {
    pub fn listening_gram_flashcard(&self, deck: &Deck, gram: SpurGram) -> FlashCard {
        let language_pack: &Arc<LanguagePack> = &deck.context.language_pack;
        let target_language = deck.context.course.target_language;

        let gram_atoms = language_pack.gram_rodeo.resolve(&gram);

        let single_heteronym: Option<Heteronym<Spur>> = match gram_atoms.atoms() {
            [Atom::Tok(word)] => match &word.word_type {
                WordType::Heteronym(het) => Some(*het),
                _ => None,
            },
            _ => None,
        };

        let pronunciation = single_heteronym
            .and_then(|heteronym| language_pack.word_to_pronunciation.get(&heteronym.word));
        let candidate_grams = pronunciation
            .into_iter()
            .flat_map(|pronunciation| language_pack.pronunciation_to_words.get(pronunciation))
            .flat_map(|values| values.iter())
            .flat_map(|word| language_pack.words_to_heteronyms.get(word))
            .flat_map(|values| values.iter())
            .flat_map(|heteronym| language_pack.heteronym_to_grams.get(heteronym))
            .flat_map(|values| values.iter())
            .copied()
            // Include the target even if the pronunciation index has no candidates.
            .chain(std::iter::once(gram))
            .collect::<std::collections::BTreeSet<_>>();

        let candidates = candidate_grams.into_iter().map(|candidate_gram| {
            let senses = language_pack.senses_of(candidate_gram);
            let known = pronunciation.is_none()
                || senses.iter().any(|sense| {
                    deck.cards
                        .get(&CardIndicator::WrittenGram { gram: *sense })
                        .is_some_and(|card| !card.is_new())
                });
            let resolved = language_pack
                .gram_rodeo
                .resolve(&candidate_gram)
                .resolve(&language_pack.string_rodeo);
            ListeningCandidate {
                known,
                is_target: candidate_gram == gram,
                frequency: senses
                    .iter()
                    .filter_map(|sense| language_pack.sense_frequencies.get(sense))
                    .map(|frequency| u64::from(frequency.count))
                    .sum(),
                literals: atoms_to_literals(resolved.as_ref(), target_language),
                definitions: language_pack
                    .visible_senses(candidate_gram, target_language)
                    .iter()
                    .filter_map(|sense| language_pack.gram_definition(sense))
                    .map(definition_view)
                    .collect(),
            }
        });
        let possible_grams = group_listening_candidates(candidates);

        let content = CardContent::Listening { possible_grams };

        let gram_resolved = gram_atoms.resolve(&language_pack.string_rodeo);
        let audio_text = gram_resolved.to_display_string(deck.context.course.target_language);
        let audio = AudioRequest {
            request: TtsRequest {
                text: audio_text,
                language: deck.context.course.target_language,
                is_ssml: false,
                instructions: None,
                speed: 1.0,
                verification_hints: Vec::new(),
                voice: None,
            },
            provider: TtsProvider::Google,
        };

        FlashCard {
            content,
            audio: Some(audio),
        }
    }

    pub fn listening_gram_transcription_challenge(
        &self,
        deck: &Deck,
        gram: SpurGram,
    ) -> Option<Challenge<Gram<String>>> {
        let language_pack: &Arc<LanguagePack> = &deck.context.language_pack;
        let sentence = language_pack.senses_of(gram).iter().find_map(|entry| {
            deck.get_comprehensible_sentence_containing(
                Some(entry),
                deck.get_comprehensible_written_grams(false),
                &deck.stats.sentences_reviewed,
                language_pack,
            )
            .filter(|sentence| {
                sentence
                    .target_language_sentence_grams
                    .grams
                    .iter()
                    .any(|g| g.learnable().is_some_and(|entry| entry.gram == gram))
            })
        })?;

        deck.transcription_challenge_for_sentence(gram, sentence.target_language)
            .map(Challenge::TranscribeComprehensibleSentence)
    }

    pub fn listening_gram_challenge(
        &self,
        deck: &Deck,
        ctx: &CardContext,
        gram: SpurGram,
    ) -> Challenge<Gram<String>> {
        if let Some(challenge) = self.listening_gram_transcription_challenge(deck, gram) {
            challenge
        } else {
            let flashcard = self.listening_gram_flashcard(deck, gram);
            ctx.wrap_flashcard(deck, flashcard)
        }
    }

    pub fn written_gram_flashcard(&self, deck: &Deck, gram: TaggedGram<SpurGram>) -> FlashCard {
        let language_pack: &Arc<LanguagePack> = &deck.context.language_pack;

        let gram_resolved = language_pack
            .gram_rodeo
            .resolve(&gram.gram)
            .resolve(&language_pack.string_rodeo);
        let literals =
            language_utils::front_literals(&gram_resolved, deck.context.course.target_language);

        let prefix = language_pack.word_prefix(gram.gram, deck.context.course.target_language);
        let mut eligible: Vec<_> = language_pack
            .sentences
            .prefixed_text
            .get(&gram.gram)
            .and_then(|text| language_pack.sentences.grams_with_prefixed_text.get(text))
            .into_iter()
            .flat_map(|values| values.iter())
            .copied()
            .filter(|member| {
                *member == gram
                    || matches!(
                        deck.cards
                            .get(&CardIndicator::WrittenGram { gram: *member }),
                        Some(crate::CardData::Added { .. })
                    )
            })
            .collect();
        if !eligible.contains(&gram) {
            eligible.push(gram);
        }
        eligible.sort_by_key(|member| language_pack.sense_frequencies.get_index_of(member));
        let mut consumed = std::collections::BTreeSet::new();
        let mut meanings = Vec::new();
        for representative in &eligible {
            if consumed.contains(representative) {
                continue;
            }
            let set = language_pack.redundant_with(*representative);
            let members: Vec<_> = eligible
                .iter()
                .filter(|member| set.contains(member))
                .copied()
                .collect();
            consumed.extend(members.iter().copied());
            let definition = language_pack.gram_definition(representative).unwrap();
            let resolved = language_pack.resolve_gram(&representative.gram);
            let label = if matches!(definition, GramDefinition::Phrasebook(_)) {
                Some(yap_i18n::tr!("challenge-multiword"))
            } else {
                resolved
                    .heteronym()
                    .map(crate::challenge_views::part_of_speech_label)
            };
            let is_new = members.iter().all(|member| {
                deck.cards
                    .get(&CardIndicator::WrittenGram { gram: *member })
                    .is_none_or(|card| card.is_new())
            });
            meanings.push(crate::FlashcardMeaning {
                cards: members
                    .into_iter()
                    .map(|gram| {
                        CardIndicator::WrittenGram { gram }
                            .resolve(&language_pack.string_rodeo, &language_pack.gram_rodeo)
                    })
                    .collect(),
                definition: definition_view(definition),
                label,
                is_new,
            });
        }
        let content = CardContent::Gram {
            ruby: crate::ruby::word_ruby(
                literals
                    .iter()
                    .flat_map(|l| [l.word.text.as_str(), l.whitespace.as_str()])
                    .collect::<String>()
                    .trim(),
                language_pack.readings_for_sense(gram).next(),
                deck.context.course.target_language,
                &language_pack.sentences.ruby_segmentations,
            ),
            gram: literals,
            prefix,
            // Morpheme-level breakdown for single heteronyms, word-level for
            // multi-atom grams. Punctuation atoms in multi-word grams render with
            // `None` gloss.
            breakdown: language_pack.compute_breakdown(gram.gram),
            meanings,
        };

        let audio_text = gram_resolved.to_display_string(deck.context.course.target_language);
        let audio = AudioRequest {
            request: TtsRequest {
                text: audio_text,
                language: deck.context.course.target_language,
                is_ssml: false,
                instructions: None,
                speed: 1.0,
                verification_hints: Vec::new(),
                voice: None,
            },
            provider: TtsProvider::Google,
        };

        FlashCard {
            content,
            audio: Some(audio),
        }
    }

    pub fn translation_challenge(
        &self,
        deck: &Deck,
        gram: TaggedGram<SpurGram>,
    ) -> Option<Challenge<Gram<String>>> {
        let sentence = deck.pick_translation_sentence(&gram)?;
        Some(Challenge::TranslateComprehensibleSentence(
            deck.translation_challenge_for_sentence(gram, sentence)?,
        ))
    }
}

impl Deck {
    /// Build the app's transcription blanks for a particular corpus sentence.
    pub fn transcription_challenge_for_sentence(
        &self,
        gram: SpurGram,
        sentence: language_utils::SentenceSpur,
    ) -> Option<TranscribeComprehensibleSentence> {
        let language_pack = &self.context.language_pack;
        let sentence = crate::comprehensible_sentence_from_spur(language_pack, sentence)?;
        let sentence_grams = sentence.target_language_sentence_grams.to_literals(
            &language_pack.string_rodeo,
            &language_pack.gram_rodeo,
            self.context.course.target_language,
        );

        type Breakdown = Vec<(String, Option<String>, Option<String>)>;
        let mut parts = Vec::<transcription_challenge::Part>::new();
        let mut part_gram_indices = Vec::<Vec<usize>>::new();
        let mut gram_definitions_for_lookup = Vec::<Option<GramDefinition>>::new();
        let mut gram_breakdowns_for_lookup = Vec::<Option<Breakdown>>::new();
        let register_gram = |gram_spur: &TaggedGram<SpurGram>,
                             defs: &mut Vec<Option<GramDefinition>>,
                             breakdowns: &mut Vec<Option<Breakdown>>|
         -> usize {
            let idx = defs.len();
            defs.push(language_pack.gram_definition(gram_spur));
            breakdowns.push(language_pack.compute_breakdown(gram_spur.gram));
            idx
        };
        // A gram that contains the tested gram (the supertoken "attends,
        // attends" when testing "attends") is blanked too: printing it would
        // give the answer away.
        let tested_atoms = language_pack.gram_rodeo.resolve(&gram).atoms();
        let contains_tested_gram = |sentence_gram: SpurGram| {
            language_pack
                .gram_rodeo
                .resolve(&sentence_gram)
                .atoms()
                .windows(tested_atoms.len())
                .any(|window| window == tested_atoms)
        };
        for sentence_gram in sentence_grams {
            match sentence_gram {
                SentenceGram::Learnable((sentence_gram, literals))
                    if contains_tested_gram(sentence_gram.gram)
                        || self.is_listened_gram_comprehensible(&sentence_gram, false) =>
                {
                    let gram_idx = register_gram(
                        &sentence_gram,
                        &mut gram_definitions_for_lookup,
                        &mut gram_breakdowns_for_lookup,
                    );
                    let new_indices = vec![gram_idx; literals.len()];
                    if let Some(transcription_challenge::Part::AskedToTranscribe {
                        parts: existing_parts,
                    }) = parts.last_mut()
                    {
                        existing_parts.extend(literals);
                        part_gram_indices.last_mut().unwrap().extend(new_indices);
                    } else {
                        parts.push(transcription_challenge::Part::AskedToTranscribe {
                            parts: literals,
                        });
                        part_gram_indices.push(new_indices);
                    }
                }
                SentenceGram::Obvious((sentence_gram, literals))
                | SentenceGram::Learnable((sentence_gram, literals)) => {
                    let gram_idx = register_gram(
                        &sentence_gram,
                        &mut gram_definitions_for_lookup,
                        &mut gram_breakdowns_for_lookup,
                    );
                    for literal in literals {
                        parts.push(transcription_challenge::Part::Provided { part: literal });
                        part_gram_indices.push(vec![gram_idx]);
                    }
                }
            }
        }

        let movie_titles = language_pack
            .source_of(sentence.target_language)
            .movie_ids()
            .filter_map(|movie_id| {
                language_pack
                    .sentences
                    .movies
                    .get(movie_id)
                    .map(|metadata| (movie_id.to_string(), metadata.title.to_string()))
            })
            .collect();

        let proper_noun_definitions: Vec<(String, language_utils::ProperNounDefinition)> = parts
            .iter()
            .flat_map(|part| match part {
                transcription_challenge::Part::AskedToTranscribe { parts } => parts.iter(),
                transcription_challenge::Part::Provided { part } => {
                    std::slice::from_ref(part).iter()
                }
            })
            .filter_map(|literal| {
                if let language_utils::WordType::Other(other) = &literal.word.word_type
                    && other.other_tag == language_utils::OtherWordType::Propn
                {
                    let text_spur = language_pack.string_rodeo.get(&literal.word.text)?;
                    language_pack
                        .proper_noun_definitions
                        .get(&text_spur)
                        .map(|def| {
                            (
                                literal.word.text.clone(),
                                rkyv::deserialize::<
                                    language_utils::ProperNounDefinition,
                                    rkyv::rancor::Error,
                                >(def)
                                .unwrap(),
                            )
                        })
                } else {
                    None
                }
            })
            .collect();

        let second_chance = self.stats.wrong_sentences.iter().any(|(s, t)| {
            *s == sentence.target_language && *t == SentenceChallengeType::Transcription
        });

        let literals: Vec<_> = parts
            .iter()
            .flat_map(|part| match part {
                transcription_challenge::Part::AskedToTranscribe { parts } => parts.as_slice(),
                transcription_challenge::Part::Provided { part } => std::slice::from_ref(part),
            })
            .cloned()
            .collect();
        let literal_ruby = crate::ruby::sentence_ruby(
            language_pack,
            self.context.course.target_language,
            sentence.target_language,
            &literals,
            &part_gram_indices
                .iter()
                .flat_map(|values| values.iter())
                .copied()
                .collect::<Vec<_>>(),
        );
        Some(TranscribeComprehensibleSentence {
            literal_ruby,
            target_language: language_pack.sentence_text(sentence.target_language),
            native_language: language_pack
                .sentences
                .translation_rodeo
                .resolve_string(sentence.native_languages.first()?),
            parts,
            part_gram_indices,
            gram_definitions_for_lookup,
            gram_breakdowns_for_lookup,
            audio: AudioRequest {
                request: TtsRequest {
                    text: language_pack.sentence_text(sentence.target_language),
                    language: self.context.course.target_language,
                    is_ssml: false,
                    // Left at the provider default so a human recording of
                    // this sentence still wins over TTS — see
                    // `human_audio_applies`.
                    instructions: None,
                    speed: 1.0,
                    verification_hints: verification_hints(&proper_noun_definitions),
                    voice: None,
                },
                // Gemini reads whole sentences with far more natural
                // prosody than Chirp3, which is what a transcription
                // exercise is actually testing.
                provider: TtsProvider::Gemini,
            },
            movie_titles,
            proper_noun_definitions,
            second_chance,
        })
    }

    /// Build the translation-challenge payload for a specific corpus
    /// sentence containing `gram`. Callers pick the sentence (e.g. via
    /// `pick_translation_sentence`); everything else derives from the
    /// language pack. Returns None when the sentence doesn't actually
    /// contain the gram — the gram is the challenge's primary expression,
    /// so an unrelated sentence would grade the wrong word.
    pub fn translation_challenge_for_sentence(
        &self,
        gram: TaggedGram<SpurGram>,
        sentence: language_utils::SentenceSpur,
    ) -> Option<TranslateComprehensibleSentence> {
        let language_pack: &Arc<LanguagePack> = &self.context.language_pack;
        if !language_pack
            .sentences_containing(&gram)
            .any(|candidate| candidate == sentence)
        {
            return None;
        }
        let ComprehensibleSentence {
            target_language,
            target_language_sentence_grams,
            unique_target_language_phrases,
            native_languages,
        } = crate::comprehensible_sentence_from_spur(language_pack, sentence)?;

        let sentence_grams_with_literals = target_language_sentence_grams.to_literals(
            &language_pack.string_rodeo,
            &language_pack.gram_rodeo,
            self.context.course.target_language,
        );

        let mut target_language_literals = Vec::new();
        let mut literal_gram_indices = Vec::new();
        let mut gram_definitions_for_lookup = Vec::new();
        let mut gram_breakdowns_for_lookup = Vec::new();
        // Recorded while flattening, where each literal's gram is known exactly;
        // matching back by spelling could pick another occurrence of the word.
        let mut primary_literal_indices = Vec::new();

        for sentence_gram in sentence_grams_with_literals {
            let (gram_spur, literals) = match sentence_gram {
                SentenceGram::Learnable((g, l)) | SentenceGram::Obvious((g, l)) => (g, l),
            };

            let group_index = gram_definitions_for_lookup.len();
            let definition = language_pack.gram_definition(&gram_spur);
            gram_definitions_for_lookup.push(definition);
            let breakdown = language_pack.compute_breakdown(gram_spur.gram);
            gram_breakdowns_for_lookup.push(breakdown);

            for literal in literals {
                if gram_spur == gram {
                    primary_literal_indices.push(target_language_literals.len());
                }
                literal_gram_indices.push(group_index);
                target_language_literals.push(literal);
            }
        }

        // Phrase matches already carry occurrence positions, including gaps in
        // discontinuous phrases. Do not reconstruct those from surface text.
        let encoded = language_pack.sentence_grams(sentence)?;
        primary_literal_indices.extend(
            encoded
                .multiword_terms
                .iter()
                .chain(&encoded.low_confidence_multiword_terms)
                .filter(|term| term.gram.sense == gram)
                .flat_map(|term| {
                    term.matched_word_indices
                        .iter()
                        .map(|&index| usize::from(index))
                }),
        );
        primary_literal_indices.sort_unstable();
        primary_literal_indices.dedup();

        let movie_titles = language_pack
            .source_of(target_language)
            .movie_ids()
            .filter_map(|movie_id| {
                language_pack
                    .sentences
                    .movies
                    .get(movie_id)
                    .map(|metadata| (movie_id.to_string(), metadata.title.to_string()))
            })
            .collect();

        let proper_noun_definitions: Vec<(String, language_utils::ProperNounDefinition)> =
            target_language_literals
                .iter()
                .filter_map(|literal| {
                    if let language_utils::WordType::Other(other) = &literal.word.word_type
                        && other.other_tag == language_utils::OtherWordType::Propn
                    {
                        let text_spur = language_pack.string_rodeo.get(&literal.word.text)?;
                        return language_pack
                            .proper_noun_definitions
                            .get(&text_spur)
                            .map(|def| {
                                (
                                    literal.word.text.clone(),
                                    rkyv::deserialize::<
                                        language_utils::ProperNounDefinition,
                                        rkyv::rancor::Error,
                                    >(def)
                                    .unwrap(),
                                )
                            });
                    }
                    None
                })
                .collect();

        let second_chance = self
            .stats
            .wrong_sentences
            .iter()
            .any(|(s, t)| *s == target_language && *t == SentenceChallengeType::Translation);

        let literal_ruby = crate::ruby::sentence_ruby(
            language_pack,
            self.context.course.target_language,
            target_language,
            &target_language_literals,
            &literal_gram_indices,
        );
        Some(TranslateComprehensibleSentence {
            literal_ruby,
            target_language: language_pack.sentence_text(target_language),
            target_language_literals,
            literal_gram_indices,
            gram_definitions_for_lookup,
            gram_breakdowns_for_lookup,
            unique_target_language_phrases: unique_target_language_phrases
                .iter()
                .map(|p| {
                    p.resolve(&language_pack.gram_rodeo)
                        .resolve(&language_pack.string_rodeo)
                })
                .collect(),
            phrase_definitions: unique_target_language_phrases
                .iter()
                .map(|p| language_pack.gram_definition(p))
                .collect(),
            phrase_breakdowns: unique_target_language_phrases
                .iter()
                .map(|p| language_pack.compute_breakdown(p.gram))
                .collect(),
            native_translations: native_languages
                .iter()
                .map(|n| language_pack.sentences.translation_rodeo.resolve_string(n))
                .collect(),
            audio: AudioRequest {
                request: TtsRequest {
                    text: language_pack.sentence_text(target_language),
                    language: self.context.course.target_language,
                    is_ssml: false,
                    instructions: None,
                    speed: 1.0,
                    verification_hints: verification_hints(&proper_noun_definitions),
                    voice: None,
                },
                provider: TtsProvider::ElevenLabs,
            },
            movie_titles,
            proper_noun_definitions,
            primary_expression: gram
                .resolve(&language_pack.gram_rodeo)
                .resolve(&language_pack.string_rodeo),
            primary_literal_indices,
            second_chance,
        })
    }
}

impl ReviewInfo {
    pub fn written_challenge(
        &self,
        deck: &Deck,
        ctx: &CardContext,
        gram: TaggedGram<SpurGram>,
    ) -> Challenge<Gram<String>> {
        if !ctx.is_new
            && let Some(challenge) = self.translation_challenge(deck, gram)
        {
            return challenge;
        }

        let flashcard = self.written_gram_flashcard(deck, gram);
        ctx.wrap_flashcard(deck, flashcard)
    }

    /// None when the pattern has no pronunciation guide in the language pack
    /// (a deck/pack mismatch — the card exists but there's nothing to teach).
    pub fn pronunciation_challenge(
        &self,
        deck: &Deck,
        ctx: &CardContext,
        pattern: Spur,
        position: PatternPosition,
    ) -> Option<Challenge<Gram<String>>> {
        let language_pack = &deck.context.language_pack;
        let guide = rkyv::deserialize::<language_utils::PronunciationGuide, rkyv::rancor::Error>(
            language_pack.pronunciation_guide(pattern, position)?,
        )
        .unwrap();
        let pattern_str = guide.pattern.clone();

        let target_language = deck.context.course.target_language;
        let native_language = deck.context.course.native_language;
        let cues = guide
            .example_words
            .iter()
            .map(|example| {
                let segments = language_utils::pronunciation_challenge_segments(
                    target_language,
                    &pattern_str,
                    &example.target,
                );
                let spoken = segments
                    .iter()
                    .map(|segment| segment.spoken.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                let segments = cue_segments(
                    segments,
                    language_pack
                        .sentences
                        .pronunciation_audio
                        .get(spoken.as_str()),
                );
                crate::PronunciationCue {
                    audio: AudioRequest {
                        // The request and pack lookup share the exact spoken text.
                        request: TtsRequest {
                            text: spoken,
                            language: target_language,
                            is_ssml: false,
                            instructions: Some(
                                language_utils::pronunciation_challenge_tts_instructions(
                                    target_language,
                                ),
                            ),
                            speed: 1.0,
                            verification_hints: Vec::new(),
                            voice: None,
                        },
                        provider: TtsProvider::Gemini,
                    },
                    segments,
                    native_connector: native_language.pronunciation_connector().to_string(),
                }
            })
            .collect();

        Some(Challenge::PronunciationChallenge {
            indicator: ctx
                .indicator
                .resolve(&language_pack.string_rodeo, &language_pack.gram_rodeo),
            pattern: pattern_str,
            guide,
            cues,
            is_new: ctx.is_new,
            times_type_seen: ctx.times_type_seen,
        })
    }
}

/// Alignment is all-or-nothing: stale pack segments must never time the wrong text.
fn cue_segments(
    segments: Vec<language_utils::SpokenSegment>,
    clip: Option<&language_utils::ArchivedPronunciationClip>,
) -> Vec<crate::CueSegment> {
    let timings = clip.filter(|clip| {
        if clip.segments.is_empty() {
            return false;
        }
        if clip.segments.len() != segments.len() {
            log::warn!(
                "Pronunciation cue alignment has {} segments; expected {}",
                clip.segments.len(),
                segments.len()
            );
            return false;
        }
        true
    });
    segments
        .into_iter()
        .enumerate()
        .map(|(index, segment)| crate::CueSegment {
            text: segment.display,
            role: segment.role,
            start_ms: timings.map(|clip| clip.segments[index].start_ms.to_native()),
        })
        .collect()
}

#[cfg(test)]
mod cue_tests {
    use super::*;
    use language_utils::{Audio, CueSegmentRole, Language, PronunciationClip, TimedSegment};

    #[test]
    fn cue_roles_and_timings_preserve_display_segments() {
        let segments =
            language_utils::pronunciation_challenge_segments(Language::German, "ü", "über");
        let clip = PronunciationClip {
            audio: Audio { bytes: vec![] },
            segments: segments
                .iter()
                .enumerate()
                .map(|(index, segment)| TimedSegment {
                    text: segment.display.clone(),
                    start_ms: index as u32 * 100,
                    end_ms: index as u32 * 100 + 20,
                })
                .collect(),
        };
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&clip).unwrap();
        let clip =
            rkyv::access::<language_utils::ArchivedPronunciationClip, rkyv::rancor::Error>(&bytes)
                .unwrap();
        let cue = cue_segments(segments, Some(clip));
        assert_eq!(
            cue.iter()
                .map(|s| (s.text.as_str(), s.role, s.start_ms))
                .collect::<Vec<_>>(),
            vec![
                ("ü", CueSegmentRole::Pattern, Some(0)),
                ("wie", CueSegmentRole::Connector, Some(100)),
                ("in", CueSegmentRole::Connector, Some(200)),
                ("über", CueSegmentRole::Example, Some(300)),
            ]
        );
    }

    #[test]
    fn absent_empty_or_mismatched_alignment_has_no_timings() {
        let segments =
            language_utils::pronunciation_challenge_segments(Language::French, "ch", "chat");
        let empty = PronunciationClip {
            audio: Audio { bytes: vec![] },
            segments: vec![],
        };
        let mismatch = PronunciationClip {
            audio: Audio { bytes: vec![] },
            segments: vec![TimedSegment {
                text: "c".into(),
                start_ms: 0,
                end_ms: 20,
            }],
        };
        let empty_bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&empty).unwrap();
        let mismatch_bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&mismatch).unwrap();
        let empty = rkyv::access::<language_utils::ArchivedPronunciationClip, rkyv::rancor::Error>(
            &empty_bytes,
        )
        .unwrap();
        let mismatch =
            rkyv::access::<language_utils::ArchivedPronunciationClip, rkyv::rancor::Error>(
                &mismatch_bytes,
            )
            .unwrap();
        for clip in [None, Some(empty), Some(mismatch)] {
            let cue = cue_segments(segments.clone(), clip);
            assert_eq!(cue.len(), segments.len());
            assert!(cue.iter().all(|s| s.start_ms.is_none()));
        }
    }
}

#[cfg(test)]
mod listening_candidate_tests {
    use super::*;
    use language_utils::{OtherWord, OtherWordType, Whitespace, Word};
    use yap_frontend_reducers::DefinitionSense;

    fn candidate(
        text: &str,
        known: bool,
        target: bool,
        frequency: u64,
        meanings: &[&str],
    ) -> ListeningCandidate {
        ListeningCandidate {
            known,
            is_target: target,
            frequency,
            literals: vec![Literal {
                word: Word {
                    text: text.into(),
                    word_type: WordType::Other(OtherWord {
                        other_tag: OtherWordType::X,
                    }),
                },
                whitespace: Whitespace::None,
            }],
            definitions: vec![DefinitionView {
                headword: text.into(),
                is_phrase: false,
                morphology_label: String::new(),
                senses: meanings
                    .iter()
                    .map(|meaning| DefinitionSense {
                        meaning: (*meaning).into(),
                        note: None,
                        note_is_curated: false,
                        example: None,
                    })
                    .collect(),
            }],
        }
    }

    #[test]
    fn merges_before_filtering_and_prefers_target_then_frequency() {
        let groups = group_listening_candidates([
            candidate("Je", false, true, 1, &["I"]),
            candidate("je", true, false, 100, &["I"]),
            candidate("J’", true, false, 2, &["I"]),
            candidate("jʼ", false, false, 10, &["I"]),
            candidate("j'", false, false, 5, &["I"]),
            candidate("île", false, false, 100, &["island"]),
            candidate("îles", false, false, 100, &["islands"]),
        ]);
        assert_eq!(groups.len(), 2);
        assert!(groups.iter().all(|group| group.0));
        assert_eq!(literals_to_text(&groups[0].1), "Je");
        assert_eq!(literals_to_text(&groups[1].1), "jʼ");
        assert!(groups.iter().all(|group| group.2.len() == 1));
    }

    #[test]
    fn dedupes_meanings_within_and_across_definitions_preserving_order() {
        let groups = group_listening_candidates([
            candidate("एक", true, true, 1, &["one", "a", "an", "one"]),
            candidate("एक", false, true, 1, &["one", "someone", "a"]),
            candidate("एक", false, true, 1, &["one"]),
        ]);
        let definitions = &groups[0].2;
        assert_eq!(definitions.len(), 2);
        assert_eq!(
            definitions
                .iter()
                .flat_map(|d| d.senses.iter().map(|s| s.meaning.as_str()))
                .collect::<Vec<_>>(),
            ["one", "a", "an", "someone"]
        );
    }

    #[test]
    fn keeps_unknown_target_but_not_unknown_homophones() {
        let groups = group_listening_candidates([
            candidate("il", false, true, 1, &["he"]),
            candidate("île", false, false, 10, &["island"]),
        ]);
        assert_eq!(groups.len(), 1);
        assert!(!groups[0].0);
        assert_eq!(literals_to_text(&groups[0].1), "il");
    }
}
