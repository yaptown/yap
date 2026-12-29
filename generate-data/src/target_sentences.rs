use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use anyhow::Context;
use language_utils::{Course, Language, SentenceSource};
use movie_subtitles::SubtitleLine;
use movie_subtitles::segment::{RuleSegmenter, SubtitleSegmenter};
use movie_subtitles::sentences::KeyedSentence;
pub use movie_subtitles::sentences::{
    has_encoding_corruption, has_quote_apostrophe, is_proper_sentence, should_include_sentence,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct PimsleurSentence {
    target_language: String,
    #[allow(dead_code)]
    native_language: String,
}

pub use language_utils::PimsleurLesson;

pub struct TargetSentences {
    /// Film id → the dialect most of its marked sentences belong to (dialect
    /// corpora only), so the app can prefer clips of the course's variety.
    pub movie_varieties: HashMap<String, Language>,
    /// Attribution derived alongside the corpus, shared with language-pack assembly.
    pub books: rustc_hash::FxHashMap<String, language_utils::BookMetadata>,
    /// Sentences that can be used in the app, including eligible reader-book prose.
    pub app_sentences: Vec<(String, Option<String>, SentenceSource)>,
    /// Legacy training-book-only prose, kept out of packs and included by clean-nlp-data.
    /// Overlap with a reader book or any other shipping source stays in app_sentences.
    pub book_sentences: Vec<(String, Option<String>, SentenceSource)>,
    /// Restricted sentences (e.g. Pimsleur) — used for frequency/tokenization only, not in the app.
    /// Each entry is (target_sentence, list of lessons it appears in).
    pub restricted_sentences: Vec<(String, Vec<PimsleurLesson>)>,
    /// Stories, as written. Their sentences are also in `app_sentences`.
    pub stories: Vec<crate::stories::Story>,
}

impl TargetSentences {
    /// The app sentences someone added by hand, or wrote for a story. The course
    /// teaches their words however rare, which includes those a story introduces.
    pub fn manual_texts(&self) -> HashSet<&str> {
        self.app_sentences
            .iter()
            .filter(|(_, _, source)| source.is_manual())
            .map(|(text, _, _)| text.as_str())
            .collect()
    }
}

const DEFAULT_TARGET_SENTENCE_COUNT: usize = 200_000;

/// macOS XProtect's `XProtect_MACOS_DAILYDUMPLING_UNST` yara rule SIGKILLs
/// (silently, with no log entry) any locally built Mach-O binary matching
/// ALL of {"That's strange", "brainpoolP224r1", "wonder"} AND one of
/// {"Welcome to H3LL", "Welcome to Paradise"}. Our subtitle corpus is
/// embedded into binaries via the language packs, so a single line of movie
/// dialogue can make every local `ai-backend` test binary unrunnable.
///
/// Hacky workaround: ban the second group from the corpus (sentences and
/// translations alike), which defeats the rule's AND condition. Only this
/// group is bannable — "wonder" and "That's strange" appear in thousands of
/// legitimate sentences, and "brainpoolP224r1" comes from crypto crates.
///
/// The yara rule is case-sensitive (capital W/P/H), so the lowercase
/// literals below don't themselves trip it — don't "fix" their casing.
pub fn contains_xprotect_tripwire(s: &str) -> bool {
    let lower = s.to_lowercase();
    ["welcome to paradise", "welcome to h3ll"]
        .iter()
        .any(|tripwire| lower.contains(tripwire))
}

/// Cleaned, deduplicated inputs to dialect routing, including manual and books.
/// Exposed separately for audits that must count requests without submitting them.
pub struct RoutingCandidates {
    pub book_catalog: crate::books::BookCatalog,
    pub sentences: Vec<(String, Option<String>, SentenceSource)>,
    pub restricted_sentences: Vec<(String, Vec<PimsleurLesson>)>,
    pub stories: Vec<crate::stories::Story>,
}

impl RoutingCandidates {
    fn retain_script(&mut self, language: Language) {
        // Script is a course identity boundary, not a source quality heuristic.
        // Apply it once to every source, including manual and restricted text.
        self.sentences
            .retain(|(text, _, _)| !language.contains_wrong_han_script(text));
        self.restricted_sentences
            .retain(|(text, _)| !language.contains_wrong_han_script(text));
    }
}

pub async fn load_routing_candidates(course: Course) -> anyhow::Result<RoutingCandidates> {
    let source_data_path = PathBuf::from(format!(
        "./generate-data/data/{}",
        course.target_language.corpus_code()
    ));

    let mut banned_sentences = load_banned_sentences(&source_data_path, course.target_language)?;
    // An edition that shares its corpus can also ban sentences just for itself.
    if course.target_language.code() != course.target_language.corpus_code() {
        banned_sentences.extend(load_banned_sentences(
            &PathBuf::from(format!(
                "./generate-data/data/{}",
                course.target_language.code()
            )),
            course.target_language,
        )?);
    }

    // Manual sentences bypass quality filters, but not dialect routing.
    let manual_sentences = load_manual_sentences(&source_data_path)?;

    let all_cards = crate::read_anki::get_all_cards(&source_data_path);
    let tatoeba_pairs =
        crate::tatoeba::get_tatoeba_pairs(&source_data_path, course, DEFAULT_TARGET_SENTENCE_COUNT);

    let use_native_card_side = course.native_language == language_utils::Language::English;
    let anki_sentences = all_cards
        .iter()
        .flat_map(|card| {
            card.target.iter().map(|target_language_sentence| {
                let native_sentence = if use_native_card_side {
                    let trimmed_native = card.english.trim();
                    if trimmed_native.is_empty() {
                        None
                    } else {
                        Some(trimmed_native.to_string())
                    }
                } else {
                    None
                };
                let mut source = SentenceSource::none();
                source.from_anki = true;
                (target_language_sentence.clone(), native_sentence, source)
            })
        })
        .collect::<Vec<_>>();

    let tatoeba_sentences = tatoeba_pairs.iter().map(|pair| {
        let native_sentence = if course.native_language == language_utils::Language::English {
            let trimmed_native = pair.native.trim();
            if trimmed_native.is_empty() {
                None
            } else {
                Some(trimmed_native.to_string())
            }
        } else {
            None
        };
        let mut source = SentenceSource::none();
        source.from_tatoeba = true;
        (pair.target.clone(), native_sentence, source)
    });

    let movie_sentences = load_movie_sentences(&source_data_path, course.target_language).await?;

    let crate::books::BookCorpus {
        sentences: book_sentences,
        catalog: book_catalog,
    } = crate::books::BookCorpus::load(
        std::path::Path::new("./generate-data/data"),
        std::path::Path::new("books"),
        course.target_language,
    )?;

    let stories = crate::stories::load(
        std::path::Path::new("./generate-data/data"),
        course.target_language,
    )?;
    // No length or shape filter: a story needs every sentence it was written with.
    let story_sentences = stories.iter().flat_map(|story| {
        story.sentences().map(|sentence| {
            let mut source = SentenceSource::none();
            source.story_ids.push(story.id.clone());
            (sentence.clone(), None, source)
        })
    });

    println!(
        "  Loaded sentences: Anki: {}, Tatoeba: {}, Movies: {}, Books: {}, Stories: {} files, Manual: {}",
        anki_sentences.len(),
        tatoeba_sentences.len(),
        movie_sentences.len(),
        book_sentences.len(),
        stories.len(),
        manual_sentences.len(),
    );

    let manual_sentences_iter = manual_sentences.into_iter().map(|sentence| {
        let mut source = SentenceSource::none();
        source.from_manual = true;
        (sentence, None, source)
    });

    // Apply cleanup BEFORE checking banned sentences to ensure proper matching
    let all_sentences: Vec<(String, Option<String>, SentenceSource)> = anki_sentences
        .into_iter()
        .chain(tatoeba_sentences)
        .chain(movie_sentences) // Add movie sentences
        .chain(
            book_sentences
                .into_iter()
                .map(|(sentence, source)| (sentence, None, source)),
        )
        .chain(story_sentences)
        .chain(manual_sentences_iter)
        .map(|(sentence, native, source)| {
            (
                language_utils::text_cleanup::cleanup_sentence(sentence, course.target_language),
                native,
                source,
            )
        })
        .filter(|(sentence, _, source)| {
            // Never filter manual sentences
            source.is_manual() || !banned_sentences.contains(&ban_key(sentence))
        })
        .filter(|(sentence, _, source)| source.is_manual() || !has_encoding_corruption(sentence))
        // Unlike quality filters, this must hold even for manual sentences.
        .filter(|(sentence, native, _)| {
            !contains_xprotect_tripwire(sentence)
                && !native.as_deref().is_some_and(contains_xprotect_tripwire)
        })
        .collect();

    // Deduplicate by target sentence while preserving order
    // When there are duplicates, prefer entries with translations and merge sources
    let mut result: Vec<(String, Option<String>, SentenceSource)> = Vec::new();
    let mut target_to_index: HashMap<String, usize> = HashMap::new();

    for (target, native, source) in all_sentences {
        if let Some(&existing_index) = target_to_index.get(&target) {
            result[existing_index].2.merge(&source);
            if result[existing_index].1.is_none() && native.is_some() {
                result[existing_index].1 = native;
            }
        } else {
            let index = result.len();
            target_to_index.insert(target.clone(), index);
            result.push((target, native, source));
        }
    }

    let mut candidates = RoutingCandidates {
        book_catalog,
        sentences: result,
        restricted_sentences: load_pimsleur_sentences(&source_data_path, course)?,
        stories,
    };
    candidates.retain_script(course.target_language);
    Ok(candidates)
}

pub async fn get_target_sentences(course: Course) -> anyhow::Result<TargetSentences> {
    let RoutingCandidates {
        book_catalog,
        sentences: mut result,
        mut restricted_sentences,
        stories,
    } = load_routing_candidates(course).await?;
    let mut movie_varieties = HashMap::new();
    if !course.target_language.sibling_dialects().is_empty() {
        let labels = crate::dialect::judge(
            course.target_language,
            result
                .iter()
                .map(|(text, _, _)| text.as_str())
                .chain(restricted_sentences.iter().map(|(text, _)| text.as_str())),
            crate::dialect::Transport::Batch,
        )
        .await?;
        let movies = course_movies(&PathBuf::from(format!(
            "./generate-data/data/{}/sentence-sources/movies",
            course.target_language.corpus_code()
        )))?;
        movie_varieties = film_varieties(&result, &labels, &movies)?;
        retain_dialect(
            course.target_language,
            &labels,
            &mut result,
            &mut restricted_sentences,
        );
    }

    // Dialect routing applies to both distributions; only legacy-exclusive prose
    // stays in the gold pool. Reader provenance is a real shipping source.
    let (book_sentences, app_sentences) = partition_book_sentences(result, &book_catalog);

    println!(
        "  Loaded restricted sentences: Pimsleur: {}",
        restricted_sentences.len(),
    );

    Ok(TargetSentences {
        books: book_catalog.metadata,
        movie_varieties,
        app_sentences,
        book_sentences,
        restricted_sentences,
        stories,
    })
}

type SourcedSentence = (String, Option<String>, SentenceSource);

pub(crate) fn partition_book_sentences(
    sentences: Vec<SourcedSentence>,
    catalog: &crate::books::BookCatalog,
) -> (Vec<SourcedSentence>, Vec<SourcedSentence>) {
    sentences
        .into_iter()
        .partition(|(_, _, source)| catalog.is_training_only(source))
}

/// Explicit film metadata wins; otherwise vote before course filtering.
/// Neutral and conflicting labels cast no vote.
fn film_varieties(
    sentences: &[(String, Option<String>, SentenceSource)],
    labels: &HashMap<String, crate::dialect::Dialect>,
    movies: &[language_utils::MovieMetadataBasic],
) -> anyhow::Result<HashMap<String, Language>> {
    let mut votes: HashMap<&str, std::collections::BTreeMap<Language, usize>> = HashMap::new();
    for (text, _, source) in sentences {
        if let crate::dialect::Dialect::Only(variety) = labels[text] {
            for movie in &source.movie_ids {
                *votes.entry(movie).or_default().entry(variety).or_default() += 1;
            }
        }
    }
    let mut varieties: HashMap<String, Language> = votes
        .into_iter()
        .filter_map(|(movie, counts)| {
            let (&variety, &count) = counts.iter().max_by_key(|(_, count)| *count).unwrap();
            (counts.values().filter(|&&votes| votes == count).count() == 1)
                .then(|| (movie.to_owned(), variety))
        })
        .collect();
    for movie in movies {
        if let Some(code) = &movie.variety {
            let variety = Language::from_code(code)
                .with_context(|| format!("unknown film variety {code} for {}", movie.id))?;
            varieties.insert(movie.id.clone(), variety);
        }
    }
    Ok(varieties)
}

/// Retain whole records so translations, merged provenance and lesson IDs survive.
fn retain_dialect(
    language: Language,
    labels: &HashMap<String, crate::dialect::Dialect>,
    sentences: &mut Vec<(String, Option<String>, SentenceSource)>,
    restricted: &mut Vec<(String, Vec<PimsleurLesson>)>,
) {
    // Counts overlap when one sentence has several sources.
    let mut counts = std::collections::BTreeMap::<&str, [usize; 2]>::new();
    sentences.retain(|(text, _, source)| {
        // A story is written for the one edition whose folder it is in.
        let keep = !source.story_ids.is_empty() || labels[text].keeps(language);
        for (name, present) in [
            ("Anki", source.from_anki),
            ("Tatoeba", source.from_tatoeba),
            ("Manual", source.from_manual),
            ("Song", source.from_song),
            ("Movie", !source.movie_ids.is_empty()),
            ("Book", !source.book_ids.is_empty()),
            ("Story", !source.story_ids.is_empty()),
            ("All unrestricted", true),
        ] {
            if present {
                counts.entry(name).or_default()[usize::from(!keep)] += 1;
            }
        }
        keep
    });
    restricted.retain(|(text, _)| {
        let keep = labels[text].keeps(language);
        counts.entry("Pimsleur").or_default()[usize::from(!keep)] += 1;
        keep
    });
    for (source, [kept, dropped]) in counts {
        println!(
            "  Dialect {} {source}: kept {kept}, dropped {dropped}",
            language.code()
        );
    }
}

/// The form a sentence is banned under: lowercase, with trailing punctuation
/// and whitespace dropped, so banning "Qu'est-ce que s'est." also bans the
/// same words ending in " ?" or "…".
fn ban_key(sentence: &str) -> String {
    sentence
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Whether cleanup already makes the correction an AI ban asked for. The ban was
/// for a spelling like "Dónde está?" that no longer reaches the course, and
/// keeping it would block the correct "¿Dónde está?".
fn cleanup_repairs(banned: &str, corrected: &str, language: Language) -> bool {
    let cleanup =
        |raw: &str| language_utils::text_cleanup::cleanup_sentence(raw.trim().into(), language);
    banned != corrected && cleanup(banned) == cleanup(corrected)
}

/// Load banned sentences from both manual and AI-generated files, as `ban_key`s.
///
/// Entries are normalized through `cleanup_sentence` first so they match the
/// form that input sentences take after cleanup (e.g. thin NBSP before `?` /
/// `!` in French).
fn load_banned_sentences(
    source_data_path: &std::path::Path,
    language: Language,
) -> anyhow::Result<HashSet<String>> {
    let mut banned_sentences = HashSet::new();

    let normalize = |raw: &str| {
        ban_key(&language_utils::text_cleanup::cleanup_sentence(
            raw.trim().to_string(),
            language,
        ))
    };

    let banned_sentences_file = source_data_path.join("banned_sentences.txt");
    if banned_sentences_file.exists() {
        let content = std::fs::read_to_string(&banned_sentences_file)
            .context("Failed to read banned sentences file")?;
        for line in content.lines() {
            if line.trim_start().starts_with('#') {
                continue;
            }
            let normalized = normalize(line);
            if !normalized.is_empty() {
                banned_sentences.insert(normalized);
            }
        }
    }

    // Written by `subtitle-corpus proofread --anki`: deck sentences its
    // coherence pass flagged.
    let proofread_banned_file = source_data_path.join("banned_sentences_proofread.jsonl");
    if proofread_banned_file.exists() {
        #[derive(Deserialize)]
        struct Ban {
            sentence: String,
        }
        for line in std::fs::read_to_string(&proofread_banned_file)?.lines() {
            let ban: Ban = serde_json::from_str(line)?;
            banned_sentences.insert(normalize(&ban.sentence));
        }
    }

    let ai_banned_file = source_data_path.join("banned_sentences_ai.txt");
    if ai_banned_file.exists() {
        let content = std::fs::read_to_string(&ai_banned_file)
            .context("Failed to read AI banned sentences file")?;
        for line in content.lines() {
            if let Ok(banned_entry) = serde_json::from_str::<serde_json::Value>(line)
                && let Some(sentence) = banned_entry.get("sentence").and_then(|s| s.as_str())
                && !banned_entry["corrected_sentence"]
                    .as_str()
                    .is_some_and(|corrected| cleanup_repairs(sentence, corrected, language))
            {
                banned_sentences.insert(normalize(sentence));
            }
        }
    }

    Ok(banned_sentences)
}

/// Load manual sentences from the extra/manual.txt file
/// These sentences bypass quality filters, but still follow dialect routing.
fn load_manual_sentences(source_data_path: &std::path::Path) -> anyhow::Result<Vec<String>> {
    let mut manual_sentences = Vec::new();

    let manual_file = source_data_path.join("sentence-sources/extra/manual.txt");
    if manual_file.exists() {
        let content = std::fs::read_to_string(&manual_file)
            .context("Failed to read manual sentences file")?;
        for line in content.lines() {
            let line = line.trim().to_string();
            if !line.is_empty() {
                manual_sentences.push(line);
            }
        }
    }

    Ok(manual_sentences)
}

/// The films a course is built from: `metadata.jsonl`, narrowed to the IMDb
/// ids in `allowlist.txt` (one per line) when the directory has one.
pub fn course_movies(
    movies_dir: &std::path::Path,
) -> anyhow::Result<Vec<language_utils::MovieMetadataBasic>> {
    let metadata = movies_dir.join("metadata.jsonl");
    if !metadata.exists() {
        return Ok(vec![]);
    }
    let metadata = std::fs::read_to_string(metadata).context("Failed to read movie metadata")?;
    let mut movies: Vec<language_utils::MovieMetadataBasic> = metadata
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).context("Failed to parse movie metadata"))
        .collect::<anyhow::Result<_>>()?;
    let allowlist = movies_dir.join("allowlist.txt");
    if allowlist.exists() {
        let allowlist =
            std::fs::read_to_string(allowlist).context("Failed to read movie allowlist")?;
        let allowed: HashSet<&str> = allowlist.lines().map(str::trim).collect();
        movies.retain(|movie| allowed.contains(movie.id.as_str()));
    }
    Ok(movies)
}

