//! Current (V4) deck event types.

use std::collections::BTreeSet;

use crate::deck_selection::DailyReviewTarget;
use crate::transcription_challenge;
use crate::{CardType, FlashcardType};
use language_utils::{Gram, Language, Literal, PatternPosition, SpurGram, TaggedGram};
use lasso::Spur;
use serde::{Deserialize, Serialize};

// Frozen serialized event format: keep existing option names and meanings compatible.
#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnkiCardTypes {
    Reading,
    Listening,
    Both,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AnkiDeckOptions {
    pub card_types: AnkiCardTypes,
    /// Introduce each new word on a card of its own before its sentence.
    pub word_cards: bool,
    /// Old immutable export events allowed every published clip.
    #[serde(default = "allow_explicit_clips")]
    pub explicit_clips: bool,
}

fn allow_explicit_clips() -> bool {
    true
}

#[bridgerton::bridge(transparent)]
#[derive(
    Copy,
    Clone,
    Debug,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
    Ord,
    PartialOrd,
    Hash,
    schemars::JsonSchema,
)]
#[serde(tag = "type")]
// Every variant is an object; saying so at the top level keeps MCP clients
// that key off `type` from treating the union as untyped.
#[schemars(extend("type" = "object"))]
pub enum CardIndicator<G, S> {
    WrittenGram {
        gram: TaggedGram<G>,
    },
    ListeningGram {
        gram: G,
    },
    LetterPronunciation {
        pattern: S,
        position: PatternPosition,
    },
}

impl<G, S> CardIndicator<G, S> {
    pub fn written_gram(&self) -> Option<&TaggedGram<G>> {
        match self {
            CardIndicator::WrittenGram { gram } => Some(gram),
            _ => None,
        }
    }

    pub fn listening_gram(&self) -> Option<&G> {
        match self {
            CardIndicator::ListeningGram { gram } => Some(gram),
            _ => None,
        }
    }

    pub fn letter_pronunciation(&self) -> Option<&S> {
        match self {
            CardIndicator::LetterPronunciation { pattern, .. } => Some(pattern),
            _ => None,
        }
    }

    pub fn card_type(&self) -> CardType {
        match self {
            CardIndicator::WrittenGram { .. } => CardType::TargetLanguage,
            CardIndicator::ListeningGram { .. } => CardType::Listening,
            CardIndicator::LetterPronunciation { .. } => CardType::LetterPronunciation,
        }
    }
}

impl CardIndicator<Gram<String>, String> {
    pub fn get_interned(
        &self,
        pack: &language_utils::language_pack::LanguagePack,
    ) -> Option<CardIndicator<SpurGram, Spur>> {
        Some(match self {
            CardIndicator::WrittenGram { gram } => {
                let gram = pack.resolve_entry(gram)?;
                CardIndicator::WrittenGram { gram }
            }
            CardIndicator::ListeningGram { gram } => {
                let gram = pack.current_gram(gram).or_else(|| pack.intern_gram(gram))?;
                CardIndicator::ListeningGram { gram }
            }
            CardIndicator::LetterPronunciation { pattern, position } => {
                CardIndicator::LetterPronunciation {
                    pattern: pack.string_rodeo.get(pattern)?,
                    position: *position,
                }
            }
        })
    }
}

impl CardIndicator<SpurGram, Spur> {
    pub fn get_flashcard_type(&self) -> Option<FlashcardType> {
        match self {
            CardIndicator::WrittenGram { .. } => Some(FlashcardType::WrittenGram),
            CardIndicator::ListeningGram { .. } => Some(FlashcardType::Listening),
            CardIndicator::LetterPronunciation { .. } => Some(FlashcardType::LetterPronunciation),
        }
    }

