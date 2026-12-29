use crate::{
    AudioRequest, TtsRequest, human_audio, offline_voice, persistent, utils::hit_ai_server,
};
use base64::Engine;
use bridgerton::Error;
use futures::FutureExt;
use futures::future::{LocalBoxFuture, Shared};
use language_utils::{Compensation, TtsProvider};
pub use language_utils::{audio_mime_type, tts_cache_filename};
use opfs::{DirectoryHandle as _, FileHandle as _, WritableFileStream as _};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};

type SharedFetch = Shared<LocalBoxFuture<'static, Result<Vec<u8>, String>>>;

thread_local! {
    /// One in-flight TTS fetch per cache filename. The play button and the
    /// background prefetcher both call `fetch_and_cache` for the same clip at
    /// nearly the same moment (a rating re-runs the prefetcher, whose first
    /// simulated challenge is the card now on screen). Without this they each
    /// miss the OPFS cache and issue independent `/tts` requests — and since
    /// the backend races providers, those return *different* audio, so the
    /// clip cached (last writer) isn't the clip the user just heard. Sharing
    /// one future per filename means one request, one set of bytes, one write.
    static IN_FLIGHT_FETCHES: RefCell<HashMap<String, SharedFetch>> =
        RefCell::new(HashMap::new());

    /// Synchronous mirror of which clip filenames exist in the OPFS audio
    /// directory. Challenge selection is a synchronous wasm call, but every
    /// OPFS probe is async — this mirror is how `get_review_info` can ask
    /// "is this clip already local?" without I/O. `None` until the first
    /// `AudioCache::new` enumerates the directory; callers must treat unknown as
    /// available so nothing gets hidden before the mirror loads.
    static CACHED_CLIPS: RefCell<Option<BTreeSet<String>>> = const { RefCell::new(None) };

    /// Bumped whenever what is playable here changes: `CACHED_CLIPS` or
    /// `SPOKEN_OFFLINE`. The frontend polls this cheap counter to know when to
    /// re-run challenge selection as prefetched clips land.
    static CACHED_CLIPS_VERSION: Cell<u32> = const { Cell::new(0) };

    /// Whether the last audio request failed to reach any server.
    static OFFLINE: Cell<bool> = const { Cell::new(false) };

    /// What the on-device voice has said since the network went away, by clip
    /// filename. Kept apart from the cached clips and dropped once the network
    /// is back, so the better recordings are still fetched.
    static SPOKEN_OFFLINE: RefCell<BTreeMap<String, Vec<u8>>> =
        const { RefCell::new(BTreeMap::new()) };

    /// The clip played last, and whether it was the on-device voice's turn.
    static LAST_PLAYED: RefCell<Option<(String, bool)>> = const { RefCell::new(None) };
}

fn availability_changed() {
    CACHED_CLIPS_VERSION.with(|v| v.set(v.get().wrapping_add(1)));
}

fn set_offline(offline: bool) {
    OFFLINE.set(offline);
    if !offline && !SPOKEN_OFFLINE.take().is_empty() {
        availability_changed();
    }
}

async fn speak_on_device(request: &TtsRequest) -> Result<Vec<u8>, Error> {
    let script = human_audio::pack(request.language)
        .and_then(|pack| offline_voice::script(&pack, request.language, &request.text))
        .ok_or_else(|| Error::new("No phonemes for this text"))?;
    offline_voice::speak_in_background(request.language, script).await
}

/// Whether playing `filename` now is the on-device voice's turn: every other
/// time the same clip plays in a row.
fn on_device_turn(filename: String) -> bool {
    LAST_PLAYED.with_borrow_mut(|last| {
        let turn = *last == Some((filename.clone(), false));
        *last = Some((filename, turn));
        turn
    })
}

/// Replays alternate between the clip and the on-device voice, so the learner
/// hears a second speaker. `None` when it's the clip's turn, or the voice
/// can't say this (or isn't downloaded yet).
pub async fn alternate_voice(request: &AudioRequest) -> Option<FetchedAudio> {
    let AudioRequest { request, provider } = request;
    if !on_device_turn(tts_cache_filename(request, provider)) || !human_audio_applies(request) {
        return None;
    }
    Some(FetchedAudio {
        bytes: speak_on_device(request).await.ok()?,
        voice_actor: None,
    })
}

