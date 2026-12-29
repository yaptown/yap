//! The course's choose-your-own-adventure stories, as the pack carries them.
use crate::Deck;
use language_utils::{
    Language, SentenceGram, SentenceSpur, Whitespace, language_pack::LanguagePack,
    story::ArchivedPackStory,
};
use serde::{Deserialize, Serialize};
use yap_frontend_reducers::{
    StoryContent, StoryGram, StoryLine, StoryScene, StorySpeaker, StoryStep, StoryWord, story_start,
};

/// The endings the learner has reached in a story.
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FinishedStory {
    pub id: String,
    pub endings: Vec<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoriesScreenView {
    pub title: String,
    pub home: String,
    /// The ones the learner knows the most words of first, then the finished ones.
    pub stories: Vec<StoryCardView>,
}

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoryCardView {
    pub id: String,
    pub title: String,
    pub title_translation: String,
    pub known_label: String,
    /// Once the learner has reached an ending.
    pub endings_label: Option<String>,
}

#[bridgerton::bridge]
pub async fn match_story_choice(
    request: language_utils::story::StoryChoiceRequest,
    access_token: Option<String>,
) -> Result<language_utils::story::StoryChoiceReply, bridgerton::Error> {
    crate::utils::fetch_ai_json(
        fetch_happen::Method::POST,
        "/story-choice",
        Some(request),
        access_token.as_ref(),
    )
    .await
}

/// A story's line is whole sentences; these languages don't space them.
fn sentence_gap(language: Language) -> &'static str {
    match language {
        Language::Japanese | Language::ChineseSimplified | Language::ChineseTraditional => "",
        _ => " ",
    }
}

/// The sentence cut into its words and what's between them, with readings over
/// the words that have one.
fn sentence_grams(
    pack: &LanguagePack,
    language: Language,
    sentence: SentenceSpur,
) -> Vec<StoryGram> {
    let mut literals = vec![];
    let mut groups = vec![];
    let grams = pack
        .sentence_grams(sentence)
        .expect("a story's sentences are in its pack")
        .without_readings()
        .to_literals(&pack.string_rodeo, &pack.gram_rodeo, language);
    let mut senses = vec![];
    for (group, gram) in grams.into_iter().enumerate() {
        let (SentenceGram::Learnable((sense, words)) | SentenceGram::Obvious((sense, words))) =
            gram;
        if !words.is_empty() {
            senses.push(sense);
        }
        groups.extend(std::iter::repeat_n(group, words.len()));
        literals.extend(words);
    }
    crate::ruby::sentence_ruby_groups(pack, language, sentence, &literals, &groups)
        .into_iter()
        .zip(senses)
        .map(|(group, sense)| StoryGram {
            text: group.text,
            ruby: group.ruby,
            whitespace: group.literals.last().unwrap().whitespace,
            definition: pack
                .gram_definition(&sense)
                .map(crate::definition_view)
                .map(|view| StoryWord {
                    word: view.headword,
                    meaning: view
                        .senses
                        .into_iter()
                        .map(|sense| sense.meaning)
                        .collect::<Vec<_>>()
                        .join("; "),
                })
                .filter(|definition| !definition.meaning.is_empty()),
        })
        .collect()
}

fn line(
    pack: &LanguagePack,
    language: Language,
    line: &rkyv::Archived<language_utils::story::Line<SentenceSpur>>,
    speaker: Option<StorySpeaker>,
    glossary: &std::collections::HashMap<String, String>,
) -> StoryLine {
    let mut grams: Vec<StoryGram> = vec![];
    for sentence in line.sentences.iter() {
        if let Some(last) = grams.last_mut()
            && !sentence_gap(language).is_empty()
        {
            last.whitespace = Whitespace::Space;
        }
        let sentence = rkyv::deserialize::<SentenceSpur, rkyv::rancor::Error>(sentence).unwrap();
        grams.extend(sentence_grams(pack, language, sentence));
    }
    for gram in &mut grams {
        if gram.definition.is_none()
            && let Some(meaning) = glossary.get(&gram.text.to_lowercase())
        {
            gram.definition = Some(StoryWord {
                word: gram.text.clone(),
                meaning: meaning.clone(),
            });
        }
    }
    let text = grams
        .iter()
        .flat_map(|gram| [gram.text.as_str(), gram.whitespace.as_str()])
        .collect();
    StoryLine {
        speaker,
        text,
        grams,
        translation: line.english.as_str().to_owned(),
    }
}

#[bridgerton::bridge]
impl Deck {
    pub fn stories_screen_view(&self, finished: Vec<FinishedStory>) -> StoriesScreenView {
        let pack = &self.context.language_pack;
        let known = self.get_comprehensible_written_grams(false);
        let mut stories: Vec<_> = pack
            .sentences
            .stories
            .iter()
            .map(|ArchivedPackStory { story, grams, .. }| {
                let unknown = grams
                    .iter()
                    .filter(|gram| {
                        let gram = rkyv::deserialize::<_, rkyv::rancor::Error>(*gram).unwrap();
                        !known.contains(pack.reading_gram(gram))
                    })
                    .count();
                // Rounded down: all of them means all of them.
                let percent = (grams.len() - unknown) * 100 / grams.len();
                let endings = finished
                    .iter()
                    .find(|finished| finished.id == story.id.as_str())
                    .map(|finished| finished.endings.len());
                let card = StoryCardView {
                    id: story.id.as_str().to_owned(),
                    title: story.title.as_str().to_owned(),
                    title_translation: story.title_english.as_str().to_owned(),
                    known_label: yap_i18n::tr!("stories-known", percent = percent),
                    endings_label: endings.map(|found| {
                        yap_i18n::tr!(
                            "stories-endings",
                            found = found,
                            total = story
                                .scenes
                                .iter()
                                .filter(|scene| scene.choices.is_empty())
                                .count()
                        )
                    }),
                };
                (
                    (endings.is_some(), std::cmp::Reverse(percent), unknown),
                    card,
                )
            })
            .collect();
        stories.sort_by_key(|(order, _)| *order);
        StoriesScreenView {
            title: yap_i18n::tr!("stories-title"),
            home: yap_i18n::tr!("common-home"),
            stories: stories.into_iter().map(|(_, card)| card).collect(),
        }
    }

