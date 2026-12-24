//! Choose-your-own-adventure stories: `data/<language>/stories/<slug>.json`.
//!
//! Story text joins the course as ordinary sentences, so it is tokenized, gets
//! cards and trains the unigram model like everything else. A sentence can
//! still fall out along the way, so [`Story::prune`] fits each story to what shipped.
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::{Context, ensure};
use language_utils::{Language, text_cleanup::cleanup_sentence};
use serde::{Deserialize, Serialize};

/// A story as written: each scene's `text` and `english` are parallel lines.
#[derive(Deserialize)]
struct Manuscript {
    language: String,
    title: String,
    title_english: String,
    genre: String,
    names: Vec<String>,
    extra_words: Vec<TaughtWord>,
    scenes: Vec<ManuscriptScene>,
}

#[derive(Deserialize)]
struct ManuscriptScene {
    id: String,
    text: Vec<String>,
    english: Vec<String>,
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub id: String,
    pub title: String,
    pub title_english: String,
    pub genre: String,
    pub names: Vec<String>,
    /// Words the story introduces itself, with every spelling it uses.
    pub extra_words: Vec<TaughtWord>,
    pub scenes: Vec<Scene>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaughtWord {
    pub forms: Vec<String>,
    pub english: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub lines: Vec<Line>,
    /// Empty for an ending.
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// Spelled exactly as the pack keys them.
    pub sentences: Vec<String>,
    pub english: String,
}

/// The player sees `english` and types it in the language they're learning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub english: String,
    /// Sample translations, not an exhaustive list.
    pub answers: Vec<String>,
    pub to: String,
}

/// Every story written for this edition of the language, in slug order.
pub fn load(data_root: &Path, language: Language) -> anyhow::Result<Vec<Story>> {
    let directory = data_root.join(language.code()).join("stories");
    if !directory.is_dir() {
        return Ok(vec![]);
    }
    let mut paths: Vec<_> = std::fs::read_dir(&directory)?
        .map(|entry| Ok(entry?.path()))
        .collect::<std::io::Result<_>>()?;
    paths.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "json")
    });
    paths.sort();
    let segmenter =
        lexide::Segmenter::from_pretrained().context("loading the sentence segmenter")?;
    use rayon::prelude::*;
    paths
        .par_iter()
        .map(|path| {
            let manuscript: Manuscript = serde_json::from_slice(&std::fs::read(path)?)?;
            ensure!(
                manuscript.language == language.code(),
                "written for {}",
                manuscript.language
            );
            let id = path.file_stem().unwrap().to_str().unwrap().to_owned();
            manuscript.segment(id, |line| split_line(&segmenter, line, language))
        })
        .zip(&paths)
        .map(|(story, path)| story.with_context(|| path.display().to_string()))
        .collect()
}

fn split_line(
    segmenter: &lexide::Segmenter,
    line: &str,
    language: Language,
) -> anyhow::Result<Vec<String>> {
    Ok(rejoin_speech_tags(
        crate::reader_book_sentences::segment_local(Some(segmenter), line, language)?,
    ))
}

/// The segmenter can end a sentence inside the speech: `—¡Corre! —dijo ella.`
/// The tag means nothing alone, so it goes back to the speech before it.
fn rejoin_speech_tags(pieces: Vec<String>) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::new();
    for piece in pieces {
        let starts_lowercase = piece
            .chars()
            .find(|c| c.is_alphanumeric())
            .is_some_and(char::is_lowercase);
        match sentences.last_mut() {
            Some(previous) if starts_lowercase => {
                previous.push(' ');
                previous.push_str(&piece);
            }
            _ => sentences.push(piece),
        }
    }
    sentences
}