/// Load movie sentences from OpenSubtitles data
async fn load_movie_sentences(
    source_data_path: &std::path::Path,
    language: Language,
) -> anyhow::Result<Vec<(String, Option<String>, SentenceSource)>> {
    let movies_dir = source_data_path.join("sentence-sources/movies");

    // If movies directory doesn't exist, return empty vec
    if !movies_dir.exists() {
        return Ok(vec![]);
    }

    // Films reach this directory by several routes (the OpenSubtitles
    // downloader, subtitle-corpus exports, by hand), so fill in any missing
    // metadata rows and posters here, before the films are enumerated, rather
    // than trusting whoever wrote the subtitle to have done it.
    // Without the keys (e.g. clean-nlp-data, which does not read .env) the
    // films on disk are used as they are.
    let keys = (std::env::var("TMDB_API_KEY"), std::env::var("OMDB_API_KEY"));
    if crate::cache_only() {
        println!("  Skipping movie metadata refresh (cache-only)");
    } else if let (Ok(tmdb_key), Ok(omdb_key)) = keys {
        let tmdb = movie_metadata::TmdbClient::new(tmdb_key);
        let omdb = movie_metadata::OmdbClient::new(omdb_key);
        let report = movie_metadata::refresh(&movies_dir, language, &tmdb, &omdb)
            .await
            .context("Failed to refresh movie metadata and posters")?;
        println!("  Movie metadata refresh: {report}");
        if !report.no_metadata.is_empty() || !report.no_poster.is_empty() {
            eprintln!(
                "⚠ WARNING: missing movie metadata: {:?}; missing posters: {:?}",
                report.no_metadata, report.no_poster
            );
        }
    } else {
        eprintln!("⚠ WARNING: TMDB_API_KEY or OMDB_API_KEY not set; not refreshing movie metadata");
    }

    let movies = course_movies(&movies_dir)?;
    let segmenter = SubtitleSegmenter::for_language(language)?;

    // Loading and the language check are per film and cheap; films are
    // processed in parallel and results keep metadata order.
    use rayon::prelude::*;
    let loaded: Vec<Option<(movie_subtitles::Source, Vec<SubtitleLine>)>> = movies
        .par_iter()
        .map(|movie| {
            // Prefer the raw SRT and clean it here, in memory, so improvements to
            // the cleaning rules reach every course on the next build. Movies whose
            // raw SRT was never kept fall back to the pre-cleaned JSONL.
            let Some((subtitles, source)) =
                movie_subtitles::load(&movies_dir, &movie.id, language)?
            else {
                return Ok(None);
            };

            // Sanity check: verify subtitles are actually in the target language
            if !passes_language_sanity_check(&subtitles, language, &movie.id) {
                eprintln!(
                    "Warning: subtitles for movie {} failed language sanity check, skipping",
                    movie.id
                );
                return Ok(None);
            }
            Ok(Some((source, subtitles)))
        })
        .collect::<anyhow::Result<_>>()?;
    let films: Vec<(
        &language_utils::MovieMetadataBasic,
        movie_subtitles::Source,
        Vec<SubtitleLine>,
    )> = movies
        .iter()
        .zip(loaded)
        .filter_map(|(movie, loaded)| loaded.map(|(source, subtitles)| (movie, source, subtitles)))
        .collect();

    type MovieSentences = Vec<(String, Option<String>, SentenceSource)>;
    let per_movie: Vec<(movie_subtitles::Source, MovieSentences)> = match &segmenter {
        // Segmentation is the expensive step (tens of seconds for a long
        // film), so films are segmented in parallel.
        SubtitleSegmenter::Rules(rules) => films
            .par_iter()
            .map(|(movie, source, subtitles)| {
                let keyed = movie_subtitles::sentences::keyed_sentences_by_rules(
                    subtitles, language, &movie.id, rules,
                );
                (*source, attributed(keyed, &movie.id))
            })
            .collect(),
        // One Batch API round trip for the whole course: every cue of every
        // film is one request, answered from the cache after the first run.
        SubtitleSegmenter::Llm(_) => {
            let client = crate::apply_cache_only(movie_subtitles::llm_segment::client()?);
            let prepared: Vec<Vec<SubtitleLine>> = films
                .iter()
                .map(|(_, _, subtitles)| movie_subtitles::sentences::prepared_lines(subtitles))
                .collect();
            let tracks: Vec<(&[SubtitleLine], Language)> =
                prepared.iter().map(|p| (p.as_slice(), language)).collect();
            let cues: usize = tracks.iter().map(|(t, _)| t.len()).sum();
            println!(
                "  segmenting {} films ({cues} cues) with {}",
                films.len(),
                movie_subtitles::llm_segment::MODEL
            );
            let (splits, report) = movie_subtitles::llm_segment::split_tracks(
                &client,
                &tracks,
                movie_subtitles::llm_segment::print_progress(),
            )
            .await?;
            if report.fallbacks > 0 {
                println!(
                    "  {} of the {} cues put to the model fell back to per-cue segmentation",
                    report.fallbacks, report.asked
                );
            }
            films
                .iter()
                .zip(&prepared)
                .zip(&splits)
                .filter_map(|(((movie, source, _), lines), splits)| {
                    let splits = match splits {
                        Ok(splits) => splits,
                        Err(error) => {
                            eprintln!("segmentation {}: {error:#}; skipped", movie.id);
                            return None;
                        }
                    };
                    let keyed = movie_subtitles::sentences::keyed_sentences_from_splits(
                        lines, splits, language, &movie.id,
                    );
                    Some((*source, attributed(keyed, &movie.id)))
                })
                .collect()
        }
    };

    let mut all_movie_sentences = Vec::new();
    let (mut from_raw, mut from_derived) = (0usize, 0usize);
    for (source, sentences) in per_movie {
        match source {
            movie_subtitles::Source::RawSrt => from_raw += 1,
            movie_subtitles::Source::DerivedJsonl => from_derived += 1,
        }
        all_movie_sentences.extend(sentences);
    }

    if from_derived > 0 {
        println!(
            "  movies: {from_raw} cleaned from raw SRT, {from_derived} still on the pre-cleaned \
             JSONL"
        );
    } else if from_raw > 0 {
        println!("  movies: all {from_raw} cleaned from raw SRT");
    }

    Ok(all_movie_sentences)
}

