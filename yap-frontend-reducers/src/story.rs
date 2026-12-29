//! Playing a choose-your-own-adventure story. The choices are shown in the
//! player's own language, and they pick one by typing it in the language
//! they're learning; what they type is matched to a choice, never graded.
use language_utils::{
    Language, SentenceChunk, Whitespace,
    readings::RubySegment,
    story::{Choice, StoryChoiceReply, StoryChoiceRequest},
    text_cleanup::levenshtein_distance,
};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization as _;

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryContent {
    pub id: String,
    pub language: Language,
    pub native_language: Language,
    pub title: String,
    pub title_translation: String,
    pub new_words: Vec<StoryWord>,
    /// Starts at the first scene.
    pub scenes: Vec<StoryScene>,
}

/// A word the story introduces itself.
#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryWord {
    pub word: String,
    pub meaning: String,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryScene {
    pub id: String,
    pub lines: Vec<StoryLine>,
    /// Empty for an ending.
    pub choices: Vec<Choice>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryGram {
    pub text: String,
    pub ruby: Vec<RubySegment>,
    #[serde(with = "language_utils::literal_whitespace")]
    #[bridge(type = "string")]
    pub whitespace: Whitespace,
    pub definition: Option<StoryWord>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StorySpeaker {
    pub label: String,
    pub portrait: String,
    /// A stable role within a story, independent of the speech provider. Zero is narration.
    pub voice: u32,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryLine {
    pub speaker: Option<StorySpeaker>,
    pub text: String,
    pub grams: Vec<StoryGram>,
    pub translation: String,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryState {
    pub story: StoryContent,
    /// The scenes so far; the last is the one being played.
    pub turns: Vec<StoryTurn>,
    pub draft: String,
    pub status: StoryStatus,
    pub answers_shown: bool,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryTurn {
    pub scene: usize,
    /// Lines whose translation is showing.
    pub translated: Vec<usize>,
    /// What the player said to move on.
    pub said: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StoryStatus {
    Idle,
    Matching,
    Unclear,
    /// Nothing could read the answer, so the choices themselves can be tapped.
    Unmatchable,
}

#[bridgerton::bridge(transparent, namespace)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type")]
pub enum StoryEvent {
    LineTapped { turn: usize, line: usize },
    DraftChanged { text: String },
    Submit,
    Matched { reply: StoryChoiceReply },
    MatchFailed,
    ShowAnswers,
    ChoiceTapped { choice: usize },
    BackToChoice,
    Restart,
}

#[bridgerton::bridge(transparent, namespace)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type")]
pub enum StoryEffect {
    Match {
        request: StoryChoiceRequest,
    },
    /// An ending was reached: remember it.
    Finished {
        story: String,
        ending: String,
    },
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryStep {
    pub state: StoryState,
    pub effects: Vec<StoryEffect>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryControls {
    pub narrator: String,
    pub reply: String,
    pub translate: String,
    pub play: String,
    pub stop: String,
    pub unavailable: String,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryView {
    pub controls: StoryControls,
    pub title: String,
    pub title_translation: String,
    pub new_words_title: String,
    pub new_words: Vec<StoryWord>,
    /// Shown until the player finds out that lines can be tapped.
    pub tap_hint: Option<String>,
    pub turns: Vec<StoryTurnView>,
    /// Absent at an ending.
    pub prompt: Option<StoryPromptView>,
    pub ending: Option<StoryEndingView>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryTurnView {
    pub lines: Vec<StoryLineView>,
    pub said: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryLineView {
    pub speaker: Option<StorySpeaker>,
    pub text: String,
    pub language: Language,
    pub grams: Vec<StoryGram>,
    pub chunks: Vec<SentenceChunk>,
    pub translation: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryPromptView {
    pub title: String,
    pub choices: Vec<StoryChoiceView>,
    pub choices_tappable: bool,
    pub draft: String,
    pub placeholder: String,
    pub editable: bool,
    pub can_send: bool,
    pub send_label: String,
    /// Absent once the answers are showing.
    pub show_answers_label: Option<String>,
    pub status: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryChoiceView {
    pub text: String,
    /// One way to say it, once the player asked.
    pub answer: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryEndingView {
    pub title: String,
    pub back_label: String,
    pub restart_label: String,
    pub done_label: String,
}

/// What an answer comes down to when accents, case, punctuation and spacing
/// don't count. Vowel signs count as letters, and decomposing makes one wrong
/// Korean letter one slip.
fn letters(text: &str) -> String {
    text.to_lowercase()
        .nfkd()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// The choice `typed` almost spells, if it's clearly that one. A slip in every
/// eight letters is let through, so short answers have to be exact.
fn closest_choice(typed: &str, choices: &[Choice]) -> Option<usize> {
    let typed = letters(typed);
    let mut distances: Vec<(usize, usize)> = choices
        .iter()
        .enumerate()
        .filter_map(|(index, choice)| {
            let distance = |answer: &String| levenshtein_distance(&letters(answer), &typed);
            Some((choice.answers.iter().map(distance).min()?, index))
        })
        .collect();
    distances.sort();
    let &(best, choice) = distances.first()?;
    let distinct = distances.get(1).is_none_or(|&(next, _)| next > 2 * best);
    (best * 8 <= typed.chars().count() && distinct && !typed.is_empty()).then_some(choice)
}

impl StoryState {
    fn turn(&self) -> &StoryTurn {
        self.turns.last().expect("a story always has a scene")
    }

    fn scene(&self) -> &StoryScene {
        &self.story.scenes[self.turn().scene]
    }

    fn can_send(&self) -> bool {
        self.status != StoryStatus::Matching && !self.draft.trim().is_empty()
    }

    fn go(mut self, scene: usize) -> StoryStep {
        self.turns.push(StoryTurn {
            scene,
            translated: vec![],
            said: None,
        });
        self.at_choice()
    }

    /// Ready for the current scene to be answered, or finished.
    fn at_choice(mut self) -> StoryStep {
        self.draft.clear();
        self.status = StoryStatus::Idle;
        self.answers_shown = false;
        let scene = self.scene();
        let finished = scene.choices.is_empty().then(|| StoryEffect::Finished {
            story: self.story.id.clone(),
            ending: scene.id.clone(),
        });
        StoryStep {
            effects: finished.into_iter().collect(),
            state: self,
        }
    }

    fn pick(mut self, choice: usize, said: String) -> StoryStep {
        let to = &self.scene().choices[choice].to;
        let scene = self
            .story
            .scenes
            .iter()
            .position(|scene| scene.id == *to)
            .expect("every choice leads to a scene");
        self.turns.last_mut().unwrap().said = Some(said);
        self.go(scene)
    }
}

/// Hosts start through `Deck::story`, which reads the story out of the pack.
pub fn story_start(story: StoryContent) -> StoryStep {
    StoryState {
        story,
        turns: vec![],
        draft: String::new(),
        status: StoryStatus::Idle,
        answers_shown: false,
    }
    .go(0)
}

#[bridgerton::bridge]
pub fn story_transition(mut state: StoryState, event: StoryEvent) -> StoryStep {
    let mut effects = vec![];
    match event {
        StoryEvent::LineTapped { turn, line } => {
            let translated = &mut state.turns[turn].translated;
            match translated.iter().position(|shown| *shown == line) {
                Some(shown) => {
                    translated.remove(shown);
                }
                None => translated.push(line),
            }
        }
        StoryEvent::DraftChanged { text } if state.status != StoryStatus::Matching => {
            state.draft = text;
        }
        StoryEvent::Submit if state.can_send() => {
            let typed = state.draft.trim().to_owned();
            if let Some(choice) = closest_choice(&typed, &state.scene().choices) {
                return state.pick(choice, typed);
            }
            effects.push(StoryEffect::Match {
                request: StoryChoiceRequest {
                    language: state.story.language,
                    native_language: state.story.native_language,
                    scene: state
                        .scene()
                        .lines
                        .iter()
                        .map(|line| line.text.clone())
                        .collect(),
                    choices: state.scene().choices.clone(),
                    typed,
                },
            });
            state.status = StoryStatus::Matching;
        }
        StoryEvent::Matched { reply } if state.status == StoryStatus::Matching => {
            if let Some(choice) = reply.choice {
                let typed = state.draft.trim().to_owned();
                return state.pick(choice, typed);
            }
            state.status = StoryStatus::Unclear;
        }
        StoryEvent::MatchFailed if state.status == StoryStatus::Matching => {
            state.status = StoryStatus::Unmatchable;
        }
        StoryEvent::ShowAnswers => state.answers_shown = true,
        StoryEvent::ChoiceTapped { choice } if state.status == StoryStatus::Unmatchable => {
            let said = state.scene().choices[choice].answers[0].clone();
            return state.pick(choice, said);
        }
        StoryEvent::BackToChoice if state.turns.len() > 1 => {
            state.turns.pop();
            state.turns.last_mut().unwrap().said = None;
            return state.at_choice();
        }
        StoryEvent::Restart => return story_start(state.story),
        _ => {}
    }
    StoryStep { state, effects }
}

#[bridgerton::bridge]
pub fn story_view(state: StoryState) -> StoryView {
    let language_name =
        |language: Language| yap_i18n::tr!("language-name.common", language = language.code());
    let scene = state.scene();
    let playing = !scene.choices.is_empty();
    StoryView {
        controls: StoryControls {
            narrator: yap_i18n::tr!("stories-narrator"),
            reply: yap_i18n::tr!("stories-reply"),
            translate: yap_i18n::tr!("stories-translate"),
            play: yap_i18n::tr!("audio-button-play-audio"),
            stop: yap_i18n::tr!("stories-stop"),
            unavailable: yap_i18n::tr!("stories-no-voice"),
        },
        new_words_title: yap_i18n::tr!("stories-new-words"),
        tap_hint: state
            .turns
            .iter()
            .all(|turn| turn.translated.is_empty() && turn.said.is_none())
            .then(|| {
                yap_i18n::tr!(
                    "stories-tap-hint",
                    language = language_name(state.story.native_language)
                )
            }),
        turns: state
            .turns
            .iter()
            .map(|turn| StoryTurnView {
                lines: state.story.scenes[turn.scene]
                    .lines
                    .iter()
                    .enumerate()
                    .map(|(index, line)| StoryLineView {
                        speaker: line.speaker.clone(),
                        text: line.text.clone(),
                        language: state.story.language,
                        grams: line.grams.clone(),
                        chunks: language_utils::sentence_chunks(
                            &line
                                .grams
                                .iter()
                                .map(|gram| (gram.text.as_str(), gram.whitespace))
                                .collect::<Vec<_>>(),
                            state.story.language,
                        ),
                        translation: turn
                            .translated
                            .contains(&index)
                            .then(|| line.translation.clone()),
                    })
                    .collect(),
                said: turn.said.clone(),
            })
            .collect(),
        prompt: playing.then(|| StoryPromptView {
            title: yap_i18n::tr!("stories-prompt"),
            choices: scene
                .choices
                .iter()
                .map(|choice| StoryChoiceView {
                    text: choice.english.clone(),
                    answer: state.answers_shown.then(|| choice.answers[0].clone()),
                })
                .collect(),
            choices_tappable: state.status == StoryStatus::Unmatchable,
            placeholder: yap_i18n::tr!(
                "stories-placeholder",
                language = language_name(state.story.language)
            ),
            editable: state.status != StoryStatus::Matching,
            can_send: state.can_send(),
            send_label: yap_i18n::tr!("stories-send"),
            show_answers_label: (!state.answers_shown)
                .then(|| yap_i18n::tr!("stories-show-answers")),
            status: match state.status {
                StoryStatus::Idle => None,
                StoryStatus::Matching => Some(yap_i18n::tr!("stories-matching")),
                StoryStatus::Unclear => Some(yap_i18n::tr!("stories-unclear")),
                StoryStatus::Unmatchable => Some(yap_i18n::tr!("stories-unmatchable")),
            },
            draft: state.draft.clone(),
        }),
        ending: (!playing).then(|| StoryEndingView {
            title: yap_i18n::tr!("stories-the-end"),
            back_label: yap_i18n::tr!("stories-back-to-choice"),
            restart_label: yap_i18n::tr!("stories-restart"),
            done_label: yap_i18n::tr!("stories-done"),
        }),
        title: state.story.title,
        title_translation: state.story.title_translation,
        new_words: state.story.new_words,
    }
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryVoice {
    pub locale: String,
    pub index: Option<usize>,
    pub pitch: f32,
}

/// Hosts supply voices in preference order. Stay in the course dialect when
/// possible and distinguish roles by pitch if several share the same voice.
#[bridgerton::bridge]
pub fn story_voice(language: Language, role: u32, locales: Vec<String>) -> StoryVoice {
    let locale = language.tmdb_language_code();
    let mut voices = vec![];
    for (i, tag) in locales.iter().enumerate() {
        let tag = tag.replace('_', "-");
        if tag
            .split('-')
            .next()
            .unwrap()
            .eq_ignore_ascii_case(language.iso_639_1())
        {
            voices.push((!tag.eq_ignore_ascii_case(locale), i));
        }
    }
    voices.sort_unstable();
    if voices.first().is_some_and(|v| !v.0) {
        voices.retain(|v| !v.0);
    }
    let slot = role as usize;
    let count = voices.len().max(1);
    StoryVoice {
        locale: locale.into(),
        index: voices.get(slot % count).map(|v| v.1),
        pitch: [1.0, 1.09, 0.91, 1.16, 0.84][(slot / count) % 5],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voices_prefer_course_dialect_and_distinguish_shared_roles() {
        let voice = |role| {
            story_voice(
                Language::Italian,
                role,
                vec![
                    "en-US".into(),
                    "it-CH".into(),
                    "it_IT".into(),
                    "it-IT".into(),
                ],
            )
        };
        assert_eq!(voice(0).index, Some(2));
        assert_eq!(voice(1).index, Some(3));
        assert_eq!(voice(2).index, Some(2));
        assert_ne!(voice(0).pitch, voice(2).pitch);
        assert_eq!(
            story_voice(Language::Thai, 0, vec!["en-US".into()]).index,
            None
        );
    }

    fn choice(answers: &[&str], to: &str) -> Choice {
        Choice {
            english: format!("Go to {to}"),
            answers: answers.iter().map(|answer| answer.to_string()).collect(),
            to: to.into(),
        }
    }

    fn scene(id: &str, choices: Vec<Choice>) -> StoryScene {
        StoryScene {
            id: id.into(),
            lines: vec![StoryLine {
                speaker: None,
                text: "«Allora? È buono?»".into(),
                grams: vec![],
                translation: "“Well? Is it good?”".into(),
            }],
            choices,
        }
    }

    fn start() -> StoryState {
        let step = story_start(StoryContent {
            id: "buono".into(),
            language: Language::Italian,
            native_language: Language::English,
            title: "Che buono!".into(),
            title_translation: "Delicious!".into(),
            new_words: vec![],
            scenes: vec![
                scene(
                    "start",
                    vec![
                        choice(&["Che buono!", "È molto buono!"], "lie"),
                        choice(&["Mi dispiace, non è buono."], "truth"),
                    ],
                ),
                scene("lie", vec![]),
                scene("truth", vec![choice(&["C'è troppo sale."], "lie")]),
            ],
        });
        assert_eq!(step.effects, []);
        step.state
    }

    fn send(state: StoryState, text: &str) -> StoryStep {
        let state = story_transition(state, StoryEvent::DraftChanged { text: text.into() }).state;
        story_transition(state, StoryEvent::Submit)
    }

    #[test]
    fn a_known_answer_moves_on_and_an_ending_is_remembered() {
        let step = send(start(), " mi dispiace non e buno ");
        assert_eq!(step.effects, []);
        assert_eq!(
            step.state.turns[0].said.as_deref(),
            Some("mi dispiace non e buno")
        );
        assert_eq!(step.state.scene().id, "truth");
        assert_eq!(step.state.draft, "");
        let step = send(step.state, "C’è troppo sale");
        assert_eq!(
            step.effects,
            [StoryEffect::Finished {
                story: "buono".into(),
                ending: "lie".into()
            }]
        );
        let view = story_view(step.state.clone());
        assert!(view.prompt.is_none() && view.ending.is_some());
        let step = story_transition(step.state, StoryEvent::BackToChoice);
        assert_eq!(step.state.scene().id, "truth");
        assert!(step.effects.is_empty() && step.state.turn().said.is_none());
        assert_eq!(
            story_transition(step.state, StoryEvent::Restart).state,
            start()
        );
    }

    #[test]
    fn other_words_are_matched_by_the_server() {
        let step = send(start(), "mi piace tanto");
        let [StoryEffect::Match { request }] = &step.effects[..] else {
            panic!("{:?}", step.effects)
        };
        assert_eq!(request.typed, "mi piace tanto");
        assert_eq!(request.choices.len(), 2);
        assert!(!story_view(step.state.clone()).prompt.unwrap().editable);
        // Nothing sends twice or changes the text under a pending answer.
        assert_eq!(
            send(step.state.clone(), "altro"),
            StoryStep {
                state: step.state.clone(),
                effects: vec![]
            }
        );
        let matched = |choice| StoryEvent::Matched {
            reply: StoryChoiceReply { choice },
        };
        let unclear = story_transition(step.state.clone(), matched(None)).state;
        assert_eq!(unclear.status, StoryStatus::Unclear);
        assert_eq!(unclear.draft, "mi piace tanto");
        let moved = story_transition(step.state, matched(Some(0))).state;
        assert_eq!(moved.scene().id, "lie");
        assert_eq!(moved.turns[0].said.as_deref(), Some("mi piace tanto"));
    }

    #[test]
    fn choices_can_only_be_tapped_when_nothing_can_read_the_answer() {
        let tap = StoryEvent::ChoiceTapped { choice: 1 };
        assert_eq!(story_transition(start(), tap.clone()).state, start());
        let waiting = send(start(), "boh").state;
        let failed = story_transition(waiting, StoryEvent::MatchFailed).state;
        assert!(story_view(failed.clone()).prompt.unwrap().choices_tappable);
        let moved = story_transition(failed, tap).state;
        assert_eq!(moved.scene().id, "truth");
        assert_eq!(
            moved.turns[0].said.as_deref(),
            Some("Mi dispiace, non è buono.")
        );
    }

    #[test]
    fn close_answers_need_to_be_clearly_one_choice() {
        let closest = |typed: &str, answers: &[&str]| {
            let choices: Vec<_> = answers
                .iter()
                .map(|answer| choice(&[answer], "x"))
                .collect();
            closest_choice(typed, &choices)
        };
        let doors = ["Apro la porta.", "Non apro la porta."];
        assert_eq!(closest("apro la porta", &doors), Some(0));
        assert_eq!(closest("non apro la prta", &doors), Some(1));
        assert_eq!(closest("na apro la porta", &doors), None);
        assert_eq!(closest("Sí", &["Sì.", "No."]), Some(0));
        assert_eq!(closest("Se", &["Sì.", "No."]), None);
        assert_eq!(closest("…", &["Sì.", "No."]), None);
        // One vowel sign apart, and different words.
        assert_eq!(closest("दो", &["दो", "दे"]), Some(0));
        assert_eq!(closest("右に行く", &["左に行く。", "右に行く。"]), Some(1));
        assert_eq!(
            closest("집에 갈게요", &["집에 갈게요.", "안 가요."]),
            Some(0)
        );
    }

    #[test]
    fn a_tapped_line_shows_and_hides_its_translation() {
        let tap = StoryEvent::LineTapped { turn: 0, line: 0 };
        assert!(story_view(start()).tap_hint.is_some());
        let state = story_transition(start(), tap.clone()).state;
        let view = story_view(state.clone());
        assert_eq!(
            view.turns[0].lines[0].translation.as_deref(),
            Some("“Well? Is it good?”")
        );
        assert!(view.tap_hint.is_none());
        assert_eq!(story_transition(state, tap).state, start());
    }
}
