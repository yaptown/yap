//! The course's choose-your-own-adventure stories, as the pack carries them.
use crate::Deck;
use language_utils::{
    Language, SentenceGram, SentenceSpur, language_pack::LanguagePack, readings::RubySegment,
    story::ArchivedPackStory,
};
use serde::{Deserialize, Serialize};
use yap_frontend_reducers::{
    StoryContent, StoryLine, StoryScene, StoryStep, StoryWord, story_start,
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
fn sentence_segments(
    pack: &LanguagePack,
    language: Language,
    sentence: SentenceSpur,
) -> Vec<RubySegment> {
    let mut literals = vec![];
    let mut groups = vec![];
    let grams = pack
        .sentence_grams(sentence)
        .expect("a story's sentences are in its pack")
        .without_readings()
        .to_literals(&pack.string_rodeo, &pack.gram_rodeo, language);
    for (group, gram) in grams.into_iter().enumerate() {
        let (SentenceGram::Learnable((_, words)) | SentenceGram::Obvious((_, words))) = gram;
        groups.extend(std::iter::repeat_n(group, words.len()));
        literals.extend(words);
    }
    let ruby = crate::ruby::sentence_ruby(pack, language, sentence, &literals, &groups);
    let plain = |base: String| RubySegment { base, ruby: None };
    literals
        .into_iter()
        .zip(ruby)
        .flat_map(|(literal, mut segments)| {
            if segments.is_empty() {
                segments.push(plain(literal.word.text));
            }
            segments.push(plain(literal.whitespace.as_str().to_owned()));
            segments
        })
        .collect()
}

fn line(
    pack: &LanguagePack,
    language: Language,
    line: &rkyv::Archived<language_utils::story::Line<SentenceSpur>>,
) -> StoryLine {
    let mut ruby = vec![];
    for sentence in line.sentences.iter() {
        if !ruby.is_empty() {
            ruby.push(RubySegment {
                base: sentence_gap(language).to_owned(),
                ruby: None,
            });
        }
        let sentence = rkyv::deserialize::<SentenceSpur, rkyv::rancor::Error>(sentence).unwrap();
        ruby.extend(sentence_segments(pack, language, sentence));
    }
    let text = ruby.iter().map(|segment| segment.base.as_str()).collect();
    if ruby.iter().all(|segment| segment.ruby.is_none()) {
        ruby.clear();
    }
    StoryLine {
        text,
        ruby,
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
                        .map(|text| line(pack, language, text))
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
                        readings += line.ruby.iter().filter(|s| s.ruby.is_some()).count();
                    }
                    for choice in &scene.choices {
                        assert!(scenes.iter().any(|scene| scene.id == choice.to));
                        assert!(!choice.answers.is_empty());
                    }
                }
            }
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
