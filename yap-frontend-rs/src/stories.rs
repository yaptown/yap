//! The course's choose-your-own-adventure stories, as the pack carries them.
use crate::{Deck, story_cast::StoryCast, story_speech};
use language_utils::{
    Language, RubySegment, SentenceGram, SentenceSpur, Whitespace, language_pack::LanguagePack,
    story::ArchivedPackStory,
};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use yap_frontend_reducers::{
    StoryContent, StoryGram, StoryLine, StoryPlayer, StoryPortrait, StoryScene, StorySpeaker,
    StoryWord,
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
            new: false,
            aside: false,
        })
        .collect()
}

/// A line as the messages it makes: one, or the narration that leads up to
/// someone speaking and then what they say.
fn messages(
    pack: &LanguagePack,
    language: Language,
    line: &rkyv::Archived<language_utils::story::Line<SentenceSpur>>,
    speaker: StorySpeaker,
    glossary: &std::collections::HashMap<String, String>,
) -> Vec<StoryLine> {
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
        // On its own, or inside a phrase: the `sel` of `du sel`.
        let text = gram.text.to_lowercase();
        let mut words = text.split(|c: char| !c.is_alphanumeric());
        if let Some(meaning) = glossary
            .get(&text)
            .or_else(|| words.find_map(|word| glossary.get(word)))
        {
            gram.new = true;
            // Manuscript vocabulary may not be in the course dictionary yet.
            gram.definition.get_or_insert_with(|| StoryWord {
                word: gram.text.clone(),
                meaning: meaning.clone(),
            });
        }
    }
    let english = line.english.as_str();
    if speaker == StorySpeaker::Narrator {
        return vec![StoryLine {
            speaker,
            grams,
            translation: english.to_owned(),
        }];
    }

    let text: String = grams
        .iter()
        .flat_map(|gram| [gram.text.as_str(), gram.whitespace.as_str()])
        .collect();
    let spoken = story_speech::spoken(&text, language);
    let grams = unquote(grams, &spoken);
    let speech = grams.iter().position(|gram| !gram.aside).unwrap_or(0);
    let (before, said) = grams.split_at(speech);
    let leads_in = before
        .iter()
        .any(|gram| gram.text.contains(char::is_alphanumeric));
    // The translation is cut where its own speech starts. One worded in another
    // order, or that quotes something else, can't be, so its line stays whole.
    let same_speech = leads_in && english.matches('“').count() == spoken.len();
    let (Some(at @ 1..), true) = (english.find('“'), same_speech) else {
        return vec![StoryLine {
            speaker,
            grams,
            translation: unquote_english(english),
        }];
    };
    let (english_before, english_said) = english.split_at(at);
    let mut before = before.to_vec();
    for gram in &mut before {
        gram.aside = false;
    }
    vec![
        StoryLine {
            speaker: StorySpeaker::Narrator,
            grams: before,
            translation: english_before.trim_end().to_owned(),
        },
        StoryLine {
            speaker,
            grams: said.to_vec(),
            translation: unquote_english(english_said),
        },
    ]
}

/// Drops the marks around the speech, since a bubble already says it's speech,
/// and tells it from the narration between.
fn unquote(grams: Vec<StoryGram>, spoken: &[Range<usize>]) -> Vec<StoryGram> {
    let mut kept: Vec<StoryGram> = vec![];
    let mut at = 0;
    let mut before = None;
    // A gram's button would lose a space at either end of its text.
    let space_after = |kept: &mut Vec<StoryGram>, whitespace| {
        if let Some(last) = kept.last_mut()
            && last.whitespace == Whitespace::None
        {
            last.whitespace = whitespace;
        }
    };
    for gram in grams {
        let start = at;
        at += gram.text.len() + gram.whitespace.as_str().len();
        let said = |at: usize| spoken.iter().any(|range| range.contains(&at));
        let mut words = vec![];
        for (i, c) in gram.text.char_indices() {
            // Marks inside the speech are its own, a title or a quote in a quote,
            // but for the dash that opens it.
            let opens = matches!(c, '—' | '–') && spoken.iter().any(|r| r.start == start + i);
            if story_speech::is_mark(c) && (opens || !said(start + i)) {
                continue;
            }
            // `„Nein!“, sagt er.` needs its comma only for the mark that's gone.
            if matches!(c, ',' | '，') && matches!(before, Some('!' | '?' | '…' | '！' | '？'))
            {
                continue;
            }
            if words.is_empty() && c.is_whitespace() {
                space_after(&mut kept, Whitespace::Space);
                continue;
            }
            before = Some(c);
            words.push((i, c));
        }
        let Some(&(opening, first)) = words.first() else {
            space_after(&mut kept, gram.whitespace);
            continue;
        };
        // The dash of `digo —, minha mãe` took the space before it along.
        if matches!(first, ',' | '.')
            && let Some(last) = kept.last_mut()
        {
            last.whitespace = Whitespace::None;
        }
        // A phrase can begin before the speech and end in it. Each side becomes a
        // gram of its own, and what isn't a letter stays with the ones before it.
        let mut aside = !said(start + opening);
        let words: Vec<_> = words
            .into_iter()
            .map(|(i, c)| {
                if c.is_alphanumeric() {
                    aside = !said(start + i);
                }
                (i, c, aside)
            })
            .collect();
        for piece in words.chunk_by(|a, b| a.2 == b.2) {
            let end = piece.iter().rposition(|(_, c, _)| !c.is_whitespace());
            let (piece, space) = piece.split_at(end.unwrap() + 1);
            let letters = |range: Range<usize>| -> String {
                piece
                    .iter()
                    .filter(|(i, ..)| range.contains(i))
                    .map(|(_, c, _)| c)
                    .collect()
            };
            let mut end = 0;
            let ruby = gram.ruby.iter().map(|segment| {
                let range = end..end + segment.base.len();
                end = range.end;
                RubySegment {
                    base: letters(range),
                    ..segment.clone()
                }
            });
            kept.push(StoryGram {
                ruby: ruby.filter(|segment| !segment.base.is_empty()).collect(),
                text: letters(0..gram.text.len()).replace("  ", " "),
                whitespace: if space.is_empty() {
                    Whitespace::None
                } else {
                    Whitespace::Space
                },
                aside: piece[0].2,
                ..gram.clone()
            });
        }
        space_after(&mut kept, gram.whitespace);
    }
    kept
}

