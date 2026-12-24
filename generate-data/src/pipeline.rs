//! The per-course corpus pipeline, shared between the main generate-data
//! binary and the standalone `usage_discovery` tool. Two independent
//! branches hang off `target_sentences::get_target_sentences`:
//!
//! - [`segment_corpus`]: tokenization → multiword-term patterns → unigram
//!   encoding → multiword matching → slot-loosened matching. Produces the
//!   segmented corpus ([`SegmentedCorpus`]) entirely in memory; the files it
//!   writes (sentence list, sources, vocabulary, encodings, diagnostics) are
//!   pure outputs, never re-read in the same run.
//! - [`translate_sentences`]: the translation pass, returning the
//!   translations map (and writing the translations file as an output).
//!
//! Segmentation never touches the translator, so tools that only need the
//! segmented corpus (sense discovery, embeddings) run without translation
//! credentials or cost. Every inner step is incremental (tokenization files
//! are load-or-extend caches, LLM calls hit the tysm cache), so a warm
//! invocation is fast and a cold one is simply the pipeline doing its
//! normal work.

use anyhow::Context;
use indexmap::IndexSet;
use language_utils::{
    Course, Gram, GramVocabEntry, MultiwordTermMatch, MultiwordTerms, SentenceInfo, SentenceSource,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::target_sentences::TargetSentences;
use crate::tokenize::{SentenceEncoder, TrainedEncoding};
use crate::translate::Translator;
use language_utils::GramInterners;

struct PhraseDetectionData {
    tokens: Option<lexide::Tokenization>, // we don't have this for grams
}
type PhraseDetectionDataMap = BTreeMap<Gram<String>, PhraseDetectionData>;

/// Deduplicates a pattern map where multiple grams may produce the same matcher pattern.
/// Convert language_utils PartOfSpeech to lexide PartOfSpeech.
fn convert_pos(pos: language_utils::PartOfSpeech) -> lexide::pos::PartOfSpeech {
    use language_utils::PartOfSpeech as LP;
    use lexide::pos::PartOfSpeech as XP;
    match pos {
        LP::Adj => XP::Adj,
        LP::Adp => XP::Adp,
        LP::Adv => XP::Adv,
        LP::Aux => XP::Aux,
        LP::Cconj => XP::Cconj,
        LP::Det => XP::Det,
        LP::Intj => XP::Intj,
        LP::Noun => XP::Noun,
        LP::Num => XP::Num,
        LP::Part => XP::Part,
        LP::Pron => XP::Pron,
        LP::Sconj => XP::Sconj,
        LP::Sym => XP::Sym,
        LP::Verb => XP::Verb,
    }
}

/// When exactly one gram in a duplicate group is from wiktionary, keeps that one.
/// When multiple are from wiktionary, keeps the shortest (then alphabetically first).
/// When none are from wiktionary, warns and skips the pattern entirely.
fn deduplicate_patterns<P: Eq + Hash + Clone>(
    patterns: BTreeMap<Gram<String>, P>,
    wiktionary_grams: &HashSet<Gram<String>>,
    gram_frequencies: &rustc_hash::FxHashMap<Gram<String>, u32>,
    alt_forms: &BTreeMap<String, String>,
    lang: language_utils::Language,
) -> BTreeMap<Gram<String>, P> {
    // Invert: group grams by their pattern value
    let mut by_pattern: rustc_hash::FxHashMap<P, Vec<Gram<String>>> =
        rustc_hash::FxHashMap::default();
    for (gram, pattern) in &patterns {
        by_pattern
            .entry(pattern.clone())
            .or_default()
            .push(gram.clone());
    }

    let mut result = BTreeMap::new();
    for (pattern, grams) in by_pattern {
        if grams.len() == 1 {
            result.insert(grams.into_iter().next().unwrap(), pattern);
            continue;
        }
        let wiktionary_entries: Vec<_> = grams
            .iter()
            .filter(|g| wiktionary_grams.contains(g))
            .cloned()
            .collect();
        // Prefer wiktionary entries, but fall back to all candidates
        let candidates = if wiktionary_entries.is_empty() {
            grams
        } else {
            wiktionary_entries
        };
        // Score each candidate: (is_alt_form, has_punct, lemma_mismatches, -frequency, char_count, text)
        let score = |g: &Gram<String>| {
            let s = g.to_display_string(lang);
            let is_alt_form = alt_forms.contains_key(&s);
            let has_punct = s
                .chars()
                .any(|c| c.is_ascii_punctuation() && c != '\'' && c != '-');
            let lemma_mismatches: usize = g
                .iter()
                .filter(|atom| match atom {
                    language_utils::Atom::Tok(word) => match &word.word_type {
                        language_utils::WordType::Heteronym(h) => word.text != h.lemma,
                        _ => false,
                    },
                    _ => false,
                })
                .count();
            let freq = gram_frequencies.get(g).copied().unwrap_or(0);
            (
                is_alt_form,
                has_punct,
                lemma_mismatches,
                std::cmp::Reverse(freq),
                s.chars().count(),
                s,
            )
        };
        let best = candidates.into_iter().min_by_key(score).unwrap();
        result.insert(best, pattern);
    }
    result
}

/// A course's output directories, created and canonicalized — a pure
/// derivation of the course.
pub struct CourseDirs {
    /// Shared corpus-derived caches: tokenizations, multiword terms, etymology,
    /// and morphemes. Dialects share `Language::corpus_code()` so these expensive
    /// per-text computations are reused without sharing course-filtered outputs.
    pub corpus_dir: PathBuf,
    /// Dialect-filtered sentence/source diagnostics, frequencies, pronunciation,
    /// and what is built on it (homophones, minimal pairs, audio).
    pub target_language_dir: PathBuf,
    pub native_specific_dir: PathBuf,
}

pub fn course_dirs(course: &Course) -> anyhow::Result<CourseDirs> {
    let out_dir = |name: &str, what: &str| -> anyhow::Result<PathBuf> {
        let dir = PathBuf::from(format!("./out/{name}"));
        std::fs::create_dir_all(&dir).with_context(|| format!("Failed to create {what}"))?;
        dir.canonicalize()
            .with_context(|| format!("Failed to canonicalize {what}"))
    };
    let corpus_dir = out_dir(course.target_language.corpus_code(), "corpus directory")?;
    let target_language_dir = out_dir(course.target_language.code(), "target language directory")?;

    let native_specific_dir = PathBuf::from(format!(
        "./out/{}_for_{}",
        course.target_language.code(),
        course.native_language.code()
    ));
    std::fs::create_dir_all(&native_specific_dir)
        .context("Failed to create native-specific directory")?;
    let native_specific_dir = native_specific_dir
        .canonicalize()
        .context("Failed to canonicalize native-specific output directory")?;

    Ok(CourseDirs {
        corpus_dir,
        target_language_dir,
        native_specific_dir,
    })
}

/// The banned-words list for a course's target language (empty if the file
/// doesn't exist).
pub fn load_banned_words(
    course: &Course,
) -> anyhow::Result<HashSet<language_utils::Heteronym<String>>> {
    let path = format!(
        "./generate-data/data/{}/banned_words.jsonl",
        course.target_language.corpus_code()
    );
    let path = Path::new(&path);
    if !path.exists() {
        return Ok(HashSet::new());
    }
    let content = std::fs::read_to_string(path).context("Failed to read banned words file")?;
    Ok(content
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str::<language_utils::Heteronym<String>>(line).unwrap())
        .collect())
}

