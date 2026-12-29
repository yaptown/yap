use anyhow::{Context, Result};
use futures::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use language_utils::{Gram, Language};
use lexide::{Lexide, RemoteClient, RemoteConfig, Tokenization};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

/// Convert language_utils::Language to lexide::Language
/// Returns None if the language is not supported by lexide
fn to_lexide_language(lang: Language) -> Option<lexide::Language> {
    match lang {
        Language::French => Some(lexide::Language::French),
        Language::English => Some(lexide::Language::English),
        Language::SpanishLatinAmerican | Language::SpanishPeninsular => {
            Some(lexide::Language::SpanishEuro)
        }
        Language::Korean => Some(lexide::Language::Korean),
        Language::German => Some(lexide::Language::German),
        Language::Italian => Some(lexide::Language::Italian),
        Language::PortugueseBrazilian | Language::PortugueseEuropean => {
            Some(lexide::Language::PortugueseBrazil)
        }
        Language::Russian => Some(lexide::Language::Russian),
        Language::Hindi => Some(lexide::Language::Hindi),
        Language::Japanese => Some(lexide::Language::Japanese),
        Language::ChineseSimplified => Some(lexide::Language::ChineseSimplified),
        Language::Thai => Some(lexide::Language::Thai),
        // There is no Traditional Chinese NLP pipeline yet.
        Language::ChineseTraditional => None,
    }
}

/// Track sentences that have failed tokenization
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FailureRecord {
    sentence: String,
    failure_count: u32,
}

/// Get the path to the failure tracking file for a given output file
fn get_failure_file_path(output_file: &Path) -> PathBuf {
    let mut failure_path = output_file.to_path_buf();
    let filename = failure_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    failure_path.set_file_name(format!("{filename}.failures.jsonl"));
    failure_path
}

/// Load failure records from the failure tracking file
fn load_failures(failure_file: &Path) -> Result<BTreeMap<String, u32>> {
    let mut failures = BTreeMap::new();

    if failure_file.exists() {
        let file = std::fs::File::open(failure_file)?;
        let reader = BufReader::new(file);

        for line in reader.lines().map_while(Result::ok) {
            if let Ok(record) = serde_json::from_str::<FailureRecord>(&line) {
                failures.insert(record.sentence, record.failure_count);
            }
        }
    }

    Ok(failures)
}

/// How many separate runs a sentence may fail before we stop retrying it.
/// Most tokenization failures are transient — a DNS blip, a cold Modal
/// container, a momentary refusal — so a single failure must not be permanent.
const MAX_TOKENIZATION_ATTEMPTS: u32 = 3;

/// The sampling temperature of each attempt within a run, before a sentence
/// counts as failed for that run. The model must copy the sentence exactly, and
/// at temperature 0 it repeats the same slip ("Livio" as "Lvio") every time. An
/// analysis is only accepted if it spells the sentence, so sampling is safe.
const ATTEMPT_TEMPERATURES: [f64; 6] = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];

/// Attempts within a single run when the endpoint itself fails to answer (a
/// 5xx or 429 while Modal scales, a timeout, a dropped connection) before the
/// sentence is left for the next run. These are retried patiently — with 600
/// requests in flight a scaling hiccup hits thousands of sentences at once —
/// and never count against the sentence.
const ENDPOINT_ATTEMPTS: usize = 8;

/// Whether `error` is the model's verdict on the sentence — its analysis came
/// back but could not be parsed into tokens — as opposed to the endpoint not
/// answering at all. Only lexide's parser produces the former (these are its
/// messages), so everything else says nothing about the sentence and must not
/// spend its failure budget: the run that recorded endpoint errors as sentence
/// failures silently dropped 75k good sentences, a seventh of the corpus.
fn is_models_verdict(error: &anyhow::Error) -> bool {
    if error.downcast_ref::<lexide::TokenizationError>().is_some() {
        return true;
    }
    let message = format!("{error:#}");
    [
        "Reconstructed text does not match",
        "Failed to parse POS",
        "Failed to parse dependency",
    ]
    .iter()
    .any(|verdict| message.contains(verdict))
}

