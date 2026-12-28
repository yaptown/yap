//! Speech without a network. Each language has a small voice (Pizza, from
//! lexide's `tts/`; about 22 MB) that downloads in the background and stays in
//! OPFS. It speaks a request the server can't be reached for, from the phonemes
//! the language pack stores for every sentence. Its audio is not cached as a
//! clip, so the better recording is still fetched once there is a network.

use crate::persistent;
use bridgerton::Error;
use futures::StreamExt as _;
use language_utils::{
    Language, SentenceGram, language_pack::LanguagePack, sentence_codec::GramKey,
    sentence_phonemes::words_and_pos,
};
use lasso::Key as _;
use lexide_tts::{
    Gram,
    pizza::{PizzaOptions, PizzaVoice},
};
use opfs::{DirectoryHandle as _, FileHandle as _, WritableFileStream as _};
use rustc_hash::FxHashMap;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::{Arc, Weak};

const VOICES_URL: &str = "https://voices.yap.town";

/// SHA-256 of the language's voice, which names its file.
fn voice(language: Language) -> Option<&'static str> {
    Some(match language {
        Language::English => "b6e9e5f1219c8a5a19febd11a9494746463d72afd38672f4bf41d4e869e5d6db",
        Language::French => "127ea22f6dddcab4b705789f3adcb5bafdb121c5ccb5369971339221c16adfc5",
        Language::German => "39eb7971c1edb0ee9e7c6b21059ce869dd7afb6b82c93386dc56b8cbe2eee9c6",
        Language::Italian => "cfbf46721f63ca81810d63689e36b7a5d76a151eb2040c9d8c99deddfab49c24",
        Language::SpanishPeninsular => {
            "c780504f73ed81c090f1593f24edff8a1c39c24938932b7043d5ca1525897860"
        }
        Language::SpanishLatinAmerican => {
            "f36fa4149cb0cd55ed3e685cc28e66706e571aa9f06ffb0fd3b97fa4b846f2c3"
        }
        Language::PortugueseBrazilian => {
            "153c2d5f933f9a363d56a584d4f0bc238ef5b628f7752482ecbf95e256bf7977"
        }
        Language::Russian => "65cedae7b95494e745f731079523025a46fe3890ab6a89aedcc1ea6930a60b0b",
        Language::Hindi => "0bd2d5e06a560fa777bb74ebbe722eb7c08046ff40b3234dcddb4739d96f48ce",
        Language::ChineseSimplified => {
            "efe0b4101caa85ccb4b0fab9a8993e8de8ff47fbc6b907c1b3d7175afd6097e9"
        }
        Language::Japanese => "cc8b61d3e7a20c3f1676328df8a29ceb6672d8bdc2e8ab26d2888b345fce75b9",
        Language::Korean => "f3d88fec4db3c29fb1e29c38975e05bac2b94c0cd56e18be5d056883800bcfff",
        Language::Thai => "e8ca1f829271c4ea3e0112d638afa7b1301b6365f601afef35be9c7ad6982b00",
        // No recordings to learn from yet.
        Language::PortugueseEuropean | Language::ChineseTraditional => return None,
    })
}

thread_local! {
    /// The voice that spoke last. Loading one takes about as long as speaking.
    static LOADED: RefCell<Option<(Language, Arc<PizzaVoice>)>> = const { RefCell::new(None) };
    static WORDS: RefCell<Option<Words>> = const { RefCell::new(None) };
}

/// The words and phrases of a pack that have phonemes, by spelling.
struct Words {
    pack: Weak<LanguagePack>,
    grams: FxHashMap<String, GramKey>,
}

/// The word or phrase spelled `text`: the most frequent, if several are.
fn word(pack: &Arc<LanguagePack>, language: Language, text: &str) -> Option<GramKey> {
    WORDS.with_borrow_mut(|words| {
        if !matches!(words, Some(words) if words.pack.as_ptr() == Arc::as_ptr(pack)) {
            let table = &pack.sentences.gram_phonemes;
            let mut grams = FxHashMap::default();
            for &key in pack.gram_frequencies.entries.keys() {
                if table
                    .by_gram
                    .get(key.into_usize())
                    .is_some_and(|g| g.is_some())
                {
                    let gram = pack.resolve_gram(&pack.reading_gram(key).sense.gram);
                    grams.entry(gram.to_display_string(language)).or_insert(key);
                }
            }
            *words = Some(Words {
                pack: Arc::downgrade(pack),
                grams,
            });
        }
        words.as_ref()?.grams.get(text).copied()
    })
}