    pub fn resolve(
        &self,
        string_rodeo: &impl lasso::Reader<String>,
        gram_rodeo: &impl lasso::Reader<Gram<Spur>, SpurGram>,
    ) -> CardIndicator<Gram<String>, String> {
        match self {
            CardIndicator::WrittenGram { gram } => {
                let gram_atoms = gram_rodeo.resolve(&gram.gram);
                CardIndicator::WrittenGram {
                    gram: TaggedGram {
                        gram: gram_atoms.resolve(string_rodeo),
                        sense: gram.sense,
                    },
                }
            }
            CardIndicator::ListeningGram { gram } => {
                let gram_atoms = gram_rodeo.resolve(gram);
                CardIndicator::ListeningGram {
                    gram: gram_atoms.resolve(string_rodeo),
                }
            }
            CardIndicator::LetterPronunciation { pattern, position } => {
                CardIndicator::LetterPronunciation {
                    pattern: string_rodeo.resolve(pattern).to_string(),
                    position: *position,
                }
            }
        }
    }
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
pub struct LiteralResult {
    pub remembered: Option<bool>,
    pub hinted: bool,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(tag = "type")]
pub enum GradePart<S> {
    Ungradable,
    Graded { val: S },
}

/// Alias for backwards compatibility with v2 migration code
pub type TranscriptionGradePart<S> = GradePart<S>;

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(tag = "type")]
pub enum SentenceReviewResult {
    Perfect {
        challenge: String,
        submission: String,
        /// None for Other word types, Some(hinted) for heteronyms
        literals: Vec<(Literal<String>, Option</* hinted */ bool>)>,
    },
    Graded {
        challenge: String,
        submission: String,
        /// None for Other word types, Some(result) for heteronyms
        literals: Vec<(Literal<String>, Option<LiteralResult>)>,
        phrases: Vec<(TaggedGram<Gram<String>>, /* remembered */ Option<bool>)>,
    },
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
pub struct LanguageEvent {
    pub target_language: Language,
    pub native_language: Language,
    pub content: LanguageEventContent,
}

#[bridgerton::bridge(transparent)]
#[derive(Copy, Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum Rating {
    Again,
    Remembered,
    Hard,
    Good,
    Easy,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
pub struct PlacementTest {
    pub known_words: Vec<String>,
    pub unknown_words: Vec<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(tag = "type")]
pub enum SentenceListSelection {
    Movie {
        id: String,
    },
    PimsleurLesson {
        level: u32,
        #[serde(alias = "unit")]
        lesson: u32,
    },
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
pub struct CardReview {
    pub card: CardIndicator<Gram<String>, String>,
    pub rating: Rating,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(tag = "type")]
pub enum LanguageEventContent {
    /// Record only; exporting does not add cards or count as learning activity.
    AnkiDeckExported {
        /// UUID of the minted `anki_decks` row (not Anki's numeric deck id).
        deck_id: String,
        options: AnkiDeckOptions,
        /// New meanings taught, including sentence prerequisites without standalone word notes.
        taught_words: Vec<TaggedGram<Gram<String>>>,
        /// Exact sentence text, as in sentence review events.
        sentences: Vec<String>,
        /// Subset used only as word-note clips; absent on older exports.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        word_clip_sentences: Option<Vec<String>>,
    },

    CompletePlacementTest {
        results: PlacementTest,
    },
    AddCards {
        cards: Vec<CardIndicator<Gram<String>, String>>,
        #[serde(default, alias = "goal")]
        sentence_list: Option<SentenceListSelection>,
    },
    ReviewCards {
        reviews: Vec<CardReview>,
    },
    /// Historical single-card events remain readable; new clients write ReviewCards.
    ReviewCard {
        reviewed: CardIndicator<Gram<String>, String>,
        rating: Rating,
    },
    TranslationChallenge {
        review: SentenceReviewResult,
        #[serde(skip)]
        legacy: LegacyTranslationChallenge,
    },
    TranscriptionChallenge {
        challenge: Vec<transcription_challenge::PartGraded>,
    },
    #[serde(alias = "SetGoal")]
    SetSentenceList {
        #[serde(alias = "goal")]
        sentence_list: Option<SentenceListSelection>,
    },
    SetDailyReviewTarget {
        daily_review_target: DailyReviewTarget,
    },
    /// Lock up every added card EXCEPT the listed ones. Locked cards are
    /// hidden from the review queue (and only from the review queue) until
    /// released via `UnlockCards` or until any review touches them.
    #[serde(alias = "LockDueCardsExcept")]
    LockCardsExcept {
        keep: Vec<CardIndicator<Gram<String>, String>>,
    },
    /// Release the listed cards from lockup.
    UnlockCards {
        cards: Vec<CardIndicator<Gram<String>, String>>,
    },
}

#[derive(PartialEq, Eq, Ord, PartialOrd, Default, Clone, Debug)]
pub struct LegacyTranslationChallenge {
    pub lexemes_remembered: BTreeSet<language_utils::Lexeme<String>>,
    pub lexemes_forgotten: BTreeSet<language_utils::Lexeme<String>>,
    pub heteronyms_needed_hint: BTreeSet<language_utils::Heteronym<String>>,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
#[serde(tag = "type")]
pub enum DeckEvent {
    Language(LanguageEvent),
}