/// Replace the failure file in sentence order to keep diffs stable across runs.
fn write_failures(failures: &BTreeMap<String, u32>, failure_file: &Path) -> Result<()> {
    let file = std::fs::File::create(failure_file)?;
    let mut writer = std::io::BufWriter::new(file);

    for (sentence, &failure_count) in failures {
        let record = FailureRecord {
            sentence: sentence.clone(),
            failure_count,
        };
        let json = serde_json::to_string(&record)?;
        writeln!(writer, "{json}")?;
    }

    writer.flush()?;
    Ok(())
}

/// Load the incremental tokenization store, applying the deterministic correction
/// pass (`token_corrections::fix_tokens`) to every RETURNED entry. The store itself
/// is never touched: it holds the model's raw output, so the correction rules can
/// be revisited later without having lost what the model actually said. Everything
/// downstream of this loader (app data, and training exports via
/// `export-training-data`) therefore sees canonical tokens, while the file keeps
/// the raw form. Public so the export bin shares the exact same load path.
pub fn load_canonicalized(
    output_file: &Path,
    language: Language,
) -> Result<BTreeMap<String, Tokenization>> {
    Ok(load_with_report(output_file, language)?.rows)
}

#[derive(Default)]
pub struct LoadedTokenizations {
    pub rows: BTreeMap<String, Tokenization>,
    pub invalid_rows: usize,
    pub invalid_sentences: HashSet<String>,
}

pub fn load_with_report(path: &Path, language: Language) -> Result<LoadedTokenizations> {
    load_tokenizations(path, language, |line| Ok(serde_json::from_str(line)?))
}

pub(crate) fn load_tokenizations(
    path: &Path,
    language: Language,
    parse: impl Fn(&str) -> Result<Tokenization>,
) -> Result<LoadedTokenizations> {
    let mut loaded = LoadedTokenizations::default();
    if !path.exists() {
        return Ok(loaded);
    }
    for line in BufReader::new(std::fs::File::open(path)?).lines() {
        let line = line?;
        match parse(&line) {
            Ok(row) => {
                let row = token_corrections::fix_tokens(language, row);
                loaded.rows.insert(row.sentence().to_owned(), row);
            }
            Err(error) => {
                loaded.invalid_rows += 1;
                let sentence = serde_json::from_str::<serde_json::Value>(&line)
                    .ok()
                    .and_then(|v| v["sentence"].as_str().map(str::to_owned));
                if let Some(sentence) = &sentence {
                    loaded.invalid_sentences.insert(sentence.clone());
                }
                if loaded.invalid_rows <= 3 {
                    eprintln!(
                        "tokenization[{}] {} sentence {sentence:?}: {error:#}",
                        language.code(),
                        path.display()
                    );
                }
            }
        }
    }
    if loaded.invalid_rows > 0 {
        eprintln!(
            "tokenization[{}] {}: rejected {} invalid rows",
            language.code(),
            path.display(),
            loaded.invalid_rows
        );
    }
    Ok(loaded)
}

fn pending_sentences(
    sentences: &[String],
    processed: &BTreeMap<String, Tokenization>,
    failures: &BTreeMap<String, u32>,
) -> HashSet<String> {
    sentences
        .iter()
        .filter(|s| !processed.contains_key(*s))
        .filter(|s| {
            failures
                .get(*s)
                .is_none_or(|&count| count < MAX_TOKENIZATION_ATTEMPTS)
        })
        .cloned()
        .collect()
}