/// Speech and nothing else needs no quotation marks in a bubble.
fn unquote_english(english: &str) -> String {
    english
        .strip_prefix('“')
        .and_then(|english| english.strip_suffix('”'))
        .filter(|english| !english.contains('“'))
        .unwrap_or(english)
        .to_owned()
}

/// Cuts a face out of its cover, with a little air around it, holding still.
pub(crate) fn portrait(cover: &str, portrait: &StoryPortrait) -> String {
    let &StoryPortrait { x, y, size, .. } = portrait;
    let air = size as f32 * 0.06;
    let side = size as f32 + 2.0 * air;
    let (head, rest) = cover.split_once("<style>").unwrap();
    let (_, drawing) = rest.split_once("</style>").unwrap();
    let frame = format!(
        r#"viewBox="{} {} {side} {side}""#,
        x as f32 - air,
        y as f32 - air
    );
    head.replacen(r#"viewBox="0 0 320 200""#, &frame, 1) + drawing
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
    pub fn story(&self, id: String) -> Option<StoryPlayer> {
        self.story_content(id).map(StoryPlayer::new)
    }
}

impl Deck {
    fn story_content(&self, id: String) -> Option<StoryContent> {
        let pack = &self.context.language_pack;
        let language = self.context.course.target_language;
        let story = &pack
            .sentences
            .stories
            .iter()
            .find(|story| story.story.id.as_str() == id)?
            .story;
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
        let cast = StoryCast::find(language, &id);
        let (player_voice, characters) = cast.parts();
        Some(StoryContent {
            id,
            language,
            native_language: self.context.course.native_language,
            title: story.title.as_str().to_owned(),
            title_translation: story.title_english.as_str().to_owned(),
            new_words: story
                .extra_words
                .iter()
                .map(|word| StoryWord {
                    word: word.forms[0].as_str().to_owned(),
                    meaning: word.english.as_str().to_owned(),
                })
                .collect(),
            characters,
            player_voice,
            names: story
                .names
                .iter()
                .map(|name| name.as_str().to_owned())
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
                        .flat_map(|(index, line)| {
                            let speaker = cast.speaker(scene.id.as_str(), index);
                            messages(pack, language, line, speaker, &glossary)
                        })
                        .collect(),
                    choices: rkyv::deserialize::<_, rkyv::rancor::Error>(&scene.choices).unwrap(),
                })
                .collect(),
        })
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
        for language in [Language::Japanese, Language::Italian, Language::French] {
            let deck = deck(language);
            let pack = &deck.context.language_pack;
            let mut readings = 0;
            for story in pack.sentences.stories.iter() {
                let id = story.story.id.as_str().to_owned();
                let scenes = deck.story_content(id).unwrap().scenes;
                for (scene, packed) in scenes.iter().zip(story.story.scenes.iter()) {
                    // Every word is still there, whatever marks and splits its line went through.
                    let letters = |text: &str| text.replace(|c: char| !c.is_alphanumeric(), "");
                    let written: String = packed
                        .lines
                        .iter()
                        .flat_map(|line| line.sentences.iter())
                        .map(|sentence| {
                            pack.sentence_text(
                                rkyv::deserialize::<_, rkyv::rancor::Error>(sentence).unwrap(),
                            )
                        })
                        .collect();
                    let told: String = scene.lines.iter().map(|line| line.text()).collect();
                    assert_eq!(letters(&told), letters(&written));
                    for line in &scene.lines {
                        assert!(!line.translation.is_empty());
                        if line.speaker != StorySpeaker::Narrator {
                            assert!(!line.text().starts_with(['—', '–', '「', '«']));
                        }
                    }
                    let read = |grams: &mut dyn Iterator<Item = StoryGram>| {
                        grams
                            .flat_map(|gram| gram.ruby)
                            .filter(|segment| segment.ruby.is_some())
                            .count()
                    };
                    assert_eq!(
                        read(&mut scene.lines.iter().flat_map(|line| line.grams.clone())),
                        read(
                            &mut packed
                                .lines
                                .iter()
                                .flat_map(|line| line.sentences.iter())
                                .flat_map(|sentence| {
                                    let sentence =
                                        rkyv::deserialize::<_, rkyv::rancor::Error>(sentence)
                                            .unwrap();
                                    sentence_grams(pack, language, sentence)
                                })
                        )
                    );
                    for gram in scene.lines.iter().flat_map(|line| &line.grams) {
                        if !gram.ruby.is_empty() {
                            let base: String = gram.ruby.iter().map(|s| s.base.as_str()).collect();
                            assert_eq!(base, gram.text);
                            readings += 1;
                        }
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