/// `request` in the on-device voice, if there is no network and it can say it.
async fn speak_offline(request: &TtsRequest, filename: String) -> Option<Vec<u8>> {
    if !OFFLINE.get() || request.is_ssml {
        return None;
    }
    if let Some(bytes) = SPOKEN_OFFLINE.with_borrow(|spoken| spoken.get(&filename).cloned()) {
        return Some(bytes);
    }
    let bytes = speak_on_device(request)
        .await
        .inspect_err(|e| log::warn!("The offline voice failed: {e:?}"))
        .ok()?;
    // Unless the network came back meanwhile.
    if OFFLINE.get() {
        SPOKEN_OFFLINE.with_borrow_mut(|spoken| spoken.insert(filename, bytes.clone()));
        availability_changed();
    }
    Some(bytes)
}

fn cached_clips_publish(files: BTreeSet<String>) {
    let changed = CACHED_CLIPS.with(|clips| {
        let mut clips = clips.borrow_mut();
        if clips.as_ref() == Some(&files) {
            return false;
        }
        *clips = Some(files);
        true
    });
    if changed {
        availability_changed();
    }
}

fn cached_clips_insert(filename: &str) {
    let changed = CACHED_CLIPS.with(|clips| {
        clips
            .borrow_mut()
            .as_mut()
            .is_some_and(|set| set.insert(filename.to_string()))
    });
    if changed {
        availability_changed();
    }
}

fn cached_clips_remove(filename: &str) {
    let changed = CACHED_CLIPS.with(|clips| {
        clips
            .borrow_mut()
            .as_mut()
            .is_some_and(|set| set.remove(filename))
    });
    if changed {
        availability_changed();
    }
}

/// Whether the mirror has been populated at all. When false, availability is
/// unknown and challenge selection must not hold anything back.
pub(crate) fn cached_clips_loaded() -> bool {
    CACHED_CLIPS.with(|clips| clips.borrow().is_some())
}

pub(crate) fn cached_clips_version() -> u32 {
    CACHED_CLIPS_VERSION.with(|v| v.get())
}

/// Synchronously judge whether `request` can be played without a network
/// fetch: a human recording bundled in the language pack, a clip already
/// in the OPFS cache, or one the on-device voice has made. `None` means the
/// cache mirror hasn't loaded yet, so availability is unknown.
pub(crate) fn locally_available(request: &AudioRequest) -> Option<bool> {
    let AudioRequest { request, provider } = request;
    if pronunciation_audio_applies(request, provider)
        && human_audio::has_pronunciation_audio(request.language, &request.text)
    {
        return Some(true);
    }
    if human_audio_applies(request) && human_audio::has_clip(request.language, &request.text) {
        return Some(true);
    }
    let filename = tts_cache_filename(request, provider);
    CACHED_CLIPS.with_borrow(|clips| {
        let cached = clips.as_ref()?.contains(&filename);
        Some(cached || SPOKEN_OFFLINE.with_borrow(|spoken| spoken.contains_key(&filename)))
    })
}

/// Result of fetching an audio clip — the bytes plus a sidecar saying who
/// recorded it, when the clip came from a human voice actor (vs. TTS).
pub struct FetchedAudio {
    pub bytes: Vec<u8>,
    pub voice_actor: Option<VoiceActorInfo>,
}

/// Identifies the voice actor behind a human-recorded clip. Crosses the
/// wasm boundary as a plain object (`{ name, compensation }`) so the
/// frontend shares this type rather than redeclaring it.
#[bridgerton::bridge(transparent)]
#[derive(Clone, serde::Serialize, schemars::JsonSchema)]
pub struct VoiceActorInfo {
    pub name: String,
    pub compensation: Compensation,
}

/// Sidecar in the audio directory mapping cache filename → unix seconds of
/// last use. OPFS exposes no modification times, so cleanup's age check needs
/// its own bookkeeping.
const CACHE_INDEX_FILENAME: &str = "last_used.json";

/// How long a cached clip survives after its last use when it is *not* in the
/// prefetch simulation's keep set. The simulation only looks ~30 challenges
/// ahead and can diverge from real usage, so deleting everything outside its
/// horizon throws away clips that are about to be replayed (e.g. a card rated
/// Again coming back in minutes). Age is the backstop instead: recently used
/// clips stay put, and only genuinely stale ones are evicted.
const CACHE_MAX_UNUSED_AGE_SECS: i64 = 7 * 24 * 60 * 60;