/// Tokenize sentences missing from the output file and return the combined results.
pub async fn process_sentences(
    sentences: Vec<String>,
    output_file: &Path,
    language: Language,
) -> Result<BTreeMap<String, Tokenization>> {
    let lexide_language = to_lexide_language(language)
        .ok_or_else(|| anyhow::anyhow!("Language {language} is not yet supported by lexide"))?;

    // Load the already-processed store; the returned entries are canonicalized,
    // the file keeps the model's raw output.
    let mut already_processed = load_canonicalized(output_file, language)?;
    // Gold beats silver for any sentence we have hand-corrected, and a
    // gold-only sentence stops being a cache miss — so this must run before the
    // miss set is computed, not after.
    crate::gold::overlay(
        language,
        sentences.iter().map(String::as_str),
        &mut already_processed,
    )?;

    // The measurement barrier must use the same retry-budget filter as the
    // live path: exhausted inputs are deliberately excluded, not dependencies.
    let failure_file = get_failure_file_path(output_file);
    let mut failures = load_failures(&failure_file)?;
    let sentences_to_process = pending_sentences(&sentences, &already_processed, &failures);

    // In cache-only mode, skip the Modal server entirely and return only
    // sentences already present in the output file.
    if crate::cache_only() && !crate::measurement::modal_allowed() {
        let absent = sentences
            .iter()
            .filter(|s| !already_processed.contains_key(*s))
            .collect::<HashSet<_>>()
            .len();
        let missing = sentences_to_process.len();
        let exhausted = absent - missing;
        if tysm::measurement::enabled() && missing > 0 {
            return Err(crate::measurement::DependencyBarrier {
                component: "tokenization",
                pending: missing,
                exhausted,
                input: Some(output_file.to_owned()),
            }
            .into());
        }
        if exhausted > 0 {
            log::info!(
                "tokenization[{language}]: {exhausted} exhausted inputs excluded by the production retry policy"
            );
        }
        if missing > 0 {
            eprintln!(
                "cache-only: skipping {missing} untokenized sentence(s) for {language} (output: {})",
                output_file.display()
            );
        }
        let result: BTreeMap<String, Tokenization> = sentences
            .into_iter()
            .filter_map(|s| already_processed.get(&s).map(|tokens| (s, tokens.clone())))
            .collect();
        return Ok(result);
    }

    // A sentence that failed a previous run is retried unless its own retry
    // budget is exhausted; the pending set above is shared with measurement.

    if sentences_to_process.is_empty() {
        // Return only the sentences that were requested
        let result: BTreeMap<String, Tokenization> = sentences
            .into_iter()
            .filter_map(|s| already_processed.get(&s).map(|tokens| (s, tokens.clone())))
            .collect();
        return Ok(result);
    }

    let lexides = ATTEMPT_TEMPERATURES
        .iter()
        .map(|&temperature| {
            Ok(Lexide::Remote(RemoteClient::new(RemoteConfig {
                endpoint_url: "https://anchpop--lexide-gemma-4-31b-vllm-serve.modal.run".into(),
                max_tokens: 1024,
                temperature,
                ..Default::default()
            })?))
        })
        .collect::<Result<Vec<_>>>()
        .context("Failed to initialize lexide")?;

    // Open output file in append mode
    let output_file_handle = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(output_file)?;
    let mut writer = std::io::BufWriter::new(output_file_handle);

    // Process sentences concurrently

    let pb = ProgressBar::new(sentences_to_process.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} sentences ({per_sec}, {eta})")
            .unwrap()
            .progress_chars("#>-"),
    );
    pb.enable_steady_tick(std::time::Duration::from_millis(100));

    // Process all sentences concurrently with buffering and collect results
    let mut newly_processed: BTreeMap<String, Tokenization> = BTreeMap::new();
    let mut endpoint_failures = 0usize;
    let mut results = futures::stream::iter(sentences_to_process)
        .map(|sentence| {
            let lexides = &lexides;
            let pb = pb.clone();
            async move {
                let (mut slips, mut outages) = (0, 0);
                loop {
                    let error = match lexides[slips].analyze(&sentence, lexide_language).await {
                        Ok(tokenization) => {
                            pb.inc(1);
                            return Ok(tokenization);
                        }
                        Err(error) => error,
                    };
                    let verdict = is_models_verdict(&error);
                    if verdict {
                        slips += 1;
                    } else {
                        outages += 1;
                    }
                    if slips == lexides.len() || outages == ENDPOINT_ATTEMPTS {
                        eprintln!(
                            "Warning: Failed to analyze sentence '{sentence}' after {} attempts: {error:?}",
                            slips + outages
                        );
                        pb.inc(1);
                        return Err((sentence, !verdict));
                    }
                    // Back off, for up to half a minute, when the endpoint is the
                    // problem; the model's own slips are worth resampling at once.
                    if !verdict {
                        let delay = std::time::Duration::from_secs(1u64 << outages)
                            .min(std::time::Duration::from_secs(30));
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        })
        .buffer_unordered(600);

    // Write results as they come in and collect them in memory
    let mut failures_changed = false;
    while let Some(result) = results.next().await {
        match result {
            Ok(tokenized) => {
                // the store records the model's raw output…
                let json = serde_json::to_string(&tokenized)?;
                writeln!(writer, "{json}")?;
                // …while everything downstream sees the canonical form
                let tokenized = token_corrections::fix_tokens(language, tokenized);
                // A sentence that came back this time has earned its budget
                // back, so a later blip starts from a clean slate.
                failures_changed |= failures.remove(tokenized.sentence()).is_some();
                newly_processed.insert(tokenized.sentence().to_owned(), tokenized);
            }
            Err((failed_sentence, endpoint)) => {
                // An endpoint failure (cold start, overload, network out) says
                // nothing about the sentence; recording it would silently drop
                // a good sentence from every future build. Only the model's
                // own failures count against a sentence.
                if endpoint {
                    endpoint_failures += 1;
                } else {
                    *failures.entry(failed_sentence).or_insert(0) += 1;
                    failures_changed = true;
                }
            }
        }
    }

    pb.finish_and_clear();
    if endpoint_failures > 0 {
        eprintln!(
            "Warning: {endpoint_failures} sentence(s) not tokenized because the endpoint did \
             not answer; they are not recorded as failures and will be retried next run"
        );
    }

    writer.flush()?;

    // One rewrite at the end. Rewriting per failure was quadratic in the
    // number of failures, which is why a bad run crawled.
    if failures_changed {
        write_failures(&failures, &failure_file)?;
    }

    // Build result map containing only the requested sentences
    // Merge newly processed sentences with already processed ones
    already_processed.extend(newly_processed);

    // Filter to only return the sentences that were requested
    let result: BTreeMap<String, Tokenization> = sentences
        .into_iter()
        .filter_map(|s| already_processed.get(&s).map(|tokens| (s, tokens.clone())))
        .collect();

    Ok(result)
}

/// Convert tokenizations to Literals without multiword detection.
/// This is useful when you only need the literal words from sentences
/// (e.g., for unigram training) without the heavier multiword matching.
pub fn convert_tokens_to_literals(
    sentences_tokenizations: &BTreeMap<String, Tokenization>,
    language: Language,
) -> BTreeMap<String, Vec<language_utils::Literal<String>>> {
    use language_utils::Literal;

    let proper_nouns = BTreeMap::new();

    sentences_tokenizations
        .iter()
        .map(|(sentence_str, tokens)| {
            let words: Vec<Literal<String>> = tokens
                .tokens()
                .iter()
                .enumerate()
                .map(|(i, token)| {
                    crate::lexide_token::lexide_token_to_literal(
                        token,
                        &proper_nouns,
                        language,
                        i == 0,
                    )
                })
                .collect();
            (sentence_str.clone(), words)
        })
        .collect()
}

fn is_capitalized(text: &str) -> bool {
    text.starts_with(char::is_uppercase)
}

/// The lemma of a term's word that is an ordinary noun written as a name, like
/// "Porta" in the surname "La Porta". Terms match by lemma, so without asking
/// the sentence for the capital too, the surname would claim every "la porta".
fn name_lemma(atom: &language_utils::Atom<String>) -> Option<&str> {
    match atom {
        language_utils::Atom::Tok(language_utils::Word {
            text,
            word_type: language_utils::WordType::Heteronym(h),
        }) if h.pos == language_utils::PartOfSpeech::Noun
            && is_capitalized(text)
            && !is_capitalized(&h.lemma) =>
        {
            Some(&h.lemma)
        }
        _ => None,
    }
}

/// Generate NLP analyzed sentences by matching multiword terms against sentences
/// using lemma matcher (high confidence), discontinuous lemma matcher (low confidence),
/// and dependency matcher (low confidence).
///
/// Takes pre-computed literals (from `convert_tokens_to_literals`), the raw
/// sentence tokenizations, and pre-computed matcher data:
/// - `lemma_patterns`: maps multiword term labels to their lemma sequences (contiguous)
/// - `discontinuous_lemma_patterns`: maps multiword term labels to their lemma sequences (gapped)
/// - `tree_patterns`: maps multiword term labels to their dependency tree patterns
///
/// This is fast since it only involves local pattern matching (no API calls).
///
/// Returns a BTreeMap containing all the input sentences that were successfully processed
pub async fn generate_nlp_sentences(
    sentence_literals: &BTreeMap<String, Vec<language_utils::Literal<String>>>,
    sentences_tokenizations: &BTreeMap<String, Tokenization>,
    lemma_patterns: &BTreeMap<Gram<String>, Vec<(String, lexide::pos::PartOfSpeech)>>,
    discontinuous_lemma_patterns: &BTreeMap<Gram<String>, Vec<(String, lexide::pos::PartOfSpeech)>>,
    tree_patterns: &BTreeMap<Gram<String>, lexide::matching::TreeNode>,
) -> Result<
    BTreeMap<
        String,
        language_utils::MultiwordTerms<language_utils::MultiwordTermMatch<Gram<String>>>,
    >,
> {
    use language_utils::{MultiwordTermMatch, MultiwordTerms};
    use lexide::matching::{DependencyMatcher, DiscontinuousLemmaMatcher, LemmaMatcher, TreeNode};

    type PatternList<'a> = Vec<(Gram<String>, Vec<(&'a str, lexide::pos::PartOfSpeech)>)>;

    // Build lemma matcher (high confidence) — use Gram<String> keys directly
    let lemma_patterns: PatternList<'_> = lemma_patterns
        .iter()
        .map(|(gram, lemma_pos_pairs)| {
            (
                gram.clone(),
                lemma_pos_pairs
                    .iter()
                    .map(|(s, pos)| (s.as_str(), *pos))
                    .collect(),
            )
        })
        .collect();
    let lemma_matcher = LemmaMatcher::new(&lemma_patterns);

    // Build discontinuous lemma matcher (low confidence) — max gap of 5 tokens between anchors
    // Uses lemma-only matching (no POS) because spaCy tags discontinuous constructions
    // like "ne...que" inconsistently (ADV vs SCONJ depending on context).
    let disc_patterns: Vec<(Gram<String>, Vec<&str>)> = discontinuous_lemma_patterns
        .iter()
        .map(|(gram, lemma_pos_pairs)| {
            (
                gram.clone(),
                lemma_pos_pairs.iter().map(|(s, _pos)| s.as_str()).collect(),
            )
        })
        .collect();
    let discontinuous_matcher = DiscontinuousLemmaMatcher::new(&disc_patterns, Some(5));

    // Build dependency matcher (low confidence) — use Gram<String> keys directly
    let tree_patterns: Vec<(Gram<String>, TreeNode)> = tree_patterns
        .iter()
        .map(|(gram, tree)| (gram.clone(), tree.clone()))
        .collect();
    let dependency_matcher = DependencyMatcher::new(&tree_patterns);

    // Process all sentences that survived the literal-level filters (the
    // tokenization map may cover more).
    let mut result: BTreeMap<String, MultiwordTerms<MultiwordTermMatch<Gram<String>>>> =
        BTreeMap::new();

    for (sentence_str, tokens) in sentences_tokenizations.iter() {
        if !sentence_literals.contains_key(sentence_str) {
            continue;
        }
        let tokenization = tokens;

        // Find high confidence matches using lemma matcher. The matched word
        // indices are the contiguous token span.
        let lemma_matches = lemma_matcher.find_all(tokenization);
        let mut high_confidence: Vec<MultiwordTermMatch<Gram<String>>> = lemma_matches
            .iter()
            .map(|m| MultiwordTermMatch {
                gram: m.matched_label.clone(),
                matched_word_indices: (m.start..m.end).map(|i| i as u16).collect(),
            })
            .collect();

        // Find matches using discontinuous lemma matcher
        // Gap ≤ 1 → high confidence, gap > 1 → low confidence
        let disc_matches = discontinuous_matcher.find_all(tokenization);
        let mut low_confidence: Vec<MultiwordTermMatch<Gram<String>>> = Vec::new();
        for m in &disc_matches {
            if high_confidence.iter().any(|t| t.gram == m.matched_label) {
                continue;
            }
            let max_gap = m
                .positions
                .windows(2)
                .map(|w| w[1] - w[0] - 1)
                .max()
                .unwrap_or(0);
            let term = MultiwordTermMatch {
                gram: m.matched_label.clone(),
                matched_word_indices: m.positions.iter().map(|&p| p as u16).collect(),
            };
            if max_gap <= 1 {
                high_confidence.push(term);
            } else {
                low_confidence.push(term);
            }
        }

        let names_written_as_names = |term: &MultiwordTermMatch<Gram<String>>| {
            term.gram.iter().all(|atom| {
                name_lemma(atom).is_none_or(|lemma| {
                    term.matched_word_indices.iter().any(|&i| {
                        let token = &tokenization.tokens()[i as usize];
                        token.lemma.lemma == lemma && is_capitalized(&token.text.text)
                    })
                })
            })
        };

        // Find low confidence matches using dependency matcher
        if let Ok(tree) = TreeNode::try_from(tokenization.clone()) {
            let dep_matches = dependency_matcher.find_all(&tree);

            for m in &dep_matches {
                if !high_confidence.iter().any(|t| t.gram == m.matched_label)
                    && !low_confidence.iter().any(|t| t.gram == m.matched_label)
                {
                    low_confidence.push(MultiwordTermMatch {
                        gram: m.matched_label.clone(),
                        matched_word_indices: m
                            .matched_token_indices
                            .iter()
                            .map(|&i| i as u16)
                            .collect(),
                    });
                }
            }
        }

        high_confidence.retain(names_written_as_names);
        low_confidence.retain(names_written_as_names);
        result.insert(
            sentence_str.clone(),
            MultiwordTerms {
                high_confidence,
                low_confidence,
            },
        );
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measurement_pending_set_is_the_production_retry_budget() {
        let sentences = vec![
            "pending".to_owned(),
            "exhausted".to_owned(),
            "pending".to_owned(),
        ];
        let failures = BTreeMap::from([
            ("pending".into(), MAX_TOKENIZATION_ATTEMPTS - 1),
            ("exhausted".into(), MAX_TOKENIZATION_ATTEMPTS),
        ]);
        assert_eq!(
            pending_sentences(&sentences, &BTreeMap::new(), &failures),
            HashSet::from(["pending".to_owned()])
        );
    }

    fn tok(text: &str, pos: lexide::pos::PartOfSpeech, head: i32) -> lexide::Token {
        lexide::Token {
            text: lexide::Text {
                text: text.to_string(),
            },
            whitespace: lexide::Whitespace::None,
            pos,
            lemma: lexide::Lemma {
                lemma: text.to_string(),
            },
            dep: lexide::DependencyRelation::Dep,
            head,
        }
    }

    #[test]
    fn invalid_model_outputs_spend_the_failure_budget() {
        let invalid = lexide::TokenizationError::InvalidGap {
            index: 0,
            gap: ", ".into(),
        };
        let error = anyhow::Error::new(invalid).context("analyzing sentence");
        assert!(is_models_verdict(&error));
        let invalid = Tokenization::new(
            "different",
            vec![tok("hello", lexide::PartOfSpeech::Intj, 0)],
        )
        .unwrap_err();
        assert!(is_models_verdict(&anyhow::Error::new(invalid)));
        assert!(!is_models_verdict(&anyhow::anyhow!("endpoint unavailable")));
    }

    #[test]
    fn valid_cached_version_survives_a_later_invalid_row() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tokens.jsonl");
        let row =
            Tokenization::new("hello", vec![tok("hello", lexide::PartOfSpeech::Intj, 0)]).unwrap();
        let valid = serde_json::to_string(&row).unwrap();
        let mut invalid = serde_json::to_value(&row).unwrap();
        invalid["tokens"][0]["whitespace"] = serde_json::json!(", ");
        std::fs::write(&path, format!("{valid}\n{invalid}\n")).unwrap();
        let loaded = load_with_report(&path, Language::English).unwrap();
        assert_eq!(loaded.invalid_rows, 1);
        assert_eq!(loaded.rows["hello"].sentence(), "hello");
    }

    #[test]
    fn invalid_silver_is_counted_and_retryable() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tokens.jsonl");
        let token = tok("hello", lexide::pos::PartOfSpeech::Intj, 0);
        let mut value = serde_json::to_value(&token).unwrap();
        value["whitespace"] = serde_json::json!(", ");
        let record = serde_json::json!({"sentence":"hello", "tokens":[value]});
        std::fs::write(&path, format!("{record}\n")).unwrap();
        let loaded = load_with_report(&path, Language::English).unwrap();
        assert!(loaded.rows.is_empty());
        assert_eq!(loaded.invalid_rows, 1);
        assert!(loaded.invalid_sentences.contains("hello"));
        let requested = ["hello".into(), "unseen".into()];
        assert_eq!(
            pending_sentences(&requested, &loaded.rows, &BTreeMap::new()),
            HashSet::from(["hello".into(), "unseen".into()])
        );
        assert_eq!(
            pending_sentences(
                &requested,
                &loaded.rows,
                &BTreeMap::from([("hello".into(), MAX_TOKENIZATION_ATTEMPTS)])
            ),
            HashSet::from(["unseen".into()])
        );
    }

    #[test]
    fn load_canonicalized_corrects_in_memory_only() {
        use lexide::pos::PartOfSpeech as P;
        let dir = std::env::temp_dir().join(format!("nlp-canon-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("target_language_sentences_tokenization.jsonl");

        // A raw model-output entry: 不要 as one token.
        let record = Tokenization::new(
            "不要走",
            vec![tok("不要", P::Verb, 0), tok("走", P::Verb, 1)],
        )
        .unwrap();
        std::fs::write(
            &path,
            format!("{}\n", serde_json::to_string(&record).unwrap()),
        )
        .unwrap();

        // The returned tokens are canonical; the raw store stays byte-untouched.
        let before = std::fs::read_to_string(&path).unwrap();
        let map = load_canonicalized(&path, Language::ChineseSimplified).unwrap();
        let texts: Vec<&str> = map["不要走"]
            .tokens()
            .iter()
            .map(|t| t.text.text.as_str())
            .collect();
        assert_eq!(texts, vec!["不", "要", "走"]);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