/// Load Pimsleur sentences (restricted/copyrighted).
///
/// Directory structure: `sentence-sources/pimsleur/for_{native_iso}/level_{N}/unit_{NN}/sentences.jsonl`
///
/// Each sentence may appear in multiple lessons, so we deduplicate and collect all lessons per sentence.
fn load_pimsleur_sentences(
    source_data_path: &std::path::Path,
    course: Course,
) -> anyhow::Result<Vec<(String, Vec<PimsleurLesson>)>> {
    let pimsleur_dir = source_data_path.join(format!(
        "sentence-sources/pimsleur/for_{}",
        course.native_language.code()
    ));

    if !pimsleur_dir.exists() {
        return Ok(vec![]);
    }

    // Collect all (sentence, lesson) pairs, then deduplicate
    let mut sentence_to_lessons: HashMap<String, Vec<PimsleurLesson>> = HashMap::new();

    // Iterate over level directories
    let mut level_dirs: Vec<_> = std::fs::read_dir(&pimsleur_dir)
        .context("Failed to read pimsleur directory")?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .collect();
    level_dirs.sort_by_key(|e| e.file_name());

    for level_entry in level_dirs {
        let level_name = level_entry.file_name();
        let level_str = level_name.to_string_lossy();
        let Some(level_num) = level_str
            .strip_prefix("level_")
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };

        // Iterate over unit directories within this level
        let mut unit_dirs: Vec<_> = std::fs::read_dir(level_entry.path())
            .context("Failed to read pimsleur level directory")?
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .collect();
        unit_dirs.sort_by_key(|e| e.file_name());

        for unit_entry in unit_dirs {
            let unit_name = unit_entry.file_name();
            let unit_str = unit_name.to_string_lossy();
            let Some(unit_num) = unit_str
                .strip_prefix("unit_")
                .and_then(|s| s.parse::<u32>().ok())
            else {
                continue;
            };

            let sentences_file = unit_entry.path().join("sentences.jsonl");
            if !sentences_file.exists() {
                continue;
            }

            let content = std::fs::read_to_string(&sentences_file).with_context(|| {
                format!(
                    "Failed to read pimsleur sentences: {}",
                    sentences_file.display()
                )
            })?;

            let lesson = PimsleurLesson {
                level: level_num,
                lesson: unit_num,
            };

            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }

                let entry: PimsleurSentence = serde_json::from_str(line).with_context(|| {
                    format!(
                        "Failed to parse pimsleur sentence in {}",
                        sentences_file.display()
                    )
                })?;

                let cleaned = language_utils::text_cleanup::cleanup_sentence(
                    entry.target_language,
                    course.target_language,
                );

                if !should_include_sentence(&cleaned, course.target_language) {
                    continue;
                }

                sentence_to_lessons
                    .entry(cleaned)
                    .or_default()
                    .push(lesson.clone());
            }
        }
    }

    Ok(sentence_to_lessons.into_iter().collect())
}