/// Skip rewriting the index when the entry was touched this recently, so
/// replaying the same card doesn't rewrite the file on every play.
const CACHE_TOUCH_GRANULARITY_SECS: i64 = 60 * 60;

#[derive(Clone)]
pub struct AudioCache {
    audio_dir: opfs::persistent::DirectoryHandle,
}

impl AudioCache {
    pub async fn new() -> Result<Self, Error> {
        let root = persistent::app_specific_dir()
            .await
            .map_err(|e| Error::new(format!("Failed to get app directory: {e:?}")))?;

        let audio_dir = root
            .get_directory_handle_with_options(
                "audio",
                &opfs::GetDirectoryHandleOptions { create: true },
            )
            .await
            .map_err(|e| Error::new(format!("Failed to get audio directory: {e:?}")))?;

        // First construction this session: enumerate the directory once to
        // seed the synchronous mirror. Later constructions skip this — the
        // mirror is kept current by the insert/remove hooks below.
        if !cached_clips_loaded() {
            use futures::StreamExt;
            if let Ok(mut entries) = audio_dir.entries().await {
                let mut files = BTreeSet::new();
                while let Some(Ok((filename, _))) = entries.next().await {
                    if filename.ends_with(".mp3") {
                        files.insert(filename);
                    }
                }
                cached_clips_publish(files);
            }
        }

        Ok(Self { audio_dir })
    }

    pub async fn get_or_evict_cached(
        &self,
        request: &TtsRequest,
        provider: &TtsProvider,
    ) -> Option<Vec<u8>> {
        let cache_filename = tts_cache_filename(request, provider);

        if let Ok(file_handle) = self
            .audio_dir
            .get_file_handle_with_options(
                &cache_filename,
                &opfs::GetFileHandleOptions { create: false },
            )
            .await
        {
            match file_handle.read().await {
                Ok(cached_bytes) => {
                    if is_valid_audio_data(&cached_bytes) {
                        self.touch_index(&cache_filename).await;
                        return Some(cached_bytes);
                    }

                    let head: Vec<u8> = cached_bytes.iter().take(8).copied().collect();
                    log::warn!(
                        "Invalid audio cache detected for {cache_filename} ({} bytes, magic={head:02x?}), refetching",
                        cached_bytes.len()
                    );
                    let mut audio_dir = self.audio_dir.clone();
                    if let Err(e) = audio_dir.remove_entry(&cache_filename).await {
                        log::warn!("Failed to remove invalid audio cache {cache_filename}: {e:?}");
                    }
                    cached_clips_remove(&cache_filename);
                }
                Err(_) => {
                    // File exists but couldn't read
                    let mut audio_dir = self.audio_dir.clone();
                    if let Err(e) = audio_dir.remove_entry(&cache_filename).await {
                        log::warn!(
                            "Failed to remove unreadable audio cache {cache_filename}: {e:?}"
                        );
                    }
                    cached_clips_remove(&cache_filename);
                }
            }
        }
        None
    }

    pub async fn remove_cached(
        &self,
        request: &TtsRequest,
        provider: &TtsProvider,
    ) -> Result<(), Error> {
        let cache_filename = tts_cache_filename(request, provider);

        let mut audio_dir = self.audio_dir.clone();
        if let Err(e) = audio_dir.remove_entry(&cache_filename).await {
            log::warn!("Failed to remove audio cache {cache_filename}: {e:?}");
        }
        cached_clips_remove(&cache_filename);

        Ok(())
    }

    pub async fn cache_audio(&self, request: &TtsRequest, provider: &TtsProvider, bytes: Vec<u8>) {
        let cache_filename = tts_cache_filename(request, provider);

        if let Ok(mut file_handle) = self
            .audio_dir
            .get_file_handle_with_options(
                &cache_filename,
                &opfs::GetFileHandleOptions { create: true },
            )
            .await
            && let Ok(mut writable) = file_handle
                .create_writable_with_options(&opfs::CreateWritableOptions {
                    keep_existing_data: false,
                })
                .await
        {
            let _ = writable.write_at_cursor_pos(&bytes).await;
            let _ = writable.close().await;
            cached_clips_insert(&cache_filename);
        }

        self.touch_index(&cache_filename).await;
    }