impl Manuscript {
    fn segment(
        self,
        id: String,
        split: impl Fn(&str) -> anyhow::Result<Vec<String>>,
    ) -> anyhow::Result<Story> {
        let language = Language::from_code(&self.language).context("unknown language")?;
        let scenes = self
            .scenes
            .into_iter()
            .map(|scene| {
                ensure!(
                    scene.text.len() == scene.english.len(),
                    "scene {} has {} lines but {} translations",
                    scene.id,
                    scene.text.len(),
                    scene.english.len()
                );
                let lines = scene
                    .text
                    .iter()
                    .zip(scene.english)
                    .map(|(text, english)| {
                        Ok(Line {
                            sentences: split(text)?,
                            english,
                        })
                    })
                    .collect::<anyhow::Result<_>>()?;
                let choices = scene
                    .choices
                    .into_iter()
                    .map(|choice| Choice {
                        answers: choice
                            .answers
                            .into_iter()
                            .map(|answer| cleanup_sentence(answer, language))
                            .collect(),
                        ..choice
                    })
                    .collect();
                Ok(Scene {
                    id: scene.id,
                    lines,
                    choices,
                })
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(Story {
            id,
            title: self.title,
            title_english: self.title_english,
            genre: self.genre,
            names: self.names,
            extra_words: self.extra_words,
            scenes,
        })
    }
}

impl Story {
    pub fn sentences(&self) -> impl Iterator<Item = &String> {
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

    /// The part of the story that can be played when only `shipped` sentences
    /// exist: scenes whose every sentence shipped, that the first scene leads to
    /// and that lead to an ending. `None` when the first scene isn't among them.
    pub fn prune(mut self, shipped: &HashSet<String>) -> Option<Self> {
        let start = self.scenes.first()?.id.clone();
        self.scenes.retain(|scene| {
            scene
                .lines
                .iter()
                .flat_map(|line| &line.sentences)
                .all(|sentence| shipped.contains(sentence))
        });

        let mut finishable: HashSet<String> = HashSet::new();
        loop {
            let before = finishable.len();
            for scene in &self.scenes {
                if scene.choices.is_empty()
                    || scene.choices.iter().any(|c| finishable.contains(&c.to))
                {
                    finishable.insert(scene.id.clone());
                }
            }
            if finishable.len() == before {
                break;
            }
        }
        if !finishable.contains(&start) {
            return None;
        }
        for scene in &mut self.scenes {
            scene.choices.retain(|c| finishable.contains(&c.to));
        }

        let mut reachable = HashSet::new();
        let mut queue = vec![start];
        while let Some(id) = queue.pop() {
            if reachable.insert(id.clone()) {
                let scene = self.scenes.iter().find(|scene| scene.id == id).unwrap();
                queue.extend(scene.choices.iter().map(|choice| choice.to.clone()));
            }
        }
        self.scenes.retain(|scene| reachable.contains(&scene.id));
        Some(self)
    }
}

/// Fit every story to the shipped sentences, and say what that cost.
pub fn prune_all(stories: Vec<Story>, shipped: &HashSet<String>) -> Vec<Story> {
    let written = stories.len();
    let (mut whole, mut scenes, mut kept_scenes) = (0, 0, 0);
    let mut missing: BTreeMap<String, usize> = BTreeMap::new();
    let kept: Vec<Story> = stories
        .into_iter()
        .filter_map(|story| {
            for sentence in story.sentences().filter(|s| !shipped.contains(*s)) {
                *missing.entry(sentence.clone()).or_default() += 1;
            }
            let (id, before) = (story.id.clone(), story.scenes.len());
            scenes += before;
            let pruned = story.prune(shipped);
            let after = pruned.as_ref().map_or(0, |story| story.scenes.len());
            kept_scenes += after;
            whole += usize::from(after == before);
            if after < before {
                println!("  story {id}: {after} of {before} scenes kept");
            }
            pruned
        })
        .collect();
    println!(
        "Stories: {} of {written} playable, {whole} whole; {kept_scenes} of {scenes} scenes; {} sentences missing",
        kept.len(),
        missing.len()
    );
    for sentence in missing.keys() {
        println!("  story sentence missing: {sentence}");
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(scenes: &[(&str, &[&str])]) -> Story {
        Story {
            id: "test".into(),
            title: String::new(),
            title_english: String::new(),
            genre: String::new(),
            names: vec![],
            extra_words: vec![],
            scenes: scenes
                .iter()
                .map(|(id, to)| Scene {
                    id: id.to_string(),
                    lines: vec![Line {
                        sentences: vec![id.to_string()],
                        english: String::new(),
                    }],
                    choices: to
                        .iter()
                        .map(|to| Choice {
                            english: String::new(),
                            answers: vec![],
                            to: to.to_string(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    /// Prune with each scene's one sentence named after it, minus `missing`.
    fn kept(story: Story, missing: &[&str]) -> Option<Vec<String>> {
        let shipped = story
            .sentences()
            .filter(|s| !missing.contains(&s.as_str()))
            .cloned()
            .collect();
        let story = story.prune(&shipped)?;
        let ids: HashSet<_> = story.scenes.iter().map(|s| s.id.clone()).collect();
        assert!(
            story
                .scenes
                .iter()
                .all(|s| { s.choices.iter().all(|c| ids.contains(&c.to)) })
        );
        Some(story.scenes.into_iter().map(|s| s.id).collect())
    }

    #[test]
    fn pruning_leaves_only_scenes_that_can_be_played_to_an_ending() {
        let graph = || {
            story(&[
                ("opening", &["left", "right"]),
                ("left", &["deep", "end_a"]),
                ("deep", &["end_b"]),
                ("right", &["end_c"]),
                ("end_a", &[]),
                ("end_b", &[]),
                ("end_c", &[]),
            ])
        };
        assert_eq!(kept(graph(), &[]).unwrap().len(), 7);
        // Losing an ending takes the scene that led only to it.
        assert_eq!(
            kept(graph(), &["end_b"]).unwrap(),
            ["opening", "left", "right", "end_a", "end_c"]
        );
        // Losing a scene takes the endings only it reached.
        assert_eq!(
            kept(graph(), &["left"]).unwrap(),
            ["opening", "right", "end_c"]
        );
        assert_eq!(kept(graph(), &["opening"]), None);
        assert_eq!(kept(graph(), &["end_a", "end_b", "end_c"]), None);
        // A loop with no way out is not playable.
        let looped = story(&[("start", &["a", "end"]), ("a", &["start"]), ("end", &[])]);
        assert_eq!(kept(looped.clone(), &["end"]), None);
        assert_eq!(kept(looped, &[]).unwrap().len(), 3);
    }

    #[test]
    fn speech_tags_stay_with_the_speech() {
        let pieces = ["—¡Corre!", "—dijo ella.", "—¿Adónde?", "—Al río."].map(String::from);
        assert_eq!(
            rejoin_speech_tags(pieces.into()),
            ["—¡Corre! —dijo ella.", "—¿Adónde?", "—Al río."]
        );
    }
}