/// Check if subtitle lines pass the language sanity check.
fn passes_language_sanity_check(
    subtitles: &[SubtitleLine],
    language: Language,
    movie_id: &str,
) -> bool {
    let skip_markers = sanity_check_skip_markers(language, movie_id);
    let skip_refs: Vec<&str> = skip_markers.to_vec();
    match language.check_subtitle_sanity(subtitles.iter().map(|s| s.sentence.as_str()), &skip_refs)
    {
        Ok(()) => true,
        Err(reason) => {
            eprintln!("  Sanity check failed: {reason}");
            false
        }
    }
}

/// Returns corruption markers to skip for a specific (language, movie) pair.
/// This allows whitelisting files where markers produce false positives
/// (e.g., a character named "Rourke" triggering the French "rour" marker).
fn sanity_check_skip_markers(language: Language, movie_id: &str) -> Vec<&'static str> {
    match (language, movie_id) {
        // Atlantis: character named "Rourke"
        (Language::French, "tt0230011") => vec!["rour"],
        _ => vec![],
    }
}

/// Course-worthy sentences of a subtitle track, spelled as the pack keys
/// them. The segmentation, filtering and keying all live in
/// [`movie_subtitles::sentences::keyed_sentences`] — the same code the
/// subtitle corpus's clip mapping runs, so a pack sentence and its clip
/// agree byte-for-byte.
pub async fn subtitle_sentences(
    subtitles: &[SubtitleLine],
    language: Language,
    imdb: &str,
    segmenter: &SubtitleSegmenter,
) -> anyhow::Result<Vec<String>> {
    Ok(course_sentences(
        movie_subtitles::sentences::keyed_sentences(subtitles, language, imdb, segmenter).await?,
    ))
}

