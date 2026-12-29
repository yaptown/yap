//! Playing a choose-your-own-adventure story. The choices are shown in the
//! player's own language, and they pick one by typing it in the language
//! they're learning; what they type is matched to a choice, never graded.
use crate::AudioRequest;
use language_utils::{
    CastVoice, Language, SentenceChunk, TtsProvider, TtsRequest, Whitespace,
    readings::RubySegment,
    story::{Choice, StoryChoiceReply, StoryChoiceRequest},
    text_cleanup::levenshtein_distance,
};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use unicode_normalization::UnicodeNormalization as _;

#[derive(Clone, Debug, PartialEq)]
pub struct StoryContent {
    pub id: String,
    pub language: Language,
    pub native_language: Language,
    pub title: String,
    pub title_translation: String,
    pub new_words: Vec<StoryWord>,
    /// Everyone but the player.
    pub characters: Vec<StoryCharacter>,
    /// The stories are told in the first person, so this narrates them too.
    pub player_voice: CastVoice,
    /// Names the speech check would otherwise take for mistakes.
    pub names: Vec<String>,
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

#[derive(Clone, Debug, PartialEq)]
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
    /// Absent for names and punctuation.
    pub definition: Option<StoryWord>,
    /// One of the story's own new words.
    pub new: bool,
    /// Narration inside someone's line: the "says Mathilde" between their words.
    pub aside: bool,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryCharacter {
    pub name: String,
    /// Absent for a crowd.
    pub portrait: Option<StoryPortrait>,
    pub voice: CastVoice,
}

/// A face, as a square cut from a story's cover.
#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryPortrait {
    pub story: String,
    pub x: u32,
    pub y: u32,
    pub size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StorySpeaker {
    Narrator,
    Player,
    Character { index: usize },
}

/// One message of the thread.
#[derive(Clone, Debug, PartialEq)]
pub struct StoryLine {
    pub speaker: StorySpeaker,
    pub grams: Vec<StoryGram>,
    pub translation: String,
}

impl StoryLine {
    pub fn text(&self) -> String {
        self.grams
            .iter()
            .flat_map(|gram| [gram.text.as_str(), gram.whitespace.as_str()])
            .collect::<String>()
            .trim()
            .to_owned()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryState {
    pub story: StoryContent,
    /// The scenes so far; the last is the one being played.
    pub turns: Vec<StoryTurn>,
    pub draft: String,
    pub status: StoryStatus,
    pub answers_shown: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryTurn {
    pub scene: usize,
    /// How many of its lines have arrived.
    pub shown: usize,
    /// Lines whose translation is showing.
    pub translated: Vec<usize>,
    /// What the player said to move on.
    pub said: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// The player is ready for the next line.
    NextLine,
    LineTapped {
        turn: usize,
        line: usize,
    },
    DraftChanged {
        text: String,
    },
    Submit,
    Matched {
        reply: StoryChoiceReply,
    },
    MatchFailed,
    ShowAnswers,
    ChoiceTapped {
        choice: usize,
    },
    BackToChoice,
    /// Hosts also send this on opening the story, to have its first line read.
    Restart,
}

#[bridgerton::bridge(transparent, namespace)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type")]
pub enum StoryEffect {
    Match {
        request: StoryChoiceRequest,
    },
    /// A line arrived: read it aloud, instead of whatever is playing.
    Speak {
        turn: usize,
        line: usize,
    },
    /// An ending was told to its last line: remember it.
    Finished {
        story: String,
        ending: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryStep {
    pub state: StoryState,
    pub effects: Vec<StoryEffect>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryView {
    pub title: String,
    pub title_translation: String,
    pub new_words_title: String,
    pub new_words: Vec<StoryWord>,
    /// Shown until the player has used what it explains, or moved on.
    pub tap_hint: Option<String>,
    /// How many there are, each read with `StoryPlayer::turn`.
    pub turns: usize,
    /// The button that sends `NextLine`, until the scene has been told.
    pub continue_label: Option<String>,
    /// How the next line will sound, to have it ready.
    pub next_audio: Option<AudioRequest>,
    /// Absent until the scene has been told, and at an ending.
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
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum StorySide {
    /// Told rather than said: no bubble.
    Narration,
    Theirs,
    /// Written for the player, unlike what they type themselves.
    Yours,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoryLineView {
    pub side: StorySide,
    /// Whose bubble this is, on the first of several in a row.
    pub speaker: Option<StoryCharacter>,
    pub grams: Vec<StoryGram>,
    pub chunks: Vec<SentenceChunk>,
    pub translation: Option<String>,
    /// Shows or hides the translation.
    pub translate_label: String,
    pub audio: AudioRequest,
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

    /// The scene's next line, until they have all arrived.
    fn upcoming(&self) -> Option<&StoryLine> {
        self.scene().lines.get(self.turn().shown)
    }

    /// Whoever says the turn's line `index`, unless they said the one before too.
    fn new_speaker(&self, turn: &StoryTurn, index: usize) -> Option<StoryCharacter> {
        let lines = &self.story.scenes[turn.scene].lines;
        let speaker = lines[index].speaker;
        let StorySpeaker::Character { index: character } = speaker else {
            return None;
        };
        let again = index > 0 && lines[index - 1].speaker == speaker;
        (!again).then(|| self.story.characters[character].clone())
    }

    fn line_view(&self, turn: &StoryTurn, index: usize) -> StoryLineView {
        let language = self.story.language;
        let line = &self.story.scenes[turn.scene].lines[index];
        let translated = turn.translated.contains(&index);
        StoryLineView {
            side: match line.speaker {
                StorySpeaker::Narrator => StorySide::Narration,
                StorySpeaker::Player => StorySide::Yours,
                StorySpeaker::Character { .. } => StorySide::Theirs,
            },
            speaker: self.new_speaker(turn, index),
            chunks: language_utils::sentence_chunks(
                &line
                    .grams
                    .iter()
                    .map(|gram| (gram.text.as_str(), gram.whitespace))
                    .collect::<Vec<_>>(),
                language,
            ),
            grams: line.grams.clone(),
            translation: translated.then(|| line.translation.clone()),
            translate_label: if translated {
                yap_i18n::tr!("stories-hide-translation")
            } else {
                yap_i18n::tr!("stories-translate")
            },
            audio: self.audio(line),
        }
    }

    fn audio(&self, line: &StoryLine) -> AudioRequest {
        let text = line.text();
        let names = self.story.names.iter();
        let hints = names.filter(|name| text.contains(*name)).cloned().collect();
        AudioRequest {
            request: TtsRequest {
                voice: Some(match line.speaker {
                    StorySpeaker::Character { index } => self.story.characters[index].voice,
                    StorySpeaker::Narrator | StorySpeaker::Player => self.story.player_voice,
                }),
                ..TtsRequest::plain(self.story.language, &text, hints)
            },
            provider: TtsProvider::Gemini,
        }
    }

    fn can_send(&self) -> bool {
        self.status != StoryStatus::Matching && !self.draft.trim().is_empty()
    }

    fn go(mut self, scene: usize) -> StoryStep {
        self.turns.push(StoryTurn {
            scene,
            shown: 0,
            translated: vec![],
            said: None,
        });
        self.at_choice().state.next_line()
    }

    fn next_line(mut self) -> StoryStep {
        let turn = self.turns.len() - 1;
        let line = self.turns[turn].shown;
        self.turns[turn].shown += 1;
        let mut effects = vec![StoryEffect::Speak { turn, line }];
        if self.upcoming().is_none() && self.scene().choices.is_empty() {
            effects.push(StoryEffect::Finished {
                story: self.story.id.clone(),
                ending: self.scene().id.clone(),
            });
        }
        StoryStep {
            state: self,
            effects,
        }
    }

    /// Ready for the current scene to be answered.
    fn at_choice(mut self) -> StoryStep {
        self.draft.clear();
        self.status = StoryStatus::Idle;
        self.answers_shown = false;
        StoryStep {
            state: self,
            effects: vec![],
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

/// A story being played. Hosts get one from `Deck::story`, send it events, and
/// read it again after each. The story itself stays here, rather than crossing to
/// the host and back at every step.
#[bridgerton::bridge(opaque)]
pub struct StoryPlayer {
    state: RefCell<StoryState>,
}

impl StoryPlayer {
    pub fn new(story: StoryContent) -> Self {
        Self {
            state: RefCell::new(story_start(story).state),
        }
    }
}

#[bridgerton::bridge]
impl StoryPlayer {
    pub fn send(&self, event: StoryEvent) -> Vec<StoryEffect> {
        let state = self.state.borrow().clone();
        let step = story_transition(state, event);
        self.state.replace(step.state);
        step.effects
    }

    pub fn view(&self) -> StoryView {
        story_view(&self.state.borrow())
    }

    /// Stable, so that only the turn an event changed is sent to the host again.
    #[bridgerton::stable]
    pub fn turn(&self, index: usize) -> StoryTurnView {
        story_turn_view(&self.state.borrow(), index)
    }

    /// The faces the story will show, to have them ready.
    pub fn portraits(&self) -> Vec<StoryPortrait> {
        let characters = &self.state.borrow().story.characters;
        characters
            .iter()
            .filter_map(|c| c.portrait.clone())
            .collect()
    }
}

fn story_start(story: StoryContent) -> StoryStep {
    StoryState {
        story,
        turns: vec![],
        draft: String::new(),
        status: StoryStatus::Idle,
        answers_shown: false,
    }
    .go(0)
}

fn story_transition(mut state: StoryState, event: StoryEvent) -> StoryStep {
    let mut effects = vec![];
    match event {
        StoryEvent::NextLine if state.upcoming().is_some() => {
            return state.next_line();
        }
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
                        .map(|line| match line.speaker {
                            StorySpeaker::Character { index } => {
                                let name = &state.story.characters[index].name;
                                format!("{name}: “{}”", line.text())
                            }
                            StorySpeaker::Player => format!("“{}”", line.text()),
                            StorySpeaker::Narrator => line.text(),
                        })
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

fn story_turn_view(state: &StoryState, index: usize) -> StoryTurnView {
    let turn = &state.turns[index];
    StoryTurnView {
        lines: (0..turn.shown).map(|i| state.line_view(turn, i)).collect(),
        said: turn.said.clone(),
    }
}

fn story_view(state: &StoryState) -> StoryView {
    let language_name =
        |language: Language| yap_i18n::tr!("language-name.common", language = language.code());
    let scene = state.scene();
    let upcoming = state.upcoming();
    let told = upcoming.is_none();
    let playing = !scene.choices.is_empty();
    StoryView {
        new_words_title: yap_i18n::tr!("stories-new-words"),
        tap_hint: state
            .turns
            .iter()
            .all(|turn| turn.translated.is_empty() && turn.said.is_none())
            .then(|| yap_i18n::tr!("stories-tap-hint")),
        turns: state.turns.len(),
        continue_label: upcoming.map(|_| yap_i18n::tr!("common-continue")),
        next_audio: upcoming.map(|line| state.audio(line)),
        prompt: (told && playing).then(|| StoryPromptView {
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
        ending: (told && !playing).then(|| StoryEndingView {
            title: yap_i18n::tr!("stories-the-end"),
            back_label: yap_i18n::tr!("stories-back-to-choice"),
            restart_label: yap_i18n::tr!("stories-restart"),
            done_label: yap_i18n::tr!("stories-done"),
        }),
        title: state.story.title.clone(),
        title_translation: state.story.title_translation.clone(),
        new_words: state.story.new_words.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use language_utils::Sex;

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
                speaker: StorySpeaker::Character { index: 0 },
                grams: vec![],
                translation: "Well? Is it good?".into(),
            }],
            choices,
        }
    }

    fn start() -> StoryState {
        let mut ending = scene("lie", vec![]);
        ending.lines.push(ending.lines[0].clone());
        story_start(StoryContent {
            id: "buono".into(),
            language: Language::Italian,
            native_language: Language::English,
            title: "Che buono!".into(),
            title_translation: "Delicious!".into(),
            new_words: vec![],
            characters: vec![StoryCharacter {
                name: "Nonna".into(),
                portrait: None,
                voice: CastVoice {
                    sex: Sex::Female,
                    index: 1,
                },
            }],
            player_voice: CastVoice {
                sex: Sex::Female,
                index: 0,
            },
            names: vec![],
            scenes: vec![
                scene(
                    "start",
                    vec![
                        choice(&["Che buono!", "È molto buono!"], "lie"),
                        choice(&["Mi dispiace, non è buono."], "truth"),
                    ],
                ),
                ending,
                scene("truth", vec![choice(&["C'è troppo sale."], "lie")]),
            ],
        })
        .state
    }

    fn send(state: StoryState, text: &str) -> StoryStep {
        let state = story_transition(state, StoryEvent::DraftChanged { text: text.into() }).state;
        story_transition(state, StoryEvent::Submit)
    }

    #[test]
    fn a_known_answer_moves_on_and_an_ending_is_remembered() {
        let step = send(start(), " mi dispiace non e buno ");
        assert_eq!(step.effects, [StoryEffect::Speak { turn: 1, line: 0 }]);
        assert_eq!(
            step.state.turns[0].said.as_deref(),
            Some("mi dispiace non e buno")
        );
        assert_eq!(step.state.scene().id, "truth");
        assert_eq!(step.state.draft, "");
        let step = send(step.state, "C’è troppo sale");
        assert_eq!(step.effects, [StoryEffect::Speak { turn: 2, line: 0 }]);
        assert!(story_view(&step.state).ending.is_none());
        let step = story_transition(step.state, StoryEvent::NextLine);
        assert_eq!(
            step.effects,
            [
                StoryEffect::Speak { turn: 2, line: 1 },
                StoryEffect::Finished {
                    story: "buono".into(),
                    ending: "lie".into()
                }
            ]
        );
        let view = story_view(&step.state);
        assert!(view.prompt.is_none() && view.ending.is_some());
        let step = story_transition(step.state, StoryEvent::NextLine);
        assert!(step.effects.is_empty());
        let step = story_transition(step.state, StoryEvent::BackToChoice);
        assert_eq!(step.state.scene().id, "truth");
        assert!(step.effects.is_empty() && step.state.turn().said.is_none());
        let step = story_transition(step.state, StoryEvent::Restart);
        assert_eq!(step.state, start());
        assert_eq!(step.effects, [StoryEffect::Speak { turn: 0, line: 0 }]);
    }

    #[test]
    fn other_words_are_matched_by_the_server() {
        let step = send(start(), "mi piace tanto");
        let [StoryEffect::Match { request }] = &step.effects[..] else {
            panic!("{:?}", step.effects)
        };
        assert_eq!(request.typed, "mi piace tanto");
        assert_eq!(request.choices.len(), 2);
        assert!(!story_view(&step.state).prompt.unwrap().editable);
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
        assert!(story_view(&failed).prompt.unwrap().choices_tappable);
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
    fn a_scene_arrives_line_by_line_before_it_can_be_answered() {
        let mut state = start();
        let again = state.story.scenes[0].lines[0].clone();
        state.story.scenes[0].lines.push(again);
        let view = story_view(&state);
        assert_eq!(story_turn_view(&state, 0).lines.len(), 1);
        assert_eq!(
            story_turn_view(&state, 0).lines[0]
                .speaker
                .as_ref()
                .unwrap()
                .name,
            "Nonna"
        );
        assert!(view.prompt.is_none() && view.continue_label.is_some());
        let next = view.next_audio;
        let step = story_transition(state, StoryEvent::NextLine);
        assert_eq!(step.effects, [StoryEffect::Speak { turn: 0, line: 1 }]);
        let state = step.state;
        let view = story_view(&state);
        let line = &story_turn_view(&state, 0).lines[1];
        // Still her, so she isn't introduced again.
        assert_eq!(line.speaker, None);
        assert_eq!(next.as_ref(), Some(&line.audio));
        assert!(view.continue_label.is_none() && view.prompt.is_some());
        assert_eq!(
            story_transition(state.clone(), StoryEvent::NextLine).state,
            state
        );
    }

    #[test]
    fn a_tapped_line_shows_and_hides_its_translation() {
        let tap = StoryEvent::LineTapped { turn: 0, line: 0 };
        assert!(story_view(&start()).tap_hint.is_some());
        let state = story_transition(start(), tap.clone()).state;
        let view = story_view(&state);
        assert_eq!(
            story_turn_view(&state, 0).lines[0].translation.as_deref(),
            Some("Well? Is it good?")
        );
        assert!(view.tap_hint.is_none());
        assert_eq!(story_transition(state, tap).state, start());
    }
}