async fn directory() -> Result<persistent::DirectoryHandle, Error> {
    let root = persistent::app_specific_dir().await;
    root.map_err(storage_error)?
        .get_directory_handle_with_options(
            "voices",
            &opfs::GetDirectoryHandleOptions { create: true },
        )
        .await
        .map_err(storage_error)
}

fn storage_error(error: persistent::Error) -> Error {
    Error::new(format!("Voice storage failed: {error:?}"))
}

/// Put the language's voice on this device, unless it is there or doesn't exist.
/// Superseded voices are deleted.
pub(crate) async fn download(language: Language) -> Result<(), Error> {
    let Some(hash) = voice(language) else {
        return Ok(());
    };
    let mut directory = directory().await?;
    let current: BTreeSet<_> = language_utils::COURSES
        .iter()
        .filter_map(|course| voice(course.target_language))
        .collect();
    let mut names = Vec::new();
    let mut entries = directory.entries().await.map_err(storage_error)?;
    while let Some(entry) = entries.next().await {
        names.push(entry.map_err(storage_error)?.0);
    }
    drop(entries);
    for name in names.iter().filter(|name| !current.contains(name.as_str())) {
        directory.remove_entry(name).await.map_err(storage_error)?;
    }
    let mut file = directory
        .get_file_handle_with_options(hash, &opfs::GetFileHandleOptions { create: true })
        .await
        .map_err(storage_error)?;
    // Empty if new, or if the app was closed before its write finished.
    if file.size().await.map_err(storage_error)? == 0 {
        let bytes = async {
            let url = format!("{VOICES_URL}/{hash}.safetensors");
            let response = fetch_happen::Client.get(url).send().await?;
            response.error_for_status()?.bytes().await
        }
        .await
        .map_err(|error| Error::new(format!("Voice download failed: {error:?}")))?;
        let options = opfs::CreateWritableOptions {
            keep_existing_data: false,
        };
        let mut writable = file
            .create_writable_with_options(&options)
            .await
            .map_err(storage_error)?;
        writable
            .write_at_cursor_pos(&bytes)
            .await
            .map_err(storage_error)?;
        writable.close().await.map_err(storage_error)?;
    }
    Ok(())
}

/// What the voice reads for `text`: a sentence of the pack, or a word or phrase it teaches.
pub(crate) fn script(
    pack: &Arc<LanguagePack>,
    language: Language,
    text: &str,
) -> Option<Vec<Gram>> {
    let gram = |gram: language_utils::SpurGram, phonemes: String| {
        let (words, pos) = words_and_pos(&pack.resolve_gram(&gram));
        let count = pack.gram_frequency_total(gram).map_or(0, |f| f.count);
        Gram {
            words,
            pos,
            count: count.into(),
            phonemes,
        }
    };
    if let Some(sentence) = pack.sentence_key(text) {
        let (sentence, phonemes) = pack.sentence_grams_with_phonemes(sentence)?;
        let grams = sentence.grams.iter().zip(phonemes?);
        return Some(
            grams
                .map(
                    |(SentenceGram::Learnable(entry) | SentenceGram::Obvious(entry), phonemes)| {
                        gram(entry.sense.gram, phonemes)
                    },
                )
                .collect(),
        );
    }
    let key = word(pack, language, text)?;
    let table = &pack.sentences.gram_phonemes;
    Some(vec![gram(
        pack.reading_gram(key).sense.gram,
        table.text(&table.sequence(key, 0)),
    )])
}

/// `speak`, off the main thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use speak as speak_in_background;
#[cfg(target_arch = "wasm32")]
pub(crate) use web::speak_in_background;