/// The fewest occurrences a taught gram has. Training respects it too: a sentence
/// containing an untaught chunk is dropped, so a rarer chunk only costs sentences.
pub const MIN_TAUGHT_COUNT: u32 = 4;

/// Whether a course teaches a gram this frequent in its corpus. Each one
/// becomes a card and a dictionary entry, and what occurs in three sentences or
/// fewer is often not a real word, unless a manual sentence uses it.
pub fn teaches(gram: &Gram<String>, count: u32, manual_grams: &HashSet<Gram<String>>) -> bool {
    count >= MIN_TAUGHT_COUNT || manual_grams.contains(gram)
}

/// The learnable grams of the sentences someone added by hand (`manual.txt`).
pub fn manual_grams(
    sentences: &[(
        String,
        language_utils::ReadingSentence<Gram<String>, String>,
    )],
    manual: &HashSet<&str>,
) -> HashSet<Gram<String>> {
    sentences
        .iter()
        .filter(|(text, _)| manual.contains(text.as_str()))
        .flat_map(|(_, sentence)| {
            sentence
                .grams
                .iter()
                .filter_map(language_utils::SentenceGram::learnable)
                .map(|gram| gram.sense.gram.clone())
        })
        .collect()
}

/// Keep only sentences whose every learnable reading-tagged gram (gram, sense
/// and reading) the course [`teaches`].
pub fn drop_sentences_with_rare_grams(
    sentences: Vec<(
        String,
        language_utils::ReadingSentence<Gram<String>, String>,
    )>,
    gram_vocabulary: &[GramVocabEntry<String>],
    manual_grams: &HashSet<Gram<String>>,
) -> Vec<(
    String,
    language_utils::ReadingSentence<Gram<String>, String>,
)> {
    use language_utils::SentenceGram;
    let common: HashSet<_> =
        crate::frequencies::compute_reading_gram_frequencies(&sentences, gram_vocabulary)
            .into_iter()
            .filter(|entry| teaches(&entry.gram.sense.gram, entry.count, manual_grams))
            .map(|entry| entry.gram)
            .collect();
    sentences
        .into_iter()
        .filter(|(_, sentence)| {
            sentence.grams.iter().all(|gram| match gram {
                SentenceGram::Learnable(gram) => common.contains(gram),
                SentenceGram::Obvious(_) => true,
            })
        })
        .collect()
}

/// Decode sentence grams identically for pack generation and cache measurement.
pub fn sentence_grams(
    sentences: &[(String, language_utils::EncodedSentence)],
    nlp: &BTreeMap<String, SentenceInfo>,
    vocabulary: &[GramVocabEntry<String>],
    readings: &crate::readings::CorpusReadings,
    phrases: &BTreeMap<Gram<String>, language_utils::ReadingTaggedGram<Gram<String>, String>>,
) -> Vec<(
    String,
    language_utils::ReadingSentence<Gram<String>, String>,
)> {
    use language_utils::{ReadingTaggedGram, SentenceGram, SentenceGrams, TaggedGram};
    use lasso::Key;
    sentences
        .iter()
        .map(|(text, encoded)| {
            let grams: Vec<_> = encoded
                .tokens
                .iter()
                .enumerate()
                .map(|(index, &token)| {
                    let entry = &vocabulary[token.gram.into_usize()];
                    SentenceGram::from(entry.atoms.clone()).map(|gram| ReadingTaggedGram {
                        sense: TaggedGram {
                            gram,
                            sense: token.sense,
                        },
                        reading: readings.reading(text, index).map(str::to_owned),
                    })
                })
                .collect();
            let gram_set: HashSet<_> = grams
                .iter()
                .map(|gram| match gram {
                    SentenceGram::Learnable(g) | SentenceGram::Obvious(g) => &g.sense.gram,
                })
                .collect();
            let (multiword_terms, low_confidence_multiword_terms) = nlp
                .get(text)
                .map(|info| {
                    (
                        info.multiword_terms
                            .high_confidence
                            .iter()
                            .filter(|m| !gram_set.contains(&m.gram.gram))
                            .map(|m| m.map(|g| phrases[&g.gram].clone()))
                            .collect(),
                        info.multiword_terms
                            .low_confidence
                            .iter()
                            .filter(|m| !gram_set.contains(&m.gram.gram))
                            .map(|m| m.map(|g| phrases[&g.gram].clone()))
                            .collect(),
                    )
                })
                .unwrap_or_default();
            (
                text.clone(),
                SentenceGrams {
                    grams,
                    capitalize_first: encoded.capitalize_first,
                    multiword_terms,
                    low_confidence_multiword_terms,
                },
            )
        })
        .collect()
}

/// The matcher patterns compiled from multiword terms and the gram
/// vocabulary (also used by `main()` to run multiword detection over
/// secondary sentence sets like homophone practice).
pub struct MatchingPatterns {
    pub contiguous_lemma_patterns: BTreeMap<Gram<String>, Vec<(String, lexide::pos::PartOfSpeech)>>,
    pub discontinuous_lemma_patterns:
        BTreeMap<Gram<String>, Vec<(String, lexide::pos::PartOfSpeech)>>,
    pub tree_patterns: BTreeMap<Gram<String>, lexide::matching::TreeNode>,
    /// Instantiation gram → the entry it should be recorded as. Both of the
    /// pipeline's sources for that claim feed this one map: Wiktionary's
    /// "alternative form of" relations, and the citation forms the discovery
    /// lane mints (themselves ordinary multiword terms — see
    /// [`crate::usage_discovery::DiscoveredTerm::citation`]).
    ///
    /// Three invariants hold by construction, all established in
    /// [`build_citation_map`]:
    ///
    /// - No self-edges. A gram equal to its own citation is a group of one,
    ///   so it contributes nothing and is dropped.
    /// - Exactly one level deep. Chains are collapsed to their terminal form
    ///   and cycles are dropped, so no consumer walks the map.
    /// - Keys are restricted to grams present in `contiguous_lemma_patterns`,
    ///   so no entry dangles on something that can never match.
    pub citations: BTreeMap<Gram<String>, Gram<String>>,
}