    /// Read the last-used index, treating a missing or corrupt file as empty.
    async fn read_index(&self) -> HashMap<String, i64> {
        let Ok(file_handle) = self
            .audio_dir
            .get_file_handle_with_options(
                CACHE_INDEX_FILENAME,
                &opfs::GetFileHandleOptions { create: false },
            )
            .await
        else {
            return HashMap::new();
        };
        let Ok(bytes) = file_handle.read().await else {
            return HashMap::new();
        };
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    async fn write_index(&self, index: &HashMap<String, i64>) {
        let Ok(bytes) = serde_json::to_vec(index) else {
            return;
        };
        if let Ok(mut file_handle) = self
            .audio_dir
            .get_file_handle_with_options(
                CACHE_INDEX_FILENAME,
                &opfs::GetFileHandleOptions { create: true },
            )
            .await
            && let Ok(mut writable) = file_handle
                .create_writable_with_options(&opfs::CreateWritableOptions {
                    keep_existing_data: false,
                })
                .await
        {
            let _ = writable.write_at_cursor_pos(&bytes).await;
            let _ = writable.close().await;
        }
    }

    /// Record that `filename` was just used, so age-based cleanup spares it.
    async fn touch_index(&self, filename: &str) {
        let now = chrono::Utc::now().timestamp();
        let mut index = self.read_index().await;
        if index
            .get(filename)
            .is_some_and(|&t| now - t < CACHE_TOUCH_GRANULARITY_SECS)
        {
            return;
        }
        index.insert(filename.to_string(), now);
        self.write_index(&index).await;
    }

    pub async fn fetch_and_cache(
        &self,
        request: &AudioRequest,
        access_token: Option<&String>,
    ) -> Result<FetchedAudio, Error> {
        let AudioRequest { request, provider } = request;

        if pronunciation_audio_applies(request, provider)
            && let Some(bytes) = human_audio::pronunciation_audio(request.language, &request.text)
        {
            return Ok(FetchedAudio {
                bytes,
                voice_actor: None,
            });
        }

        // Human recordings live in the language pack and don't need OPFS caching.
        // Only serve them for a plain request — see `human_audio_applies`.
        if human_audio_applies(request)
            && let Some(human) = human_audio::lookup(request.language, &request.text)
        {
            return Ok(FetchedAudio {
                bytes: human.bytes,
                voice_actor: Some(VoiceActorInfo {
                    name: human.actor_name,
                    compensation: human.compensation,
                }),
            });
        }

        // Check cache first
        if let Some(cached_bytes) = self.get_or_evict_cached(request, provider).await {
            return Ok(FetchedAudio {
                bytes: cached_bytes,
                voice_actor: None,
            });
        }

        let bytes = self
            .fetch_and_cache_coalesced(request, provider, access_token)
            .await
            .map_err(Error::new)?;

        Ok(FetchedAudio {
            bytes,
            voice_actor: None,
        })
    }

    /// Fetch a clip through the per-filename shared future (see
    /// `IN_FLIGHT_FETCHES`), writing it to the cache exactly once. Every
    /// concurrent caller for the same filename gets the same bytes, so what
    /// the user hears and what replays from the cache can't diverge.
    async fn fetch_and_cache_coalesced(
        &self,
        request: &TtsRequest,
        provider: &TtsProvider,
        access_token: Option<&String>,
    ) -> Result<Vec<u8>, String> {
        let key = tts_cache_filename(request, provider);
        let fetch = IN_FLIGHT_FETCHES.with(|map| {
            let mut map = map.borrow_mut();
            if let Some(fetch) = map.get(&key) {
                return fetch.clone();
            }
            let cache = self.clone();
            let request = request.clone();
            let provider = *provider;
            let access_token = access_token.cloned();
            let key_in_future = key.clone();
            let fetch: SharedFetch = async move {
                let mut result = fetch_tts(&request, &provider, access_token.as_ref()).await;
                if let Ok(bytes) = &result {
                    cache.cache_audio(&request, &provider, bytes.clone()).await;
                } else if let Some(bytes) = speak_offline(&request, key_in_future.clone()).await {
                    result = Ok(bytes);
                }
                // Remove only after the cache write, so a caller arriving
                // between removal and return finds the file in OPFS.
                IN_FLIGHT_FETCHES.with(|map| map.borrow_mut().remove(&key_in_future));
                result
            }
            .boxed_local()
            .shared();
            map.insert(key, fetch.clone());
            fetch
        });
        fetch.await
    }

    /// Evict cache entries that are neither in `keep_filenames` (the prefetch
    /// simulation's upcoming clips) nor recently used. The age gate matters
    /// because the simulation can diverge from what the app actually shows
    /// (and only looks ~30 challenges ahead), so "not in the keep set" alone
    /// is not evidence a clip is done with.
    pub async fn cleanup_except(&mut self, keep_filenames: BTreeSet<String>) -> Result<(), Error> {
        use futures::StreamExt;

        let now = chrono::Utc::now().timestamp();
        let mut index = self.read_index().await;
        let mut index_changed = false;

        // First, collect all files to delete
        let (files_to_delete, present_files) = {
            let mut entries = self
                .audio_dir
                .entries()
                .await
                .map_err(|e| Error::new(format!("Failed to read audio directory: {e:?}")))?;

            let mut to_delete = Vec::new();
            let mut present = BTreeSet::new();

            while let Some(Ok((filename, _))) = entries.next().await {
                if !filename.ends_with(".mp3") {
                    continue;
                }
                if keep_filenames.contains(&filename) {
                    present.insert(filename);
                    continue;
                }
                match index.get(&filename) {
                    Some(&last_used) if now - last_used > CACHE_MAX_UNUSED_AGE_SECS => {
                        to_delete.push(filename);
                    }
                    Some(_) => {
                        present.insert(filename);
                    }
                    None => {
                        // Unindexed (predates the index, or its touch failed):
                        // start its clock now rather than deleting something
                        // that may have been used a minute ago.
                        index.insert(filename.clone(), now);
                        index_changed = true;
                        present.insert(filename);
                    }
                }
            }

            (to_delete, present)
        };

        // Delete the files
        for filename in files_to_delete {
            log::info!("Removing unused audio file: {filename}");
            if let Err(e) = self.audio_dir.remove_entry(&filename).await {
                log::info!("Failed to remove audio file {filename}: {e:?}");
                continue;
            }
            index.remove(&filename);
            index_changed = true;
        }

        // Drop index entries for files that no longer exist.
        let stale: Vec<String> = index
            .keys()
            .filter(|name| !present_files.contains(*name))
            .cloned()
            .collect();
        for name in stale {
            index.remove(&name);
            index_changed = true;
        }

        if index_changed {
            self.write_index(&index).await;
        }

        SPOKEN_OFFLINE.with_borrow_mut(|spoken| {
            spoken.retain(|filename, _| keep_filenames.contains(filename));
        });

        // The enumeration above is ground truth; republish it so the mirror
        // recovers from any drift (e.g. an insert hook missed by an
        // interrupted write).
        cached_clips_publish(present_files);

        Ok(())
    }
}

/// A temporary audio cache that stores files with timestamps in the filename.
/// Files older than 24 hours are cleaned up automatically.
pub struct TempAudioCache {
    temp_dir: opfs::persistent::DirectoryHandle,
}

impl TempAudioCache {
    pub async fn new() -> Result<Self, Error> {
        let root = persistent::app_specific_dir()
            .await
            .map_err(|e| Error::new(format!("Failed to get app directory: {e:?}")))?;

        let temp_dir = root
            .get_directory_handle_with_options(
                "audio_temp",
                &opfs::GetDirectoryHandleOptions { create: true },
            )
            .await
            .map_err(|e| Error::new(format!("Failed to get temp audio directory: {e:?}")))?;

        Ok(Self { temp_dir })
    }

