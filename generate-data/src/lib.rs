#[cfg(test)]
mod db_info;

use movie_subtitles::llm_segment::small_batch_threshold;
use std::sync::atomic::{AtomicBool, Ordering};

static CACHE_ONLY: AtomicBool = AtomicBool::new(false);

/// Enable cache-only mode process-wide. In this mode, tysm ChatClients,
/// the Translator, and lexide tokenization will never make network calls —
/// cache misses produce errors (or are skipped, for lexide).
pub fn set_cache_only(enabled: bool) {
    CACHE_ONLY.store(enabled, Ordering::Relaxed);
    phoneme_verify::set_cache_only(enabled);
}

pub fn cache_only() -> bool {
    CACHE_ONLY.load(Ordering::Relaxed)
}

/// Update an indicatif bar from a Batch API status poll. `offset` is the number
/// of items handled by earlier batches and `expected` includes cache hits, which
/// OpenAI's request counts do not include.
pub fn report_batch_progress(
    progress: &indicatif::ProgressBar,
    offset: u64,
    expected: usize,
    batch: &tysm::batch::Batch,
) {
    let total = u64::from(batch.request_counts.total);
    let processed = u64::from(batch.request_counts.completed + batch.request_counts.failed);
    let cached = (expected as u64).saturating_sub(total);
    let position = offset + cached + processed;
    progress.set_position(position.min(progress.length().unwrap_or(u64::MAX)));
}

/// Progress over several Batch API jobs polled at the same time. Each job
/// reports into its own slot and the bar shows the sum, so jobs completing
/// in any order never move it backwards — [`report_batch_progress`]'s fixed
/// offsets only work for jobs run one after another.
pub struct BatchProgress<'a> {
    bar: &'a indicatif::ProgressBar,
    done: Vec<std::sync::atomic::AtomicU64>,
}

impl<'a> BatchProgress<'a> {
    pub fn new(bar: &'a indicatif::ProgressBar, jobs: usize) -> Self {
        Self {
            bar,
            done: (0..jobs).map(|_| Default::default()).collect(),
        }
    }

    /// Record job `job`'s standing (`expected` requests were put to it,
    /// however many the cache already had) and redraw the bar.
    pub fn report(&self, job: usize, expected: usize, batch: &tysm::batch::Batch) {
        use std::sync::atomic::Ordering;
        let total = u64::from(batch.request_counts.total);
        let processed = u64::from(batch.request_counts.completed + batch.request_counts.failed);
        let cached = (expected as u64).saturating_sub(total);
        self.done[job].store(cached + processed, Ordering::Relaxed);
        let position: u64 = self.done.iter().map(|d| d.load(Ordering::Relaxed)).sum();
        self.bar
            .set_position(position.min(self.bar.length().unwrap_or(u64::MAX)));
    }
}

/// Apply the process-wide cache-only setting to a tysm ChatClient.
pub fn apply_cache_only(
    client: tysm::chat_completions::ChatClient,
) -> tysm::chat_completions::ChatClient {
    if cache_only() {
        client.with_cached_only()
    } else {
        client
    }
}

fn cached_chat_client(model: &str, reasoning_effort: &str) -> tysm::chat_completions::ChatClient {
    base_chat_client(model).with_reasoning_effort(reasoning_effort)
}

/// Wall-clock stage timer for profiling pipeline runs: each `lap` logs the
/// time since the previous one at info level (`RUST_LOG=generate_data=info`).
/// Use `run` for overlapping futures: each gets its own clock, starting on poll.
/// Spend snapshots are cumulative process-wide checkpoints, never stage costs.
pub struct StageTimer {
    started: std::time::Instant,
    last: std::time::Instant,
}

impl StageTimer {
    pub async fn run<T>(label: &str, future: impl std::future::Future<Output = T>) -> T {
        let mut timer = Self::new();
        let output = future.await;
        timer.lap(label);
        output
    }

    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let now = std::time::Instant::now();
        Self {
            started: now,
            last: now,
        }
    }

    pub fn lap(&mut self, label: &str) {
        tysm::spend::snapshot_label(label).expect("persist stage spend snapshot");
        let now = std::time::Instant::now();
        log::info!(
            "timing[{label}]: {:.1}s (total {:.1}s), openai spend so far {}",
            (now - self.last).as_secs_f64(),
            (now - self.started).as_secs_f64(),
            tysm::chat_completions::process_spend()
        );
        self.last = now;
    }
}