/// Rewrite every match of an instantiation to the entry it realizes.
///
/// Each instantiation carries its own pattern and is attempted independently —
/// that is the whole reason paradigm expansion exists, since a lemma pattern
/// built from French "me" can never match "te" or "se". But whichever one
/// fires, what we record is the entry, so all of them accrue to one vocabulary
/// item instead of splitting into near-duplicates the learner meets
/// separately. This is also what finally makes Wiktionary's alternative-form
/// data do something: it has always been collected, but until now it only
/// broke ties in pattern dedup.
///
/// `matched_word_indices` is deliberately left alone: it points at the words
/// the variant actually bound, which is what graders and the UI need to
/// highlight, and those words are the variant's, not the citation's.
///
/// Rewriting can collide — two variants of one phrase matching the same words
/// both become the same citation match — so duplicates are collapsed
/// afterwards. Matches at different positions are distinct and both survive.
pub fn apply_citations(
    citations: &BTreeMap<Gram<String>, Gram<String>>,
    matches: &mut BTreeMap<String, MultiwordTerms<MultiwordTermMatch<Gram<String>>>>,
) {
    if citations.is_empty() {
        return;
    }
    let mut rewritten = 0usize;
    let mut rewrite = |terms: &mut Vec<MultiwordTermMatch<Gram<String>>>| {
        for term in terms.iter_mut() {
            if let Some(citation) = citations.get(&term.gram) {
                term.gram = citation.clone();
                rewritten += 1;
            }
        }
        terms.sort();
        terms.dedup();
    };
    for terms in matches.values_mut() {
        rewrite(&mut terms.high_confidence);
        rewrite(&mut terms.low_confidence);
    }
    if rewritten > 0 {
        println!("Citations: rewrote {rewritten} matches to their citation form");
    }
}

/// Collapse `a → b → c` to `a → c` so the map is exactly one level deep and no
/// consumer has to walk it.
///
/// Wiktionary genuinely contains chains, and that data is not ours to reject,
/// so a chain is resolved rather than refused. A cycle has no terminal form to
/// resolve to, so its members are dropped and returned for reporting.
fn collapse_chains<T: Ord + Clone>(edges: &BTreeMap<T, T>) -> (BTreeMap<T, T>, Vec<T>) {
    let mut cycles = Vec::new();
    let resolved = edges
        .iter()
        .filter_map(|(from, to)| {
            let mut target = to;
            let mut seen: BTreeSet<&T> = BTreeSet::from([from]);
            while let Some(next) = edges.get(target) {
                if !seen.insert(target) {
                    cycles.push(from.clone());
                    return None;
                }
                target = next;
            }
            (target != from).then(|| (from.clone(), target.clone()))
        })
        .collect();
    (resolved, cycles)
}

/// Build the citation map: every gram that should be recorded as some other
/// gram when it matches.
///
/// Two sources, deliberately one map. Wiktionary states "alternative form of"
/// relations between page titles, and the discovery lane states which mined
/// variants realize which phrase; both are the same claim — this surface is an
/// instantiation, that one is the entry — and both want the same effect on a
/// match, so they get one mechanism rather than two that drift.
///
/// Filtering happens here rather than at either source so the discovery record
/// stays a faithful account of what the judge proposed (the property the
/// append-only adoption log relies on), hand edits to it get the same checks,
/// and the Wiktionary data is taken as-is rather than being pre-cleaned.
fn build_citation_map(
    language: language_utils::Language,
    matchable: &BTreeMap<Gram<String>, Vec<(String, lexide::pos::PartOfSpeech)>>,
    alt_forms: &BTreeMap<String, String>,
    term_grams: &BTreeMap<String, Gram<String>>,
) -> anyhow::Result<BTreeMap<Gram<String>, Gram<String>>> {
    let mut citations: BTreeMap<Gram<String>, Gram<String>> = BTreeMap::new();
    let (mut self_edges, mut unresolved) = (0usize, 0usize);
    let mut add = |from: Gram<String>, to: Gram<String>| {
        if from == to {
            self_edges += 1;
        } else {
            citations.insert(from, to);
        }
    };
    for (alt, canonical) in alt_forms {
        // The canonical is parsed out of wikitext and need not be a multiword
        // term itself, in which case we have no tokenization and so no gram
        // for it. Those relations are dropped rather than tokenized: they do
        // nothing today either, so resolving the ones we can is already a
        // strict improvement.
        match (term_grams.get(alt), term_grams.get(canonical)) {
            (Some(from), Some(to)) => add(from.clone(), to.clone()),
            (Some(_), None) => unresolved += 1,
            _ => {}
        }
    }
    for entry in crate::usage_discovery::load_discovered_terms(language)? {
        if let Some(citation) = entry.citation {
            add(entry.gram, citation);
        }
    }

    // Collapse before filtering: a chain may pass through a gram that lost
    // its pattern to dedup, and its members must still resolve to the
    // terminal form rather than stopping at the unmatchable middle.
    let (mut resolved, cycles) = collapse_chains(&citations);
    if !cycles.is_empty() {
        log::warn!(
            "citations[{}]: dropped {} entries in alternative-form cycles (e.g. {})",
            language.code(),
            cycles.len(),
            cycles
                .first()
                .map(|g| g.to_display_string(language))
                .unwrap_or_default(),
        );
    }
    // A key with no pattern can never match, so its entry would only ever
    // dangle. Both sources produce these: a variant the trainer pruned, an
    // alt form pattern dedup collapsed.
    let before = resolved.len();
    resolved.retain(|from, _| matchable.contains_key(from));
    let unmatchable = before - resolved.len();
    println!(
        "Citations: {} entries ({self_edges} self-cited, {unmatchable} unmatchable, \
         {unresolved} alt forms whose canonical is not a term)",
        resolved.len(),
    );
    Ok(resolved)
}