    /// Filename format: `{timestamp_secs}_{hash}.mp3`
    fn temp_filename(base_filename: &str) -> String {
        let now = chrono::Utc::now().timestamp();
        format!("{now}_{base_filename}")
    }

    /// Extract timestamp from a temp filename, returns None if the format doesn't match.
    fn parse_timestamp(filename: &str) -> Option<i64> {
        let (ts, _) = filename.split_once('_')?;
        ts.parse().ok()
    }

    /// Extract the base filename (hash part) from a temp filename.
    fn parse_base_filename(filename: &str) -> Option<&str> {
        let (_, base) = filename.split_once('_')?;
        Some(base)
    }

    /// Find an existing cached file by its base filename (hash), regardless of timestamp.
    async fn find_cached(&self, base_filename: &str) -> Option<(String, Vec<u8>)> {
        use futures::StreamExt;

        let mut entries = self.temp_dir.entries().await.ok()?;
        while let Some(Ok((filename, _))) = entries.next().await {
            if Self::parse_base_filename(&filename) == Some(base_filename)
                && let Ok(file_handle) = self
                    .temp_dir
                    .get_file_handle_with_options(
                        &filename,
                        &opfs::GetFileHandleOptions { create: false },
                    )
                    .await
                && let Ok(bytes) = file_handle.read().await
                && is_valid_audio_data(&bytes)
            {
                return Some((filename, bytes));
            }
        }
        None
    }