/// On the web the voice speaks in a worker, which only the page can start.
#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use js_sys::{Function, Promise, Uint8Array};
    use wasm_bindgen::prelude::*;

    thread_local! {
        static SPEAKER: RefCell<Option<Function>> = const { RefCell::new(None) };
    }

    /// How to have a worker call `speak_offline`.
    #[wasm_bindgen]
    pub fn set_offline_speaker(
        #[wasm_bindgen(unchecked_param_type = "(speech: string) => Promise<Uint8Array>")]
        speaker: Function,
    ) {
        SPEAKER.set(Some(speaker));
    }

    /// The worker's side.
    #[wasm_bindgen]
    pub async fn speak_offline(speech: String) -> Result<Vec<u8>, JsError> {
        let (language, grams) = serde_json::from_str(&speech)?;
        let spoken = speak(language, grams).await;
        spoken.map_err(|error| JsError::new(&error.to_string()))
    }

    pub(crate) async fn speak_in_background(
        language: Language,
        grams: Vec<Gram>,
    ) -> Result<Vec<u8>, Error> {
        let speech = serde_json::to_string(&(language, grams)).unwrap();
        let speaker = SPEAKER.with_borrow(Clone::clone);
        let speaker = speaker.ok_or_else(|| Error::new("No worker to speak in"))?;
        let failed = |error: JsValue| Error::new(format!("{error:?}"));
        let promise = speaker
            .call1(&JsValue::NULL, &speech.into())
            .map_err(failed)?;
        let promise = Promise::resolve(&promise);
        let bytes = wasm_bindgen_futures::JsFuture::from(promise).await;
        Ok(Uint8Array::new(&bytes.map_err(failed)?).to_vec())
    }
}

/// Speak `grams` with the downloaded voice, as a WAV file.
pub(crate) async fn speak(language: Language, grams: Vec<Gram>) -> Result<Vec<u8>, Error> {
    let loaded = LOADED.with(|loaded| match &*loaded.borrow() {
        Some((held, voice)) if *held == language => Some(voice.clone()),
        _ => None,
    });
    let voice = match loaded {
        Some(voice) => voice,
        None => {
            let hash = voice(language).ok_or_else(|| Error::new("No voice for this language"))?;
            let mut directory = directory().await?;
            let file = directory
                .get_file_handle_with_options(hash, &opfs::GetFileHandleOptions { create: false })
                .await
                .map_err(storage_error)?;
            let bytes = file.read().await.map_err(storage_error)?;
            if bytes.is_empty() {
                return Err(Error::new("The voice is still downloading"));
            }
            let voice =
                bridgerton::platform::run_blocking(move || PizzaVoice::load(&bytes)).await?;
            let voice = match voice {
                Ok(voice) => Arc::new(voice),
                Err(error) => {
                    // A damaged file: the next download replaces it.
                    let _ = directory.remove_entry(hash).await;
                    return Err(Error::new(error));
                }
            };
            LOADED.with(|loaded| *loaded.borrow_mut() = Some((language, voice.clone())));
            voice
        }
    };
    // The default seed, so a replay sounds the same.
    let speech =
        bridgerton::platform::run_blocking(move || voice.speak(&grams, &PizzaOptions::default()))
            .await?
            .map_err(Error::new)?;
    let samples: Vec<i16> = speech
        .samples
        .iter()
        .map(|sample| (sample * f32::from(i16::MAX)) as i16)
        .collect();
    Ok(audio_codec::pcm_to_wav(&samples, speech.sample_rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pack_scripts_its_sentences_and_words() {
        let language = Language::French;
        let directory =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../out/fra_for_eng"));
        let pack = Arc::new(language_utils::language_pack::load_split_dir(directory).unwrap());
        let phonemes = |text: &str| {
            let script = script(&pack, language, text)?;
            Some(
                script
                    .into_iter()
                    .map(|gram| gram.phonemes)
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(phonemes("chat"), Some(vec!["ʃ ˈa".into()]));
        assert_eq!(phonemes("chta"), None);
        let sentences: Vec<_> = pack.sentence_keys().collect();
        let spoken = sentences
            .iter()
            .filter(|&&key| phonemes(&pack.sentence_text(key)).is_some());
        assert!(spoken.count() * 100 > sentences.len() * 99);
    }
}