/// Which measured dependencies remain unknown. Slot answers can change only
/// overlays, never the already-trained/encoded sentence tokens used by B/C.
#[derive(Debug, Default, Clone, Copy, serde::Serialize)]
pub struct SegmentationMeasurement {
    pub encoding_misses: u64,
    pub overlay_misses: u64,
}
impl SegmentationMeasurement {
    pub fn readings_ready(self) -> bool {
        self.encoding_misses == 0
    }
    pub fn overlays_ready(self) -> bool {
        self.readings_ready() && self.overlay_misses == 0
    }
}

/// The segmented corpus: every sentence in its canonical encoded form with
/// its multiword matches, the vocabulary that decodes it, and the machinery
/// to segment new sentences the same way.
pub struct SegmentedCorpus {
    pub measurement: SegmentationMeasurement,
    /// App sentences (multiword-matched).
    pub nlp_sentences: BTreeMap<String, SentenceInfo>,
    /// Restricted (Pimsleur) sentences: encoded, but never multiword-matched.
    pub restricted_nlp_sentences: BTreeMap<String, SentenceInfo>,
    /// Gram vocabulary; index = encoded token key's `into_usize()`.
    pub gram_vocabulary: Vec<GramVocabEntry<String>>,
    /// The interners behind the vocabulary (decode goes through these).
    pub interners: GramInterners,
    pub patterns: MatchingPatterns,
    /// Encoder for sentences minted after training (homophone practice).
    pub encoder: SentenceEncoder,
}