    pub async fn fetch_and_cache(
        &self,
        request: &AudioRequest,
        access_token: Option<&String>,
    ) -> Result<FetchedAudio, Error> {
        let AudioRequest { request, provider } = request;

        if pronunciation_audio_applies(request, provider)
            && let Some(bytes) = human_audio::pronunciation_audio(request.language, &request.text)
        {
            return Ok(FetchedAudio {
                bytes,
                voice_actor: None,
            });
        }

        // Human recordings live in the language pack and don't need OPFS caching.
        // Only serve them for a plain request — see `human_audio_applies`.
        if human_audio_applies(request)
            && let Some(human) = human_audio::lookup(request.language, &request.text)
        {
            return Ok(FetchedAudio {
                bytes: human.bytes,
                voice_actor: Some(VoiceActorInfo {
                    name: human.actor_name,
                    compensation: human.compensation,
                }),
            });
        }

        let base_filename = tts_cache_filename(request, provider);

        // Check cache first (match by hash, ignore timestamp)
        if let Some((_filename, bytes)) = self.find_cached(&base_filename).await {
            return Ok(FetchedAudio {
                bytes,
                voice_actor: None,
            });
        }

        let bytes = match fetch_tts(request, provider, access_token).await {
            Ok(bytes) => bytes,
            Err(error) => {
                let bytes = speak_offline(request, base_filename).await;
                return Ok(FetchedAudio {
                    bytes: bytes.ok_or_else(|| Error::new(error))?,
                    voice_actor: None,
                });
            }
        };

        // Cache with timestamp in filename
        let temp_filename = Self::temp_filename(&base_filename);
        if let Ok(mut file_handle) = self
            .temp_dir
            .get_file_handle_with_options(
                &temp_filename,
                &opfs::GetFileHandleOptions { create: true },
            )
            .await
            && let Ok(mut writable) = file_handle
                .create_writable_with_options(&opfs::CreateWritableOptions {
                    keep_existing_data: false,
                })
                .await
        {
            let _ = writable.write_at_cursor_pos(&bytes).await;
            let _ = writable.close().await;
        }

        Ok(FetchedAudio {
            bytes,
            voice_actor: None,
        })
    }

    /// Remove all temp audio files older than 24 hours.
    pub async fn cleanup_old(&mut self) -> Result<(), Error> {
        use futures::StreamExt;

        let cutoff = chrono::Utc::now().timestamp() - 24 * 60 * 60;

        let files_to_delete = {
            let mut entries =
                self.temp_dir.entries().await.map_err(|e| {
                    Error::new(format!("Failed to read temp audio directory: {e:?}"))
                })?;

            let mut files = Vec::new();
            while let Some(Ok((filename, _))) = entries.next().await {
                if let Some(ts) = Self::parse_timestamp(&filename)
                    && ts < cutoff
                {
                    files.push(filename);
                }
            }
            files
        };

        for filename in files_to_delete {
            log::info!("Removing expired temp audio file: {filename}");
            if let Err(e) = self.temp_dir.remove_entry(&filename).await {
                log::info!("Failed to remove temp audio file {filename}: {e:?}");
            }
        }

        Ok(())
    }
}

/// Whether a human recording may satisfy this request. A human clip is a
/// single fixed rendering of the phrase, so it can't honor non-default
/// speed, SSML, or style instructions — when any of those is set we skip
/// the human clip and fall through to TTS, which can actually apply them.
/// (Provider is deliberately ignored: human audio is preferred over any
/// TTS provider for a plain request.)
pub fn human_audio_applies(request: &TtsRequest) -> bool {
    !request.is_ssml
        && request.instructions.is_none()
        && request.voice.is_none()
        && (request.speed - 1.0).abs() < f64::EPSILON
}

/// A pronunciation cue as `PronunciationChallenge` builds it: the pack's
/// precached clip answers it whichever provider the fallback names.
fn pronunciation_audio_applies(request: &TtsRequest, _provider: &TtsProvider) -> bool {
    !request.is_ssml
        && request.instructions.as_deref()
            == Some(
                language_utils::pronunciation_challenge_tts_instructions(request.language).as_str(),
            )
        && request.verification_hints.is_empty()
        && (request.speed - 1.0).abs() < f64::EPSILON
}

/// Backend route for each TTS provider — shared with the native MCP server,
/// whose transport is reqwest rather than the browser fetch used here.
pub fn tts_endpoint(provider: &TtsProvider) -> &'static str {
    match provider {
        TtsProvider::Google => "/tts/google",
        TtsProvider::ElevenLabs => "/tts",
        TtsProvider::OpenAI => "/tts/openai",
        TtsProvider::Gemini => "/tts/gemini",
    }
}

