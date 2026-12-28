//! Reading state that syncs across devices.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use language_utils::Language;
use weapon::data_model::{Event, Timestamped};

use crate::books::BookPosition;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReadingEvent {
    SetBookPosition {
        language: Language,
        slug: String,
        position: BookPosition,
    },
    /// The learner reached one of a story's endings.
    FinishStory {
        language: Language,
        story: String,
        ending: String,
    },
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(tag = "version")]
pub enum VersionedReadingEvent {
    V1(ReadingEvent),
}

impl Event for ReadingEvent {
    type Versioned = VersionedReadingEvent;
    type Context = ();

    fn to_versioned(&self) -> Self::Versioned {
        VersionedReadingEvent::V1(self.clone())
    }

    fn from_versioned(versioned: &Self::Versioned, _: &()) -> Option<Self> {
        let VersionedReadingEvent::V1(event) = versioned;
        Some(event.clone())
    }
}

pub struct ReadingPosition {
    pub position: BookPosition,
    pub read_at: DateTime<Utc>,
}

#[derive(Default)]
pub struct ReadingProgress {
    pub books: BTreeMap<(Language, String), ReadingPosition>,
    /// The endings found in each story.
    pub stories: BTreeMap<(Language, String), BTreeSet<String>>,
}

impl weapon::AppState for ReadingProgress {
    type Event = ReadingEvent;
    type Partial = Self;

    fn process_event(mut partial: Self, _: &(), event: &Timestamped<ReadingEvent>) -> Self {
        match event.event.clone() {
            ReadingEvent::SetBookPosition {
                language,
                slug,
                position,
            } => {
                partial.books.insert(
                    (language, slug),
                    ReadingPosition {
                        position,
                        read_at: event.timestamp,
                    },
                );
            }
            ReadingEvent::FinishStory {
                language,
                story,
                ending,
            } => {
                partial
                    .stories
                    .entry((language, story))
                    .or_default()
                    .insert(ending);
            }
        }
        partial
    }

    fn finalize(partial: Self, _: &()) -> Self {
        partial
    }
}