/// Build the segmented corpus for a course. No translation happens here; the
/// sentence set is every sentence_corpus app sentence (deduplicated by text).
pub async fn segment_corpus(
    course: &Course,
    sentence_corpus: &TargetSentences,
    scratch: Option<&Path>,
) -> anyhow::Result<SegmentedCorpus> {
    let course = *course;
    let measurement_started = tysm::measurement::misses();
    let mut timer = crate::StageTimer::new();
    // Sample runs seed their input caches in scratch; every incremental cache
    // and derived output stays there, without changing any matching logic.
    let (corpus_dir, target_language_dir) = if let Some(scratch) = scratch {
        (scratch.to_owned(), scratch.to_owned())
    } else {
        let dirs = course_dirs(&course)?;
        (dirs.corpus_dir, dirs.target_language_dir)
    };
    let banned_words = load_banned_words(&course)?;

    // The sentence set: sentence_corpus app sentences, deduplicated by text (last
    // source wins, matching the old BTreeMap-collect behavior). Written out
    // as pure outputs — the in-memory maps are the source of truth below.
    let sources_by_text: BTreeMap<&str, &SentenceSource> = sentence_corpus
        .app_sentences
        .iter()
        .map(|(text, _, source)| (text.as_str(), source))
        .collect();
    if sources_by_text.len() < 10 {
        panic!("Too few sentences: {}", sources_by_text.len());
    }
    {
        let file = File::create(target_language_dir.join("target_language_sentences.jsonl"))
            .context("Failed to create target language sentences file")?;
        let mut writer = BufWriter::new(file);
        for text in sources_by_text.keys() {
            writeln!(writer, "{}", serde_json::to_string(text)?)?;
        }
        writer.flush()?;

        let file = File::create(target_language_dir.join("sentence_sources.jsonl"))
            .context("Failed to create sentence sources file")?;
        let mut writer = BufWriter::new(file);
        for (text, source) in &sources_by_text {
            writeln!(writer, "{}", serde_json::to_string(&(text, source))?)?;
        }
        writer.flush()?;
    }

    // Tokenize (incremental cache file: already-processed sentences load).
    let sentences: Vec<String> = sources_by_text.keys().map(|s| s.to_string()).collect();
    let tokenize_app = async {
        crate::nlp::process_sentences(
            sentences,
            &corpus_dir.join("target_language_sentences_tokenization.jsonl"),
            course.target_language,
        )
        .await
        .context("Failed to process sentences tokenization")
    };
    let tokenize_restricted = async {
        let texts: Vec<String> = sentence_corpus
            .restricted_sentences
            .iter()
            .map(|(s, _)| s.clone())
            .collect();
        if texts.is_empty() {
            Ok(BTreeMap::new())
        } else {
            crate::nlp::process_sentences(
                texts,
                &corpus_dir.join("restricted_sentences_tokenization.jsonl"),
                course.target_language,
            )
            .await
            .context("Failed to process restricted sentences tokenization")
        }
    };
    let tokenize_terms = async {
        let terms = crate::wiktionary_terms::ensure_multiword_terms_file(&course, &corpus_dir)
            .await
            .context("Failed to ensure multiword terms file exists")?;
        let alt_forms = crate::wiktionary_terms::download_alt_forms(&terms, &corpus_dir)
            .await
            .context("Failed to download alt forms")?;
        let tokens = crate::nlp::process_sentences(
            terms,
            &corpus_dir.join("target_language_multiword_terms_tokenization.jsonl"),
            course.target_language,
        )
        .await
        .context("Failed to process multiword terms tokenization")?;
        anyhow::Ok((alt_forms, tokens))
    };
    // The three caches are disjoint; nothing interns until all three finish.
    // Measurement uses process-global stage labels, so retain its serial path.
    let (
        sentences_tokenizations,
        restricted_tokenizations,
        (wiktionary_alt_forms, multiword_terms_tokenizations),
    ) = if tysm::measurement::enabled() {
        (
            tokenize_app.await?,
            tokenize_restricted.await?,
            tokenize_terms.await?,
        )
    } else {
        tokio::try_join!(
            crate::StageTimer::run("app tokenization", tokenize_app),
            crate::StageTimer::run("restricted tokenization", tokenize_restricted),
            crate::StageTimer::run("multiword terms + tokenization", tokenize_terms),
        )?
    };
    timer.lap("tokenization fork");

    // Convert tokenizations to literals (without multiword detection)
    // Multiword detection will happen later, after unigram training
    let sentence_literals =
        crate::nlp::convert_tokens_to_literals(&sentences_tokenizations, course.target_language);

    // Filter out sentences containing banned words before gram processing
    let sentence_literals: BTreeMap<String, Vec<language_utils::Literal<String>>> =
        sentence_literals
            .into_iter()
            .filter(|(_, words)| {
                !words.iter().any(|word| {
                    word.heteronym()
                        .map(|h| banned_words.contains(h))
                        .unwrap_or(false)
                })
            })
            .collect();

    // Filter out sentences containing unknown (X) POS tags
    let (sentence_literals, unknown): (BTreeMap<_, _>, BTreeMap<_, _>) =
        sentence_literals.into_iter().partition(|(_, words)| {
            !words.iter().any(|word| {
                matches!(
                    &word.word.word_type,
                    language_utils::WordType::Other(language_utils::OtherWord {
                        other_tag: language_utils::OtherWordType::X
                    })
                )
            })
        });
    let sentence_literals: BTreeMap<String, Vec<language_utils::Literal<String>>> =
        sentence_literals;
    if !unknown.is_empty() {
        println!(
            "Dropped {} sentences with a word of unknown type (X), e.g. {:?}",
            unknown.len(),
            unknown
                .keys()
                .step_by((unknown.len() / 5).max(1))
                .take(5)
                .collect::<Vec<_>>()
        );
    }

    // Restricted literals keep their original merge order below.
    let restricted_literals =
        crate::nlp::convert_tokens_to_literals(&restricted_tokenizations, course.target_language);
    timer.lap("literals + filters");

    // Merge restricted literals into sentence_literals for unigram training.
    // BTreeMap insert means duplicates (sentences in both sets) are naturally handled.
    let mut all_sentence_literals = sentence_literals.clone();
    for (text, lits) in &restricted_literals {
        all_sentence_literals
            .entry(text.clone())
            .or_insert_with(|| lits.clone());
    }

    // Filter out "multiword terms" that tokenized to a single token —
    // these are inflected forms or bad tokenizations, not real multi-word expressions
    let multiword_terms_tokenizations: BTreeMap<String, lexide::Tokenization> =
        multiword_terms_tokenizations
            .into_iter()
            .filter(|(term, tokens)| {
                if tokens.tokens().len() <= 1 {
                    log::info!(
                        "Dropping single-token multiword term: {:?} ({} tokens)",
                        term,
                        tokens.tokens().len()
                    );
                    false
                } else {
                    true
                }
            })
            .collect();

    // Convert multiword term tokenizations to grams for seeding into unigram
    timer.lap("multiword term filtering");
    let multiword_term_literals = crate::nlp::convert_tokens_to_literals(
        &multiword_terms_tokenizations,
        course.target_language,
    );
    // Surface → gram for every multiword term. Kept as a map (rather than
    // just the grams) because the alt-form data is stated in surfaces and has
    // to be resolved through it to join the citation map.
    let term_grams: BTreeMap<String, Gram<String>> = multiword_term_literals
        .iter()
        .map(|(term, lits)| {
            let (atoms, _) = language_utils::literals_to_atoms(lits, course.target_language);
            (term.clone(), Gram::from(atoms))
        })
        .collect();
    let seed_grams: Vec<Gram<String>> = term_grams.values().cloned().collect();
    let wiktionary_grams: HashSet<Gram<String>> = seed_grams.iter().cloned().collect();

    // Train supertokens; the vocabulary, every sentence's encoding, and the
    // encoder come back in memory (the files are pure outputs).
    let TrainedEncoding {
        gram_vocabulary,
        interners,
        encoded_sentences,
        encoder,
    } = crate::tokenize::train_supertokens_and_write_diagnostics(
        &all_sentence_literals,
        course.target_language,
        &corpus_dir,
        &seed_grams,
    );
    timer.lap("unigram training");

    // Get set of terms that are known to be discontinuous (had "..." in source files)
    let discontinuous_terms = crate::wiktionary_terms::get_discontinuous_terms(&course);

    // Build phrase detection map from both Wiktionary multiword terms and unigram-learned multi-atom grams
    let mut discontinuous_grams: std::collections::HashSet<Gram<String>> =
        std::collections::HashSet::new();
    let phrase_detection_map: PhraseDetectionDataMap = {
        let mut map = PhraseDetectionDataMap::new();
        // Wiktionary/lexide multiword terms (with tokens)
        for (phrase, lits) in &multiword_term_literals {
            let (atoms, _) = language_utils::literals_to_atoms(lits, course.target_language);
            let gram = Gram::from(atoms);
            let tokens = multiword_terms_tokenizations.get(phrase).cloned();
            if discontinuous_terms.contains(phrase) {
                discontinuous_grams.insert(gram.clone());
            }
            map.insert(gram, PhraseDetectionData { tokens });
        }
        // Unigram-learned multi-atom grams (no tokens)
        for entry in &gram_vocabulary {
            if entry.atoms.len() > 1 {
                map.entry(entry.atoms.clone())
                    .or_insert(PhraseDetectionData { tokens: None });
            }
        }
        map
    };

    // Pre-compute matcher data from phrase detection map
    let lang = course.target_language;
    let lemma_patterns: BTreeMap<Gram<String>, Vec<(String, lexide::pos::PartOfSpeech)>> =
        phrase_detection_map
            .iter()
            .filter_map(|(gram, data)| {
                // If we have lexide tokens, use their lemmas and POS
                if let Some(tokens) = data.tokens.as_ref() {
                    if tokens.tokens().len() <= 1 {
                        return None;
                    }
                    return Some((
                        gram.clone(),
                        tokens
                            .tokens()
                            .iter()
                            .map(|t| (t.lemma.lemma.clone(), t.pos))
                            .collect(),
                    ));
                }
                // For unigram-discovered grams without lexide tokens,
                // build lemma+POS patterns from the gram's atoms directly
                if gram.len() <= 1 {
                    return None;
                }
                let lemma_pos_pairs: Vec<(String, lexide::pos::PartOfSpeech)> = gram
                    .iter()
                    .filter_map(|atom| match atom {
                        language_utils::Atom::Tok(word) => match &word.word_type {
                            language_utils::WordType::Heteronym(h) => {
                                Some((h.lemma.clone(), convert_pos(h.pos)))
                            }
                            _ => None,
                        },
                        _ => None,
                    })
                    .collect();
                // Only include if we got a lemma+POS for every atom
                if lemma_pos_pairs.len() == gram.len() {
                    Some((gram.clone(), lemma_pos_pairs))
                } else {
                    None
                }
            })
            .collect();

    let tree_patterns: BTreeMap<Gram<String>, lexide::matching::TreeNode> = phrase_detection_map
        .iter()
        .filter_map(|(gram, data)| {
            let tokens = data.tokens.as_ref()?;
            let tokenization = tokens.clone();
            let tree = lexide::matching::TreeNode::try_from(tokenization).ok()?;
            Some((gram.clone(), tree))
        })
        .collect();

    // Build frequency map for deduplication heuristic
    let gram_freq_map: rustc_hash::FxHashMap<Gram<String>, u32> = gram_vocabulary
        .iter()
        .map(|entry| (entry.atoms.clone(), entry.frequency))
        .collect();

    // Deduplicate patterns: if two grams produce the same matcher, prefer the wiktionary one
    let lemma_patterns_before: std::collections::HashSet<Gram<String>> =
        lemma_patterns.keys().cloned().collect();
    let lemma_patterns = deduplicate_patterns(
        lemma_patterns,
        &wiktionary_grams,
        &gram_freq_map,
        &wiktionary_alt_forms,
        lang,
    );
    // Remove tree_patterns for grams that were deduplicated away by lemma dedup
    let lemma_survivors: std::collections::HashSet<Gram<String>> =
        lemma_patterns.keys().cloned().collect();
    let tree_patterns: BTreeMap<_, _> = tree_patterns
        .into_iter()
        .filter(|(gram, _)| {
            // Keep if it wasn't in lemma_patterns to begin with, or if it survived dedup
            !lemma_patterns_before.contains(gram) || lemma_survivors.contains(gram)
        })
        .collect();
    let tree_patterns = deduplicate_patterns(
        tree_patterns,
        &wiktionary_grams,
        &gram_freq_map,
        &wiktionary_alt_forms,
        lang,
    );

    // Split discontinuous patterns into their own map, but keep them in the
    // contiguous map too so truly contiguous occurrences still get high confidence
    // from the LemmaMatcher.
    let discontinuous_lemma_patterns: BTreeMap<
        Gram<String>,
        Vec<(String, lexide::pos::PartOfSpeech)>,
    > = lemma_patterns
        .iter()
        .filter(|(gram, _)| discontinuous_grams.contains(gram))
        .map(|(gram, lemma_pos_pairs)| (gram.clone(), lemma_pos_pairs.clone()))
        .collect();
    let contiguous_lemma_patterns = lemma_patterns;
    let citations = build_citation_map(
        course.target_language,
        &contiguous_lemma_patterns,
        &wiktionary_alt_forms,
        &term_grams,
    )?;

    // Run multiword detection (after unigram training)
    let mut multiword_matches = crate::nlp::generate_nlp_sentences(
        &sentence_literals,
        &sentences_tokenizations,
        &contiguous_lemma_patterns,
        &discontinuous_lemma_patterns,
        &tree_patterns,
    )
    .await
    .context("Failed to generate NLP sentences")?;
    timer.lap("multiword matching");

    let before_slots = tysm::measurement::misses();
    // Slot-loosened multiword matching: citation forms like "arriver à
    // quelqu'un" contain placeholder words that never appear literally in
    // real sentences, so their tree patterns above never fire. Compile
    // loosened realizations of the argument slots (slot filled by any
    // nominal, or realized as a clitic pronoun), match them, LLM-grade a
    // sample per (term, realization), and merge the survivors.
    'slot_overlays: {
        use crate::slot_analysis::{self, SlotRealization};

        tysm::measurement::stage(&format!(
            "{}:slot-analysis:{}",
            course.target_language.code(),
            course.native_language.code()
        ));
        let slot_specs = match slot_analysis::analyze_slots(
            &course,
            &multiword_terms_tokenizations,
            &target_language_dir,
        )
        .await
        .context("Failed to analyze multiword term slots")
        {
            Ok(specs) => specs,
            Err(error)
                if tysm::measurement::enabled() && crate::measurement::is_cache_miss(&error) =>
            {
                // Unknown hints block overlays, not the already-known encodings.
                // No missing hint/spec response is replaced with a fake answer.
                break 'slot_overlays;
            }
            Err(error) => return Err(error),
        };

        // Clitic realizations are high-precision; process them first so a
        // sentence matching both realizations lands in high confidence.
        let mut slot_patterns: Vec<(
            &String,
            Gram<String>,
            SlotRealization,
            lexide::matching::PatternNode,
        )> = Vec::new();
        for (term, specs) in &slot_specs {
            let (Some(tokens), Some(lits)) = (
                multiword_terms_tokenizations.get(term),
                multiword_term_literals.get(term),
            ) else {
                continue;
            };
            let (atoms, _) = language_utils::literals_to_atoms(lits, course.target_language);
            let gram = Gram::from(atoms);
            for (realization, pattern) in slot_analysis::compile_realizations(tokens, specs) {
                slot_patterns.push((term, gram.clone(), realization, pattern));
            }
        }
        slot_patterns.sort_by_key(|(term, _, realization, _)| {
            (std::cmp::Reverse(*realization), term.to_string())
        });

        timer.lap("slot analysis + compile");
        let matches_per_pattern = slot_analysis::find_slot_matches(
            &sentences_tokenizations,
            &slot_patterns
                .iter()
                .map(|(_, _, _, p)| p.clone())
                .collect::<Vec<_>>(),
        );

        timer.lap("slot matching");
        // Grade every pattern's sample in one batch, then keep only the
        // realizations that clear the precision bar. Per-pattern detail
        // goes to a TSV rather than the log — there are thousands of
        // patterns for a language like English.
        let mut slot_samples = slot_analysis::MatchSamples::load(
            target_language_dir.join("slot_match_samples.jsonl"),
        )?;
        let grade_requests: Vec<slot_analysis::GradeRequest> = slot_patterns
            .iter()
            .zip(&matches_per_pattern)
            .filter(|(_, matched)| !matched.is_empty())
            .map(|((term, _, realization, _), matched)| {
                slot_analysis::GradeRequest::new(
                    (*term).clone(),
                    *realization,
                    matched,
                    &mut slot_samples,
                )
            })
            .collect();
        slot_samples.save()?;
        tysm::measurement::stage(&format!(
            "{}:slot-grading:{}",
            course.target_language.code(),
            course.native_language.code()
        ));
        let graded = slot_analysis::grade_patterns(&grade_requests)
            .await
            .context("Failed to grade slot patterns")?;

        let summary_path = target_language_dir.join("slot_patterns.tsv");
        slot_analysis::write_summary(&summary_path, &graded)
            .context("Failed to write slot pattern summary")?;

        let kept_patterns: HashSet<(&str, SlotRealization)> = graded
            .iter()
            .filter(|g| g.kept())
            .map(|g| (g.term.as_str(), g.realization))
            .collect();

        let mut kept_matches = 0usize;
        for ((term, gram, realization, _), matched) in
            slot_patterns.iter().zip(&matches_per_pattern)
        {
            if !kept_patterns.contains(&(term.as_str(), *realization)) {
                continue;
            }
            for slot_match in matched {
                let Some(terms) = multiword_matches.get_mut(&slot_match.sentence) else {
                    continue;
                };
                if terms.high_confidence.iter().any(|t| t.gram == *gram)
                    || terms.low_confidence.iter().any(|t| t.gram == *gram)
                {
                    continue;
                }
                let term = language_utils::MultiwordTermMatch {
                    gram: gram.clone(),
                    matched_word_indices: slot_match
                        .matched_token_indices
                        .iter()
                        .map(|&i| i as u16)
                        .collect(),
                };
                match realization {
                    SlotRealization::Clitic | SlotRealization::Infinitive => {
                        terms.high_confidence.push(term)
                    }
                    SlotRealization::Filled => terms.low_confidence.push(term),
                }
                kept_matches += 1;
            }
        }
        println!(
            "Slot patterns: {} graded, {} kept, {kept_matches} sentence matches added (details: {})",
            graded.len(),
            kept_patterns.len(),
            summary_path.display(),
        );
    }

    timer.lap("slot grading + merge");

    // Every variant of a discovered phrase gets its own pattern and is
    // attempted independently, but whichever one fires, the match records the
    // phrase's citation form. Applied after slot merging so it covers every
    // match in the map.
    apply_citations(&citations, &mut multiword_matches);

    // Assemble the corpus: every filtered sentence in its canonical encoded
    // form, paired with its matches.
    let empty_terms = || MultiwordTerms {
        high_confidence: Vec::new(),
        low_confidence: Vec::new(),
    };
    let assemble =
        |texts: &mut dyn Iterator<Item = &String>,
         matches: &mut BTreeMap<String, MultiwordTerms<MultiwordTermMatch<Gram<String>>>>|
         -> BTreeMap<String, SentenceInfo> {
            let mut out = BTreeMap::new();
            let mut unencoded = 0usize;
            for text in texts {
                let Some(sentence) = encoded_sentences.get(text) else {
                    unencoded += 1;
                    continue;
                };
                out.insert(
                    text.clone(),
                    SentenceInfo {
                        untaught_meanings: Vec::new(),
                        sentence: sentence.clone(),
                        multiword_terms: matches.remove(text).unwrap_or_else(empty_terms).map(
                            |term| {
                                term.map(|gram| language_utils::TaggedGram {
                                    gram: gram.clone(),
                                    sense: None,
                                })
                            },
                        ),
                    },
                );
            }
            if unencoded > 0 {
                log::warn!("{unencoded} sentences had no encoding and were dropped");
            }
            out
        };
    let nlp_sentences = assemble(&mut sentence_literals.keys(), &mut multiword_matches);
    let restricted_nlp_sentences = assemble(
        &mut restricted_literals
            .keys()
            .filter(|k| !sentence_literals.contains_key(*k)),
        &mut BTreeMap::new(),
    );
    timer.lap("corpus assembly");
    println!(
        "Segmented corpus: {} app sentences, {} restricted-only",
        nlp_sentences.len(),
        restricted_nlp_sentences.len(),
    );

    Ok(SegmentedCorpus {
        measurement: SegmentationMeasurement {
            encoding_misses: before_slots - measurement_started,
            overlay_misses: tysm::measurement::misses() - before_slots,
        },
        nlp_sentences,
        restricted_nlp_sentences,
        gram_vocabulary,
        interners,
        patterns: MatchingPatterns {
            citations,
            contiguous_lemma_patterns,
            discontinuous_lemma_patterns,
            tree_patterns,
        },
        encoder,
    })
}