/// Synthesize audio for a request, returning decoded bytes. Shared with the
/// native MCP server — fetch-happen's native transport makes the browser and
/// native wire calls identical.
///
/// The shared cache is tried first, straight from its public bucket: the key
/// is computed here, so a clip any user has already had verified comes back
/// as a plain GET that never touches the backend (nor its cold start). Only
/// a miss falls through to `/tts`, where the backend synthesizes, checks, and
/// — if the clip passed — writes it to the bucket for everyone after.
pub async fn fetch_tts(
    request: &TtsRequest,
    provider: &TtsProvider,
    access_token: Option<&String>,
) -> Result<Vec<u8>, String> {
    if let Some(bytes) = fetch_shared_cache(request, provider).await {
        set_offline(false);
        return Ok(bytes);
    }

    let endpoint = tts_endpoint(provider);

    let response = hit_ai_server(
        fetch_happen::Method::POST,
        endpoint,
        Some(request),
        access_token,
    )
    .await;
    set_offline(response.is_err());
    let response = response.map_err(|e| format!("Request error: {e:?}"))?;

    if !response.ok() {
        return Err(format!("HTTP error: {}", response.status()));
    }

    let audio_data = response
        .text()
        .await
        .map_err(|e| format!("Response parsing error: {e:?}"))?;

    base64::engine::general_purpose::STANDARD
        .decode(&audio_data)
        .map_err(|e| format!("Base64 decode error: {e:?}"))
}

/// The shared cache's copy of this clip, if it has one. Any failure — offline,
/// a 404 miss, a truncated body — is a plain `None`: the cache is an
/// accelerator, and the backend path behind it still works without it.
async fn fetch_shared_cache(request: &TtsRequest, provider: &TtsProvider) -> Option<Vec<u8>> {
    let url = language_utils::tts_cache_url(&tts_cache_filename(request, provider));
    let response = fetch_happen::Client.get(url).send().await.ok()?;
    if !response.ok() {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    is_valid_audio_data(&bytes).then_some(bytes)
}

fn is_valid_audio_data(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }

    // MP3: ID3 tag or MPEG frame sync (0xFFF)
    // WAV: RIFF header (Gemini TTS returns WAV)
    // Ogg Opus: "OggS" page header (old cached audio)
    bytes.starts_with(b"ID3")
        || (bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0)
        || bytes.starts_with(b"RIFF")
        || bytes.starts_with(b"OggS")
        || bytes.get(4..8) == Some(b"ftyp")
}

#[cfg(test)]
mod publication_tests {
    use super::*;

    #[test]
    fn replays_alternate_and_another_clip_starts_over() {
        let turns = ["a", "a", "a", "a", "b", "b", "a"].map(|clip| on_device_turn(clip.into()));
        assert_eq!(turns, [false, true, false, true, false, true, false]);
    }

    #[test]
    fn publish_changes_version_only_when_availability_changes() {
        CACHED_CLIPS.with(|clips| *clips.borrow_mut() = None);
        CACHED_CLIPS_VERSION.with(|version| version.set(0));
        cached_clips_publish(BTreeSet::new());
        assert!(cached_clips_loaded());
        assert_eq!(cached_clips_version(), 1); // unknown -> known-empty matters
        cached_clips_publish(BTreeSet::new());
        assert_eq!(cached_clips_version(), 1);
        cached_clips_publish(BTreeSet::from(["a".into()]));
        assert_eq!(cached_clips_version(), 2);
        cached_clips_publish(BTreeSet::from(["a".into()]));
        assert_eq!(cached_clips_version(), 2);
        cached_clips_publish(BTreeSet::new());
        assert_eq!(cached_clips_version(), 3);
        CACHED_CLIPS.with(|clips| *clips.borrow_mut() = None);
        CACHED_CLIPS_VERSION.with(|version| version.set(0));
    }
}