/// Every chat client in this crate starts here, so the Batch API escape hatch
/// (`YAP_NO_BATCH`) needs to exist in exactly one place. No tysm cache: the
/// translator keeps its own, everything else adds one via [`base_chat_client`].
pub fn uncached_chat_client(model: &str) -> anyhow::Result<tysm::chat_completions::ChatClient> {
    let client = tysm::chat_completions::ChatClient::from_env(model)?
        .with_small_batch_threshold(small_batch_threshold());
    Ok(if movie_subtitles::llm_segment::no_batch() {
        client.with_no_batch()
    } else {
        client
    })
}

pub fn base_chat_client(model: &str) -> tysm::chat_completions::ChatClient {
    uncached_chat_client(model)
        .unwrap()
        .with_cache_directory("./.cache")
}

/// The model a current-generation model replaced. Its cache is consulted
/// first among the fallbacks, so bumping a model never regenerates what the
/// previous generation already answered.
fn previous_generation(model: &str) -> Option<&'static str> {
    match model {
        "gpt-6-luna" => Some("gpt-5.6-luna"),
        "gpt-6-sol" => Some("gpt-5.6-sol"),
        _ => None,
    }
}

/// A current generation client whose cache is checked first, followed by historical model
/// configurations newest-to-oldest. Only the current model may make an API request.
pub fn migrating_chat_client(model: &str) -> tysm::chat_completions::ChatClient {
    let mut client = cached_chat_client(model, "low");
    if let Some(previous) = previous_generation(model) {
        // Checked before the older fallbacks.
        client = client.with_cache_fallback(cached_chat_client(previous, "low"));
    }
    apply_cache_only(
        client
            .with_cache_fallback(cached_chat_client("gpt-5.4", "high"))
            .with_cache_fallback(cached_chat_client("gpt-5.4", "low"))
            .with_cache_fallback(cached_chat_client("gpt-5.4-mini", "low"))
            .with_cache_fallback(base_chat_client("gpt-5.4-nano"))
            .with_cache_fallback(base_chat_client("gpt-5.2").with_reasoning_effort("high"))
            .with_cache_fallback(cached_chat_client("gpt-5.2", "low"))
            .with_cache_fallback(base_chat_client("gpt-5"))
            .with_cache_fallback(base_chat_client("gpt-4o")),
    )
}

pub use phoneme_verify as audio_verification;
pub mod books;
pub mod cache_remote;
pub mod card_corrections;
pub mod corpus_samples;
pub mod curated_notes;
pub mod custom_breakdowns;
pub mod custom_definitions;
pub mod custom_phrasebook;
pub mod dialect;
pub mod dict;
pub mod disambiguation_practice;
pub mod etymology;
pub mod frequencies;
pub mod gold;
pub mod human_audio;
pub mod illustrations;
pub mod lexide_token;
pub mod llm_etymology;
pub mod measurement;
pub mod morpheme_info;
pub mod morphology_analysis;
pub mod nlp;
pub mod phrase_glosses;
pub mod pipeline;
pub mod pronunciation_audio;
pub mod pronunciation_audio_only;
pub mod pronunciation_patterns;
mod pronunciation_whisper;
pub mod pronunciations;
pub mod proper_noun_definitions;
pub mod read_anki;
pub mod reader_book_sentences;
pub mod reader_books;
pub mod readings;
mod sense_identity;
pub mod sense_labels;
pub mod sense_redundancy;
pub mod sentence_phonemes;
pub mod slot_analysis;
pub mod stories;
pub mod strokes;
pub mod target_sentences;
pub mod tatoeba;
pub mod taught_readings;
pub mod token_embeddings;
pub mod tokenize;
pub mod translate;
pub mod translation_review;
pub mod usage_discovery;
pub mod wiktionary_conjugations;
pub mod wiktionary_terms;