/// Translate supplied sentences into the course's native language.
/// (osmo-cached; warmed before this stage). Returns text → translations —
/// sentences with no usable translation are absent from the map, which is
/// how downstream pack assembly excludes them. The caller merges translation
/// passes before writing their combined output.
pub async fn translate_sentences<'a>(
    course: &Course,
    sentences: impl ExactSizeIterator<Item = (&'a str, Option<&'a str>)>,
    translator: &Translator,
    token_counts: &BTreeMap<String, usize>,
) -> anyhow::Result<BTreeMap<String, Vec<String>>> {
    let course = *course;
    let total = sentences.len() as u64;
    let translate_label = format!(
        "translations {} → {}",
        course.target_language.iso_639_1(),
        course.native_language.iso_639_1(),
    );
    let pb = indicatif::ProgressBar::new(total);
    pb.set_style(
        indicatif::ProgressStyle::default_bar()
            .template(&format!("{{spinner:.green}} [{{elapsed_precise}}] [{{bar:40.cyan/blue}}] {{pos}}/{{len}} {translate_label} ({{per_sec}}, {{msg}}, {{eta}})"))
            .unwrap()
            .progress_chars("#>-"),
    );
    pb.enable_steady_tick(std::time::Duration::from_millis(100));

    use futures::{StreamExt, TryStreamExt};
    let pb_ref = &pb;
    let all_translations: BTreeMap<String, IndexSet<String>> = futures::stream::iter(
        sentences.map(|(target_language_sentence, native_sentence)| async move {
            let translation_set = translator
                .sentence_translations(target_language_sentence, native_sentence)
                .await?;
            pb_ref.inc(1);
            anyhow::Ok((target_language_sentence.to_owned(), translation_set))
        }),
    )
    .buffer_unordered(100)
    .try_collect()
    .await?;

    pb.finish_with_message(format!(
        "~${:.4} cumulative · {} calls",
        translator.cost_estimate_usd(),
        translator.api_calls()
    ));
    let review_client = (course.target_language == language_utils::Language::Japanese)
        .then(|| translator.review_client());
    let decisions = translator.decisions();

    let mut translations: BTreeMap<String, Vec<String>> = all_translations
        .into_iter()
        .filter(|(_, set)| !set.is_empty())
        .map(|(text, set)| (text, set.into_iter().collect()))
        .collect();

    if let Some(client) = review_client {
        crate::translation_review::review(
            course,
            decisions,
            token_counts,
            &mut translations,
            &client,
        )
        .await?;
    }

    Ok(translations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_misses_do_not_block_readings_but_encoding_misses_do() {
        let overlay = SegmentationMeasurement {
            encoding_misses: 0,
            overlay_misses: 2,
        };
        assert!(overlay.readings_ready());
        assert!(!overlay.overlays_ready());
        let encoding = SegmentationMeasurement {
            encoding_misses: 1,
            overlay_misses: 0,
        };
        assert!(!encoding.readings_ready());
        assert!(!encoding.overlays_ready());
    }

    #[test]
    fn rare_grams_of_manual_sentences_are_taught() {
        use language_utils::{
            Atom, Heteronym, PartOfSpeech, ReadingTaggedGram, SentenceGram, SentenceGrams,
            TaggedGram, Word, WordType,
        };
        let gram = |text: &str| {
            Gram(vec![Atom::Tok(Word {
                text: text.into(),
                word_type: WordType::Heteronym(Heteronym {
                    word: text.into(),
                    lemma: text.into(),
                    pos: PartOfSpeech::Noun,
                }),
            })])
        };
        let (cat, jowl, wattle) = (gram("cat"), gram("jowl"), gram("wattle"));
        let vocabulary: Vec<_> = [&cat, &jowl, &wattle]
            .into_iter()
            .map(|atoms| GramVocabEntry {
                atoms: atoms.clone(),
                frequency: 1,
            })
            .collect();
        let sentence = |text: &str, grams: &[&Gram<String>]| {
            (
                text.to_owned(),
                SentenceGrams {
                    grams: grams
                        .iter()
                        .map(|&gram| {
                            SentenceGram::Learnable(ReadingTaggedGram::without_reading(
                                TaggedGram {
                                    gram: gram.clone(),
                                    sense: None,
                                },
                            ))
                        })
                        .collect(),
                    capitalize_first: false,
                    multiword_terms: vec![],
                    low_confidence_multiword_terms: vec![],
                },
            )
        };
        let sentences = vec![
            sentence("1", &[&cat]),
            sentence("2", &[&cat]),
            sentence("3", &[&cat]),
            sentence("4", &[&cat]),
            sentence("jowl", &[&cat, &jowl]),
            sentence("wattle", &[&cat, &wattle]),
        ];
        let kept = |manual: &[&str]| {
            let manual_grams = manual_grams(&sentences, &manual.iter().copied().collect());
            drop_sentences_with_rare_grams(sentences.clone(), &vocabulary, &manual_grams)
                .into_iter()
                .map(|(text, _)| text)
                .collect::<Vec<_>>()
        };
        assert_eq!(kept(&[]), ["1", "2", "3", "4"]);
        assert_eq!(kept(&["jowl"]), ["1", "2", "3", "4", "jowl"]);
        let manual_grams = manual_grams(&sentences, &HashSet::from(["jowl"]));
        assert!(teaches(&jowl, 1, &manual_grams));
        assert!(!teaches(&wattle, 1, &manual_grams));
        assert!(teaches(&wattle, 4, &manual_grams));
    }

    #[test]
    fn multi_atom_overlays_do_not_change_unigram_frequency_inputs() {
        use language_utils::{
            Atom, Heteronym, PartOfSpeech, SentenceGram, SentenceGrams, TaggedGram, Word, WordType,
        };
        let word = |text: &str| {
            Atom::Tok(Word {
                text: text.into(),
                word_type: WordType::Heteronym(Heteronym {
                    word: text.into(),
                    lemma: text.into(),
                    pos: PartOfSpeech::Noun,
                }),
            })
        };
        let first = Gram(vec![word("help")]);
        let second = Gram(vec![word("person")]);
        let phrase = Gram(vec![word("help"), word("someone")]);
        let vocabulary = [first.clone(), second.clone(), phrase.clone()]
            .into_iter()
            .map(|atoms| GramVocabEntry {
                atoms,
                frequency: 4,
            })
            .collect::<Vec<_>>();
        let sentences = (0..4)
            .map(|i| {
                (
                    format!("sentence {i}"),
                    SentenceGrams {
                        grams: vec![
                            SentenceGram::Learnable(TaggedGram {
                                gram: first.clone(),
                                sense: None,
                            }),
                            SentenceGram::Learnable(TaggedGram {
                                gram: second.clone(),
                                sense: None,
                            }),
                        ],
                        capitalize_first: false,
                        multiword_terms: vec![],
                        low_confidence_multiword_terms: vec![],
                    },
                )
            })
            .collect::<Vec<_>>();
        let mut sentences: Vec<_> = sentences
            .into_iter()
            .map(|(text, sentence)| {
                (
                    text,
                    sentence.map(language_utils::ReadingTaggedGram::without_reading),
                )
            })
            .collect();
        let words = |sentences: &[_]| {
            pack_builder::aggregate_sense_frequencies(
                &crate::frequencies::compute_reading_gram_frequencies(sentences, &vocabulary),
            )
            .into_iter()
            .filter(|entry| entry.gram.gram.len() == 1)
            .map(|entry| (entry.gram, entry.count))
            .collect::<Vec<_>>()
        };
        let before = words(&sentences);
        for (_, sentence) in &mut sentences {
            sentence.multiword_terms.push(MultiwordTermMatch {
                gram: language_utils::ReadingTaggedGram::without_reading(TaggedGram {
                    gram: phrase.clone(),
                    sense: None,
                }),
                matched_word_indices: vec![0, 1],
            });
        }
        assert_eq!(before, words(&sentences));
    }

    fn edges(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn chains_collapse_to_their_terminal_form() {
        let (resolved, cycles) = collapse_chains(&edges(&[("a", "b"), ("b", "c")]));
        assert!(cycles.is_empty());
        // Every member points at "c" directly, so a consumer never walks.
        assert_eq!(resolved, edges(&[("a", "c"), ("b", "c")]));
    }

    #[test]
    fn cycles_are_dropped_not_walked_forever() {
        let (resolved, cycles) = collapse_chains(&edges(&[("a", "b"), ("b", "a"), ("x", "y")]));
        assert_eq!(cycles, vec!["a".to_string(), "b".to_string()]);
        // The unrelated edge survives — one bad Wiktionary loop must not take
        // the rest of the map with it.
        assert_eq!(resolved, edges(&[("x", "y")]));
        // A self-loop has no terminal form either.
        let (resolved, cycles) = collapse_chains(&edges(&[("a", "a")]));
        assert_eq!(cycles, vec!["a".to_string()]);
        assert!(resolved.is_empty());
    }
}
