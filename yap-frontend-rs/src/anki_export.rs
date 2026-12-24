//! A host-independent Anki recipe. Hosts package these notes and media, not learning logic.
#[cfg(test)]
#[path = "anki_export_skill_levels.rs"]
mod skill_levels;
use crate::{
    comprehensible::{GramMembership, RankBitset},
    simulation::{DailySimulationIterator, DayChallengeIterator},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use bridgerton::Error;
use language_utils::{
    Atom, Course, GramDefinition, Language, Literal, MovieMetadataBasic, OtherWord, OtherWordType,
    SentenceGram, SpurGram, TaggedGram, TtsProvider, TtsRequest, Word, WordType, clip_url,
    dictionary_entry_slug, language_pack::LanguagePack, tts_cache_filename, tts_cache_url,
};
use language_utils::{SentenceSpur, SpurReadingGram};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{BTreeSet, VecDeque},
};
use xxhash_rust::xxh3::xxh3_64;

use crate::{Deck, clips, get_language_metadata, human_audio, utils};

pub use crate::deck_event::{AnkiCardTypes, AnkiDeckOptions};

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiDeckPlan {
    pub language: Language,
    pub native_language: Language,
    pub options: AnkiDeckOptions,
    /// All new meanings taught by sentences or word notes, not just standalone word notes.
    pub taught_words: Vec<TaggedGram<language_utils::Gram<String>>>,
    /// Sentence text is the stable sentence identifier used by the learning event log.
    pub sentences: Vec<String>,
    /// The subset of sentences used as word-note clips rather than sentence notes.
    pub word_clip_sentences: Vec<String>,
    /// `{target}-{native}` language codes, e.g. `fra-eng`; names the note
    /// types, tags, and the package file.
    pub course_code: String,
    pub deck_name: String,
    /// Anki shows this on the deck's overview screen; the only place the
    /// deck itself can point back at Yap.
    pub deck_description: String,
    pub deck_id: i64,
    pub sentence_model_id: i64,
    pub word_model_id: i64,
    /// Whether the notes' furigana fields carry readings, so the templates
    /// should show them (on the back only) instead of the plain text.
    pub furigana: bool,
    pub notes: Vec<AnkiNote>,
    pub bundled: Vec<AnkiBundledMedia>,
    /// How much of everyday language (the Essential bar's measure) the
    /// learner will understand once they know every word the deck teaches;
    /// only when that's a gain worth mentioning.
    pub finish_message: Option<String>,
    pub stats: AnkiDeckStats,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiDeckStats {
    pub sentence_count: u32,
    pub word_count: u32,
    pub card_count: u32,
    pub new_sentence_count: u32,
    pub new_card_count: u32,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum AnkiNote {
    Sentence {
        guid: String,
        note_id: i64,
        card_id: i64,
        sentence: String,
        /// `sentence` as HTML in Anki's furigana markup (see [`furigana`]),
        /// with names muted and a lone learnable word highlighted.
        sentence_html: String,
        translation: String,
        target_word: String,
        glosses: Vec<AnkiGloss>,
        /// The app's hint rows naming who or what the sentence's names are.
        proper_nouns: Vec<yap_frontend_reducers::ProperNounGroup>,
        source: Option<AnkiSource>,
        clip: AnkiClip,
        tts: String,
        subtitles: String,
        masked_subtitles: Option<String>,
        /// The Listening prompt: the sentence with each word to catch hidden;
        /// see [`masked_sentence_html`].
        masked_sentence: Option<String>,
        include_reading: bool,
        include_listening: bool,
        tags: Vec<String>,
    },
    Word {
        guid: String,
        note_id: i64,
        card_id: i64,
        word: String,
        /// `word` in Anki's furigana markup; see [`furigana`].
        word_furigana: String,
        /// As the app's flashcard shows them: each meaning with its note and
        /// example sentence.
        senses: Vec<yap_frontend_reducers::DefinitionSense>,
        audio: String,
        source: Option<AnkiSource>,
        clip: Option<AnkiClip>,
        subtitles: Option<String>,
        tags: Vec<String>,
    },
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiClip {
    pub mp4: String,
    pub webm: String,
    /// A still from the clip, shown until it plays.
    pub poster: String,
    /// Width over height, so the card can size the clip before it loads.
    pub aspect_ratio: Option<f64>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiGloss {
    pub text: String,
    pub gloss: Option<String>,
    pub url: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiSource {
    pub title: String,
    pub year: Option<u16>,
    pub imdb_id: String,
    pub poster_filename: Option<String>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiBundledMedia {
    pub filename: String,
    pub source: AnkiMediaSource,
}

/// Where a bundled file's bytes come from: the language pack (via
/// `Deck::anki_bundled_media`) or a fetch the host performs. `Subtitles` is
/// the exception that isn't a file: its bytes are caption markup the host
/// writes into the note's subtitle field, keyed by `filename`.
#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum AnkiMediaSource {
    Poster {
        imdb_id: String,
    },
    HumanAudio {
        text: String,
    },
    /// `cached` are the shared cache's copies of this recording in each voice
    /// the app may have verified it with, in order of preference; the host
    /// tries them before `url`, which synthesizes on a miss.
    Tts {
        cached: Vec<String>,
        url: String,
    },
    Subtitles {
        clip_id: String,
        sentence: String,
        masked_sentence: Option<String>,
    },
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiExportView {
    pub latest_deck: Option<AnkiExistingDeckView>,
    pub title: String,
    /// Films the deck's clips come from, most clips first; only films with
    /// a poster, since the page shows them as a strip of posters.
    pub films: Vec<MovieMetadataBasic>,
    pub needs_placement: bool,
    pub placement_intro: String,
    /// "Essential French": what `percent_known` is a percentage of. The deck
    /// deliberately says nothing about levels.
    pub progress_label: String,
    /// How much of the whole frequency list the learner knows, weighted by
    /// frequency, as the app's curriculum bars count it.
    pub percent_known: f64,
    pub too_advanced: bool,
    pub too_advanced_message: Option<String>,
    pub clips_loaded: bool,
    pub clip_sentence_count: u32,
    /// The course pill: tapping it picks another course for the deck.
    pub course_icon: String,
    pub course_label: String,
    pub card_types_label: String,
    pub reading_label: String,
    pub listening_label: String,
    pub word_cards_label: String,
    pub explicit_clips_label: String,
    pub download_label: String,
    /// Replaces the placement test's "Begin Learning": finishing it here
    /// leads to a deck, not to the app.
    pub placement_complete_label: String,
    /// Why the deck exists, read while it builds.
    pub backstory: String,
    pub backstory_signature: String,
    /// Once the deck is downloaded, signed-in learners are invited into the
    /// app, which already has their placement test.
    pub try_yap_heading: String,
    pub try_yap_body: String,
    pub try_yap_label: String,
    pub enjoy_deck: String,
    /// The deck downloads by itself once built; this saves it again.
    pub download_again_label: String,
    pub audio_unavailable_message: String,
}

/// Sentence notes in a first deck; extensions choose their own size.
const DECK_SIZE: usize = 200;
/// Fewer sentences than this and the deck isn't worth downloading. Every
/// real course fills all 200 at every level (`skill_levels`); only manifests
/// cut below ~500 clip sentences come up short, and then by a lot (0-158).
const MIN_SENTENCES: usize = 50;

/// The option descriptions and intro, which follow what's selected: with
/// both card types on, each describes "some" cards; with one, it describes
/// all of them.
#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiOptionsCopy {
    /// Sits between the posters and the progress bar, which it introduces.
    pub intro: String,
    pub reading_description: String,
    pub listening_description: String,
    pub word_cards_description: String,
}

#[bridgerton::bridge]
#[bridgerton::stable(strong)]
pub fn anki_options_copy(reading: bool, listening: bool, word_cards: bool) -> AnkiOptionsCopy {
    AnkiOptionsCopy {
        intro: if word_cards {
            yap_i18n::tr!("anki-at-first-the-cards-will-introduce-new-words-and")
        } else {
            yap_i18n::tr!("anki-each-card-teaches-a-new-word-with-a-clip")
        },
        reading_description: if reading && !listening {
            yap_i18n::tr!("anki-cards-show-the-subtitle-and-you-try-to-translate")
        } else {
            yap_i18n::tr!("anki-some-cards-show-the-subtitle-and-you-try-to")
        },
        listening_description: if listening && !reading {
            yap_i18n::tr!("anki-cards-blank-out-the-words-you-know-in-the")
        } else {
            yap_i18n::tr!("anki-some-cards-blank-out-the-words-you-know-in")
        },
        word_cards_description: yap_i18n::tr!(
            "anki-introduce-words-as-standalone-cards-before-using-them-in"
        ),
    }
}

// Identities are scoped to the whole course: the same target language for
// two native languages must not share deck, model, or note identities, or
// Anki would merge the decks and overwrite one language's translations with
// the other's.
// Reserve the low two bits for template ordinals, staying strictly inside JS's exact range.
fn id(course: Course, kind: &str, text: &str) -> i64 {
    let hash = xxh3_64(format!("yap.anki.v1|{}|{kind}|{text}", course.code()).as_bytes());
    (((hash % ((1_u64 << 51) - 1)) + 1) * 4) as i64
}
fn guid(course: Course, kind: &str, text: &str) -> String {
    URL_SAFE_NO_PAD
        .encode(xxh3_64(format!("{}|{kind}|{text}", course.code()).as_bytes()).to_be_bytes())
}

/// Word notes have spelling identities, so their frequency combines all meanings
/// (and parts of speech) of that spelling. Ties use spelling for stable ranks.
fn spelling_frequency_ranks(pack: &LanguagePack, language: Language) -> FxHashMap<String, usize> {
    let mut counts: FxHashMap<String, u64> = FxHashMap::default();
    for (gram, frequency) in pack.gram_frequencies.resolved(pack) {
        let word = pack
            .resolve_gram(&gram.sense.gram)
            .to_display_string(language);
        *counts.entry(word).or_default() += u64::from(frequency.count);
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
        .into_iter()
        .enumerate()
        .map(|(rank, (word, _))| (word, rank))
        .collect()
}

fn frequency_band(rank: Option<usize>) -> &'static str {
    match rank {
        Some(0..100) => "top-100",
        Some(100..500) => "top-500",
        Some(500..1000) => "top-1000",
        Some(1000..2000) => "top-2000",
        Some(2000..5000) => "top-5000",
        Some(5000..10000) => "top-10000",
        Some(_) => "rare",
        None => "unknown",
    }
}

/// The word note the deck introduces a word with; it precedes the first
/// sentence that uses the word.
fn word_note(
    pack: &LanguagePack,
    course: Course,
    gram: TaggedGram<SpurGram>,
    word: &str,
    frequency_rank: Option<usize>,
    bundled: &mut Vec<AnkiBundledMedia>,
) -> AnkiNote {
    let senses = pack
        .gram_definition(&gram)
        .map(|def| crate::definition_view(def).senses)
        .unwrap_or_default();
    let audio = if pack
        .sentences
        .human_audio
        .values()
        .any(|clips| clips.contains_key(word))
    {
        let filename = human_filename(course, word);
        bundled.push(AnkiBundledMedia {
            filename: filename.clone(),
            source: AnkiMediaSource::HumanAudio {
                text: word.to_owned(),
            },
        });
        filename
    } else {
        let filename = format!("yap-word-{}.mp3", guid(course, "word", word));
        bundled.push(AnkiBundledMedia {
            filename: filename.clone(),
            source: tts_source(course.target_language, word, &[]),
        });
        filename
    };
    let mut tags = note_tags(course, "word");
    let resolved = gram.resolve(&pack.gram_rodeo);
    match resolved.gram.0.as_slice() {
        [
            Atom::Tok(Word {
                word_type: WordType::Heteronym(heteronym),
                ..
            }),
        ] => {
            let pos = serde_json::to_value(heteronym.pos).unwrap();
            tags.push(format!(
                "yap::pos::{}",
                pos.as_str().unwrap().to_lowercase()
            ));
        }
        [_, _, ..] => tags.push("yap::pos::phrase".into()),
        _ => {}
    }
    let band = frequency_band(frequency_rank);
    tags.push(format!("yap::frequency::{band}"));
    AnkiNote::Word {
        guid: guid(course, "word", word),
        note_id: id(course, "word-note", word),
        card_id: id(course, "word-card", word),
        word: word.to_owned(),
        word_furigana: furigana(
            word,
            pack.readings_for_sense(gram).next(),
            course.target_language,
            pack,
        ),
        senses,
        audio,
        source: None,
        clip: None,
        subtitles: None,
        tags,
    }
}

/// Tags every note gets: the source, the course, and the note kind, so a
/// learner can filter or suspend by any of them in Anki's browser.
fn note_tags(course: Course, kind: &str) -> Vec<String> {
    vec![
        "yap".into(),
        format!("yap::{}", course.code()),
        format!("yap::{kind}"),
    ]
}

/// Anki tags are space-separated and `::` nests them.
fn tag_segment(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
        .replace("::", ":")
}

// RFC 3986 unreserved characters stay literal; everything else (including
// UTF-8 bytes and '+') is percent-escaped, as a query component, not a form.
const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');
fn component(value: &str) -> String {
    utf8_percent_encode(value, COMPONENT).to_string()
}
fn tts_source(language: Language, text: &str, hints: &[String]) -> AnkiMediaSource {
    let request = TtsRequest::plain(language, text, hints.to_vec());
    // A clip the app already verified is free in either voice; Gemini, the
    // deck voice, is what the backend would make on a miss.
    let cached = [TtsProvider::Gemini, TtsProvider::ElevenLabs]
        .iter()
        .map(|provider| tts_cache_url(&tts_cache_filename(&request, provider)))
        .collect();
    let name = serde_json::to_value(language).unwrap();
    let mut url = format!(
        "{}/anki/tts?language={}&text={}",
        utils::ai_server_url(),
        component(name.as_str().unwrap()),
        component(&request.text)
    );
    for hint in hints {
        url.push_str(&format!("&hint={}", component(hint)));
    }
    AnkiMediaSource::Tts { cached, url }
}
fn definition(def: &GramDefinition) -> String {
    crate::definition_view(def.clone())
        .senses
        .into_iter()
        .map(|sense| sense.meaning)
        .collect::<Vec<_>>()
        .join("; ")
}
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Each word to transcribe is kept, in invisible ink over a dashed rule, so
/// the blank is exactly as wide as the word and revealing it shifts nothing.
fn masked_sentence_html(parts: &[language_utils::transcription_challenge::Part]) -> String {
    use language_utils::transcription_challenge::Part;
    let mut html = String::new();
    for part in parts {
        match part {
            Part::Provided { part } => {
                html.push_str(&escape_html(&part.word.text));
                html.push_str(part.whitespace.as_str());
            }
            Part::AskedToTranscribe { parts } => {
                for part in parts {
                    html.push_str(&format!(
                        r#"<i class="gap">{}</i>"#,
                        escape_html(&part.word.text)
                    ));
                    html.push_str(part.whitespace.as_str());
                }
            }
        }
    }
    html
}

fn sentence_glosses(
    literals: &[Literal<String>],
    indices: &[usize],
    definitions: &[Option<GramDefinition>],
    course: Course,
) -> Vec<AnkiGloss> {
    let mut positions = vec![None; definitions.len()];
    let mut glosses: Vec<AnkiGloss> = Vec::new();
    for (literal, &group) in literals.iter().zip(indices) {
        let Some(def) = &definitions[group] else {
            continue;
        };
        let position = *positions[group].get_or_insert_with(|| {
            let position = glosses.len();
            let display = crate::definition_view(def.clone()).headword;
            glosses.push(AnkiGloss {
                text: String::new(),
                gloss: Some(definition(def)),
                url: Some(format!(
                    "https://yap.town/d/{}/{}/",
                    course.dictionary_slug(),
                    dictionary_entry_slug(&display)
                )),
            });
            position
        });
        glosses[position].text.push_str(&literal.word.text);
        glosses[position].text.push_str(literal.whitespace.as_str());
    }
    for gloss in &mut glosses {
        gloss.text = gloss.text.trim_end().to_owned();
    }
    glosses
}

/// Anki's furigana markup, ` 漢字[かんじ]`: `{{furigana:…}}` renders it as
/// ruby and `{{kanji:…}}` strips the readings. Both filters consume the space
/// before a base, which stops the base from swallowing the text before it.
fn furigana(text: &str, reading: Option<&str>, language: Language, pack: &LanguagePack) -> String {
    let segments =
        crate::ruby::word_ruby(text, reading, language, &pack.sentences.ruby_segmentations);
    ruby_furigana(text, &segments)
}

fn ruby_furigana(text: &str, segments: &[language_utils::readings::RubySegment]) -> String {
    if segments.is_empty() {
        return text.to_owned();
    }
    segments
        .iter()
        .map(|segment| match &segment.ruby {
            Some(ruby) => format!(" {}[{ruby}]", segment.base),
            None => segment.base.clone(),
        })
        .collect()
}

/// The sentence as the challenge's literals spell it, each gram annotated with
/// the reading it has in this sentence and wrapped in its emphasis class.
fn sentence_html(
    pack: &LanguagePack,
    language: Language,
    sentence: SentenceSpur,
    literals: &[Literal<String>],
    indices: &[usize],
) -> String {
    let emphasis = yap_frontend_reducers::literal_emphasis(literals, indices);
    let mut start = 0;
    crate::ruby::sentence_ruby_groups(pack, language, sentence, literals, indices)
        .into_iter()
        .map(|group| {
            let text = escape_html(&ruby_furigana(&group.text, &group.ruby));
            let class = match emphasis[start] {
                yap_frontend_reducers::LiteralEmphasis::Plain => None,
                yap_frontend_reducers::LiteralEmphasis::Obvious => Some("obvious"),
                yap_frontend_reducers::LiteralEmphasis::Sole => Some("sole"),
            };
            start += group.literals.len();
            let text = match class {
                Some(class) => format!(r#"<span class="{class}">{text}</span>"#),
                None => text,
            };
            text + group.literals.last().unwrap().whitespace.as_str()
        })
        .collect()
}

fn human_filename(course: Course, text: &str) -> String {
    format!("yap-word-{}.mp3", guid(course, "word", text))
}
fn poster_filename(imdb: &str) -> String {
    format!("yap-poster-{imdb}.jpg")
}

impl AnkiDeckOptions {
    fn allows_clip(&self, row: &clips::ClipRow) -> bool {
        self.explicit_clips
            || row
                .content_ratings
                .is_some_and(|ratings| !ratings.is_explicit())
    }
}

/// Shared clip presentation for sentence notes and bare-word clips.
fn clip_presentation(
    pack: &LanguagePack,
    language: Language,
    clip: &clips::ClipRow,
    posters: &mut BTreeSet<String>,
    bundled: &mut Vec<AnkiBundledMedia>,
    tags: &mut Vec<String>,
) -> (Option<AnkiSource>, AnkiClip, String) {
    let subtitles = format!("subs-{}", clip.clip_id);
    bundled.push(AnkiBundledMedia {
        filename: subtitles.clone(),
        source: AnkiMediaSource::Subtitles {
            clip_id: clip.clip_id.clone(),
            sentence: clip.sentence.clone(),
            masked_sentence: None,
        },
    });
    let imdb = clips::clip_film(&clip.clip_id).to_owned();
    let movie = pack.sentences.movies.get(imdb.as_str());
    let poster = movie
        .and_then(|m| m.poster_bytes.as_ref())
        .map(|_| poster_filename(&imdb));
    if let Some(filename) = &poster
        && posters.insert(filename.clone())
    {
        bundled.push(AnkiBundledMedia {
            filename: filename.clone(),
            source: AnkiMediaSource::Poster {
                imdb_id: imdb.clone(),
            },
        });
    }
    if let Some(movie) = movie {
        let title = match movie.year.as_ref().map(|year| year.to_native()) {
            Some(year) => format!("{} {year}", movie.title),
            None => movie.title.to_string(),
        };
        tags.push(format!("yap::film::{}", tag_segment(&title)));
    }
    (
        movie.map(|movie| AnkiSource {
            title: movie.title.to_string(),
            year: movie.year.as_ref().map(|year| year.to_native()),
            imdb_id: imdb,
            poster_filename: poster,
        }),
        AnkiClip {
            mp4: clip_url(language, &format!("{}/lo.mp4", component(&clip.clip_id))),
            webm: clip_url(language, &format!("{}/lo.webm", component(&clip.clip_id))),
            poster: clip_url(
                language,
                &format!("{}/poster.jpg", component(&clip.clip_id)),
            ),
            aspect_ratio: clip.aspect_ratio,
        },
        subtitles,
    )
}

/// Folded export metadata, not a persisted event schema.
#[derive(Clone, Debug)]
pub(crate) struct AnkiExport {
    pub deck_id: String,
    pub options: AnkiDeckOptions,
    pub taught_words: Vec<TaggedGram<language_utils::Gram<String>>>,
    pub sentences: Vec<String>,
    pub word_clip_sentences: Option<Vec<String>>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiExtensionChoice {
    pub extra_sentences: u32,
    pub label: String,
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiExistingDeckView {
    pub deck_id: String,
    pub exported_at_ms: f64,
    pub heading: String,
    pub detail: String,
    pub sentence_count: u32,
    pub word_count: u32,
    pub card_count: u32,
    pub extension_choices: Vec<AnkiExtensionChoice>,
    pub download_again_label: String,
}

#[bridgerton::bridge]
pub fn anki_export_relative_time(exported_ms: f64, now_ms: f64) -> String {
    if (now_ms - exported_ms).abs() < 60_000.0 {
        yap_i18n::tr!("anki-just-now")
    } else {
        crate::screens::relative_time(now_ms, exported_ms).0
    }
}

fn card_count(options: &AnkiDeckOptions, sentences: u32, words: u32) -> u32 {
    words
        + sentences
            * if matches!(options.card_types, AnkiCardTypes::Both) {
                2
            } else {
                1
            }
}

impl AnkiExport {
    fn view(&self, deck: &Deck) -> AnkiExistingDeckView {
        let pack = &deck.context.language_pack;
        let language = deck.context.course.target_language;
        let words: BTreeSet<_> = self
            .taught_words
            .iter()
            .map(|g| g.to_display_string(language))
            .collect();
        let word_count = if self.options.word_cards {
            words.len() as u32
        } else {
            0
        };
        // Older events lack note kinds, so only those need a best-effort guess.
        // A bare sentence can be a sentence note when its word was already taught.
        let sentence_count = self
            .sentences
            .iter()
            .filter(|text| {
                if let Some(word_clips) = &self.word_clip_sentences {
                    return !word_clips.contains(text);
                }
                !self.options.word_cards
                    || pack
                        .sentence_key(text)
                        .and_then(|s| bare_gram(pack, s))
                        .is_none_or(|g| {
                            !self
                                .taught_words
                                .contains(&g.resolve(&pack.gram_rodeo).resolve(&pack.string_rodeo))
                        })
            })
            .count() as u32;
        let cards = card_count(&self.options, sentence_count, word_count);
        AnkiExistingDeckView {
            deck_id: self.deck_id.clone(),
            exported_at_ms: self.timestamp.timestamp_millis() as f64,
            heading: yap_i18n::tr!(
                "anki-your-language-deck",
                language = get_language_metadata(language).english_name
            ),
            detail: if self.options.word_cards {
                yap_i18n::tr!(
                    "anki-existing-deck-with-words",
                    cards = yap_i18n::format_count(cards),
                    sentences = yap_i18n::format_count(sentence_count),
                    words = yap_i18n::format_count(word_count)
                )
            } else {
                yap_i18n::tr!(
                    "anki-existing-deck-sentences",
                    cards = yap_i18n::format_count(cards),
                    sentences = yap_i18n::format_count(sentence_count)
                )
            },
            sentence_count,
            word_count,
            card_count: cards,
            extension_choices: [200, 500, 1000]
                .into_iter()
                .map(|extra_sentences| AnkiExtensionChoice {
                    extra_sentences,
                    label: yap_i18n::tr!(
                        "anki-more-sentences",
                        count = yap_i18n::format_count(extra_sentences)
                    ),
                })
                .collect(),
            download_again_label: yap_i18n::tr!("anki-download-again"),
        }
    }
}

fn bare_gram(pack: &LanguagePack, sentence: SentenceSpur) -> Option<TaggedGram<SpurGram>> {
    let sentence = pack.sentence_grams(sentence)?;
    let mut grams = sentence
        .grams
        .iter()
        .map(|g| {
            let (SentenceGram::Learnable(g) | SentenceGram::Obvious(g)) = g;
            g.sense
        })
        .filter(|g| {
            pack.gram_rodeo.resolve(&g.gram).iter().any(|atom| {
                matches!(atom, Atom::Tok(Word { word_type, .. }) if !matches!(word_type,
            WordType::Other(OtherWord { other_tag: OtherWordType::Punct })))
            })
        });
    let gram = grams.next()?;
    grams.next().is_none().then_some(gram)
}

// The page never talks about "your level": Yap's level system is due a
// rethink, so the deck is described by the words it teaches instead.
/// How many posters the page shows.
const FILM_COUNT: usize = 24;
fn placement_intro() -> String {
    yap_i18n::tr!("anki-first-tell-us-which-words-you-know-no-account")
}
fn too_advanced_copy() -> String {
    yap_i18n::tr!("anki-you-already-know-nearly-every-word-yap-teaches-the")
}
fn clips_loading() -> String {
    yap_i18n::tr!("anki-movie-clips-are-still-loading-please-try-again")
}
fn too_few_sentences() -> String {
    yap_i18n::tr!("anki-too-few-movie-clips-fit-what-you-know-right")
}
fn placement_complete_label() -> String {
    yap_i18n::tr!("anki-generate-anki-deck")
}
// Shown while the deck is being built; the page has a minute or two to fill.
fn backstory() -> String {
    yap_i18n::tr!("anki-i-wanted-language-learning-to-be-easier-so-i")
}
fn try_yap_body() -> String {
    yap_i18n::tr!("anki-my-goal-with-yap-was-to-combine-spaced-repetition")
}
const DECK_DESCRIPTION: &str = "Made with Yap (https://yap.town/anki): real movie lines built from words you know, each with its clip and a recording.\n\nWhen these run out, Yap keeps going at https://yap.town.";

#[bridgerton::bridge]
impl Deck {
    #[bridgerton::stable]
    pub fn anki_export_view(&self, starting_fresh: Option<bool>) -> AnkiExportView {
        let pack = &self.context.language_pack;
        let language = self.context.course.target_language;
        let known = Self::percent_known_in(
            pack.gram_frequencies.total_count.to_native(),
            pack.gram_frequencies
                .resolved(pack)
                .map(|(gram, frequency)| (gram, *frequency)),
            self.get_comprehensible_written_grams(true),
            self.get_comprehensible_listening_grams(true),
        );
        let too_advanced = !pack.gram_frequencies.entries.is_empty() && known.all_available_learned;
        // Walk the clip manifest, not every translated sentence in the pack.
        let clip_sentence_count = clips::map_clip_sentences(language, |text| {
            let sentence = pack.sentence_key(text)?;
            pack.sentence_is_comprehensible(sentence, &[], &|_| true)
                .then_some(())
        })
        .len() as u32;
        let films = self
            .get_movie_metadata(clips::films_by_clip_count(language))
            .into_iter()
            .take(FILM_COUNT)
            .collect();
        AnkiExportView {
            latest_deck: self
                .latest_anki_export
                .as_ref()
                .map(|export| export.view(self)),
            title: yap_i18n::tr!(
                "anki-build-a-custom-anki-deck-that-reinforces-your",
                language = get_language_metadata(language).english_name
            ),
            films,
            needs_placement: starting_fresh != Some(true)
                && !self.has_taken_placement_test()
                && self.num_cards_added() < 3,
            placement_intro: placement_intro(),
            progress_label: yap_i18n::tr!(
                "anki-essential-course",
                language = (get_language_metadata(language).common_name).to_string()
            ),
            percent_known: known.percent_known,
            too_advanced,
            too_advanced_message: too_advanced.then(too_advanced_copy),
            explicit_clips_label: yap_i18n::tr!("anki-allow-explicit-clips"),
            clips_loaded: clips::manifest_loaded(language),
            clip_sentence_count,
            course_icon: get_language_metadata(language).icon.clone(),
            course_label: yap_i18n::tr!("language-name.title-full", language = language.code()),
            card_types_label: yap_i18n::tr!("anki-card-types"),
            reading_label: yap_i18n::tr!("anki-reading"),
            listening_label: yap_i18n::tr!("common-listening"),
            word_cards_label: yap_i18n::tr!("anki-word-cards"),
            download_label: yap_i18n::tr!(
                "anki-generate-language-deck",
                language = get_language_metadata(language).english_name
            ),
            placement_complete_label: placement_complete_label(),
            backstory: backstory(),
            backstory_signature: "Andre".into(),
            try_yap_heading: yap_i18n::tr!("anki-if-you-like-the-deck-consider-trying-yap"),
            try_yap_body: try_yap_body(),
            try_yap_label: yap_i18n::tr!("anki-go-to-yap"),
            enjoy_deck: yap_i18n::tr!("anki-in-the-meantime-enjoy-your-anki-deck"),
            download_again_label: yap_i18n::tr!("anki-download-again"),
            audio_unavailable_message: yap_i18n::tr!(
                "anki-audio-downloads-are-temporarily-unavailable-please-try-again-in"
            ),
        }
    }

    /// Bytes from the language pack, or optional caption markup. TTS is not
    /// in the pack; the host fetches it from the manifest's URL instead.
    pub async fn anki_bundled_media(&self, source: AnkiMediaSource) -> Option<Vec<u8>> {
        let language = self.context.course.target_language;
        match source {
            AnkiMediaSource::Poster { imdb_id } => self.get_movie_poster(imdb_id),
            AnkiMediaSource::HumanAudio { text } => {
                human_audio::lookup(language, &text).map(|audio| audio.bytes)
            }
            AnkiMediaSource::Subtitles {
                clip_id,
                sentence,
                masked_sentence,
            } => {
                let cues = clips::download_subtitles(language, &clip_id, None)
                    .await
                    .ok()?;
                Some(
                    clips::subtitles_html(&cues, &sentence, masked_sentence.as_deref())
                        .into_bytes(),
                )
            }
            AnkiMediaSource::Tts { .. } => None,
        }
    }

    pub fn start_anki_deck_plan(
        &self,
        options: AnkiDeckOptions,
        timestamp_ms: f64,
    ) -> Result<AnkiDeckPlanner, Error> {
        AnkiDeckPlanner::new(self, options, DECK_SIZE, timestamp_ms)
    }

    /// Zero extra sentences rebuilds the latest deck without running a simulation.
    pub fn start_anki_deck_extension(
        &self,
        base_deck_id: String,
        extra_sentences: u32,
        timestamp_ms: f64,
    ) -> Result<AnkiDeckPlanner, Error> {
        let base = self
            .latest_anki_export
            .as_ref()
            .filter(|base| base.deck_id == base_deck_id)
            .ok_or_else(|| Error::new(yap_i18n::tr!("anki-base-deck-unavailable")))?;
        let planner = AnkiDeckPlanner::new(
            self,
            base.options.clone(),
            extra_sentences as usize,
            timestamp_ms,
        )?;
        {
            let mut state = planner.state.borrow_mut();
            state.base = Some(base.clone());
            state.done = false;
            state.base_taught = base
                .taught_words
                .iter()
                .filter_map(|g| {
                    Some(TaggedGram {
                        gram: self.context.language_pack.intern_gram(&g.gram)?,
                        sense: g.sense,
                    })
                })
                .collect();
        }
        Ok(planner)
    }

    /// Call only after the host has delivered the finished package.
    pub fn anki_deck_exported(
        &self,
        plan: AnkiDeckPlan,
        deck_id: String,
    ) -> crate::deck_event::DeckEvent {
        crate::deck_event::DeckEvent::Language(crate::deck_event::LanguageEvent {
            target_language: plan.language,
            native_language: plan.native_language,
            content: crate::deck_event::LanguageEventContent::AnkiDeckExported {
                deck_id,
                options: plan.options,
                taught_words: plan.taught_words,
                sentences: plan.sentences,
                word_clip_sentences: Some(plan.word_clip_sentences),
            },
        })
    }
}

#[cfg(test)]
impl Deck {
    /// The synchronous test helper uses exactly the host's stepped path.
    fn plan_anki_deck(
        &self,
        options: AnkiDeckOptions,
        size: usize,
        timestamp_ms: f64,
    ) -> Result<AnkiDeckPlan, Error> {
        let planner = AnkiDeckPlanner::new(self, options, size, timestamp_ms)?;
        while !planner.step().done {}
        planner.finish()
    }
}

#[bridgerton::bridge(transparent)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AnkiDeckStep {
    /// Exactly the new notes, including prerequisites, in final deck order.
    pub notes: Vec<AnkiNote>,
    /// Whole-deck progress: after rebuilding the base, target_size includes it.
    pub sentences_chosen: u32,
    pub target_size: u32,
    pub done: bool,
}

/// A paused planner. Hosts yield between short steps; no learner state changes.
#[bridgerton::bridge(opaque)]
pub struct AnkiDeckPlanner {
    state: RefCell<PlannerState>,
}

struct PlannerState {
    seed: Deck,
    base: Option<AnkiExport>,
    base_taught: FxHashSet<TaggedGram<SpurGram>>,
    base_ranks: FxHashSet<u32>,
    base_sentences: BTreeSet<SentenceSpur>,
    base_word_clip_sentences: Option<BTreeSet<SentenceSpur>>,
    base_sentence_count: usize,
    base_card_count: u32,
    /// The current simulated day introduced a word the base deck already
    /// teaches. Replaying the base is progress, not an empty day.
    replayed_base: bool,
    options: AnkiDeckOptions,
    size: usize,
    unindexed: Vec<SentenceSpur>,
    clip_sentence_ranks: FxHashMap<SentenceSpur, Vec<u32>>,
    /// Proper nouns per clip sentence. They count as known, so a beginner's
    /// shortest candidates are often a word plus a name ("De Niort ?").
    clip_sentence_names: FxHashMap<SentenceSpur, usize>,
    clip_sentences_of: FxHashMap<TaggedGram<SpurGram>, Vec<SentenceSpur>>,
    simulation: Option<DailySimulationIterator>,
    day: Option<DayChallengeIterator>,
    known_now: Option<RankBitset>,
    pending: VecDeque<TaggedGram<SpurGram>>,
    still_pending: VecDeque<TaggedGram<SpurGram>>,
    before: usize,
    empty_days: usize,
    done: bool,
    notes: Vec<AnkiNote>,
    bundled: Vec<AnkiBundledMedia>,
    used_sentences: BTreeSet<SentenceSpur>,
    word_clip_sentences: BTreeSet<SentenceSpur>,
    spelling_ranks: FxHashMap<String, usize>,
    used_words: BTreeSet<String>,
    /// Every gram a word note or sentence teaches, for the coverage figure.
    taught: FxHashSet<TaggedGram<SpurGram>>,
    posters: BTreeSet<String>,
}

impl AnkiDeckPlanner {
    fn new(
        deck: &Deck,
        options: AnkiDeckOptions,
        size: usize,
        timestamp_ms: f64,
    ) -> Result<Self, Error> {
        let language = deck.context.course.target_language;
        if !clips::manifest_loaded(language) {
            return Err(Error::new(clips_loading()));
        }
        if !timestamp_ms.is_finite() {
            return Err(Error::new("Invalid export time."));
        }
        let now = chrono::DateTime::from_timestamp_millis(timestamp_ms as i64)
            .ok_or_else(|| Error::new("Invalid export time."))?;
        let pack = &deck.context.language_pack;
        let unindexed = clips::map_clip_sentences_where(
            language,
            |row| options.allows_clip(row),
            |text| pack.sentence_key(text),
        );
        Ok(Self {
            state: RefCell::new(PlannerState {
                seed: deck.clone(),
                base: None,
                base_taught: FxHashSet::default(),
                base_ranks: FxHashSet::default(),
                base_sentences: BTreeSet::new(),
                base_word_clip_sentences: None,
                base_sentence_count: 0,
                base_card_count: 0,
                replayed_base: false,
                options,
                size,
                unindexed,
                clip_sentence_ranks: FxHashMap::default(),
                clip_sentence_names: FxHashMap::default(),
                clip_sentences_of: FxHashMap::default(),
                simulation: None,
                day: Some(
                    deck.simulate_usage(now)
                        .with_new_cards_per_day(20)
                        .next_day(),
                ),
                known_now: None,
                pending: VecDeque::new(),
                still_pending: VecDeque::new(),
                before: 0,
                empty_days: 0,
                done: size == 0,
                notes: Vec::new(),
                bundled: Vec::new(),
                used_sentences: BTreeSet::new(),
                word_clip_sentences: BTreeSet::new(),
                spelling_ranks: spelling_frequency_ranks(pack, language),
                used_words: BTreeSet::new(),
                taught: FxHashSet::default(),
                posters: BTreeSet::new(),
            }),
        })
    }
}

#[bridgerton::bridge]
impl AnkiDeckPlanner {
    /// Index a small batch, answer one simulated challenge, or try one pending
    /// gram. A simulated day is deliberately not an atomic unit of work.
    pub fn step(&self) -> AnkiDeckStep {
        let mut state = self.state.borrow_mut();
        let before = state.notes.len();
        if !state.done {
            state.advance();
        }
        AnkiDeckStep {
            notes: state.notes[before..].to_vec(),
            sentences_chosen: state.used_sentences.len() as u32,
            target_size: state.size as u32,
            done: state.done,
        }
    }

    /// Finish only after `step` reports done; this never runs remaining work.
    pub fn finish(&self) -> Result<AnkiDeckPlan, Error> {
        let state = self.state.borrow();
        if !state.done {
            return Err(Error::new(yap_i18n::tr!("anki-selection-unfinished")));
        }
        state.plan()
    }
}

/// A deck that barely moves the number isn't worth bragging about: an
/// advanced learner's new words are rare ones, so 200 sentences can add a
/// single point.
fn finish_message(before: f64, after: f64, name: &str) -> Option<String> {
    (after - before >= 3.0).then(|| {
        yap_i18n::tr!(
            "anki-once-you-finish-this-deck-you-ll-understand",
            after = (after).to_string(),
            name = (name).to_string(),
            before = (before).to_string()
        )
    })
}

/// Known going in, or taught by the deck: every word note ships audio, so a
/// taught word counts for listening as well as reading.
#[derive(Clone, Copy)]
struct KnownOrTaught<'a, M> {
    known: M,
    taught: &'a FxHashSet<TaggedGram<SpurGram>>,
}
impl<M: GramMembership> GramMembership for KnownOrTaught<'_, M> {
    fn contains(self, gram: &SpurReadingGram) -> bool {
        self.taught.contains(&gram.sense) || self.known.contains(gram)
    }
}

impl PlannerState {
    fn index_sentences(&mut self) {
        let pack = &self.seed.context.language_pack;
        let order = &pack.written_ease_order;
        for _ in 0..128 {
            let Some(sentence) = self.unindexed.pop() else {
                break;
            };
            let Some(encoded) = pack.sentence_grams(sentence) else {
                continue;
            };
            let learnable = encoded.grams.iter().filter_map(|g| match g {
                SentenceGram::Learnable(g) => Some(g),
                SentenceGram::Obvious(_) => None,
            });
            let multiword = encoded
                .multiword_terms
                .iter()
                .chain(&encoded.low_confidence_multiword_terms)
                .map(|m| &m.gram);
            let grams: Vec<&SpurReadingGram> = learnable.chain(multiword).collect();
            let Some(ranks) = grams
                .iter()
                .map(|g| order.rank(g))
                .collect::<Option<Vec<u32>>>()
            else {
                continue;
            };
            for gram in grams {
                self.clip_sentences_of
                    .entry(gram.sense)
                    .or_default()
                    .push(sentence);
            }
            self.clip_sentence_ranks.insert(sentence, ranks);
            let names = encoded
                .grams
                .iter()
                .filter(|g| match g {
                    SentenceGram::Obvious(g) => {
                        g.sense.resolve(&pack.gram_rodeo).gram.iter().any(|atom| {
                            matches!(
                                atom,
                                Atom::Tok(Word {
                                    word_type: WordType::Other(OtherWord {
                                        other_tag: OtherWordType::Propn
                                    }),
                                    ..
                                })
                            )
                        })
                    }
                    SentenceGram::Learnable(_) => false,
                })
                .count();
            self.clip_sentence_names.insert(sentence, names);
        }
        if self.unindexed.is_empty() && self.clip_sentence_ranks.is_empty() && self.base.is_none() {
            self.done = true;
        }
    }

    fn rebuild_base(&mut self, base: AnkiExport) {
        let pack = &self.seed.context.language_pack;
        self.base_word_clip_sentences = base.word_clip_sentences.as_ref().map(|sentences| {
            sentences
                .iter()
                .filter_map(|s| pack.sentence_key(s))
                .collect()
        });
        self.base_sentences = base
            .sentences
            .iter()
            .filter_map(|s| pack.sentence_key(s))
            .collect();
        let mut sentences: Vec<_> = self
            .base_sentences
            .iter()
            .filter_map(|s| {
                let ranks = self.clip_sentence_ranks.get(s)?;
                let gram = self
                    .base_taught
                    .iter()
                    .filter(|g| pack.reading_ranks(g).any(|(_, r)| ranks.contains(&r)))
                    .max_by_key(|g| {
                        pack.reading_ranks(g)
                            .filter(|(_, r)| ranks.contains(r))
                            .map(|(_, r)| r)
                            .max()
                    })?;
                Some((*s, *gram, ranks.iter().max().copied().unwrap_or(0)))
            })
            .collect();
        // Reconstruct easy-to-hard order; the event deliberately did not retain order.
        sentences.sort_by_cached_key(|(s, _, rank)| (*rank, pack.sentence_text(*s)));
        for (sentence, gram, _) in sentences {
            if !self.word_clip_sentences.contains(&sentence)
                && let Some(challenge) =
                    self.seed.translation_challenge_for_sentence(gram, sentence)
            {
                self.emit_sentence(gram, sentence, challenge, true);
            }
        }
        let pack = &self.seed.context.language_pack;
        let mut remaining: Vec<_> = self.base_taught.iter().copied().collect();
        remaining.sort_by_key(|g| pack.reading_ranks(g).next().map(|(_, rank)| rank));
        for gram in remaining {
            let word = gram
                .resolve(&pack.gram_rodeo)
                .resolve(&pack.string_rodeo)
                .to_display_string(self.seed.context.course.target_language);
            if self.options.word_cards && self.used_words.insert(word.clone()) {
                self.notes.push(word_note(
                    pack,
                    self.seed.context.course,
                    gram,
                    &word,
                    self.spelling_ranks.get(&word).copied(),
                    &mut self.bundled,
                ));
            }
        }
        self.base_ranks = self
            .base_taught
            .iter()
            .flat_map(|g| pack.reading_ranks(g).map(|(_, rank)| rank))
            .collect();
        self.taught.extend(&self.base_taught);
        self.base_sentence_count = self.used_sentences.len();
        self.base_card_count = card_count(
            &self.options,
            self.base_sentence_count as u32,
            self.used_words.len() as u32,
        );
        self.size += self.base_sentence_count;
        self.done = self.used_sentences.len() == self.size;
        self.still_pending.clear();
    }

    fn advance(&mut self) {
        if !self.unindexed.is_empty() {
            self.index_sentences();
            return;
        }
        if let Some(base) = self.base.take() {
            self.rebuild_base(base);
            return;
        }
        if self.clip_sentence_ranks.is_empty() {
            self.done = true;
            return;
        }
        if let Some(day) = &mut self.day {
            if day.next().is_none() {
                let simulation = self.day.take().unwrap().finish_day();
                self.pending.extend(
                    simulation
                        .last_introduced()
                        .iter()
                        .filter_map(|indicator| indicator.written_gram().copied()),
                );
                self.known_now = Some(
                    simulation
                        .deck()
                        .get_comprehensible_written_grams(false)
                        .rank_bitset(),
                );
                self.simulation = Some(simulation);
                self.before = self.used_sentences.len();
                self.replayed_base = false;
            }
            return;
        }
        if let Some(gram) = self.pending.pop_front() {
            self.choose_sentence(gram);
            self.done = self.used_sentences.len() == self.size;
            return;
        }
        self.pending = std::mem::take(&mut self.still_pending);
        self.empty_days = if self.before == self.used_sentences.len() && !self.replayed_base {
            self.empty_days + 1
        } else {
            0
        };
        self.done = self.empty_days >= 60;
        if !self.done {
            self.day = Some(self.simulation.take().unwrap().next_day());
        }
    }

    fn choose_sentence(&mut self, gram: TaggedGram<SpurGram>) {
        if self.base_taught.contains(&gram) {
            self.replayed_base = true;
            return;
        }
        let pack = &self.seed.context.language_pack;
        let deck = self.simulation.as_ref().unwrap().deck();
        let known_now = self.known_now.as_ref().unwrap();
        let gram_ranks = pack.reading_keys(&gram);
        if gram_ranks.is_empty() {
            return;
        }
        // A candidate is a clip sentence containing the gram whose
        // every other gram the learner already knows.
        let mut candidates: Vec<SentenceSpur> = self
            .clip_sentences_of
            .get(&gram)
            .into_iter()
            .flatten()
            .copied()
            .filter(|s| {
                !self.used_sentences.contains(s)
                    && !self.word_clip_sentences.contains(s)
                    && !self.base_sentences.contains(s)
            })
            .filter(|s| {
                self.clip_sentence_ranks[s].iter().all(|&r| {
                    gram_ranks.iter().any(|key| key.index() == r)
                        || known_now.contains(r)
                        || self.base_ranks.contains(&r)
                })
            })
            .collect();
        candidates.sort_by_cached_key(|s| {
            let text = pack.sentence_text(*s);
            (
                deck.stats.sentences_reviewed.get(s).copied().unwrap_or(0),
                self.clip_sentence_names[s],
                text.chars().count(),
                text,
            )
        });
        let Some((sentence, challenge)) = candidates.into_iter().find_map(|s| {
            deck.translation_challenge_for_sentence(gram, s)
                .map(|c| (s, c))
        }) else {
            self.still_pending.push_back(gram);
            return;
        };
        self.emit_sentence(gram, sentence, challenge, false);
    }

    fn emit_sentence(
        &mut self,
        gram: TaggedGram<SpurGram>,
        sentence: SentenceSpur,
        challenge: crate::TranslateComprehensibleSentence,
        rebuilding: bool,
    ) {
        let course = self.seed.context.course;
        let language = course.target_language;
        let pack = &self.seed.context.language_pack;
        let display = |gram: TaggedGram<SpurGram>| {
            gram.resolve(&pack.gram_rodeo)
                .resolve(&pack.string_rodeo)
                .to_display_string(language)
        };
        let known = self.seed.get_comprehensible_written_grams(false);
        let deck = self.simulation.as_ref().map_or(&self.seed, |s| s.deck());
        let word = display(gram);
        let Self {
            clip_sentences_of,
            used_sentences,
            word_clip_sentences,
            spelling_ranks,
            used_words,
            taught,
            notes,
            bundled,
            posters,
            options,
            still_pending,
            base_taught,
            base_sentences,
            base_word_clip_sentences,
            ..
        } = self;
        // Word notes come before the sentence: the target word, plus
        // every other word the learner did not know at export time
        // that the deck has not presented yet (whether the simulator
        // introduced it or it was already added but unlearned). One
        // word note per spelling; a later sense of the same spelling
        // still gets its sentence, whose own gloss carries that sense.
        let mut prerequisites = vec![gram];
        if let Some(encoded) = pack.sentence_grams(sentence) {
            let learnable = encoded.grams.iter().filter_map(|g| match g {
                SentenceGram::Learnable(g) => Some(*g),
                SentenceGram::Obvious(_) => None,
            });
            let multiword = encoded
                .multiword_terms
                .iter()
                .chain(&encoded.low_confidence_multiword_terms)
                .map(|m| m.gram);
            prerequisites.extend(
                learnable
                    .chain(multiword)
                    .filter(|g| {
                        g.sense != gram && (!known.contains(g) || base_taught.contains(&g.sense))
                    })
                    .map(|g| g.sense),
            );
        }
        for prerequisite in prerequisites {
            taught.insert(prerequisite);
            let word = display(prerequisite);
            if options.word_cards && used_words.insert(word.clone()) {
                let mut note = word_note(
                    pack,
                    course,
                    prerequisite,
                    &word,
                    spelling_ranks.get(&word).copied(),
                    bundled,
                );
                // Match stream gram IDs (including sense), not display text or
                // the lemma-matched phrases lists; ignore grams with no word in
                // them (punctuation, spacing).
                let bare = clip_sentences_of
                    .get(&prerequisite)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|s| !used_sentences.contains(s) && !word_clip_sentences.contains(s))
                    .filter(|s| {
                        !rebuilding
                            || base_word_clip_sentences
                                .as_ref()
                                .unwrap_or(base_sentences)
                                .contains(s)
                    })
                    .filter(|s| bare_gram(pack, *s) == Some(prerequisite))
                    // Consume the chosen clip on its word note when possible;
                    // the pending path below then looks for another sentence.
                    .min_by_key(|s| *s != sentence);
                if let Some(bare) = bare {
                    let AnkiNote::Word {
                        source,
                        clip,
                        subtitles,
                        tags,
                        ..
                    } = &mut note
                    else {
                        unreachable!()
                    };
                    let row = clips::clip_for_sentence_where(
                        language,
                        &pack.sentence_text(bare),
                        |row| options.allows_clip(row),
                    )
                    .unwrap();
                    let (credit, url, captions) =
                        clip_presentation(pack, language, &row, posters, bundled, tags);
                    *source = credit;
                    *clip = Some(url);
                    *subtitles = Some(captions);
                    word_clip_sentences.insert(bare);
                }
                notes.push(note);
            }
        }
        if word_clip_sentences.contains(&sentence)
            || (rebuilding
                && base_word_clip_sentences
                    .as_ref()
                    .is_some_and(|clips| clips.contains(&sentence)))
        {
            // The word note represents this clip. Try this gram again for a
            // sentence note, rather than counting the word toward the target.
            still_pending.push_back(gram);
            return;
        }
        let text = challenge.target_language;
        let mut tags = note_tags(course, "sentence");
        let row = clips::clip_for_sentence_where(language, &text, |row| options.allows_clip(row))
            .unwrap();
        let (source, clip, subtitles) =
            clip_presentation(pack, language, &row, posters, bundled, &mut tags);
        // Every sentence ships its recording: a Listening card cannot
        // be answered without it, and the Translate card shares the
        // same file, so there is nothing to save by streaming.
        let filename = format!("yap-sentence-{}.mp3", guid(course, "sentence", &text));
        bundled.push(AnkiBundledMedia {
            filename: filename.clone(),
            source: tts_source(language, &text, &challenge.audio.request.verification_hints),
        });
        let tts = filename;
        let include_listening = !matches!(options.card_types, AnkiCardTypes::Reading);
        let (masked_subtitles, masked_sentence) = include_listening
            .then(|| {
                let challenge = deck
                    .transcription_challenge_for_sentence(gram.gram, sentence)
                    .unwrap();
                let filename = format!("subs-{}-masked", row.clip_id);
                bundled.push(AnkiBundledMedia {
                    filename: filename.clone(),
                    source: AnkiMediaSource::Subtitles {
                        clip_id: row.clip_id,
                        sentence: text.clone(),
                        masked_sentence: Some(
                            language_utils::transcription_challenge::masked_sentence(
                                &challenge.parts,
                            ),
                        ),
                    },
                });
                (filename, masked_sentence_html(&challenge.parts))
            })
            .unzip();
        let glosses = sentence_glosses(
            &challenge.target_language_literals,
            &challenge.literal_gram_indices,
            &challenge.gram_definitions_for_lookup,
            course,
        );
        notes.push(AnkiNote::Sentence {
            guid: guid(course, "sentence", &text),
            note_id: id(course, "sentence-note", &text),
            card_id: id(course, "sentence-card", &text),
            sentence_html: sentence_html(
                pack,
                language,
                sentence,
                &challenge.target_language_literals,
                &challenge.literal_gram_indices,
            ),
            sentence: text,
            translation: challenge
                .native_translations
                .first()
                .cloned()
                .unwrap_or_default(),
            target_word: word.clone(),
            glosses,
            proper_nouns: yap_frontend_reducers::proper_noun_groups(
                &challenge.proper_noun_definitions,
            ),
            source,
            clip,
            tts,
            subtitles,
            masked_subtitles,
            masked_sentence,
            include_reading: !matches!(options.card_types, AnkiCardTypes::Listening),
            include_listening,
            tags,
        });
        used_sentences.insert(sentence);
    }

    fn plan(&self) -> Result<AnkiDeckPlan, Error> {
        let course = self.seed.context.course;
        let language = course.target_language;
        if self.used_sentences.len() < MIN_SENTENCES.min(self.size) {
            return Err(Error::new(too_few_sentences()));
        }
        let sentence_count = self.used_sentences.len() as u32;
        let word_count = self.used_words.len() as u32;
        let pack = &self.seed.context.language_pack;
        let everyday = |taught| {
            let written = KnownOrTaught {
                known: self.seed.get_comprehensible_written_grams(true),
                taught,
            };
            let listening = KnownOrTaught {
                known: self.seed.get_comprehensible_listening_grams(true),
                taught,
            };
            Deck::percent_known_in(
                pack.gram_frequencies.total_count.to_native(),
                pack.gram_frequencies
                    .resolved(pack)
                    .map(|(gram, frequency)| (gram, *frequency)),
                written,
                listening,
            )
            .percent_known
            .round()
        };
        let (before, after) = (everyday(&FxHashSet::default()), everyday(&self.taught));
        let finish_message =
            finish_message(before, after, &get_language_metadata(language).common_name);
        let taught_words = self
            .taught
            .iter()
            .map(|gram| TaggedGram {
                gram: pack
                    .gram_rodeo
                    .resolve(&gram.gram)
                    .resolve(&pack.string_rodeo),
                sense: gram.sense,
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Ok(AnkiDeckPlan {
            language,
            native_language: course.native_language,
            options: self.options.clone(),
            taught_words,
            sentences: self
                .used_sentences
                .union(&self.word_clip_sentences)
                .map(|s| pack.sentence_text(*s))
                .collect(),
            word_clip_sentences: self
                .word_clip_sentences
                .iter()
                .map(|s| pack.sentence_text(*s))
                .collect(),
            course_code: course.code(),
            deck_name: if course.native_language == Language::English {
                format!("Yap • {language}")
            } else {
                format!("Yap • {language} ({})", course.native_language)
            },
            deck_description: DECK_DESCRIPTION.into(),
            deck_id: id(course, "deck", ""),
            sentence_model_id: id(course, "sentence-model", ""),
            word_model_id: id(course, "word-model", ""),
            furigana: language_utils::readings::supports_readings(language),
            notes: self.notes.clone(),
            bundled: self.bundled.clone(),
            finish_message,
            stats: AnkiDeckStats {
                sentence_count,
                word_count,
                new_sentence_count: sentence_count - self.base_sentence_count as u32,
                new_card_count: card_count(&self.options, sentence_count, word_count)
                    - self.base_card_count,
                card_count: card_count(&self.options, sentence_count, word_count),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardIndicator;
    use language_utils::{
        Atom, Course, DictionaryEntry, Gram, GramVocabEntry, Heteronym, PartOfSpeech,
        ReadingGramFrequencyEntry as GramFrequencyEntry, SentenceGram, SentenceGrams, TaggedGram,
        TargetToNativeWord, Word, WordType, language_pack::LanguagePack,
    };
    use pack_builder::{ConsolidatedLanguageData, GramFrequencyList};
    use std::sync::Arc;
    use weapon::AppState;

    fn record_export(deck: &Deck, plan: AnkiDeckPlan, id: &str, seconds: i64) -> Deck {
        let state = Deck::process_event(
            deck.clone().into(),
            &deck.context,
            &weapon::data_model::Timestamped {
                event: deck.anki_deck_exported(plan, id.into()),
                timestamp: chrono::DateTime::from_timestamp(seconds, 0).unwrap(),
                timezone: chrono::FixedOffset::east_opt(0).unwrap(),
                within_device_events_index: 0,
            },
        );
        Deck::finalize(state, &deck.context)
    }

    fn note_guid(note: &AnkiNote) -> &str {
        match note {
            AnkiNote::Word { guid, .. } | AnkiNote::Sentence { guid, .. } => guid,
        }
    }

    #[test]
    fn anki_extension_preserves_base_and_adds_only_new_notes() {
        for word_cards in [true, false] {
            let deck = fixture();
            publish(&deck.context.language_pack, deck.context.course);
            let base = deck
                .plan_anki_deck(
                    AnkiDeckOptions {
                        word_cards,
                        ..options()
                    },
                    3,
                    1_700_000_000_000.0,
                )
                .unwrap();
            let deck = record_export(&deck, base.clone(), "base", 1_700_000_000);
            let view = deck.anki_export_view(None).latest_deck.unwrap();
            assert_eq!(view.card_count, base.stats.card_count);
            assert_eq!(view.sentence_count, base.stats.sentence_count);
            assert!(
                deck.start_anki_deck_extension("missing".into(), 10, 1_700_000_000_000.0)
                    .is_err()
            );
            for extra in [0, 10] {
                let planner = deck
                    .start_anki_deck_extension("base".into(), extra, 1_700_000_000_000.0)
                    .unwrap();
                let mut stepped = Vec::new();
                loop {
                    let step = planner.step();
                    stepped.extend(step.notes);
                    if step.done {
                        break;
                    }
                }
                let extended = planner.finish().unwrap();
                let base_guids: BTreeSet<_> = base.notes.iter().map(note_guid).collect();
                let prefix: BTreeSet<_> = extended.notes[..base.notes.len()]
                    .iter()
                    .map(note_guid)
                    .collect();
                assert_eq!(prefix, base_guids);
                let guids: BTreeSet<_> = extended.notes.iter().map(note_guid).collect();
                assert_eq!(guids.len(), extended.notes.len());
                assert_eq!(extended.stats.new_sentence_count, extra);
                assert_eq!(
                    extended.stats.sentence_count,
                    base.stats.sentence_count + extra
                );
                assert_eq!(
                    extended.stats.new_card_count,
                    extended.stats.card_count - base.stats.card_count
                );
                assert_eq!(
                    stepped.iter().map(note_guid).collect::<Vec<_>>(),
                    extended.notes.iter().map(note_guid).collect::<Vec<_>>()
                );
                assert!(
                    base.taught_words
                        .iter()
                        .all(|g| extended.taught_words.contains(g))
                );
                assert!(
                    base.sentences
                        .iter()
                        .all(|s| extended.sentences.contains(s))
                );
                if extra == 0 {
                    assert_eq!(guids, base_guids);
                }
                let base_words: BTreeSet<_> = base
                    .notes
                    .iter()
                    .filter_map(|n| match n {
                        AnkiNote::Word { word, .. } => Some(word),
                        _ => None,
                    })
                    .collect();
                assert!(extended.notes[base.notes.len()..].iter().all(|n| match n {
                    AnkiNote::Word { word, .. } => !base_words.contains(word),
                    _ => true,
                }));
            }
        }
    }

    #[test]
    fn anki_fold_keeps_latest_matching_course_without_activity() {
        let deck = fixture();
        publish(&deck.context.language_pack, deck.context.course);
        let plan = deck
            .plan_anki_deck(options(), 3, 1_700_000_000_000.0)
            .unwrap();
        let deck = record_export(&deck, plan.clone(), "first", 1_700_000_000);
        let deck = record_export(&deck, plan.clone(), "latest", 1_700_000_010);
        let deck = record_export(&deck, plan.clone(), "older", 1_700_000_005);
        for other_native in [true, false] {
            let mut other = plan.clone();
            if other_native {
                other.native_language = Language::English;
            } else {
                other.language = Language::French;
            }
            let deck = record_export(&deck, other, "other-course", 1_700_000_020);
            assert_eq!(deck.latest_anki_export.as_ref().unwrap().deck_id, "latest");
            assert_eq!(
                deck.latest_anki_export
                    .as_ref()
                    .unwrap()
                    .timestamp
                    .timestamp(),
                1_700_000_010
            );
            assert!(deck.stats.start_time.is_none());
            assert!(deck.stats.today.is_none());
            assert!(deck.stats.daily_streak.is_none());
            assert_eq!(deck.stats.total_reviews, 0);
            assert_eq!(deck.num_cards_added(), 0);
        }
    }

    fn options() -> AnkiDeckOptions {
        AnkiDeckOptions {
            card_types: AnkiCardTypes::Both,
            word_cards: true,
            explicit_clips: true,
        }
    }
    fn row(sentence: String, clip_id: String) -> clips::ClipRow {
        clips::ClipRow {
            sentence,
            clip_id,
            duration_ms: 1000,
            critical: clips::ClipCritical {
                start_ms: 0,
                end_ms: 1000,
            },
            content_ratings: None,
            clear_before_ms: None,
            clear_after_ms: None,
            pad_before_ms: None,
            pad_after_ms: None,
            aspect_ratio: None,
            lo_bytes: 0,
        }
    }
    #[test]
    fn anki_explicit_clip_filter_covers_index_notes_and_subtitles() {
        use language_utils::clip_content_ratings::{ContentRatingLevel, ContentRatings};
        let deck = fixture();
        let pack = &deck.context.language_pack;
        let language = deck.context.course.target_language;
        let ratings = |level| ContentRatings {
            profanity: level,
            horror: ContentRatingLevel::None,
            alcohol_drugs: ContentRatingLevel::None,
            sexual_nudity: ContentRatingLevel::None,
            violence_weapons: ContentRatingLevel::None,
        };
        let rows: Vec<_> = pack
            .sentence_keys()
            .flat_map(|sentence| {
                let text = pack.sentence_text(sentence);
                let make = |prefix, content_ratings| {
                    let mut row = row(text.clone(), format!("{prefix}-{text}"));
                    row.content_ratings = content_ratings;
                    row
                };
                [
                    make("a-explicit", Some(ratings(ContentRatingLevel::Intense))),
                    make("b-unrated", None),
                    make("c-mild", Some(ratings(ContentRatingLevel::Mild))),
                ]
            })
            .collect();
        // With only intense/unrated clips, no sentence enters the index.
        clips::publish_manifest(
            language,
            rows.iter()
                .filter(|row| !row.clip_id.starts_with("c-"))
                .cloned()
                .collect(),
        );
        let restricted = AnkiDeckOptions {
            explicit_clips: false,
            ..options()
        };
        let planner =
            AnkiDeckPlanner::new(&deck, restricted.clone(), 3, 1_700_000_000_000.0).unwrap();
        assert!(planner.state.borrow().unindexed.is_empty());
        let planner = AnkiDeckPlanner::new(&deck, options(), 3, 1_700_000_000_000.0).unwrap();
        assert_eq!(
            planner.state.borrow().unindexed.len(),
            pack.sentences.encoded_sentences.len()
        );
        // A safe alternate must win before preference selection, for every media path.
        clips::publish_manifest(language, rows);
        for explicit_clips in [false, true] {
            let expected = if explicit_clips {
                "a-explicit"
            } else {
                "c-mild"
            };
            let plan = deck
                .plan_anki_deck(
                    AnkiDeckOptions {
                        explicit_clips,
                        ..options()
                    },
                    3,
                    1_700_000_000_000.0,
                )
                .unwrap();
            let mut word_clips = 0;
            let mut sentence_clips = 0;
            let mut masked = 0;
            for note in &plan.notes {
                let clip = match note {
                    AnkiNote::Word {
                        clip: Some(clip), ..
                    } => {
                        word_clips += 1;
                        clip
                    }
                    AnkiNote::Sentence { clip, .. } => {
                        sentence_clips += 1;
                        clip
                    }
                    _ => continue,
                };
                assert!(clip.mp4.contains(expected), "{}", clip.mp4);
                assert!(clip.webm.contains(expected), "{}", clip.webm);
            }
            for media in &plan.bundled {
                if let AnkiMediaSource::Subtitles {
                    clip_id,
                    masked_sentence,
                    ..
                } = &media.source
                {
                    assert!(clip_id.starts_with(expected));
                    masked += usize::from(masked_sentence.is_some());
                }
            }
            assert!(word_clips > 0 && sentence_clips > 0 && masked > 0);
        }
    }

    fn fixture() -> Deck {
        fixture_with_prerequisites(false)
    }

    fn fixture_with_prerequisites(prerequisites: bool) -> Deck {
        fixture_with_data(prerequisites, "word00", |_| {})
    }

    fn fixture_with_data(
        prerequisites: bool,
        first_word: &str,
        edit: impl FnOnce(&mut ConsolidatedLanguageData),
    ) -> Deck {
        let course = Course {
            target_language: Language::English,
            native_language: Language::French,
        };
        let entries: Vec<_> = (0..64)
            .map(|i| {
                let text = if i == 0 {
                    first_word.to_owned()
                } else {
                    format!("word{i:02}")
                };
                TaggedGram {
                    gram: Gram(
                        text.split_whitespace()
                            .map(|text| {
                                Atom::Tok(Word {
                                    text: text.into(),
                                    word_type: WordType::Heteronym(Heteronym {
                                        word: text.into(),
                                        lemma: text.into(),
                                        pos: PartOfSpeech::Noun,
                                    }),
                                })
                            })
                            .collect(),
                    ),
                    sense: None,
                }
            })
            .collect();
        let sentences: Vec<_> = entries
            .iter()
            .flat_map(|gram| {
                [1, 2].map(|count| {
                    let grams = if prerequisites && count == 2 {
                        vec![entries[0].clone(), gram.clone()]
                    } else {
                        vec![gram.clone(); count]
                    };
                    let sentence = grams
                        .iter()
                        .map(|g| g.to_display_string(Language::English))
                        .collect::<Vec<_>>()
                        .join(" ");
                    (
                        sentence,
                        SentenceGrams {
                            grams: grams.into_iter().map(SentenceGram::Learnable).collect(),
                            capitalize_first: false,
                            multiword_terms: vec![],
                            low_confidence_multiword_terms: vec![],
                        },
                    )
                })
            })
            .collect();
        let mut data = ConsolidatedLanguageData {
            target_language_sentences: sentences.iter().map(|(text, _)| text.clone()).collect(),
            translations: sentences
                .iter()
                .map(|(text, _)| (text.clone(), vec![format!("translation {text}")]))
                .collect(),
            encoded_sentences: sentences
                .into_iter()
                .map(|(text, sentence)| {
                    (
                        text,
                        sentence.map(language_utils::ReadingTaggedGram::without_reading),
                    )
                })
                .collect(),
            gram_vocabulary: entries
                .iter()
                .map(|g| GramVocabEntry {
                    atoms: g.gram.clone(),
                    frequency: 100,
                })
                .collect(),
            gram_frequencies: GramFrequencyList {
                entries: entries
                    .iter()
                    .enumerate()
                    .map(|(i, g)| GramFrequencyEntry {
                        gram: language_utils::ReadingTaggedGram::without_reading(g.clone()),
                        count: 100 - i as u32,
                        direct_count: 100 - i as u32,
                        disambiguation_key: 0,
                    })
                    .collect(),
                total_count: 4384,
            },
            gram_dictionary: entries
                .iter()
                .map(|g| {
                    (
                        g.clone(),
                        DictionaryEntry {
                            target_language_word: g.to_display_string(Language::English),
                            definitions: vec![TargetToNativeWord {
                                native: "meaning".into(),
                                note: None,
                                note_is_curated: false,
                                example_sentence_target_language: String::new(),
                                example_sentence_native_language: String::new(),
                                cognate: false,
                                false_cognate: false,
                            }],
                            morphology: vec![],
                            taught_readings: vec![],
                            segments: vec![],
                        },
                    )
                })
                .collect(),
            ..Default::default()
        };
        edit(&mut data);
        let context = crate::Context {
            study_goal: None,
            language_pack: Arc::new(pack_builder::build(data, course, None)),
            course,
            timezone: chrono::FixedOffset::east_opt(0).unwrap(),
        };
        Deck::finalize(crate::DeckState::new(), &context)
    }
    fn publish(pack: &LanguagePack, course: Course) {
        let language = course.target_language;
        clips::publish_manifest(
            language,
            pack.sentence_keys()
                .map(|s| {
                    let text = pack.sentence_text(s);
                    let imdb = pack.source_of(s).movie_ids().next().unwrap_or("tt0000001");
                    row(
                        text.clone(),
                        format!("{imdb}-{}-0", guid(course, "sentence", &text)),
                    )
                })
                .collect(),
        );
    }
    #[test]
    fn anki_glosses_group_interleaved_literals_in_first_appearance_order() {
        let definition = |word: &str| {
            Some(GramDefinition::Dictionary(DictionaryEntry {
                target_language_word: word.into(),
                definitions: vec![TargetToNativeWord {
                    native: format!("meaning of {word}"),
                    note: None,
                    note_is_curated: false,
                    example_sentence_target_language: String::new(),
                    example_sentence_native_language: String::new(),
                    cognate: false,
                    false_cognate: false,
                }],
                morphology: vec![],
                taught_readings: vec![],
                segments: vec![],
            }))
        };
        let literals: Vec<_> = [
            ("take", language_utils::Whitespace::Space),
            ("it", language_utils::Whitespace::Space),
            ("off", language_utils::Whitespace::Space),
            ("!", language_utils::Whitespace::None),
        ]
        .into_iter()
        .map(|(text, whitespace)| Literal {
            word: Word {
                text: text.into(),
                word_type: WordType::Other(language_utils::OtherWord {
                    other_tag: if text == "!" {
                        language_utils::OtherWordType::Punct
                    } else {
                        language_utils::OtherWordType::X
                    },
                }),
            },
            whitespace,
        })
        .collect();
        let glosses = sentence_glosses(
            &literals,
            &[2, 0, 2, 1],
            &[definition("it"), None, definition("take off")],
            Course {
                target_language: Language::English,
                native_language: Language::French,
            },
        );
        assert_eq!(glosses.len(), 2);
        assert_eq!(glosses[0].text, "take off");
        assert_eq!(glosses[0].gloss.as_deref(), Some("meaning of take off"));
        assert_eq!(glosses[1].text, "it");
        assert_eq!(glosses[1].gloss.as_deref(), Some("meaning of it"));
        assert!(
            glosses[0]
                .url
                .as_ref()
                .unwrap()
                .ends_with(&format!("/{}/", dictionary_entry_slug("take off")))
        );
    }

    #[test]
    fn anki_subtitle_tracks_follow_card_types() {
        let deck = fixture();
        publish(&deck.context.language_pack, deck.context.course);
        for card_types in [
            AnkiCardTypes::Reading,
            AnkiCardTypes::Listening,
            AnkiCardTypes::Both,
        ] {
            let plan = deck
                .plan_anki_deck(
                    AnkiDeckOptions {
                        card_types,
                        word_cards: true,
                        explicit_clips: true,
                    },
                    3,
                    1_700_000_000_000.0,
                )
                .unwrap();
            let mut filenames = BTreeSet::new();
            assert!(
                plan.bundled
                    .iter()
                    .all(|media| filenames.insert(&media.filename))
            );
            for note in &plan.notes {
                let (subtitles, masked) = match note {
                    AnkiNote::Sentence {
                        subtitles,
                        masked_subtitles,
                        include_listening,
                        ..
                    } => {
                        assert_eq!(masked_subtitles.is_some(), *include_listening);
                        (subtitles, masked_subtitles.as_ref())
                    }
                    AnkiNote::Word {
                        subtitles, clip, ..
                    } => {
                        assert_eq!(subtitles.is_some(), clip.is_some());
                        let Some(subtitles) = subtitles else { continue };
                        (subtitles, None)
                    }
                };
                let plain = plan
                    .bundled
                    .iter()
                    .find(|media| &media.filename == subtitles)
                    .unwrap();
                let AnkiMediaSource::Subtitles {
                    clip_id,
                    masked_sentence: None,
                    ..
                } = &plain.source
                else {
                    panic!("verbatim subtitle track")
                };
                assert_eq!(*subtitles, format!("subs-{clip_id}"));
                if let Some(masked) = masked {
                    let media = plan
                        .bundled
                        .iter()
                        .find(|media| &media.filename == masked)
                        .unwrap();
                    assert_eq!(*masked, format!("subs-{clip_id}-masked"));
                    assert!(
                        matches!(&media.source, AnkiMediaSource::Subtitles { clip_id: id, masked_sentence: Some(text), .. } if id == clip_id && text.contains("____"))
                    );
                }
            }
        }
    }

    #[test]
    fn anki_plan_is_deterministic_and_does_not_change_seed() {
        let deck = fixture();
        publish(&deck.context.language_pack, deck.context.course);
        let a = deck
            .plan_anki_deck(options(), 55, 1_700_000_000_000.0)
            .unwrap();
        let b = deck
            .plan_anki_deck(options(), 55, 1_700_000_000_000.0)
            .unwrap();
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&b).unwrap()
        );
        assert_eq!(deck.num_cards_added(), 0);
        assert_eq!(deck.stats.total_reviews, 0);
        assert_eq!(a.stats.sentence_count, 55);
        assert_eq!(
            a.stats.word_count as usize,
            a.notes
                .iter()
                .filter(|n| matches!(n, AnkiNote::Word { .. }))
                .count()
        );
        assert_eq!(a.stats.card_count, 110 + a.stats.word_count);
        // A word clip keeps its own word recording, never an extra sentence fetch.
        assert_eq!(
            a.bundled
                .iter()
                .filter(|m| matches!(m.source, AnkiMediaSource::Tts { .. }))
                .count(),
            (55 + a.stats.word_count) as usize
        );
        assert_eq!(a.sentences.len(), (55 + a.stats.word_count) as usize);
        let mut clips = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut words = BTreeSet::new();
        for note in &a.notes {
            let (note_id, card_id, guid) = match note {
                AnkiNote::Word {
                    word,
                    audio,
                    clip,
                    note_id,
                    card_id,
                    guid,
                    ..
                } => {
                    assert!(words.insert(word.clone()));
                    assert!(clips.insert(clip.as_ref().unwrap().mp4.clone()));
                    let clip = clip.as_ref().unwrap();
                    assert!(clip.mp4.ends_with("/lo.mp4"));
                    assert_eq!(clip.webm, clip.mp4.replace("/lo.mp4", "/lo.webm"));
                    assert_eq!(clip.poster, clip.mp4.replace("/lo.mp4", "/poster.jpg"));
                    let entry = a.bundled.iter().find(|m| &m.filename == audio).unwrap();
                    assert_eq!(
                        audio,
                        &format!(
                            "yap-word-{}.mp3",
                            super::guid(deck.context.course, "word", word)
                        )
                    );
                    assert!(
                        matches!((&entry.source, tts_source(Language::English, word, &[])), (AnkiMediaSource::Tts { url, .. }, AnkiMediaSource::Tts { url: expected, .. }) if url == &expected)
                    );
                    (*note_id, *card_id, guid)
                }
                AnkiNote::Sentence {
                    sentence,
                    target_word,
                    clip,
                    tts,
                    note_id,
                    card_id,
                    guid,
                    glosses,
                    ..
                } => {
                    assert!(
                        words.contains(target_word),
                        "prerequisite precedes sentence"
                    );
                    assert_ne!(
                        sentence, target_word,
                        "bare clip already represented on word note"
                    );
                    assert!(clips.insert(clip.mp4.clone()));
                    assert!(clip.mp4.starts_with("https://clips.yap.town/eng/"));
                    assert!(clip.mp4.ends_with("/lo.mp4"));
                    assert_eq!(clip.webm, clip.mp4.replace("/lo.mp4", "/lo.webm"));
                    assert_eq!(clip.poster, clip.mp4.replace("/lo.mp4", "/poster.jpg"));
                    assert_eq!(glosses[0].gloss.as_deref(), Some("meaning"));
                    assert!(
                        glosses[0]
                            .url
                            .as_ref()
                            .unwrap()
                            .starts_with("https://yap.town/d/")
                    );
                    let entry = a.bundled.iter().find(|m| &m.filename == tts).unwrap();
                    assert!(
                        matches!(&entry.source, AnkiMediaSource::Tts { url, .. } if url.contains("language=English&text="))
                    );
                    assert!(ids.insert(*card_id + 1));
                    (*note_id, *card_id, guid)
                }
            };
            assert!(!guid.contains(['+', '/', '=']));
            for id in [note_id, card_id] {
                assert!(id > 0 && id < 1_i64 << 53);
                assert!(ids.insert(id));
            }
        }
        let reading = deck
            .plan_anki_deck(
                AnkiDeckOptions {
                    card_types: AnkiCardTypes::Reading,
                    word_cards: true,
                    explicit_clips: true,
                },
                55,
                1_700_000_000_000.0,
            )
            .unwrap();
        for (a, b) in a.notes.iter().zip(reading.notes) {
            if let (
                AnkiNote::Sentence {
                    guid: ga,
                    note_id: na,
                    card_id: ca,
                    ..
                },
                AnkiNote::Sentence {
                    guid: gb,
                    note_id: nb,
                    card_id: cb,
                    include_reading,
                    include_listening,
                    ..
                },
            ) = (a, b)
            {
                assert_eq!(ga, &gb);
                assert_eq!(*na, nb);
                assert_eq!(*ca, cb);
                assert!(include_reading);
                assert!(!include_listening);
            }
        }
    }
    #[test]
    fn anki_spelling_frequency_combines_senses() {
        let deck = fixture_with_data(false, "word00", |data| {
            let mut entry = data.gram_frequencies.entries[63].clone();
            entry.count = 70;
            for n in [1, 2] {
                entry.gram.sense.sense = std::num::NonZeroU32::new(n);
                data.gram_frequencies.entries.push(entry.clone());
            }
        });
        let pack = &deck.context.language_pack;
        let sense = pack
            .gram_frequencies
            .resolved(pack)
            .map(|(gram, _)| *gram)
            .find(|gram| gram.sense.sense == std::num::NonZeroU32::new(2))
            .unwrap();
        let ranks = spelling_frequency_ranks(pack, Language::English);
        assert_eq!(ranks.len(), 64);
        assert_eq!(ranks["word63"], 0);
        assert_eq!(ranks["word00"], 1);
        assert_eq!(frequency_band(None), "unknown");
        assert_eq!(frequency_band(Some(10000)), "rare");
        let note = word_note(
            pack,
            deck.context.course,
            sense.sense,
            "word63",
            ranks.get("word63").copied(),
            &mut vec![],
        );
        assert!(
            matches!(note, AnkiNote::Word { tags, .. } if tags.contains(&"yap::frequency::top-100".into()))
        );
    }

    #[test]
    fn anki_prerequisites_find_exact_bare_clips_without_spending_sentence_budget() {
        assert_prerequisite_clip(fixture_with_prerequisites(true), "word00", true);
    }

    #[test]
    fn anki_word_clips_ignore_punctuation_and_capitalization_but_not_extra_words() {
        for (prefix, suffix, tag, capitalize) in [
            ("", "!", OtherWordType::Punct, false),
            ("", "!", OtherWordType::Punct, true),
            ("¿", "?", OtherWordType::Punct, false),
            ("! ", "", OtherWordType::Punct, false),
            ("", " Alice", OtherWordType::Propn, false),
            ("", " again", OtherWordType::X, false),
        ] {
            let text = format!(
                "{prefix}{}{suffix}",
                if capitalize { "Word00" } else { "word00" }
            );
            let deck = fixture_with_data(true, "word00", |data| {
                let encoded = &mut data.encoded_sentences[0].1;
                for (position, text) in [(1, suffix), (0, prefix)] {
                    if text.is_empty() {
                        continue;
                    }
                    let gram = Gram(vec![Atom::Tok(Word {
                        text: text.trim().into(),
                        word_type: WordType::Other(OtherWord { other_tag: tag }),
                    })]);
                    data.gram_vocabulary.push(GramVocabEntry {
                        atoms: gram.clone(),
                        frequency: 100,
                    });
                    encoded.grams.insert(
                        position,
                        SentenceGram::Obvious(language_utils::ReadingTaggedGram::without_reading(
                            TaggedGram { gram, sense: None },
                        )),
                    );
                }
                encoded.capitalize_first = capitalize;
                data.encoded_sentences[0].0 = text.clone();
                data.target_language_sentences[0] = text.clone();
                data.translations[0].0 = text.clone();
            });
            assert_prerequisite_clip(deck, &text, tag == OtherWordType::Punct);
        }
    }

    #[test]
    fn anki_word_clips_preserve_multi_token_grams() {
        let deck = fixture_with_data(true, "word00 part", |_| {});
        assert_prerequisite_clip(deck, "word00 part", true);
    }

    #[test]
    fn anki_selected_word_clip_retries_for_a_distinct_sentence_clip() {
        let text = "Word00";
        let deck = fixture_with_data(true, "word00", |data| {
            let mut encoded = data.encoded_sentences[0].1.clone();
            encoded.capitalize_first = true;
            data.encoded_sentences.push((text.into(), encoded));
            data.target_language_sentences.push(text.into());
            data.translations.push((text.into(), vec!["a word".into()]));
        });
        publish(&deck.context.language_pack, deck.context.course);
        let planner = AnkiDeckPlanner::new(&deck, options(), 1, 1_700_000_000_000.0).unwrap();
        {
            let mut state = planner.state.borrow_mut();
            while !state.unindexed.is_empty() || state.simulation.is_none() {
                state.advance();
            }
            let pack = &deck.context.language_pack;
            let target = *pack.reading_gram(*pack.gram_frequencies.entries.get_index(0).unwrap().0);
            let clip = pack.sentence_key(text).unwrap();
            let other = pack.sentence_key("word00").unwrap();
            // The chosen sentence wins even when another matching clip is first
            // in the index. That distinct clip may still become a sentence note.
            state
                .clip_sentences_of
                .insert(target.sense, vec![other, clip]);
            state.choose_sentence(target.sense);
            assert!(state.used_sentences.is_empty());
            assert!(state.word_clip_sentences.contains(&clip));
            assert!(state.still_pending.contains(&target.sense));
            state.choose_sentence(target.sense);
            assert_eq!(state.used_sentences.len(), 1);
            assert!(state.used_sentences.contains(&other));
            assert!(!state.used_sentences.contains(&clip));
            state.done = true;
        }
        let plan = planner.finish().unwrap();
        assert_eq!(plan.stats.sentence_count, 1);
        assert_eq!(plan.stats.word_count, 1);
        assert_eq!(plan.sentences.len(), 2);
    }

    #[test]
    fn anki_bare_sentence_notes_keep_their_kind_when_rebuilt() {
        let deck = fixture_with_data(false, "word00", |data| {
            let mut encoded = data.encoded_sentences[0].1.clone();
            encoded.capitalize_first = true;
            data.encoded_sentences.push(("Word00".into(), encoded));
            data.target_language_sentences.push("Word00".into());
            data.translations
                .push(("Word00".into(), vec!["a word".into()]));
        });
        publish(&deck.context.language_pack, deck.context.course);
        let planner = AnkiDeckPlanner::new(&deck, options(), 1, 1_700_000_000_000.0).unwrap();
        {
            let mut state = planner.state.borrow_mut();
            while !state.unindexed.is_empty() {
                state.index_sentences();
            }
            let pack = &deck.context.language_pack;
            let target = *pack.reading_gram(*pack.gram_frequencies.entries.get_index(0).unwrap().0);
            // The word clip sorts AFTER its bare sentence note on rebuild. A
            // heuristic would steal the sentence note's clip for the word.
            for text in ["word00", "Word00"] {
                let sentence = pack.sentence_key(text).unwrap();
                let challenge = deck
                    .translation_challenge_for_sentence(target.sense, sentence)
                    .unwrap();
                state.emit_sentence(target.sense, sentence, challenge, false);
            }
            state.done = true;
        }
        let plan = planner.finish().unwrap();
        assert_eq!(plan.word_clip_sentences, ["word00"]);
        assert_eq!(plan.stats.sentence_count, 1);
        let deck = record_export(&deck, plan.clone(), "bare", 1_700_000_000);
        let view = deck.anki_export_view(None).latest_deck.unwrap();
        assert_eq!(view.sentence_count, plan.stats.sentence_count);
        assert_eq!(view.word_count, plan.stats.word_count);
        assert_eq!(view.card_count, plan.stats.card_count);
        assert_eq!(view.extension_choices[2].label, "+1,000");
        let rebuild = deck
            .start_anki_deck_extension("bare".into(), 0, 1_700_000_000_000.0)
            .unwrap();
        while !rebuild.step().done {}
        let rebuilt = rebuild.finish().unwrap();
        assert_eq!(rebuilt.word_clip_sentences, plan.word_clip_sentences);
        assert_eq!(rebuilt.stats.sentence_count, plan.stats.sentence_count);
        assert_eq!(rebuilt.stats.card_count, plan.stats.card_count);
        assert_eq!(
            rebuilt.notes.iter().map(note_guid).collect::<BTreeSet<_>>(),
            plan.notes.iter().map(note_guid).collect::<BTreeSet<_>>()
        );
        assert!(rebuilt.notes.iter().any(
            |note| matches!(note, AnkiNote::Sentence { sentence, .. } if sentence == "Word00")
        ));
        // Legacy events still have a best-effort view instead of assuming the
        // newly added field existed in their JSON.
        let mut legacy = deck;
        legacy
            .latest_anki_export
            .as_mut()
            .unwrap()
            .word_clip_sentences = None;
        assert_eq!(
            legacy
                .anki_export_view(None)
                .latest_deck
                .unwrap()
                .sentence_count,
            0
        );
    }

    #[test]
    fn anki_export_age_under_a_minute_is_just_now() {
        for elapsed in [0.0, 1_000.0, 59_999.0] {
            assert_eq!(anki_export_relative_time(0.0, elapsed), "just now");
        }
        assert_eq!(anki_export_relative_time(0.0, 60_000.0), "1 minute ago");
    }

    fn assert_prerequisite_clip(deck: Deck, clip_text: &str, expected: bool) {
        let pack = &deck.context.language_pack;
        let prerequisite =
            pack.reading_gram(*pack.gram_frequencies.entries.get_index(0).unwrap().0);
        let prerequisite_word = pack
            .resolve_gram(&prerequisite.sense.gram)
            .to_display_string(Language::English);
        publish(pack, deck.context.course);
        let planner = AnkiDeckPlanner::new(&deck, options(), 1, 1_700_000_000_000.0).unwrap();
        {
            let mut state = planner.state.borrow_mut();
            while !state.unindexed.is_empty() || state.simulation.is_none() {
                state.advance();
            }
            let target = *pack.reading_gram(*pack.gram_frequencies.entries.get_index(1).unwrap().0);
            let sentence = pack
                .sentence_key(&format!("{prerequisite_word} word01"))
                .unwrap();
            // The target has only a multiword clip; its prerequisite still
            // finds its own exact-word clip through the prerequisite's index.
            let target_rank = pack.written_ease_order.rank(&target).unwrap();
            state
                .clip_sentence_ranks
                .insert(sentence, vec![target_rank]);
            state.clip_sentences_of.insert(target.sense, vec![sentence]);
            state.choose_sentence(target.sense);
            assert_eq!(state.used_sentences.len(), 1, "{clip_text}");
            assert_eq!(
                state.word_clip_sentences.len(),
                usize::from(expected),
                "{clip_text}"
            );
            state.done = true;
        }
        let plan = planner.finish().unwrap();
        assert_eq!(plan.stats.sentence_count, 1);
        assert_eq!(plan.stats.word_count, 2);
        assert_eq!(plan.stats.card_count, 4);
        assert_eq!(plan.sentences.len(), 1 + usize::from(expected));
        assert_eq!(plan.sentences.contains(&clip_text.into()), expected);
        for note in &plan.notes {
            if let AnkiNote::Word {
                word, audio, clip, ..
            } = note
            {
                assert_eq!(clip.is_some(), expected && word == &prerequisite_word);
                assert_eq!(
                    audio,
                    &format!("yap-word-{}.mp3", guid(deck.context.course, "word", word))
                );
            }
        }
        assert_eq!(
            plan.bundled
                .iter()
                .filter(|m| matches!(m.source, AnkiMediaSource::Tts { .. }))
                .count(),
            3
        );
    }

    #[test]
    fn finish_message_only_for_real_gains() {
        assert_eq!(finish_message(90.0, 92.0, "French"), None);
        assert_eq!(
            finish_message(0.0, 24.0, "French").as_deref(),
            Some(
                "Once you finish this deck, you'll understand 24% of everyday French, up from 0%."
            )
        );
    }

    #[test]
    fn anki_notes_are_tagged() {
        assert_eq!(
            tag_segment("Star Wars: Episode  IV::X 1977"),
            "Star_Wars:_Episode_IV:X_1977"
        );
        let deck = fixture();
        publish(&deck.context.language_pack, deck.context.course);
        let plan = deck
            .plan_anki_deck(options(), 55, 1_700_000_000_000.0)
            .unwrap();
        for note in &plan.notes {
            let (tags, kind) = match note {
                AnkiNote::Sentence { tags, .. } => (tags, "yap::sentence"),
                AnkiNote::Word { tags, .. } => (tags, "yap::word"),
            };
            assert!(
                tags.iter().all(|tag| !tag.contains(char::is_whitespace)),
                "{tags:?}"
            );
            assert!(tags.contains(&"yap::eng-fra".into()), "{tags:?}");
            assert!(tags.contains(&kind.into()), "{tags:?}");
            let specific = match note {
                AnkiNote::Sentence {
                    source: Some(_), ..
                } => "yap::film::",
                AnkiNote::Sentence {
                    source: None, tags, ..
                } => {
                    assert!(!tags.iter().any(|tag| tag.starts_with("yap::film::")));
                    continue;
                }
                AnkiNote::Word { .. } => "yap::frequency::",
            };
            assert!(tags.iter().any(|tag| tag.starts_with(specific)), "{tags:?}");
        }
    }

    #[test]
    fn anki_without_word_cards_has_only_sentences() {
        let deck = fixture();
        publish(&deck.context.language_pack, deck.context.course);
        let plan = deck
            .plan_anki_deck(
                AnkiDeckOptions {
                    word_cards: false,
                    ..options()
                },
                55,
                1_700_000_000_000.0,
            )
            .unwrap();
        assert!(
            !plan.taught_words.is_empty(),
            "sentences still teach words without word notes"
        );
        let sentences: BTreeSet<_> = plan
            .notes
            .iter()
            .filter_map(|note| match note {
                AnkiNote::Sentence { sentence, .. } => Some(sentence.clone()),
                AnkiNote::Word { .. } => None,
            })
            .collect();
        assert_eq!(
            plan.sentences.iter().cloned().collect::<BTreeSet<_>>(),
            sentences
        );
        let exported =
            deck.anki_deck_exported(plan.clone(), "70270b11-a563-4f91-baa5-f2f5cc28c331".into());
        let before: crate::DeckState = deck.clone().into();
        let mut after = Deck::process_event(
            before.clone(),
            &deck.context,
            &weapon::data_model::Timestamped {
                event: exported,
                timestamp: chrono::DateTime::from_timestamp(1_700_000_000, 0).unwrap(),
                timezone: chrono::FixedOffset::east_opt(0).unwrap(),
                within_device_events_index: 0,
            },
        );
        assert!(after.latest_anki_export.take().is_some());
        assert_eq!(
            format!("{before:?}"),
            format!("{after:?}"),
            "export must not change any learning state"
        );
        assert!(plan.stats.sentence_count > 0);
        assert_eq!(plan.stats.word_count, 0);
        assert!(
            plan.notes
                .iter()
                .all(|note| matches!(note, AnkiNote::Sentence { .. }))
        );
    }

    #[test]
    fn anki_steps_preserve_note_order_and_plan() {
        let deck = fixture();
        publish(&deck.context.language_pack, deck.context.course);
        let planner = AnkiDeckPlanner::new(&deck, options(), 55, 1_700_000_000_000.0).unwrap();
        assert!(planner.finish().is_err());
        let mut notes = Vec::new();
        let mut chosen = 0;
        loop {
            let step = planner.step();
            assert_eq!(step.target_size, 55);
            assert!(step.sentences_chosen >= chosen);
            assert!(step.sentences_chosen <= chosen + 1);
            chosen = step.sentences_chosen;
            notes.extend(step.notes);
            if step.done {
                break;
            }
        }
        let plan = planner.finish().unwrap();
        assert_eq!(
            serde_json::to_value(notes).unwrap(),
            serde_json::to_value(&plan.notes).unwrap()
        );
        let done = planner.step();
        assert!(done.done);
        assert!(done.notes.is_empty());
        assert_eq!(done.sentences_chosen, 55);
        assert_eq!(deck.num_cards_added(), 0);
    }

    #[test]
    fn anki_deck_with_too_few_clips_is_an_error() {
        let deck = fixture();
        let pack = &deck.context.language_pack;
        clips::publish_manifest(
            Language::English,
            pack.sentence_keys()
                .take(20)
                .map(|s| {
                    let text = pack.sentence_text(s);
                    row(text, format!("tt0000001-{}-0", s.into_inner()))
                })
                .collect(),
        );
        let error = deck
            .plan_anki_deck(options(), 55, 1_700_000_000_000.0)
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "Too few movie clips fit what you know right now to make a good deck."
        );
    }

    #[tokio::test]
    async fn anki_errors_and_view() {
        let deck = fixture();
        // A different language has no manifest in this test's thread-local mirror.
        assert!(!deck.anki_export_view(None).clips_loaded);
        assert!(
            deck.plan_anki_deck(options(), 1, 1_700_000_000_000.0)
                .is_err()
        );
        clips::publish_manifest(Language::English, vec![]);
        assert!(deck.anki_export_view(None).clips_loaded);
        assert_eq!(deck.anki_export_view(None).clip_sentence_count, 0);
        assert!(deck.anki_export_view(None).needs_placement);
        assert!(deck.anki_export_view(Some(false)).needs_placement);
        assert!(!deck.anki_export_view(Some(true)).needs_placement);
        assert!(
            deck.plan_anki_deck(options(), 1, 1_700_000_000_000.0)
                .is_err()
        );
        assert!(
            deck.anki_bundled_media(AnkiMediaSource::HumanAudio {
                text: "not-media".into()
            })
            .await
            .is_none()
        );
    }
    #[test]
    fn anki_tts_normalizes_and_preserves_hint_order() {
        let hints = ["Élodie".into(), "Paris".into(), "Élodie".into()];
        let AnkiMediaSource::Tts { cached, url } =
            tts_source(Language::French, "E\u{301}lodie & Paris?", &hints)
        else {
            unreachable!()
        };
        // The keys the app's own fetches use, so its clips are found directly.
        let app = TtsRequest::plain(Language::French, "Élodie & Paris?", hints.to_vec());
        assert_eq!(
            cached[0],
            tts_cache_url(&tts_cache_filename(&app, &TtsProvider::Gemini))
        );
        assert!(url.ends_with("language=French&text=%C3%89lodie%20%26%20Paris%3F&hint=%C3%89lodie&hint=Paris&hint=%C3%89lodie"));
    }
    #[test]
    fn anki_missing_movie_keeps_sentence_without_credit_or_film_tag() {
        let deck = fixture();
        assert!(deck.context.language_pack.sentences.movies.is_empty());
        publish(&deck.context.language_pack, deck.context.course);
        let plan = deck
            .plan_anki_deck(options(), 3, 1_700_000_000_000.0)
            .unwrap();
        let mut count = 0;
        for note in &plan.notes {
            if let AnkiNote::Sentence {
                source, tags, clip, ..
            } = note
            {
                count += 1;
                assert!(source.is_none());
                assert!(!tags.iter().any(|tag| tag.starts_with("yap::film::")));
                assert!(!clip.mp4.is_empty());
            }
        }
        assert!(count > 0);
        assert!(
            !plan
                .bundled
                .iter()
                .any(|media| matches!(media.source, AnkiMediaSource::Poster { .. }))
        );
    }

    #[tokio::test]
    async fn anki_bundled_human_audio_and_poster() {
        let deck = fixture_with_data(false, "word00", |data| {
            data.human_audio.insert(
                language_utils::VoiceActor {
                    name: "Fixture actor".into(),
                    compensation: language_utils::Compensation::Volunteer,
                },
                [(
                    "word00".into(),
                    language_utils::Audio {
                        bytes: b"ID3fixture".to_vec(),
                    },
                )]
                .into_iter()
                .collect(),
            );
            data.movies.insert(
                "tt0000001".into(),
                language_utils::MovieMetadata {
                    id: "tt0000001".into(),
                    title: "Fixture movie".into(),
                    year: Some(2026),
                    original_language: Some("en".into()),
                    rotten_tomatoes_score: None,
                    variety: None,
                    poster_bytes: Some(vec![1, 2, 3]),
                },
            );
        });
        human_audio::register(Language::English, &deck.context.language_pack);
        publish(&deck.context.language_pack, deck.context.course);
        let plan = deck
            .plan_anki_deck(options(), 3, 1_700_000_000_000.0)
            .unwrap();
        assert_eq!(
            plan.bundled
                .iter()
                .filter(|m| m.filename.starts_with("yap-poster-"))
                .count(),
            1
        );
        let filename = human_filename(deck.context.course, "word00");
        assert!(plan.notes.iter().any(|note| matches!(note, AnkiNote::Word { word, audio, .. } if word == "word00" && audio == &filename)));
        assert!(plan.bundled.iter().any(|m| m.filename == filename
            && matches!(&m.source, AnkiMediaSource::HumanAudio { text } if text == "word00")));
        assert_eq!(
            deck.anki_bundled_media(AnkiMediaSource::HumanAudio {
                text: "word00".into()
            })
            .await,
            Some(b"ID3fixture".to_vec())
        );
        assert_eq!(
            deck.anki_bundled_media(AnkiMediaSource::Poster {
                imdb_id: "tt0000001".into()
            })
            .await,
            Some(vec![1, 2, 3])
        );
        assert!(plan.notes.iter().any(|note| matches!(note, AnkiNote::Sentence { source, .. } if source.as_ref().is_some_and(|source| source.title == "Fixture movie" && source.year == Some(2026)))));
    }

    #[test]
    fn anki_advanced_means_all_available_not_all_unfiltered_words() {
        // The corpus denominator includes grams outside this pack's teachable inventory.
        let mut deck = fixture_with_data(false, "word00", |data| {
            data.gram_frequencies.total_count = 1_000_000
        });
        let mut state = crate::DeckState::new();
        for gram in deck
            .context
            .language_pack
            .gram_frequencies
            .resolved(&deck.context.language_pack)
            .map(|(gram, _)| gram)
        {
            for indicator in [
                CardIndicator::WrittenGram { gram: gram.sense },
                CardIndicator::ListeningGram {
                    gram: gram.sense.gram,
                },
            ] {
                state.cards.insert(
                    &deck.context,
                    indicator,
                    crate::CardData::Added {
                        fsrs_card: rs_fsrs::Card::new(chrono::Utc::now()),
                    },
                );
            }
        }
        deck = Deck::finalize(state, &deck.context);
        assert!(deck.get_percent_of_words_known() < 1.0);
        assert!(deck.anki_export_view(None).too_advanced);
        assert!(deck.anki_export_view(None).too_advanced_message.is_some());
    }

    fn assert_comprehensible_matches_brute_force(deck: &Deck) {
        let pack = &deck.context.language_pack;
        for planned in [false, true] {
            let written = deck.get_comprehensible_written_grams(planned);
            let listening = deck.get_comprehensible_listening_grams(planned);
            let bits = written.rank_bitset();
            let mut expected_written = BTreeSet::new();
            let mut expected_listening = BTreeSet::new();
            for gram in pack.gram_frequencies.resolved(pack).map(|(gram, _)| gram) {
                assert_eq!(
                    bits.contains(pack.written_ease_order.rank(gram).unwrap()),
                    written.contains(gram)
                );
                for (indicator, expected, actual) in [
                    (
                        crate::CardIndicator::WrittenGram { gram: gram.sense },
                        &mut expected_written,
                        written.contains(gram),
                    ),
                    (
                        crate::CardIndicator::ListeningGram {
                            gram: gram.sense.gram,
                        },
                        &mut expected_listening,
                        listening.contains(gram),
                    ),
                ] {
                    let known = deck.context.is_comprehensible(
                        &indicator,
                        deck.cards.get(&indicator),
                        &deck.regressions,
                        planned,
                    );
                    assert_eq!(actual, known, "{indicator:?}, planned={planned}");
                    if known {
                        expected.insert(*gram);
                    }
                }
            }
            let written_items: Vec<_> = written.iter().collect();
            let listening_items: Vec<_> = listening.iter().collect();
            assert_eq!(
                written_items.len(),
                expected_written.len(),
                "no duplicate written entries"
            );
            assert_eq!(
                listening_items.len(),
                expected_listening.len(),
                "no duplicate listening senses"
            );
            assert_eq!(
                written_items.into_iter().collect::<BTreeSet<_>>(),
                expected_written
            );
            assert_eq!(
                listening_items.into_iter().collect::<BTreeSet<_>>(),
                expected_listening
            );
        }
    }

    fn exercise_comprehensibility(deck: Deck) {
        use crate::{CardData, CardIndicator, DeckState, PlacementTest};
        use lasso::Key;

        // No regression means no predictions, not an all-known prefix.
        assert!(deck.regressions.target_language_regression.is_none());
        assert!(deck.regressions.listening_regression.is_none());
        assert_comprehensible_matches_brute_force(&deck);
        let pack = &deck.context.language_pack;
        let order: Vec<_> = pack.written_ease_order.iter_from(0).collect();
        let mut state = DeckState::new();
        let mut placement = PlacementTest {
            known_words: vec![],
            unknown_words: vec![],
        };
        for (i, gram) in order.iter().enumerate().step_by((order.len() / 100).max(1)) {
            let text = pack
                .resolve_gram(&gram.sense.gram)
                .to_display_string(deck.context.course.target_language);
            if i < order.len() / 2 {
                placement.known_words.push(text);
            } else {
                placement.unknown_words.push(text);
            }
        }
        // The synthetic Anki fixture has no NLP word lookup. Reviewed cards
        // also train the real finalize path directly from their gram eases.
        for (i, gram) in order.iter().enumerate().step_by(3) {
            let mut fsrs_card = rs_fsrs::Card::new(chrono::Utc::now());
            fsrs_card.state = rs_fsrs::State::Review;
            fsrs_card.early_lapses = i32::from(i >= order.len() / 2);
            let card = CardData::Added { fsrs_card };
            state.cards.insert(
                &deck.context,
                CardIndicator::WrittenGram { gram: gram.sense },
                card.clone(),
            );
            state.cards.insert(
                &deck.context,
                CardIndicator::ListeningGram {
                    gram: gram.sense.gram,
                },
                card,
            );
        }
        state.placement_test_results = Some(placement);
        let predicted = Deck::finalize(state.clone(), &deck.context);
        assert_comprehensible_matches_brute_force(&predicted);
        assert!(
            predicted
                .get_comprehensible_written_grams(false)
                .iter()
                .any(|gram| !predicted
                    .cards
                    .contains_key(&CardIndicator::WrittenGram { gram: gram.sense })),
            "exercise a nonempty prediction prefix"
        );
        assert!(
            predicted
                .get_comprehensible_listening_grams(false)
                .iter()
                .any(
                    |gram| !predicted.cards.contains_key(&CardIndicator::ListeningGram {
                        gram: gram.sense.gram
                    })
                )
        );
        let regression = predicted
            .regressions
            .target_language_regression
            .as_ref()
            .unwrap();
        let probabilities: Vec<_> = order
            .iter()
            .map(|gram| {
                let rank = pack.written_ease_order.rank(gram).unwrap();
                regression
                    .interpolate(pack.written_ease_order.ease_at(rank).unwrap())
                    .unwrap()
            })
            .collect();
        for pair in probabilities.windows(2) {
            // f32 box integration can introduce rounding at the last bit.
            assert!(
                pair[0] + 1e-6 >= pair[1],
                "nonmonotone interpolation: {pair:?}"
            );
        }

        // Every FSRS state, both Added and Ghost, at both ends of the ease order.
        // In particular a present New/Ghost card overrides a positive prediction.
        for (i, gram) in order
            .iter()
            .take(8)
            .chain(order.iter().rev().take(8))
            .enumerate()
        {
            let mut fsrs_card = rs_fsrs::Card::new(chrono::Utc::now());
            fsrs_card.state = [
                rs_fsrs::State::New,
                rs_fsrs::State::Learning,
                rs_fsrs::State::Relearning,
                rs_fsrs::State::Review,
            ][i % 4];
            let card = if i % 8 < 4 {
                CardData::Added { fsrs_card }
            } else {
                CardData::Ghost { fsrs_card }
            };
            state.cards.insert(
                &deck.context,
                CardIndicator::WrittenGram { gram: gram.sense },
                card.clone(),
            );
            state.cards.insert(
                &deck.context,
                CardIndicator::ListeningGram {
                    gram: gram.sense.gram,
                },
                card,
            );
        }
        let absent = TaggedGram {
            gram: language_utils::SpurGram::try_from_usize(1_000_000).unwrap(),
            sense: None,
        };
        let stale_sense = TaggedGram {
            gram: order[0].sense.gram,
            sense: std::num::NonZeroU32::new(u32::MAX),
        };
        for indicator in [
            CardIndicator::WrittenGram { gram: absent },
            CardIndicator::ListeningGram { gram: absent.gram },
            CardIndicator::WrittenGram { gram: stale_sense },
            CardIndicator::LetterPronunciation {
                pattern: lasso::Spur::try_from_usize(1_000_000).unwrap(),
                position: language_utils::PatternPosition::Anywhere,
            },
        ] {
            state.cards.insert(
                &deck.context,
                indicator,
                CardData::Added {
                    fsrs_card: rs_fsrs::Card::new(chrono::Utc::now()),
                },
            );
        }
        let deck = Deck::finalize(state, &deck.context);
        assert_comprehensible_matches_brute_force(&deck);
        for planned in [false, true] {
            for absent in [absent, stale_sense] {
                assert!(
                    !deck
                        .get_comprehensible_written_grams(planned)
                        .contains(&language_utils::ReadingTaggedGram::without_reading(absent))
                );
                assert!(
                    !deck
                        .get_comprehensible_listening_grams(planned)
                        .contains(&language_utils::ReadingTaggedGram::without_reading(absent))
                );
            }
        }
    }

    #[test]
    fn comprehensible_prediction_threshold_is_inclusive() {
        use isotonic::{Direction, Point, SmoothRegression, UnitWeight};
        let mut deck = fixture();
        for probability in [0.0, 0.799, 0.80, 1.0] {
            let points =
                [-10.0, 20.0].map(|ease| Point::new_with_weight(ease, probability, UnitWeight));
            let regression = SmoothRegression::new(&points, Direction::Ascending, 1.0);
            deck.regressions = crate::Regressions {
                target_language_regression: Some(regression.clone()),
                listening_regression: Some(regression),
            };
            deck.comprehensible = crate::CachedComprehensibleGrams::new(
                &deck.context.language_pack,
                &deck.regressions,
            );
            assert_comprehensible_matches_brute_force(&deck);
            let expected = if probability >= 0.80 {
                deck.context.language_pack.gram_frequencies.entries.len()
            } else {
                0
            };
            for planned in [false, true] {
                assert_eq!(
                    deck.get_comprehensible_written_grams(planned)
                        .iter()
                        .count(),
                    expected
                );
                assert_eq!(
                    deck.get_comprehensible_listening_grams(planned)
                        .iter()
                        .count(),
                    expected
                );
            }
        }
    }

    #[test]
    fn comprehensible_views_match_synthetic_anki_pack() {
        // Build the broad ease range and tied senses through the generator,
        // which now stores the indices instead of rebuilding them on load.
        let deck = fixture_with_data(false, "word00", |data| {
            for entry in &mut data.gram_frequencies.entries {
                entry.count = (entry.count as f32 / 10.0).exp() as u32;
                entry.direct_count = entry.count;
            }
            let mut entry = data.gram_frequencies.entries[0].clone();
            entry.count *= 2;
            entry.direct_count = entry.count;
            for sense in [1, 2] {
                entry.gram.sense.sense = std::num::NonZeroU32::new(sense);
                data.gram_frequencies.entries.push(entry.clone());
            }
            data.gram_frequencies.total_count = data
                .gram_frequencies
                .entries
                .iter()
                .map(|entry| u64::from(entry.count))
                .sum();
        });
        exercise_comprehensibility(deck);
    }

    #[test]
    #[should_panic(expected = "must have a nonempty translation")]
    fn shipped_sentence_requires_translation() {
        fixture_with_data(false, "word00", |data| data.translations.clear());
    }

    #[test]
    #[should_panic(expected = "Encoded gram has no written-ease rank")]
    fn shipped_sentence_requires_exact_reading_frequency() {
        fixture_with_data(false, "word00", |data| {
            if let SentenceGram::Learnable(gram) = &mut data.encoded_sentences[0].1.grams[0] {
                gram.reading = Some("unlisted reading".into());
            }
        });
    }

    #[test]
    fn reading_predictions_and_sense_overrides_agree_everywhere() {
        use crate::comprehensible::CachedComprehensibleGrams;
        use isotonic::{Direction, Point, SmoothRegression};
        let deck = fixture_with_data(false, "word00", |data| {
            let sense = data.gram_frequencies.entries[0].gram.sense.clone();
            data.gram_frequencies.entries[0].gram.reading = Some("common".into());
            let mut rare = data.gram_frequencies.entries[0].clone();
            rare.gram.reading = Some("rare".into());
            rare.count = 10;
            rare.direct_count = 10;
            data.gram_frequencies.entries.push(rare);
            let mut sibling = data.gram_frequencies.entries[0].clone();
            sibling.gram.sense.sense = std::num::NonZeroU32::new(2);
            data.gram_frequencies.entries.push(sibling);
            for (text, sentence) in &mut data.encoded_sentences {
                for (index, gram) in sentence.grams.iter_mut().enumerate() {
                    if let SentenceGram::Learnable(gram) = gram
                        && gram.sense == sense
                    {
                        gram.reading = Some(
                            if text == "word00 word00" && index == 1 {
                                "rare"
                            } else {
                                "common"
                            }
                            .into(),
                        );
                    }
                }
            }
            data.gram_frequencies
                .entries
                .sort_by_key(|entry| std::cmp::Reverse(entry.clone()));
            data.gram_frequencies.total_count = data
                .gram_frequencies
                .entries
                .iter()
                .map(|e| u64::from(e.count))
                .sum();
        });
        let pack = &deck.context.language_pack;
        let common = *pack
            .gram_frequencies
            .resolved(pack)
            .map(|(gram, _)| gram)
            .find(|r| {
                r.sense.sense.is_none()
                    && r.reading
                        .is_some_and(|s| pack.string_rodeo.resolve(&s) == "common")
            })
            .unwrap();
        let rare = *pack
            .gram_frequencies
            .resolved(pack)
            .map(|(gram, _)| gram)
            .find(|r| {
                r.reading
                    .is_some_and(|s| pack.string_rodeo.resolve(&s) == "rare")
            })
            .unwrap();
        let sibling = *pack
            .gram_frequencies
            .resolved(pack)
            .map(|(gram, _)| gram)
            .find(|r| r.sense.sense == std::num::NonZeroU32::new(2))
            .unwrap();
        assert_eq!(pack.reading_ranks(&common.sense).len(), 2);
        assert_eq!(
            pack.gram_frequencies
                .entries
                .get(&pack.written_ease_order.grams.get(&rare).unwrap())
                .unwrap()
                .ease,
            10_f32.ln()
        );
        assert_eq!(
            pack.gram_frequencies
                .entries
                .get(&pack.written_ease_order.grams.get(&common).unwrap())
                .unwrap()
                .ease,
            100_f32.ln()
        );
        assert_eq!(
            pack.sense_frequencies.get(&common.sense).unwrap().count,
            110
        );
        let regressions = crate::Regressions {
            target_language_regression: Some(SmoothRegression::new(
                &[Point::new(0.0, 0.0), Point::new(100_f32.ln(), 1.0)],
                Direction::Ascending,
                0.01,
            )),
            listening_regression: None,
        };
        let cache = CachedComprehensibleGrams::new(pack, &regressions);
        let mut cards = crate::Cards::default();
        let sentence = pack.sentence_key("word00 word00").unwrap();
        let check = |cards: &crate::Cards, planned, common_known, rare_known| {
            let written = cache.written(pack, cards, planned);
            assert_eq!(written.contains(&common), common_known);
            assert_eq!(written.contains(&rare), rare_known);
            assert_eq!(written.contains_sense(&common.sense), common_known);
            assert!(
                written.contains(&sibling),
                "a different sense sharing the reading is independent"
            );
            let items: Vec<_> = written.iter().collect();
            let unique: BTreeSet<_> = items.iter().copied().collect();
            assert_eq!(items.len(), unique.len());
            let bits = written.rank_bitset();
            for reading in pack.gram_frequencies.resolved(pack).map(|(gram, _)| gram) {
                assert_eq!(unique.contains(reading), written.contains(reading));
                assert_eq!(
                    bits.contains(pack.written_ease_order.rank(reading).unwrap()),
                    written.contains(reading)
                );
            }
            assert_eq!(
                pack.sentence_is_comprehensible(sentence, &[], &|rank| bits.contains(rank)),
                common_known && rare_known
            );
        };
        check(&cards, false, true, false);
        assert!(pack.sentence_is_comprehensible(
            sentence,
            pack.reading_keys(&common.sense),
            &|_| false
        ));
        assert!(!pack.sentence_is_comprehensible(
            sentence,
            pack.reading_keys(&sibling.sense),
            &|_| false
        ));
        let source = language_utils::language_pack::FrequencyList {
            entries: [common, rare]
                .into_iter()
                .map(|r| {
                    let key = pack.written_ease_order.grams.get(&r).unwrap();
                    (key, *pack.gram_frequencies.entries.get(&key).unwrap())
                })
                .collect(),
            total_count: 110,
        };
        let source_bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&source).unwrap();
        let source = rkyv::access::<
            language_utils::language_pack::ArchivedFrequencyList,
            rkyv::rancor::Error,
        >(&source_bytes)
        .unwrap();
        let score = Deck::percent_known_in(
            source.total_count.to_native(),
            source
                .resolved(pack)
                .map(|(gram, frequency)| (gram, *frequency)),
            cache.written(pack, &cards, false),
            cache.listening(pack, &cards, false),
        );
        assert!((score.percent_known - 50.0 * 100.0 / 110.0).abs() < 1e-9);
        assert!(!score.all_available_learned);
        let indicator = CardIndicator::WrittenGram { gram: common.sense };
        for ghost in [false, true] {
            for state in [
                rs_fsrs::State::New,
                rs_fsrs::State::Learning,
                rs_fsrs::State::Review,
            ] {
                let mut fsrs_card = rs_fsrs::Card::new(chrono::Utc::now());
                fsrs_card.state = state;
                let card = if ghost {
                    crate::CardData::Ghost { fsrs_card }
                } else {
                    crate::CardData::Added { fsrs_card }
                };
                cards.insert(&deck.context, indicator, card);
                for planned in [false, true] {
                    let known = state == rs_fsrs::State::Review || planned && !ghost;
                    check(&cards, planned, known, known);
                }
            }
        }
        cards.modify(&deck.context, indicator, |entry| {
            if let std::collections::hash_map::Entry::Occupied(entry) = entry {
                entry.remove();
            }
        });
        check(&cards, false, true, false);
        let mut predicted = deck.clone();
        predicted.regressions = regressions;
        predicted.comprehensible = cache;
        assert!(
            predicted
                .get_comprehensible_written_grams(false)
                .contains(&common)
        );
        assert!(
            !predicted
                .get_comprehensible_written_grams(false)
                .contains(&rare)
        );
        let offered: Vec<_> = crate::next_cards::NextCardsIterator::new(
            &predicted,
            crate::next_cards::AllowedCards::Type(crate::CardType::TargetLanguage),
            &None,
            100,
        )
        .collect();
        let unique: BTreeSet<_> = offered.iter().copied().collect();
        assert_eq!(offered.len(), unique.len());
        assert_eq!(
            offered.first(),
            Some(&indicator),
            "unknown harder reading must drive the sense's score"
        );
        let placement = predicted.get_placement_test(vec![], vec![]);
        assert!(!placement.is_empty());
        let displays: BTreeSet<_> = placement.iter().map(|word| word.word.clone()).collect();
        assert_eq!(displays.len(), placement.len());
        let next = predicted.get_placement_test(displays.iter().cloned().collect(), vec![]);
        assert!(next.iter().all(|word| !displays.contains(&word.word)));
    }

    #[test]
    fn comprehensible_views_match_real_french_pack() {
        exercise_comprehensibility(Deck::default());
    }

    #[test]
    fn anki_french_pack_sample() {
        // Real pack and simulator; an offline manifest fixture gives every pack sentence a clip.
        // This exercises selection, not the availability of the live published corpus.
        let deck = Deck::default();
        publish(&deck.context.language_pack, deck.context.course);
        let plan = deck
            .plan_anki_deck(options(), 10, 1_700_000_000_000.0)
            .unwrap();
        assert_eq!(plan.stats.sentence_count, 10);
        println!("FIRST TEN ANKI NOTES (real French pack, offline manifest fixture):");
        for note in plan.notes.iter().take(10) {
            println!("{}", serde_json::to_string(note).unwrap());
        }
    }
}