/// [`subtitle_sentences`] for a language segmented by rules.
pub fn subtitle_sentences_by_rules(
    subtitles: &[SubtitleLine],
    language: Language,
    imdb: &str,
    segmenter: &RuleSegmenter,
) -> Vec<String> {
    course_sentences(movie_subtitles::sentences::keyed_sentences_by_rules(
        subtitles, language, imdb, segmenter,
    ))
}

fn course_sentences(keyed: Vec<KeyedSentence>) -> Vec<String> {
    keyed
        .into_iter()
        .filter(|s| s.course_worthy)
        .map(|s| s.sentence)
        .collect()
}

/// A track's course-worthy sentences, tagged with the movie as source.
fn attributed(
    keyed: Vec<KeyedSentence>,
    movie_id: &str,
) -> Vec<(String, Option<String>, SentenceSource)> {
    course_sentences(keyed)
        .into_iter()
        .map(|sentence| {
            let mut source = SentenceSource::none();
            source.movie_ids.push(movie_id.to_string());
            (sentence, None, source)
        })
        .collect()
}

/// Check if a sentence pair should be included based on filtering criteria
pub fn should_include_pair(target_sentence: &str, native_sentence: &str, course: Course) -> bool {
    should_include_sentence(target_sentence, course.target_language)
        && should_include_sentence(native_sentence, course.native_language)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ban_lapses_only_when_cleanup_makes_its_correction() {
        for (banned, corrected, repaired) in [
            ("Dónde está?", "¿Dónde está?", true),
            ("Que hago aquí?", "¿Qué hago aquí?", false),
            ("Está todo.", "Está todo.", false),
        ] {
            assert_eq!(
                cleanup_repairs(banned, corrected, Language::SpanishLatinAmerican),
                repaired,
                "{banned}"
            );
        }
    }

    #[test]
    fn script_boundary_applies_to_every_source_in_both_directions() {
        let mut sources = vec![SentenceSource::none(); 5];
        sources[0].from_anki = true;
        sources[1].from_tatoeba = true;
        sources[2].from_manual = true;
        sources[3].book_ids.push("book".into());
        sources[4].movie_ids.push("movie".into());
        for (language, good, bad) in [
            (
                Language::ChineseSimplified,
                "汤姆应该喜欢妳吗",
                "湯姆應該喜歡妳嗎",
            ),
            (
                Language::ChineseTraditional,
                "湯姆應該喜歡妳嗎",
                "汤姆应该喜欢妳吗",
            ),
        ] {
            let mut candidates = RoutingCandidates {
                book_catalog: Default::default(),
                sentences: sources
                    .iter()
                    .flat_map(|source| [good, bad].map(|text| (text.into(), None, source.clone())))
                    .collect(),
                restricted_sentences: vec![(good.into(), vec![]), (bad.into(), vec![])],
                stories: vec![],
            };
            candidates.retain_script(language);
            assert_eq!(candidates.sentences.len(), sources.len());
            assert!(candidates.sentences.iter().all(|(s, _, _)| s == good));
            assert_eq!(candidates.restricted_sentences.len(), 1);
        }
        for language in [
            Language::ChineseSimplified,
            Language::ChineseTraditional,
            Language::Japanese,
        ] {
            assert!(!language.contains_wrong_han_script("妳乾坤著作狼藉沈"));
        }
        assert!(!Language::Japanese.contains_wrong_han_script("應該"));
    }

    #[test]
    fn film_variety_votes_ignore_neutral_conflicts_and_ties() {
        use crate::dialect::Dialect;
        for (a, b) in [
            (Language::SpanishLatinAmerican, Language::SpanishPeninsular),
            (Language::PortugueseBrazilian, Language::PortugueseEuropean),
        ] {
            let inputs = [
                ("a1", Dialect::Only(a), vec!["a", "tie", "shared"]),
                ("a2", Dialect::Only(a), vec!["a"]),
                ("b1", Dialect::Only(b), vec!["a", "tie", "b"]),
                ("b2", Dialect::Only(b), vec!["b"]),
                ("neutral", Dialect::Neutral, vec!["a", "unknown"]),
                ("conflict", Dialect::Conflicting, vec!["b", "unknown"]),
            ];
            let labels = inputs
                .iter()
                .map(|(text, label, _)| (text.to_string(), *label))
                .collect();
            let mut records: Vec<_> = inputs
                .iter()
                .map(|(text, _, movies)| {
                    let mut source = SentenceSource::none();
                    source.movie_ids = movies.iter().map(|id| id.to_string()).collect();
                    (text.to_string(), None, source)
                })
                .collect();
            let varieties = film_varieties(&records, &labels, &[]).unwrap();
            assert_eq!(
                varieties,
                [("a".into(), a), ("b".into(), b), ("shared".into(), a)]
                    .into_iter()
                    .collect::<HashMap<String, Language>>()
            );
            let metadata: language_utils::MovieMetadataBasic =
                serde_json::from_value(serde_json::json!({
                    "id":"a", "title":"Authoritative", "year":null, "variety":b.code()
                }))
                .unwrap();
            let explicit = film_varieties(&records, &labels, &[metadata]).unwrap();
            assert_eq!(explicit["a"], b); // Explicit metadata overrides the majority vote.
            assert_eq!(explicit["shared"], a); // Missing metadata retains the vote fallback.
            retain_dialect(a, &labels, &mut records, &mut Vec::new());
            assert_eq!(varieties["b"], b); // Computed before the sibling's rows disappear.
        }
    }

    #[test]
    fn dialect_routing_preserves_records_and_filters_every_source() {
        use crate::dialect::Dialect;
        for (a, b) in [
            (Language::SpanishLatinAmerican, Language::SpanishPeninsular),
            (Language::PortugueseBrazilian, Language::PortugueseEuropean),
        ] {
            let labels = [
                ("neutral", Dialect::Neutral),
                ("a", Dialect::Only(a)),
                ("b", Dialect::Only(b)),
            ]
            .into_iter()
            .map(|(s, dialect)| (s.to_owned(), dialect))
            .collect();
            let mut manual = SentenceSource::none();
            manual.from_manual = true;
            manual.from_tatoeba = true;
            manual.movie_ids.push("movie".into());
            let mut book = SentenceSource::none();
            book.book_ids.push("book".into());
            let records = vec![
                ("neutral".into(), Some("translation".into()), manual.clone()),
                ("a".into(), None, manual),
                ("b".into(), None, book),
            ];
            let lessons = vec![
                PimsleurLesson {
                    level: 1,
                    lesson: 2,
                },
                PimsleurLesson {
                    level: 3,
                    lesson: 4,
                },
            ];
            let restricted = ["neutral", "a", "b"]
                .map(|s| (s.to_owned(), lessons.clone()))
                .to_vec();
            for (language, expected) in [(a, "a"), (b, "b")] {
                let mut records = records.clone();
                let mut restricted = restricted.clone();
                retain_dialect(language, &labels, &mut records, &mut restricted);
                assert_eq!(records.len(), 2);
                assert_eq!(records[0].1.as_deref(), Some("translation"));
                assert!(records[0].2.from_manual && records[0].2.from_tatoeba);
                assert_eq!(records[0].2.movie_ids, ["movie"]);
                assert_eq!(records[1].0, expected);
                assert_eq!(records[1].2.is_book_only(), language == b);
                assert_eq!(
                    restricted,
                    vec![
                        ("neutral".into(), lessons.clone()),
                        (expected.into(), lessons.clone())
                    ]
                );
            }
        }
    }

    fn cue(sentence: &str, start_ms: u32, end_ms: u32) -> SubtitleLine {
        SubtitleLine {
            sentence: sentence.to_string(),
            start_ms,
            end_ms,
        }
    }

    #[test]
    fn elision_apostrophes_are_not_quotes() {
        for ok in [
            "C'est bien de l'épaule.",
            "M'aimez-vous, ma douce ?",
            "Don't stop.",
        ] {
            assert!(!has_quote_apostrophe(ok), "{ok}");
            assert!(is_proper_sentence(ok, Language::French), "{ok}");
        }
        for quote in ["'Bonjour', dit-il.", "Il a dit 'non'.", "Rock 'n roll."] {
            assert!(has_quote_apostrophe(quote), "{quote}");
        }
    }

    /// End-to-end through the real segmenter. Skipped when the weights aren't
    /// on this machine (`LEXIDE_MODEL_DIR`, as lexide's own tests use).
    #[test]
    fn multi_sentence_cues_are_split_by_the_segmenter() {
        let Ok(dir) = std::env::var("LEXIDE_MODEL_DIR") else {
            eprintln!("LEXIDE_MODEL_DIR unset; skipping");
            return;
        };
        if !std::path::Path::new(&dir)
            .join("sentence_segmenter.safetensors")
            .exists()
        {
            eprintln!("no segmenter weights in LEXIDE_MODEL_DIR; skipping");
            return;
        }
        let SubtitleSegmenter::Rules(segmenter) =
            SubtitleSegmenter::for_language(Language::French).unwrap()
        else {
            panic!("French is segmented by rules")
        };
        let cues = [
            cue("On va la dépecer vive ! Lui arracher la langue !", 0, 2_000),
            cue("M. Godefroy ! Vous voilà.", 2_100, 3_000),
            cue("- Où est mon Daniel ? - Il est là.", 3_100, 4_000),
        ];
        assert_eq!(
            subtitle_sentences_by_rules(&cues, Language::French, "test", &segmenter),
            vec![
                "On va la dépecer vive !",
                "Lui arracher la langue !",
                "M. Godefroy !",
                "Vous voilà.",
                "Où est mon Daniel ?",
                "Il est là.",
            ]
        );
    }
}