    /// Opens a story at its first scene.
    pub fn story(&self, id: String) -> Option<StoryStep> {
        let pack = &self.context.language_pack;
        let language = self.context.course.target_language;
        let story = &pack
            .sentences
            .stories
            .iter()
            .find(|story| story.story.id.as_str() == id)?
            .story;
        // Manuscript vocabulary may not be in the course dictionary yet.
        let glossary = story
            .extra_words
            .iter()
            .flat_map(|word| {
                word.forms.iter().map(move |form| {
                    (
                        form.as_str().to_lowercase(),
                        word.english.as_str().to_owned(),
                    )
                })
            })
            .collect();
        Some(story_start(StoryContent {
            id,
            language,
            native_language: self.context.course.native_language,
            title: story.title.as_str().to_owned(),
            title_translation: story.title_english.as_str().to_owned(),
            new_words: story
                .extra_words
                .iter()
                .map(|word| StoryWord {
                    word: word
                        .forms
                        .iter()
                        .map(|form| form.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                    meaning: word.english.as_str().to_owned(),
                })
                .collect(),
            scenes: story
                .scenes
                .iter()
                .map(|scene| StoryScene {
                    id: scene.id.as_str().to_owned(),
                    lines: scene
                        .lines
                        .iter()
                        .enumerate()
                        .map(|(index, text)| {
                            let speaker = crate::story_cast::cast(
                                language,
                                story.id.as_str(),
                                scene.id.as_str(),
                                index,
                            )
                            .map(|(label, portrait, voice)| StorySpeaker {
                                label: label.to_owned(),
                                portrait: portrait.to_owned(),
                                voice,
                            });
                            line(pack, language, text, speaker, &glossary)
                        })
                        .collect(),
                    choices: rkyv::deserialize::<_, rkyv::rancor::Error>(&scene.choices).unwrap(),
                })
                .collect(),
        }))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use language_utils::Course;
    use std::sync::Arc;

    fn deck(target_language: Language) -> Deck {
        let course = Course {
            target_language,
            native_language: Language::English,
        };
        let directory = std::path::Path::new("../out")
            .join(language_utils::language_pack::course_directory_slug(course));
        let context = crate::Context {
            study_goal: None,
            language_pack: Arc::new(
                language_utils::language_pack::load_split_dir(&directory).unwrap(),
            ),
            course,
            timezone: chrono::FixedOffset::east_opt(0).unwrap(),
        };
        <Deck as weapon::AppState>::finalize(crate::DeckState::new(), &context)
    }

    #[test]
    fn every_story_opens_with_its_text_and_readings_intact() {
        for language in [Language::Japanese, Language::Italian] {
            let deck = deck(language);
            let pack = &deck.context.language_pack;
            let mut readings = 0;
            let mut definitions = 0;
            let mut speakers = 0;
            for story in pack.sentences.stories.iter() {
                let step = deck.story(story.story.id.as_str().to_owned()).unwrap();
                let scenes = step.state.story.scenes;
                for (scene, packed) in scenes.iter().zip(story.story.scenes.iter()) {
                    for (line, packed) in scene.lines.iter().zip(packed.lines.iter()) {
                        let sentences: Vec<_> = packed
                            .sentences
                            .iter()
                            .map(|sentence| {
                                pack.sentence_text(
                                    rkyv::deserialize::<_, rkyv::rancor::Error>(sentence).unwrap(),
                                )
                            })
                            .collect();
                        assert_eq!(line.text, sentences.join(sentence_gap(language)));
                        speakers += usize::from(line.speaker.is_some());
                        for gram in &line.grams {
                            if let Some(definition) = &gram.definition {
                                assert!(!definition.meaning.is_empty());
                                definitions += 1;
                            }
                            if !gram.ruby.is_empty() {
                                let base: String =
                                    gram.ruby.iter().map(|s| s.base.as_str()).collect();
                                assert_eq!(base, gram.text);
                                readings += 1;
                            }
                        }
                    }
                    for choice in &scene.choices {
                        assert!(scenes.iter().any(|scene| scene.id == choice.to));
                        assert!(!choice.answers.is_empty());
                    }
                }
            }
            assert!(definitions > 0);
            assert!(speakers > 0);
            assert_eq!(readings > 0, language == Language::Japanese);
        }
    }

    #[test]
    fn finished_stories_go_last_with_their_endings() {
        let deck = deck(Language::Italian);
        let fresh = deck.stories_screen_view(vec![]);
        assert!(
            fresh
                .stories
                .iter()
                .all(|card| card.endings_label.is_none())
        );
        let first = fresh.stories[0].id.clone();
        let view = deck.stories_screen_view(vec![FinishedStory {
            id: first.clone(),
            endings: vec!["an-ending".into()],
        }]);
        let last = view.stories.last().unwrap();
        assert_eq!(last.id, first);
        assert!(last.endings_label.as_ref().unwrap().starts_with("1 of "));
    }
}
