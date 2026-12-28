//! Choose-your-own-adventure stories. `S` is how a sentence is named: its text
//! while the course is generated, its [`crate::SentenceSpur`] in a pack.
use crate::sentence_codec::GramKey;

#[derive(
    Debug,
    Clone,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
)]
pub struct Story<S> {
    pub id: String,
    pub title: String,
    pub title_english: String,
    pub genre: String,
    pub names: Vec<String>,
    /// Words the story introduces itself, with every spelling it uses.
    pub extra_words: Vec<TaughtWord>,
    /// Starts at the first scene.
    pub scenes: Vec<Scene<S>>,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
)]
pub struct TaughtWord {
    pub forms: Vec<String>,
    pub english: String,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
)]
pub struct Scene<S> {
    pub id: String,
    pub lines: Vec<Line<S>>,
    /// Empty for an ending.
    pub choices: Vec<Choice>,
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
)]
pub struct Line<S> {
    pub sentences: Vec<S>,
    pub english: String,
}

/// The player sees `english` and types it in the language they're learning.
#[bridgerton::bridge(transparent)]
#[derive(
    Debug,
    Clone,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
)]
pub struct Choice {
    pub english: String,
    /// Sample translations, not an exhaustive list.
    pub answers: Vec<String>,
    /// The scene it leads to.
    pub to: String,
}

/// A story as a language pack carries it.
#[derive(Debug, Clone, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct PackStory {
    pub story: Story<crate::SentenceSpur>,
    /// Every word and phrase a learner has to know to follow all its scenes,
    /// easiest first. Includes the words the story introduces itself.
    pub grams: Vec<GramKey>,
}

impl<S> Story<S> {
    pub fn sentences(&self) -> impl Iterator<Item = &S> {
        self.scenes
            .iter()
            .flat_map(|scene| &scene.lines)
            .flat_map(|line| &line.sentences)
    }

    pub fn answers(&self) -> impl Iterator<Item = &String> {
        self.scenes
            .iter()
            .flat_map(|scene| &scene.choices)
            .flat_map(|choice| &choice.answers)
    }

    pub fn map_sentences<T>(self, f: impl Fn(S) -> T) -> Story<T> {
        let line = |line: Line<S>| Line {
            sentences: line.sentences.into_iter().map(&f).collect(),
            english: line.english,
        };
        Story {
            id: self.id,
            title: self.title,
            title_english: self.title_english,
            genre: self.genre,
            names: self.names,
            extra_words: self.extra_words,
            scenes: self
                .scenes
                .into_iter()
                .map(|scene| Scene {
                    id: scene.id,
                    lines: scene.lines.into_iter().map(line).collect(),
                    choices: scene.choices,
                })
                .collect(),
        }
    }
}

/// Asks which of a scene's choices the player's own words were meant as.
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoryChoiceRequest {
    pub language: crate::Language,
    pub native_language: crate::Language,
    /// The scene the player is answering, a line each.
    pub scene: Vec<String>,
    pub choices: Vec<Choice>,
    pub typed: String,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoryChoiceReply {
    /// An index into the request's choices, or none if it could be several or isn't any.
    pub choice: Option<usize>,
}
