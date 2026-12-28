use anyhow::Context;
use itertools::Itertools;
use language_utils::TaggedGram;
use language_utils::{
    Atom, COURSES, Course, EncodedSentence, Gram, GramFrequencyEntry, GramVocabEntry, SentenceGram,
};
use rustc_hash::FxHashMap;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use generate_data::cache_remote;

use generate_data::morphology_analysis;
use generate_data::target_sentences::TargetSentences;
use generate_data::translate::{TranslationBackend, Translator};

type TranslationWarmup = tokio::task::JoinHandle<anyhow::Result<Translator>>;

/// A course's inputs, loading in the background: the corpus first (subtitle
/// segmentation batches included), then the translation warmup spawned from
/// it, so every course's batch latency overlaps everything else.
struct CourseWarmup {
    course: Course,
    loaded: tokio::task::JoinHandle<anyhow::Result<(TargetSentences, Option<TranslationWarmup>)>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    dotenvy::dotenv().ok();

    // Some dependency builds rustls without a default crypto provider, which
    // panics at first TLS use (runtime-only, like the jsonwebtoken incident).
    // Err here just means a provider is already installed, which is fine.
    let _ = rustls::crypto::ring::default_provider().install_default();

    // Parse CLI args. Supported forms:
    //   generate-data [--cache-only] [--pronunciation-audio-only | --tts-only] [<lang>...]
    //   generate-data --measure-cache DIR [--measure-cache-from PRIOR_PREPARATION]
    //       [--measure-allow-modal] <lang>
    // Measurement never submits tysm inference. The explicit Modal opt-in only
    // permits the Lexide/token-embedding prerequisites; without it all inference is blocked.
    // Naming one or more target languages restricts the run to the courses
    // teaching them; naming none runs every course. A language teaching more
    // than one native audience (por has por_for_eng and por_for_fra) runs all
    // of its courses.
    // --cache-only puts tysm ChatClients, the Translator, and lexide
    // tokenization into cache-only mode (no network calls; cache misses error
    // out or are skipped for lexide).
    let Args {
        lang_filter,
        cache_only,
        sync_cache_only,
        pronunciation_audio_only,
        tts_only,
        readings_sample,
        measure_cache,
        measure_allow_modal,
        measure_cache_from,
    } = Args::parse(std::env::args().skip(1))?;
    let ledger_language = if lang_filter.is_empty() {
        "all".to_owned()
    } else {
        lang_filter.iter().cloned().collect::<Vec<_>>().join("-")
    };
    let _spend_ledger =
        tysm::spend::start_ledger(Path::new("target/spend-ledger"), &ledger_language)?;
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate())?;
        let mut interrupt = signal(SignalKind::interrupt())?;
        tokio::spawn(async move {
            let code = tokio::select! {
                _ = terminate.recv() => 143,
                _ = interrupt.recv() => 130,
            };
            tysm::spend::snapshot_label(if code == 143 { "SIGTERM" } else { "SIGINT" })
                .expect("persist spend on signal");
            std::process::exit(code);
        });
    }
    if !lang_filter.is_empty() {
        println!(
            "restricting run to: {}",
            lang_filter.iter().cloned().collect::<Vec<_>>().join(", ")
        );
    }
    if let Some(directory) = measure_cache {
        return generate_data::measurement::run(
            &directory,
            &lang_filter,
            measure_allow_modal,
            measure_cache_from.as_deref(),
        )
        .await;
    }
    generate_data::set_cache_only(cache_only);
    // Branch before metadata refresh, translation warmup, or any out/ writes.
    if let Some(sample) = readings_sample {
        return generate_data::readings::sample_run::run(sample, &lang_filter).await;
    }
    if pronunciation_audio_only {
        if cache_only {
            println!(
                "cache-only mode: no TTS synthesis; verifier identity discovery may access the endpoint"
            );
        }
        return generate_data::pronunciation_audio_only::run(Path::new("out"), &lang_filter).await;
    }
    if cache_only {
        println!("cache-only mode: no API calls will be made");
    }

    // `--sync-cache`: just mirror the local .cache dir to/from the bucket and exit.
    // Useful for warming a fresh machine, or pushing an existing cache, without running
    // the pipeline. No-op (and exits) if YAP_CACHE_BUCKET isn't set.
    if sync_cache_only {
        if !cache_remote::enabled() {
            anyhow::bail!("--sync-cache requires YAP_CACHE_BUCKET (and R2 credentials) to be set");
        }
        cache_remote::warm().await;
        cache_remote::flush().await;
        return Ok(());
    }

    // Warm the local cache from the bucket before anything reads it (best-effort).
    cache_remote::warm().await;

    // Check and raise the file descriptor limit (macOS often defaults to 256)
    unsafe {
        let mut rl = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        libc::getrlimit(libc::RLIMIT_NOFILE, &mut rl);
        println!("fd limit: soft={}, hard={}", rl.rlim_cur, rl.rlim_max);
        if rl.rlim_cur < 65536 {
            let new_rl = libc::rlimit {
                rlim_cur: 65536.min(rl.rlim_max),
                rlim_max: rl.rlim_max,
            };
            libc::setrlimit(libc::RLIMIT_NOFILE, &new_rl);
            libc::getrlimit(libc::RLIMIT_NOFILE, &mut rl);
            println!(
                "fd limit raised to: soft={}, hard={}",
                rl.rlim_cur, rl.rlim_max
            );
        }
    }

    let courses: Vec<Course> = COURSES
        .iter()
        .copied()
        .filter(|course| {
            lang_filter.is_empty() || lang_filter.contains(course.target_language.code())
        })
        .collect();

    // Pay batch latency once, concurrently, rather than once per course: every
    // course loads and submits its translation batch up front, and phase 2
    // below picks each up in order. Courses sharing a corpus (`spa` for both
    // Spanish dialects, `por` for por_for_eng and por_for_fra) read and refresh
    // the same out/<corpus>/ files, so those load one at a time. Other pipeline
    // stages should move toward this all-courses fan-out shape over time.
    println!("Loading inputs for {} courses…", courses.len());
    let mut corpus_locks: HashMap<&'static str, std::sync::Arc<tokio::sync::Mutex<()>>> =
        HashMap::new();
    let warmups: Vec<CourseWarmup> = courses
        .iter()
        .map(|&course| {
            let corpus_lock = corpus_locks
                .entry(course.target_language.corpus_code())
                .or_default()
                .clone();
            let loaded = tokio::spawn(async move {
                let sentence_corpus = {
                    let _corpus = corpus_lock.lock().await;
                    generate_data::target_sentences::get_target_sentences(course)
                        .await
                        .context("Failed to get target sentences")?
                };
                if tts_only {
                    return Ok((sentence_corpus, None));
                }
                let translator = Translator::new(
                    course.target_language, // translate from target to native
                    course.native_language,
                    cache_remote::store(),
                    // Luna over the OpenAI Batch API is ~50x cheaper than Google's
                    // translation-llm; anything already in the Google cache is
                    // still reused (see translate.rs). Swap in
                    // `TranslationBackend::Google` to go back.
                    TranslationBackend::OpenAi {
                        model: "gpt-6-luna".to_string(),
                    },
                )
                .await
                .context("Failed to create translator")?;
                let targets: Vec<String> = sentence_corpus
                    .app_sentences
                    .iter()
                    .filter(|(target, _, _)| translator.needs_translation(target))
                    .map(|(target, _, _)| target.clone())
                    .collect();
                let translator = tokio::spawn(async move {
                    translator.prime(&targets).await?;
                    println!(
                        "translations {} → {}: cache warmup complete (~${:.4})",
                        course.target_language.iso_639_1(),
                        course.native_language.iso_639_1(),
                        translator.cost_estimate_usd(),
                    );
                    anyhow::Ok(translator)
                });
                anyhow::Ok((sentence_corpus, Some(translator)))
            });
            CourseWarmup { course, loaded }
        })
        .collect();

    println!("Processing warmed courses…");
    for CourseWarmup { course, loaded } in warmups {
        let course = &course;

        println!();
        println!();
        println!(
            "Processing course: {} -> {}",
            course.native_language, course.target_language
        );
        println!("================================================");

        let (mut sentence_corpus, translator) =
            loaded.await.context("Course warmup task failed")??;
        let generate_data::pipeline::SegmentedCorpus {
            measurement: _,
            mut nlp_sentences,
            mut restricted_nlp_sentences,
            gram_vocabulary,
            interners,
            patterns:
                generate_data::pipeline::MatchingPatterns {
                    contiguous_lemma_patterns,
                    discontinuous_lemma_patterns,
                    tree_patterns,
                    citations,
                },
            encoder,
        } = generate_data::pipeline::segment_corpus(course, &sentence_corpus, None).await?;
        let embedding_store = generate_data::cache_remote::store();
        generate_data::token_embeddings::ensure_token_embeddings(
            course.target_language,
            nlp_sentences.iter().chain(restricted_nlp_sentences.iter()),
            &interners,
            &embedding_store,
        )
        .await
        .context("Failed to ensure token embeddings")?;
        let mut readings = generate_data::readings::CorpusReadings::generate(
            course.target_language,
            &nlp_sentences,
            &restricted_nlp_sentences,
            &sentence_corpus.manual_texts(),
            &interners,
            &embedding_store,
            None,
        )
        .await?;
        readings.retain_corpus(
            &mut sentence_corpus,
            &mut nlp_sentences,
            &mut restricted_nlp_sentences,
        );
        // Retention is the last mutation of the translation input. Sense
        // assignment mutates only the NLP maps, so these branches are disjoint.
        let translation_token_counts = nlp_sentences
            .iter()
            .filter(|_| course.target_language == language_utils::Language::Japanese)
            .map(|(text, info)| {
                (
                    text.clone(),
                    generate_data::translation_review::token_count(
                        &info.decode_words(&interners, course.target_language),
                    ),
                )
            })
            .collect();
        let (inventories, translation_result) = tokio::try_join!(
            generate_data::StageTimer::run(
                "sense assignment",
                generate_data::usage_discovery::assign_senses(
                    course.target_language,
                    &mut nlp_sentences,
                    &mut restricted_nlp_sentences,
                    &interners,
                    &embedding_store,
                    &readings,
                )
            ),
            generate_data::StageTimer::run("translations", async {
                let Some(translator) = translator else {
                    return Ok(None);
                };
                let translator = translator
                    .await
                    .context("Translation cache warmup task failed")??;
                let translations = generate_data::pipeline::translate_sentences(
                    course,
                    sentence_corpus
                        .app_sentences
                        .iter()
                        .map(|(text, native, _)| (text.as_str(), native.as_deref())),
                    &translator,
                    &translation_token_counts,
                )
                .await
                .context("Failed to translate sentences")?;
                anyhow::Ok(Some((translations, translator)))
            }),
        )?;
        readings
            .read_phrases(
                course.target_language,
                &nlp_sentences,
                &restricted_nlp_sentences,
                &interners,
                &inventories,
            )
            .await?;
        readings
            .read_heteronyms(
                course.target_language,
                &nlp_sentences,
                &restricted_nlp_sentences,
                &interners,
                &inventories,
            )
            .await?;
        let generate_data::pipeline::CourseDirs {
            corpus_dir,
            target_language_dir,
            native_specific_dir,
        } = generate_data::pipeline::course_dirs(course)?;
        let banned_words = generate_data::pipeline::load_banned_words(course)?;
        let restricted_sentences = std::mem::take(&mut sentence_corpus.restricted_sentences);
        let lang = course.target_language;
        let segmenter = if lang == language_utils::Language::Japanese {
            Some(generate_data::readings::furigana::Segmenter::load().await?)
        } else {
            None
        };
        let segment =
            |text: &str, reading: &str| segmenter.as_ref().unwrap().segment(text, reading);
        let segment_ruby = segmenter
            .as_ref()
            .map(|_| &segment as &generate_data::sentence_phonemes::RubySegmenter<'_>);

        let source_data_path = format!(
            "./generate-data/data/{}",
            course.target_language.corpus_code()
        );
        let source_data_path = Path::new(source_data_path.as_str());

        // The encoded-sentence views the phases below consume: app-only, and
        // everything including restricted (for per-source frequencies).
        let encoded_sentences: Vec<(String, EncodedSentence)> = nlp_sentences
            .iter()
            .map(|(text, info)| (text.clone(), info.sentence.clone()))
            .collect();

        let canonical_phrases = readings.canonical_phrases(&nlp_sentences);
        // Shared with cache measurement so both paths build identical prompts.
        let convert_to_grams =
            |sentences: &[(String, EncodedSentence)],
             nlp: &BTreeMap<String, language_utils::SentenceInfo>| {
                generate_data::pipeline::sentence_grams(
                    sentences,
                    nlp,
                    &gram_vocabulary,
                    &readings,
                    &canonical_phrases,
                )
            };

        // Convert app-only encoded sentences to grams
        let encoded_sentences_with_grams: Vec<(
            String,
            language_utils::ReadingSentence<Gram<String>, String>,
        )> = convert_to_grams(&encoded_sentences, &nlp_sentences);

        // The TTS corpus includes app sentences that need no dictionary entry or translation.
        if tts_only {
            let frequencies = generate_data::frequencies::compute_reading_gram_frequencies(
                &encoded_sentences_with_grams,
                &gram_vocabulary,
            );
            export_tts(
                lang,
                &native_specific_dir,
                &encoded_sentences_with_grams,
                &frequencies,
                segment_ruby,
            )?;
            continue;
        }
        let (mut translations_map, translator) =
            translation_result.expect("a full course warms translations");

        let all_encoded_sentences: Vec<(String, EncodedSentence)> = encoded_sentences
            .iter()
            .cloned()
            .chain(
                restricted_nlp_sentences
                    .iter()
                    .map(|(text, info)| (text.clone(), info.sentence.clone())),
            )
            .collect();

        // Convert ALL encoded sentences (including restricted) to grams for per-source frequencies
        let all_encoded_sentences_with_grams: Vec<(
            String,
            language_utils::ReadingSentence<Gram<String>, String>,
        )> = convert_to_grams(&all_encoded_sentences, &nlp_sentences);

        // Save unfiltered sentences (including restricted) for computing accurate per-source total gram counts
        let unfiltered_encoded_sentences = all_encoded_sentences_with_grams;

        let manual_grams = generate_data::pipeline::manual_grams(
            &encoded_sentences_with_grams,
            &sentence_corpus.manual_texts(),
        );
        let encoded_sentences_count_before = encoded_sentences_with_grams.len();
        let mut encoded_sentences_with_grams =
            generate_data::pipeline::drop_sentences_with_rare_grams(
                encoded_sentences_with_grams,
                &gram_vocabulary,
                &manual_grams,
            );

        println!(
            "Filtered {} encoded sentences with uncommon grams ({} -> {} sentences)",
            encoded_sentences_count_before - encoded_sentences_with_grams.len(),
            encoded_sentences_count_before,
            encoded_sentences_with_grams.len()
        );

        // Compute final gram/phrase frequencies from filtered encoded sentences
        let reading_frequencies = generate_data::frequencies::compute_reading_gram_frequencies(
            &encoded_sentences_with_grams,
            &gram_vocabulary,
        );
        let gram_frequencies = pack_builder::aggregate_sense_frequencies(&reading_frequencies);
        let master_total_count: u64 = gram_frequencies.iter().map(|e| e.count as u64).sum();

        // Filter to only include the grams the course teaches
        let filtered_gram_frequencies: Vec<GramFrequencyEntry<String>> = gram_frequencies
            .iter()
            .filter(|entry| {
                generate_data::pipeline::teaches(&entry.gram.gram, entry.count, &manual_grams)
            })
            .cloned()
            .collect();

        // Create gram phrasebook (for multi-atom grams), excluding grams that already
        // have MWE phrasebook entries
        let corpus = generate_data::corpus_samples::CorpusIndex::new(&encoded_sentences_with_grams);
        // Each branch owns its outputs and borrows the same frozen corpus. No
        // interning, filtering, or completion-order merging occurs in this fork.
        let phrasebook_stage = async {
            let gram_phrasebook_file = native_specific_dir.join("gram_phrasebook.jsonl");
            let mut gram_sentences =
                generate_data::corpus_samples::PinnedSamples::<Gram<String>>::load(
                    native_specific_dir.join("gram_sentences.jsonl"),
                )?;
            let mut gram_phrasebook = generate_data::dict::create_gram_phrasebook(
                *course,
                &filtered_gram_frequencies,
                &corpus,
                &mut gram_sentences,
            )
            .await
            .context("Failed to create gram phrasebook")?;
            generate_data::custom_phrasebook::apply(
                source_data_path,
                *course,
                &mut gram_phrasebook,
            )?;
            {
                let mut file = File::create(&gram_phrasebook_file)
                    .context("Failed to create gram phrasebook file")?;
                for (gram, entry) in &gram_phrasebook {
                    // Convert gram to display string for serialization
                    let gram_text = gram.to_display_string(course.target_language);
                    let json = serde_json::to_string(&(gram_text, entry))
                        .context("Failed to serialize gram phrasebook entry")?;
                    writeln!(file, "{json}")
                        .context("Failed to write gram phrasebook entry to file")?;
                }
                println!(
                    "Wrote {} gram phrasebook entries to {:?}",
                    gram_phrasebook.len(),
                    gram_phrasebook_file
                );
            }

            // Build phrasebook from gram phrasebook entries
            let phrasebook: BTreeMap<
                TaggedGram<Gram<String>>,
                language_utils::PhrasebookDefinitionEntry,
            > = gram_phrasebook
                .into_iter()
                .map(|(gram, entry)| (TaggedGram { gram, sense: None }, entry))
                .collect();
            anyhow::Ok((phrasebook, gram_sentences))
        };

        let proper_nouns_stage = async {
            // Generate proper noun definitions
            let proper_noun_definitions_file =
                native_specific_dir.join("proper_noun_definitions.jsonl");
            let proper_noun_definitions: BTreeMap<String, language_utils::ProperNounDefinition> = {
                let definitions =
                    generate_data::proper_noun_definitions::generate_proper_noun_definitions(
                        *course,
                        &nlp_sentences,
                        &interners,
                    )
                    .await
                    .context("Failed to generate proper noun definitions")?;

                // Write the proper noun definitions to a jsonl file
                let mut file = File::create(proper_noun_definitions_file)
                    .context("Failed to create proper noun definitions file")?;
                for entry in &definitions {
                    let json = serde_json::to_string(&entry)
                        .context("Failed to serialize proper noun definition")?;
                    writeln!(file, "{json}")
                        .context("Failed to write proper noun definition to file")?;
                }

                definitions
            };
            anyhow::Ok(proper_noun_definitions)
        };

        // Build set of frequent words from gram_frequencies for pronunciation filtering
        let frequent_heteronym_words: std::collections::HashSet<String> = gram_frequencies
            .iter()
            .filter_map(|entry| entry.gram.gram.heteronym())
            .filter(|h| !banned_words.contains(h))
            .map(|h| h.word.clone())
            .collect();

        let custom_definitions =
            generate_data::custom_definitions::load(source_data_path, *course)?;

        let morphology_stage = async {
            // Compute morphology up-front so etymology can see what grammatical
            // readings each word actually has (disambiguates syncretic tags like
            // French -e = 1sg AND 3sg). This is the same morphology pass used later
            // by gram_dictionary, so no duplicated LLM calls.
            let morphology: BTreeMap<
                language_utils::Heteronym<String>,
                Vec<language_utils::features::Morphology>,
            > = morphology_analysis::create_morphology(
                course.target_language,
                &filtered_gram_frequencies,
            )
            .await
            .context("Failed to create morphology")?;

            // Collapse to per-word Leipzig-style summary:
            //   `VERB rester [1.SG.PRS.IND / 3.SG.PRS.IND]; NOUN reste`
            let word_morphology: BTreeMap<String, String> = {
                let mut per_word: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for (het, morphs) in &morphology {
                    let readings = language_utils::features::Morphology::leipzig_many(morphs);
                    let summary = if readings.is_empty() {
                        format!("{:?} {}", het.pos, het.lemma)
                    } else {
                        format!("{:?} {} [{}]", het.pos, het.lemma, readings)
                    };
                    per_word.entry(het.word.clone()).or_default().push(summary);
                }
                per_word
                    .into_iter()
                    .map(|(word, summaries)| (word, summaries.join("; ")))
                    .collect()
            };

            // Build etymology segmentations from the golden JSONL seed plus LLM
            // fills for anything uncovered.
            let golden_morphemes_path = PathBuf::from(format!(
                "generate-data/data/{}/golden_morphemes.jsonl",
                course.target_language.corpus_code()
            ));
            let etymology_segmentations = if golden_morphemes_path.exists() {
                // Extract learnable single-word grams as the word list (sorted by
                // frequency, since filtered_gram_frequencies is already sorted desc).
                let learnable_words: Vec<String> = filtered_gram_frequencies
                    .iter()
                    .filter_map(|entry| {
                        if entry.gram.gram.0.len() != 1 {
                            return None;
                        }
                        match &entry.gram.gram.0[0] {
                            Atom::Tok(word) if word.heteronym().is_some() => {
                                Some(word.text.clone())
                            }
                            _ => None,
                        }
                    })
                    .collect();
                println!(
                    "Building etymology segmentations for {} ({} learnable words)...",
                    course.target_language,
                    learnable_words.len()
                );

                generate_data::etymology::build_etymology_segmentations_with_llm(
                    *course,
                    &golden_morphemes_path,
                    &learnable_words,
                    &word_morphology,
                )
                .await?
            } else {
                std::collections::BTreeMap::new()
            };
            println!(
                "Etymology segmentations: {} words",
                etymology_segmentations.len()
            );

            // Write etymology segmentations to file
            {
                let segmentations_file = corpus_dir.join("etymology_segmentations.jsonl");
                let mut file = File::create(&segmentations_file)
                    .context("Failed to create etymology segmentations file")?;
                for (word, segments) in &etymology_segmentations {
                    let json = serde_json::to_string(&(word, segments))
                        .context("Failed to serialize etymology segmentation")?;
                    writeln!(file, "{json}").context("Failed to write etymology segmentation")?;
                }
                println!(
                    "Wrote {} etymology segmentations to {:?}",
                    etymology_segmentations.len(),
                    segmentations_file
                );
            }

            // Classify and define every morpheme that shows up in the segmentations.
            let morphemes: BTreeMap<
                language_utils::MorphemeSegment<String>,
                language_utils::MorphemeInfo<String>,
            > = if etymology_segmentations.is_empty() {
                BTreeMap::new()
            } else {
                let morpheme_to_words =
                    generate_data::morpheme_info::invert_segmentations(&etymology_segmentations);

                // Build a word → (lemma, POS) map for trie-style prefix lookup.
                // Used when resolving Free morphemes back to dictionary entries.
                let word_info: BTreeMap<String, (String, language_utils::PartOfSpeech)> =
                    filtered_gram_frequencies
                        .iter()
                        .filter_map(|entry| {
                            if entry.gram.gram.0.len() != 1 {
                                return None;
                            }
                            match &entry.gram.gram.0[0] {
                                Atom::Tok(word) => {
                                    let het = word.heteronym()?;
                                    Some((word.text.clone(), (het.lemma.clone(), het.pos)))
                                }
                                _ => None,
                            }
                        })
                        .collect();

                println!(
                    "Analyzing {} unique morphemes for {} ({} dictionary words for prefix lookup)...",
                    morpheme_to_words.len(),
                    course.target_language,
                    word_info.len(),
                );
                let analyses = generate_data::morpheme_info::analyze_morphemes(
                    *course,
                    &morpheme_to_words,
                    &word_info,
                )
                .await;

                let morpheme_info_file = corpus_dir.join("morpheme_info.jsonl");
                let mut file = File::create(&morpheme_info_file)
                    .context("Failed to create morpheme info file")?;
                for analysis in &analyses {
                    let json = serde_json::to_string(analysis)
                        .context("Failed to serialize morpheme info")?;
                    writeln!(file, "{json}").context("Failed to write morpheme info")?;
                }
                println!(
                    "Wrote {} morpheme info entries to {:?}",
                    analyses.len(),
                    morpheme_info_file,
                );

                analyses.into_iter().map(|a| (a.segment, a.kind)).collect()
            };

            anyhow::Ok((morphology, etymology_segmentations, morphemes))
        };
        let dictionary_stage = async {
            let mut samples = generate_data::corpus_samples::PinnedSamples::<
                language_utils::Heteronym<String>,
            >::load(
                native_specific_dir.join("heteronym_sentences.jsonl")
            )?;
            generate_data::dict::create_gram_dictionary(
                *course,
                &filtered_gram_frequencies,
                &corpus,
                &mut samples,
            )
            .await
            .context("Failed to create gram dictionary")
        };
        let pronunciation_stage = async {
            let generate_data::pronunciations::PronunciationCandidates { automatic, manual } =
                generate_data::pronunciations::load_candidates(
                    source_data_path,
                    &frequent_heteronym_words,
                )
                .context("Failed to load pronunciation candidates")?;
            let mut pronunciations =
                generate_data::pronunciations::select_common_pronunciations(*course, automatic)
                    .await
                    .context("Failed to select common pronunciations")?
                    .into_iter()
                    .collect::<BTreeMap<_, _>>();
            pronunciations.extend(manual);
            anyhow::Ok(pronunciations)
        };
        let (
            (mut phrasebook, gram_sentences),
            proper_noun_definitions,
            (morphology, etymology_segmentations, morphemes),
            raw_dictionary,
            (sense_definitions, sense_phrases),
            selected_pronunciations,
            (sounds, guides),
        ) = tokio::try_join!(
            generate_data::StageTimer::run("phrasebook", phrasebook_stage),
            generate_data::StageTimer::run("proper nouns", proper_nouns_stage),
            generate_data::StageTimer::run("morphology + etymology + morphemes", morphology_stage),
            generate_data::StageTimer::run("dictionary", dictionary_stage),
            generate_data::StageTimer::run(
                "sense definitions",
                generate_data::dict::create_sense_definitions(
                    *course,
                    &filtered_gram_frequencies,
                    &inventories,
                    &corpus,
                )
            ),
            generate_data::StageTimer::run("pronunciation selection", pronunciation_stage),
            generate_data::StageTimer::run("sounds + guides", pronunciation_guides(*course)),
        )?;

        // Create gram dictionary (for single-atom grams)
        // Merge morphology data and custom definitions, producing DictionaryEntry values
        let gram_dict_file = native_specific_dir.join("gram_dictionary.jsonl");
        let gram_dictionary: BTreeMap<
            language_utils::Heteronym<String>,
            language_utils::DictionaryEntry,
        > = {
            // Reuse the morphology we computed earlier (before etymology).
            raw_dictionary
                .into_iter()
                .filter_map(|(heteronym, mut def)| {
                    // Apply custom definitions if available
                    if let Some(custom_def) = custom_definitions.get(&heteronym) {
                        def = custom_def.clone();
                    }
                    for definition in &mut def.definitions {
                        generate_data::dict::normalize_english_gloss(
                            &mut definition.native,
                            course.native_language,
                        );
                        generate_data::dict::normalize_english_gloss(
                            &mut definition.example_sentence_native_language,
                            course.native_language,
                        );
                    }
                    // Only keep entries that have morphology
                    let morph = morphology.get(&heteronym)?.clone();
                    let segments = etymology_segmentations
                        .get(&heteronym.word)
                        .cloned()
                        .unwrap_or_default();
                    Some((
                        heteronym,
                        language_utils::DictionaryEntry {
                            target_language_word: def.target_language_word,
                            definitions: def.definitions,
                            morphology: morph,
                            taught_readings: Vec::new(),
                            segments,
                        },
                    ))
                })
                .collect()
        };
        {
            let mut file =
                File::create(&gram_dict_file).context("Failed to create gram dictionary file")?;
            for (heteronym, definition) in &gram_dictionary {
                let json = serde_json::to_string(&(heteronym, definition))
                    .context("Failed to serialize gram dictionary entry")?;
                writeln!(file, "{json}")
                    .context("Failed to write gram dictionary entry to file")?;
            }
            println!(
                "Wrote {} gram dictionary entries to {:?}",
                gram_dictionary.len(),
                gram_dict_file
            );
        }

        // Generate conjugations/declensions JSONL
        {
            let shared_morphology = filtered_gram_frequencies
                .iter()
                .filter_map(|entry| {
                    let heteronym = entry.gram.gram.heteronym()?;
                    Some((heteronym.clone(), morphology.get(heteronym)?.clone()))
                })
                .collect();
            let morphology_groups = morphology_analysis::analyze_morphology(&shared_morphology);

            let conjugations_path = native_specific_dir.join("conjugations.jsonl");
            morphology_analysis::write_conjugations_jsonl(&morphology_groups, &conjugations_path)
                .context("Failed to write conjugations file")?;
        }

        // Build set of grams that have definitions
        let sense_dictionary: BTreeMap<_, _> = sense_definitions
            .into_iter()
            .filter_map(|(gram, definition)| {
                let heteronym = gram.gram.heteronym()?;
                let entry = language_utils::DictionaryEntry {
                    target_language_word: heteronym.word.clone(),
                    definitions: vec![definition],
                    morphology: morphology.get(heteronym)?.clone(),
                    taught_readings: Vec::new(),
                    segments: etymology_segmentations
                        .get(&heteronym.word)
                        .cloned()
                        .unwrap_or_default(),
                };
                Some((gram, entry))
            })
            .collect();
        phrasebook.extend(sense_phrases);
        let gram_dictionary_set: std::collections::HashSet<_> =
            gram_dictionary.keys().cloned().collect();

        // Filter gram_frequencies to only include grams that have definitions
        let gram_frequencies_count_before = gram_frequencies.len();
        let gram_frequencies: Vec<GramFrequencyEntry<String>> = gram_frequencies
            .into_iter()
            .filter(|entry| {
                let gram = &entry.gram;
                if gram.gram.len() == 1 {
                    // Single-atom gram: check if the heteronym is in gram_dictionary
                    if let Some(Atom::Tok(word)) = gram.gram.first()
                        && let language_utils::WordType::Heteronym(heteronym) = &word.word_type
                    {
                        return if gram.sense.is_some() {
                            sense_dictionary.contains_key(gram)
                        } else {
                            gram_dictionary_set.contains(heteronym)
                        };
                    }
                    false
                } else {
                    // Multi-atom gram: check if it's in gram_phrasebook
                    phrasebook.contains_key(gram)
                }
            })
            .collect();

        {
            let removed_count = gram_frequencies_count_before - gram_frequencies.len();
            println!(
                "Filtered gram_frequencies: removed {removed_count} grams without definitions ({gram_frequencies_count_before} -> {})",
                gram_frequencies.len()
            );
        }

        // Build gram-keyed dictionary from filtered gram_frequencies
        // For each single-atom gram, look up its heteronym in gram_dictionary
        let mut gram_keyed_dictionary: BTreeMap<
            TaggedGram<Gram<String>>,
            language_utils::DictionaryEntry,
        > = {
            let mut map = BTreeMap::new();
            for entry in &gram_frequencies {
                let gram = &entry.gram;
                if gram.gram.len() == 1
                    && let Some(Atom::Tok(word)) = gram.gram.first()
                    && let language_utils::WordType::Heteronym(heteronym) = &word.word_type
                    && let Some(dict_entry) = gram_dictionary.get(heteronym)
                {
                    map.insert(gram.clone(), dict_entry.clone());
                }
            }
            map
        };

        gram_keyed_dictionary.extend(sense_dictionary);
        // Before anything that looks at card fronts, which the choice affects.
        generate_data::taught_readings::choose(*course, &mut gram_keyed_dictionary).await?;
        let redundancy_stage = async {
            let redundant_senses = generate_data::sense_redundancy::find_redundant_senses(
                *course,
                &gram_keyed_dictionary,
                &phrasebook,
                &inventories,
                &gram_frequencies,
            )
            .await?;
            let mut redundancy_file = BufWriter::new(std::fs::File::create(
                native_specific_dir.join("redundant_senses.jsonl"),
            )?);
            for (text, sets) in &redundant_senses {
                serde_json::to_writer(
                    &mut redundancy_file,
                    &serde_json::json!({"text": text, "sets": sets}),
                )?;
                writeln!(redundancy_file)?;
            }
            redundancy_file.flush()?;
            anyhow::Ok(redundant_senses)
        };

        // Filter gram_vocabulary to remove learnable grams without definitions
        let defined_gram_set: std::collections::HashSet<TaggedGram<Gram<String>>> =
            gram_frequencies
                .iter()
                .map(|entry| entry.gram.clone())
                .collect();
        let defined_atoms: std::collections::HashSet<_> =
            defined_gram_set.iter().map(|entry| &entry.gram).collect();
        let gram_vocabulary_count_before = gram_vocabulary.len();
        // Encoder token IDs still address the original, unfiltered vocabulary.
        let encoder_vocabulary = gram_vocabulary;
        let gram_vocabulary: Vec<GramVocabEntry<String>> = encoder_vocabulary
            .iter()
            .filter(|entry| !entry.atoms.is_learnable() || defined_atoms.contains(&entry.atoms))
            .cloned()
            .collect();
        let removed_vocab_count = gram_vocabulary_count_before - gram_vocabulary.len();
        if removed_vocab_count > 0 {
            println!(
                "Removed {removed_vocab_count} grams from vocabulary without definitions ({gram_vocabulary_count_before} -> {})",
                gram_vocabulary.len()
            );
        }

        // Validate that all grams in gram_frequencies have definitions
        {
            let mut missing_grams = Vec::new();
            for entry in &gram_frequencies {
                let gram = &entry.gram;
                let has_definition =
                    gram_keyed_dictionary.contains_key(gram) || phrasebook.contains_key(gram);
                if !has_definition {
                    missing_grams.push(format!(
                        "Gram: {}",
                        gram.gram.to_display_string(course.target_language)
                    ));
                }
            }

            if !missing_grams.is_empty() {
                missing_grams.sort();
                panic!(
                    "Found {} grams in gram_frequencies that don't have definitions:\n{}",
                    missing_grams.len(),
                    missing_grams.join("\n")
                );
            }
        }

        // Phrase matches must have a frequency entry for their exact sense, not merely
        // an atom sequence retained in the vocabulary (which also includes obvious grams).
        {
            let mut removed_high = 0usize;
            let mut removed_low = 0usize;
            for (_text, sg) in &mut encoded_sentences_with_grams {
                let before_high = sg.multiword_terms.len();
                let before_low = sg.low_confidence_multiword_terms.len();
                sg.multiword_terms
                    .retain(|term| defined_gram_set.contains(&term.gram.sense));
                sg.low_confidence_multiword_terms
                    .retain(|term| defined_gram_set.contains(&term.gram.sense));
                removed_high += before_high - sg.multiword_terms.len();
                removed_low += before_low - sg.low_confidence_multiword_terms.len();
            }
            if removed_high > 0 || removed_low > 0 {
                println!(
                    "Cleaned multiword terms: removed {removed_high} high-confidence and {removed_low} low-confidence terms without frequency entries"
                );
            }
        }

        let reading_frequencies: Vec<_> = reading_frequencies
            .into_iter()
            .filter(|entry| defined_gram_set.contains(&entry.gram.sense))
            .collect();

        // Write gram frequencies to file
        let gram_frequencies_file = target_language_dir.join("gram_frequencies.jsonl");
        generate_data::frequencies::write_gram_frequencies_file(
            &reading_frequencies,
            &gram_frequencies_file,
        )
        .context("Failed to write gram frequencies file")?;
        println!(
            "Wrote {} gram frequency entries to {:?}",
            reading_frequencies.len(),
            gram_frequencies_file
        );

        // Write a human-readable top-grams list (sorted descending, deduped by display text).
        {
            let top_grams_file = target_language_dir.join("top_grams.txt");
            let mut sorted = gram_frequencies.clone();
            sorted.sort_by_key(|entry| std::cmp::Reverse(entry.clone()));
            let mut seen = std::collections::HashSet::<String>::new();
            let mut lines = Vec::new();
            for entry in &sorted {
                let display = entry.gram.gram.to_display_string(lang);
                if seen.insert(display.clone()) {
                    lines.push(display);
                    if lines.len() >= 200 {
                        break;
                    }
                }
            }
            std::fs::write(&top_grams_file, lines.join("\n") + "\n")
                .context("Failed to write top grams file")?;
            println!("Wrote {} top grams to {:?}", lines.len(), top_grams_file);
        }

        let word_to_pronunciation_file = target_language_dir.join("word_to_pronunciation.jsonl");
        let pronunciation_to_word_file = target_language_dir.join("pronunciation_to_words.jsonl");
        {
            let word_to_pronunciation = selected_pronunciations;

            // Build word -> max frequency map for sorting
            let word_max_freq: std::collections::HashMap<&str, u32> = gram_frequencies
                .iter()
                .filter_map(|entry| {
                    let h = entry.gram.gram.heteronym()?;
                    Some((h.word.as_str(), entry.count))
                })
                .into_group_map()
                .into_iter()
                .map(|(word, counts)| (word, counts.into_iter().max().unwrap_or(0)))
                .collect();

            // Reverse map uses only the main pronunciation; alternates are
            // only relevant for verification, not for display lookups.
            let pronunciation_to_words: BTreeMap<String, Vec<String>> = word_to_pronunciation
                .iter()
                .map(|(word, pronunciation)| (pronunciation.main.clone(), word.clone()))
                .into_group_map()
                .into_iter()
                .map(|(ipa, mut words)| {
                    // Sort by frequency descending, then alphabetically for ties
                    words.sort_by(|a, b| {
                        let freq_a = word_max_freq.get(a.as_str()).copied().unwrap_or(0);
                        let freq_b = word_max_freq.get(b.as_str()).copied().unwrap_or(0);
                        freq_b.cmp(&freq_a).then_with(|| a.cmp(b))
                    });
                    (ipa, words)
                })
                .collect();

            // Convert to Vec format for ConsolidatedLanguageData, sorted by frequency descending
            let mut word_to_pronunciation: Vec<(String, language_utils::Pronunciations)> =
                word_to_pronunciation.into_iter().collect();
            word_to_pronunciation.sort_by(|a, b| {
                let freq_a = word_max_freq.get(a.0.as_str()).copied().unwrap_or(0);
                let freq_b = word_max_freq.get(b.0.as_str()).copied().unwrap_or(0);
                freq_b.cmp(&freq_a).then_with(|| a.0.cmp(&b.0))
            });
            let mut pronunciation_to_words: Vec<(String, Vec<String>)> =
                pronunciation_to_words.into_iter().collect();
            pronunciation_to_words.sort_by(|a, b| {
                let freq_a =
                    a.1.first()
                        .and_then(|w| word_max_freq.get(w.as_str()).copied())
                        .unwrap_or(0);
                let freq_b =
                    b.1.first()
                        .and_then(|w| word_max_freq.get(w.as_str()).copied())
                        .unwrap_or(0);
                freq_b.cmp(&freq_a).then_with(|| a.0.cmp(&b.0))
            });

            let mut file = File::create(word_to_pronunciation_file)
                .context("Failed to create word to pronunciation file")?;
            for (word, pronunciation) in &word_to_pronunciation {
                let json = serde_json::to_string(&(word, pronunciation))
                    .context("Failed to serialize word to pronunciation entry")?;
                writeln!(file, "{json}").context("Failed to write word to pronunciation entry")?;
            }
            let mut file = File::create(pronunciation_to_word_file)
                .context("Failed to create pronunciation to words file")?;
            for (ipa, words) in &pronunciation_to_words {
                let json = serde_json::to_string(&(ipa, words))
                    .context("Failed to serialize pronunciation to words entry")?;
                writeln!(file, "{json}").context("Failed to write pronunciation to words entry")?;
            }
        }

        // Generate disambiguation practice data
        let homophones = generate_data::disambiguation_practice::generate_homophones(
            *course,
            &target_language_dir,
            &gram_frequencies,
            1000,
        )
        .context("Failed to generate homophones")?;

        // Sentences that ship without training the unigram model: homophone
        // practice, and the sample answers to story choices, which are too alike
        // to count as evidence of what people say.
        let homophone_stage = async {
            let homophone_practice: BTreeMap<
                language_utils::HomophoneWordPair<String>,
                language_utils::HomophonePractice<String>,
            > = {
                let practice = generate_data::disambiguation_practice::generate_homophone_practice(
                    *course,
                    &homophones,
                    &target_language_dir,
                )
                .await
                .context("Failed to generate homophone practice")?;

                let sentences = practice
                    .values()
                    .flat_map(|p| {
                        p.sentence_pairs
                            .iter()
                            .flat_map(|s| [s.sentence1.clone(), s.sentence2.clone()])
                    })
                    .chain(
                        sentence_corpus
                            .stories
                            .iter()
                            .flat_map(|story| story.answers().cloned()),
                    )
                    .filter(|sentence| {
                        readings.includes_sentence(sentence)
                            && !course.target_language.contains_wrong_han_script(sentence)
                    })
                    .collect();

                let tokenizations = generate_data::nlp::process_sentences(
                    sentences,
                    &corpus_dir.join("target_language_sentences_tokenization.jsonl"),
                    course.target_language,
                )
                .await
                .context("Failed to tokenize homophone practice and story answers")?;

                let minted_literals = generate_data::nlp::convert_tokens_to_literals(
                    &tokenizations,
                    course.target_language,
                );

                let mut minted_matches = generate_data::nlp::generate_nlp_sentences(
                    &minted_literals,
                    &tokenizations,
                    &contiguous_lemma_patterns,
                    &discontinuous_lemma_patterns,
                    &tree_patterns,
                )
                .await
                .context("Failed to generate NLP for homophone practice and story answers")?;
                // Same rewrite the corpus matches got: a variant that fires here
                // records the phrase, not the instantiation.
                generate_data::pipeline::apply_citations(&citations, &mut minted_matches);

                // These sentences are minted after unigram training,
                // so encode them with the trained encoder; a sentence containing
                // an atom the corpus never saw can't be expressed in the gram
                // system and is dropped (its practice pair falls away below).
                let mut unencodable = 0usize;
                let mut new_sentences = BTreeMap::new();
                for (text, words) in &minted_literals {
                    if nlp_sentences.contains_key(text) {
                        continue;
                    }
                    let Some(sentence) = encoder.encode(words, course.target_language, &interners)
                    else {
                        unencodable += 1;
                        continue;
                    };
                    new_sentences.insert(
                        text.clone(),
                        language_utils::SentenceInfo {
                            untaught_meanings: Vec::new(),
                            sentence,
                            multiword_terms: minted_matches
                                .remove(text)
                                .unwrap_or(language_utils::MultiwordTerms {
                                    high_confidence: Vec::new(),
                                    low_confidence: Vec::new(),
                                })
                                .map(|term| {
                                    term.map(|gram| TaggedGram {
                                        gram: gram.clone(),
                                        sense: None,
                                    })
                                }),
                        },
                    );
                }
                if unencodable > 0 {
                    println!(
                        "Dropped {unencodable} homophone practice sentences and story answers that could not be encoded"
                    );
                }

                // These rows arrived after the corpus's packed-gram view was
                // built. Only existing ranked readings/phrases can be shipped;
                // this stage does not invent new vocabulary or reading labels.
                for info in new_sentences.values_mut() {
                    info.multiword_terms
                        .high_confidence
                        .retain(|term| canonical_phrases.contains_key(&term.gram.gram));
                    info.multiword_terms
                        .low_confidence
                        .retain(|term| canonical_phrases.contains_key(&term.gram.gram));
                }
                let new_encoded: Vec<_> = new_sentences
                    .iter()
                    .map(|(text, info)| (text.clone(), info.sentence.clone()))
                    .collect();
                let mut new_grams = generate_data::pipeline::sentence_grams(
                    &new_encoded,
                    &new_sentences,
                    &encoder_vocabulary,
                    &readings,
                    &canonical_phrases,
                );
                let ranked: std::collections::HashSet<_> = reading_frequencies
                    .iter()
                    .map(|entry| &entry.gram)
                    .collect();
                new_grams.retain(|(_, sentence)| {
                    sentence
                        .grams
                        .iter()
                        .filter_map(SentenceGram::learnable)
                        .all(|gram| ranked.contains(gram))
                });
                for (_, sentence) in &mut new_grams {
                    sentence
                        .multiword_terms
                        .retain(|term| ranked.contains(&term.gram));
                    sentence
                        .low_confidence_multiword_terms
                        .retain(|term| ranked.contains(&term.gram));
                }
                println!(
                    "Homophone sentences and story answers: {} encodable, {} with ranked readings/senses to translate",
                    new_encoded.len(),
                    new_grams.len()
                );
                let new_texts: Vec<_> = new_grams.iter().map(|(text, _)| text.clone()).collect();
                nlp_sentences.extend(new_sentences);
                encoded_sentences_with_grams.extend(new_grams);
                if !new_texts.is_empty() {
                    let targets: Vec<_> = new_texts
                        .iter()
                        .filter(|text| translator.needs_translation(text))
                        .cloned()
                        .collect();
                    translator.prime(&targets).await?;
                    let token_counts = new_texts
                        .iter()
                        .filter(|_| course.target_language == language_utils::Language::Japanese)
                        .map(|text| {
                            (
                                text.clone(),
                                generate_data::translation_review::token_count(
                                    &nlp_sentences[text]
                                        .decode_words(&interners, course.target_language),
                                ),
                            )
                        })
                        .collect();
                    translations_map.extend(
                        generate_data::pipeline::translate_sentences(
                            course,
                            new_texts.iter().map(|text| (text.as_str(), None)),
                            &translator,
                            &token_counts,
                        )
                        .await
                        .context("Failed to translate homophone practice and story answers")?,
                    );
                }

                practice
            };

            anyhow::Ok(homophone_practice)
        };
        let (redundant_senses, homophone_practice) = tokio::try_join!(
            generate_data::StageTimer::run("sense redundancy", redundancy_stage),
            generate_data::StageTimer::run(
                "homophone practice + NLP + translations",
                homophone_stage
            ),
        )?;
        // Last of the dictionary steps: it rewrites notes that the stages above
        // put into their prompts.
        generate_data::StageTimer::run(
            "curated notes",
            generate_data::curated_notes::curate(
                *course,
                &gram_frequencies,
                &mut gram_keyed_dictionary,
                &mut phrasebook,
                &native_specific_dir.join("curated_notes.jsonl"),
            ),
        )
        .await?;
        // After every step that writes or prompts with card text, since each
        // correction quotes the finished card.
        generate_data::card_corrections::apply(
            Path::new("generate-data/data"),
            *course,
            &mut phrasebook,
            &mut gram_keyed_dictionary,
        )?;

        // Write all NLP sentences to file (now that we have both main and homophone sentences)
        let target_language_nlp_file = corpus_dir.join("target_language_sentences_nlp.jsonl");
        {
            let nlp_file = File::create(&target_language_nlp_file)
                .context("Failed to create NLP sentences file")?;
            let mut nlp_writer = BufWriter::new(nlp_file);
            for (sentence, sentence_info) in &nlp_sentences {
                let json = serde_json::to_string(&(sentence, sentence_info))
                    .context("Failed to serialize NLP sentence")?;
                writeln!(nlp_writer, "{json}").context("Failed to write NLP sentence to file")?;
            }
            nlp_writer.flush().context("Failed to flush NLP writer")?;
        }

        // Generate pronunciation sounds and guides
        let sounds_file = target_language_dir.join("pronunciation_sounds.jsonl");
        let guides_file = native_specific_dir.join("pronunciation_guides.jsonl");

        {
            // Save to file
            let mut file =
                File::create(&sounds_file).context("Failed to create pronunciation sounds file")?;
            let json = serde_json::to_string(&sounds).context("Failed to serialize sounds")?;
            writeln!(file, "{json}").context("Failed to write sounds to file")?;
        }

        {
            let guides_with_thoughts = &guides;
            // Save to file
            let mut file =
                File::create(&guides_file).context("Failed to create pronunciation guides file")?;
            for (sound, guide_thoughts) in guides_with_thoughts {
                let json = serde_json::to_string(&(sound, guide_thoughts))
                    .context("Failed to serialize pronunciation guide")?;
                writeln!(file, "{json}").context("Failed to write pronunciation guide to file")?;
            }
        }

        // We'll calculate pattern frequencies after loading word_to_pronunciation data later

        // The pack only ships sentences that have translations; the filter
        // against `target_language_sentences` below is where untranslatable
        // sentences (which the segmented corpus deliberately includes) fall
        // out.
        // Both passes use the same translator; persist the merged output once.
        {
            let file = File::create(
                native_specific_dir.join("target_language_to_native_translations.jsonl"),
            )
            .context("Failed to create translations file")?;
            let mut writer = BufWriter::new(file);
            for entry in &translations_map {
                writeln!(writer, "{}", serde_json::to_string(&entry)?)?;
            }
            writer.flush()?;
        }
        let translations: Vec<(String, Vec<String>)> = translations_map.into_iter().collect();
        let target_language_sentences: Vec<String> =
            translations.iter().map(|(text, _)| text.clone()).collect();

        // Calculate pattern frequencies using the gram frequency data
        let pattern_freq_map = generate_data::pronunciation_patterns::calculate_pattern_frequencies(
            &sounds,
            &gram_frequencies,
            course.target_language,
        );

        // Load and process phonetics data
        let word_to_pronunciation = {
            let file = File::open(target_language_dir.join("word_to_pronunciation.jsonl"))
                .context("Failed to open word to pronunciation file")?;
            let reader = BufReader::new(file);
            reader
                .lines()
                .map(|line| serde_json::from_str(&line.unwrap()))
                .collect::<Result<Vec<(String, language_utils::Pronunciations)>, _>>()
                .context("Failed to parse word to pronunciation data")?
        };

        // Sort patterns by frequency (descending)
        let mut pattern_frequencies: Vec<((String, language_utils::PatternPosition), u32)> =
            pattern_freq_map.into_iter().collect();
        pattern_frequencies.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

        // Create PronunciationData with frequencies
        let mut pronunciation_data = language_utils::PronunciationData {
            sounds: sounds.clone(),
            guides: guides
                .into_iter()
                .map(|(_, guide_thoughts)| guide_thoughts.into())
                .collect(),
            pattern_frequencies: pattern_frequencies.clone(),
        };
        let pronunciation_to_words = {
            let file = File::open(target_language_dir.join("pronunciation_to_words.jsonl"))
                .context("Failed to open pronunciation to words file")?;
            let reader = BufReader::new(file);
            reader
                .lines()
                .map(|line| serde_json::from_str(&line.unwrap()))
                .collect::<Result<Vec<(String, Vec<String>)>, _>>()
                .context("Failed to parse pronunciation to words data")?
        };

        let nlp_sentences = {
            let target_language_sentences_set = target_language_sentences
                .clone()
                .into_iter()
                .collect::<std::collections::HashSet<_>>();

            nlp_sentences
                .into_iter()
                .filter(|(sentence, _)| target_language_sentences_set.contains(sentence))
                .collect::<Vec<_>>()
        };

        // Filter sentences against the same final frequency set as phrase matches.
        let (nlp_sentences, removed_sentences): (Vec<_>, Vec<_>) = {
            // Build a map from sentence text to its encoded grams for lookup
            let sentence_to_grams: FxHashMap<
                &str,
                &language_utils::ReadingSentence<Gram<String>, String>,
            > = encoded_sentences_with_grams
                .iter()
                .map(|(text, grams)| (text.as_str(), grams))
                .collect();

            nlp_sentences.into_iter().partition(|(sentence, _)| {
                // Check if all learnable grams in the encoded sentence are in the defined set
                sentence_to_grams
                    .get(sentence.as_str())
                    .map(|sg| {
                        sg.grams.iter().all(|g| match g {
                            SentenceGram::Learnable(gram) => defined_gram_set.contains(&gram.sense),
                            SentenceGram::Obvious(_) => true,
                        })
                    })
                    .unwrap_or(false)
            })
        };

        println!(
            "Filtered {} sentences missing encoded grams or containing learnable grams without frequency entries",
            removed_sentences.len()
        );

        // Update target_language_sentences and translations to match filtered nlp_sentences
        let kept_sentences: std::collections::HashSet<String> = nlp_sentences
            .iter()
            .map(|(sentence, _)| sentence.clone())
            .collect();

        let homophone_practice = homophone_practice
            .into_iter()
            .filter_map(|(pair, mut practice)| {
                practice.sentence_pairs.retain(|pair| {
                    kept_sentences.contains(&pair.sentence1)
                        && kept_sentences.contains(&pair.sentence2)
                });
                (!practice.sentence_pairs.is_empty()).then_some((pair, practice))
            })
            .collect();

        let target_language_sentences = target_language_sentences
            .into_iter()
            .filter(|sentence| kept_sentences.contains(sentence))
            .collect::<Vec<_>>();

        let translations = translations
            .into_iter()
            .filter(|(sentence, _)| kept_sentences.contains(sentence))
            .collect::<Vec<_>>();

        let encoded_sentences_with_grams = encoded_sentences_with_grams
            .into_iter()
            .filter(|(sentence, _)| kept_sentences.contains(sentence))
            .collect::<Vec<_>>();

        // The stories' own translations are in English.
        let stories = if course.native_language == language_utils::Language::English {
            let stories = generate_data::stories::prune_all(
                std::mem::take(&mut sentence_corpus.stories),
                &kept_sentences,
            );
            let mut file = BufWriter::new(File::create(native_specific_dir.join("stories.jsonl"))?);
            for story in &stories {
                writeln!(file, "{}", serde_json::to_string(story)?)?;
            }
            file.flush()?;
            stories
        } else {
            Vec::new()
        };

        // Validate that all learnable grams in kept sentences have definitions
        {
            let encoded_by_sentence: HashMap<_, _> = encoded_sentences_with_grams
                .iter()
                .map(|(sentence, grams)| (sentence.as_str(), grams))
                .collect();
            let mut missing_grams = Vec::new();
            for (sentence, _) in &nlp_sentences {
                if let Some(sg) = encoded_by_sentence.get(sentence.as_str()) {
                    for gram in &sg.grams {
                        if let SentenceGram::Learnable(g) = gram
                            && !defined_gram_set.contains(&g.sense)
                        {
                            missing_grams
                                .push(g.sense.gram.to_display_string(course.target_language));
                        }
                    }
                }
            }

            if !missing_grams.is_empty() {
                missing_grams.sort();
                missing_grams.dedup();
                panic!(
                    "Found {} grams in kept sentences that don't have definitions:\n{}",
                    missing_grams.len(),
                    missing_grams.join("\n")
                );
            }
        }

        let (pronunciation_to_words, word_to_pronunciation) = {
            let words_set = gram_frequencies
                .iter()
                .filter_map(|entry| entry.gram.gram.heteronym())
                .map(|h| h.word.clone())
                .collect::<std::collections::HashSet<_>>();
            let pronunciation_to_words = pronunciation_to_words
                .into_iter()
                .map(|(ipa, words)| {
                    (
                        ipa,
                        words
                            .into_iter()
                            .filter(|word| words_set.contains(word))
                            .collect::<Vec<_>>(),
                    )
                })
                .filter(|(_, words)| !words.is_empty())
                .collect::<Vec<_>>();
            let word_to_pronunciation = word_to_pronunciation
                .into_iter()
                .filter(|(word, _)| words_set.contains(word))
                .collect::<Vec<_>>();
            (pronunciation_to_words, word_to_pronunciation)
        };

        // Detect minimal pairs once over the FINAL filtered word_to_pronunciation
        // so the pack's index can't reference words that have been dropped from
        // word_to_pronunciation by the filter above.
        let minimal_pair_groups = {
            let word_max_freq: std::collections::HashMap<&str, u32> = gram_frequencies
                .iter()
                .filter_map(|entry| {
                    let h = entry.gram.gram.heteronym()?;
                    Some((h.word.as_str(), entry.count))
                })
                .into_group_map()
                .into_iter()
                .map(|(word, counts)| (word, counts.into_iter().max().unwrap_or(0)))
                .collect();
            // Minimal pairs use only the main pronunciation per word.
            let word_to_main: Vec<(String, String)> = word_to_pronunciation
                .iter()
                .map(|(w, p)| (w.clone(), p.main.clone()))
                .collect();
            let groups =
                pack_builder::minimal_pairs::find_minimal_pairs(&word_to_main, &word_max_freq);
            let minimal_pairs_file = target_language_dir.join("minimal_pairs.jsonl");
            let mut file =
                File::create(&minimal_pairs_file).context("Failed to create minimal pairs file")?;
            for group in &groups {
                let json = serde_json::to_string(group)
                    .context("Failed to serialize minimal pair group")?;
                writeln!(file, "{json}").context("Failed to write minimal pair group")?;
            }
            let total_pairs: usize = groups.iter().map(|g| g.pairs.len()).sum();
            println!(
                "Wrote {} minimal pair groups ({} pairs total) to {:?}",
                groups.len(),
                total_pairs,
                minimal_pairs_file
            );
            groups
        };

        // Load movie metadata and subtitles
        let source_data_path = std::path::PathBuf::from(format!(
            "./generate-data/data/{}",
            course.target_language.corpus_code()
        ));
        // Load movie metadata
        let movies_dir = source_data_path.join("sentence-sources/movies");
        let movies = {
            let posters_dir = movies_dir.join("posters");
            let mut movies = FxHashMap::default();
            for basic in generate_data::target_sentences::course_movies(&movies_dir)? {
                // Convert to full MovieMetadata and load poster bytes from separate file
                let localization = basic.localizations.get(course.target_language.code());
                let title = localization
                    .map_or(&basic.title, |entry| &entry.title)
                    .clone();
                let original_poster = posters_dir.join(format!("{}.jpg", basic.id));
                let poster_path = if let Some(localization) = localization {
                    localization.poster_path.as_ref().map(|_| {
                        let regional = posters_dir.join(format!(
                            "{}.{}.jpg",
                            basic.id,
                            course.target_language.code()
                        ));
                        if regional.exists() {
                            regional
                        } else {
                            original_poster.clone()
                        }
                    })
                } else {
                    Some(original_poster)
                };
                let mut movie: language_utils::MovieMetadata = basic.into();
                movie.title = title;
                movie.variety = movie
                    .variety
                    .or_else(|| sentence_corpus.movie_varieties.get(&movie.id).copied());
                if let Some(poster_path) = poster_path
                    && poster_path.exists()
                    && let Ok(bytes) = std::fs::read(&poster_path)
                {
                    // Resize and encode as lossy WebP for smaller file size
                    match image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg) {
                        Ok(img) => {
                            let resized =
                                img.resize(200, 300, image::imageops::FilterType::Lanczos3);
                            let resized = image::DynamicImage::ImageRgb8(resized.to_rgb8());
                            let encoder = webp::Encoder::from_image(&resized)
                                .expect("Failed to create WebP encoder");
                            let mut config =
                                webp::WebPConfig::new().expect("Failed to create WebP config");
                            config.quality = 30.0;
                            config.method = 6;
                            movie.poster_bytes = Some(
                                encoder
                                    .encode_advanced(&config)
                                    .expect("Failed to encode WebP")
                                    .to_vec(),
                            );
                        }
                        Err(_) => {
                            movie.poster_bytes = Some(bytes);
                        }
                    }
                }

                movies.insert(movie.id.clone(), movie);
            }
            movies
        };

        // The corpus loader derives reader attribution and loads legacy metadata once.
        let books = sentence_corpus.books;
        // Sentence sources come straight from sourcing (deduplicated by
        // text, last source wins, matching the written sentence_sources.jsonl).
        let sentence_sources: Vec<(String, language_utils::SentenceSource)> = sentence_corpus
            .app_sentences
            .iter()
            .map(|(text, _, source)| (text.clone(), source.clone()))
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect();
        for (_, source) in &sentence_sources {
            for book_id in &source.book_ids {
                anyhow::ensure!(
                    books.contains_key(book_id),
                    "sentence source references book {book_id:?} with no entry in \
                     the loaded book catalog"
                );
            }
        }

        // Build sentence_to_sources map for per-source frequency computation
        let master_gram_set: std::collections::HashSet<_> = reading_frequencies
            .iter()
            .map(|entry| entry.gram.clone())
            .collect();

        let mut sentence_to_sources: rustc_hash::FxHashMap<
            String,
            Vec<language_utils::FrequencySourceId>,
        > = rustc_hash::FxHashMap::default();
        // Add movie sources
        for (sentence, source) in &sentence_sources {
            for movie_id in &source.movie_ids {
                sentence_to_sources
                    .entry(sentence.clone())
                    .or_default()
                    .push(language_utils::FrequencySourceId::Movie(movie_id.clone()));
            }
        }
        // Add Pimsleur lesson sources
        for (sentence, lessons) in &restricted_sentences {
            for lesson in lessons {
                sentence_to_sources
                    .entry(sentence.clone())
                    .or_default()
                    .push(language_utils::FrequencySourceId::PimsleurLesson(
                        language_utils::PimsleurLesson {
                            level: lesson.level,
                            lesson: lesson.lesson,
                        },
                    ));
            }
        }

        // Compute per-source frequencies from UNFILTERED sentences (for accurate totals).
        // We need all_encoded_sentences here because restricted sentences are only in that set.
        let unfiltered_source_freqs =
            generate_data::frequencies::compute_per_source_reading_gram_frequencies(
                &unfiltered_encoded_sentences,
                &sentence_to_sources,
                &gram_vocabulary,
            );

        // Compute total counts per source BEFORE filtering, then filter entries
        let source_gram_frequencies: rustc_hash::FxHashMap<
            language_utils::FrequencySourceId,
            pack_builder::GramFrequencyList,
        > = unfiltered_source_freqs
            .into_iter()
            .map(|(source_id, freqs)| {
                let total_count: u64 = freqs.iter().map(|e| e.count as u64).sum();
                let filtered_entries: Vec<_> = freqs
                    .into_iter()
                    .filter(|entry| master_gram_set.contains(&entry.gram))
                    .collect();
                (
                    source_id,
                    pack_builder::GramFrequencyList {
                        entries: filtered_entries,
                        total_count,
                    },
                )
            })
            .filter(|(_, list)| !list.entries.is_empty())
            .collect();

        // Attribution is shipped only for usable sentences; the frequency totals
        // above intentionally include the unfiltered corpus.
        let sentence_sources = sentence_sources
            .into_iter()
            .filter(|(sentence, _)| kept_sentences.contains(sentence))
            .collect();

        // Generate landing page showcase data
        {
            let translations_map: FxHashMap<&str, &[String]> = translations
                .iter()
                .map(|(s, t)| (s.as_str(), t.as_slice()))
                .collect();

            let lang = course.target_language;

            // Collect candidate phrases: prefer multi-word, sorted by frequency
            let mut showcase_phrases = Vec::new();
            for entry in &gram_frequencies {
                if showcase_phrases.len() >= 10 {
                    break;
                }
                let gram = &entry.gram;

                // Get definition
                let definition = if gram.gram.len() > 1 {
                    phrasebook.get(gram).map(|p| p.meaning.clone())
                } else if let Some(dict_entry) = gram_keyed_dictionary.get(gram) {
                    dict_entry.definitions.first().map(|d| d.native.clone())
                } else {
                    None
                };
                let Some(definition) = definition else {
                    continue;
                };

                // Get example sentences with translations
                let examples: Vec<language_utils::ShowcaseExampleSentence> = gram_sentences
                    .get(&gram.gram)
                    .iter()
                    .filter(|s| kept_sentences.contains(s.as_str()))
                    .filter_map(|s| {
                        let native = translations_map.get(s.as_str())?.first()?;
                        Some(language_utils::ShowcaseExampleSentence {
                            target: s.clone(),
                            native: native.clone(),
                        })
                    })
                    .take(3)
                    .collect();

                if examples.len() < 2 {
                    continue;
                }

                showcase_phrases.push(language_utils::ShowcasePhrase {
                    display_text: gram.gram.to_display_string(lang),
                    definition,
                    examples,
                });
            }

            let showcase = language_utils::CourseShowcase {
                target_language: course.target_language,
                native_language: course.native_language,
                sentence_count: target_language_sentences.len(),
                phrases: showcase_phrases,
            };

            let showcase_json =
                serde_json::to_string(&showcase).context("Failed to serialize showcase data")?;
            std::fs::write(native_specific_dir.join("showcase.json"), showcase_json)
                .context("Failed to write showcase.json")?;
            println!(
                "Wrote showcase.json with {} phrases for {:?}",
                showcase.phrases.len(),
                course
            );
        }

        let audio_failures_log = target_language_dir.join("audio_verification_failures.jsonl");
        let audio_all_results_log = target_language_dir.join("audio_verification_all.jsonl");
        let http_client = reqwest::Client::new();
        let pronunciation_audio_log =
            target_language_dir.join("pronunciation_audio_verification.jsonl");
        let pronunciation_audio_stage = async {
            generate_data::pronunciation_audio::generate_pronunciation_audio(
                &mut pronunciation_data,
                &word_to_pronunciation,
                *course,
                &http_client,
                &pronunciation_audio_log,
            )
            .await
            .with_context(|| format!("Failed to generate pronunciation audio for {course:?}"))
        };
        let human_audio_stage = async {
            generate_data::human_audio::load_human_audio(
                &source_data_path,
                &word_to_pronunciation,
                &audio_failures_log,
                &audio_all_results_log,
                course.target_language,
                &http_client,
            )
            .await
            .with_context(|| format!("Failed to load human audio for {course:?}"))
        };

        // Include the final sentence set and dictionary/vocabulary display text, not
        // the larger pre-filtering corpus. Headwords can contain units absent from sentences.
        let stroke_words = gram_vocabulary
            .iter()
            .map(|entry| entry.atoms.to_display_string(lang))
            .chain(
                gram_keyed_dictionary
                    .keys()
                    .map(|gram| gram.gram.to_display_string(lang)),
            )
            .collect::<Vec<_>>();
        let strokes_stage = async {
            generate_data::strokes::table(
                course.target_language,
                target_language_sentences
                    .iter()
                    .map(String::as_str)
                    .chain(stroke_words.iter().map(String::as_str))
                    .chain(
                        gram_keyed_dictionary
                            .values()
                            .map(|entry| entry.target_language_word.as_str()),
                    ),
                &cache_remote::store(),
            )
            .await
            .with_context(|| format!("Failed to build strokes for {course:?}"))
        };
        let (pronunciation_audio, human_audio, strokes) = tokio::try_join!(
            generate_data::StageTimer::run("pronunciation audio", pronunciation_audio_stage),
            generate_data::StageTimer::run("human audio", human_audio_stage),
            generate_data::StageTimer::run("strokes", strokes_stage),
        )?;
        if !human_audio.is_empty() {
            let total_clips: usize = human_audio.values().map(|clips| clips.len()).sum();
            println!(
                "Loaded {total_clips} human audio clips from {} voice actor(s)",
                human_audio.len()
            );
        }
        let forms = strokes.values().flatten().count();
        let points: usize = strokes
            .values()
            .flatten()
            .flat_map(|glyph| &glyph.strokes)
            .map(|stroke| stroke.points.len())
            .sum();
        println!(
            "strokes[{}]: {} units, {forms} forms, {points} points",
            course.target_language.code(),
            strokes.len()
        );

        let sentence_phonemes = export_tts(
            lang,
            &native_specific_dir,
            &encoded_sentences_with_grams,
            &reading_frequencies,
            segment_ruby,
        )?;

        // From the finished phrases, corrections included.
        let mut breakdown_glosses =
            generate_data::phrase_glosses::gloss_phrases(*course, &phrasebook).await?;
        breakdown_glosses.extend(generate_data::custom_breakdowns::load(
            Path::new("generate-data/data"),
            *course,
        )?);

        // Create consolidated data structure
        let consolidated_data = pack_builder::ConsolidatedLanguageData {
            redundant_senses,
            breakdown_glosses,
            strokes,
            target_language_sentences,
            translations,
            nlp_sentences,
            phrasebook,
            proper_noun_definitions,
            source_gram_frequencies,
            word_to_pronunciation,
            pronunciation_to_words,
            minimal_pairs: minimal_pair_groups,
            pronunciation_data,
            homophone_practice,
            movies,
            books,
            sentence_sources,
            gram_vocabulary,
            gram_frequencies: pack_builder::GramFrequencyList {
                entries: reading_frequencies,
                total_count: master_total_count,
            },
            encoded_sentences: encoded_sentences_with_grams,
            sentence_phonemes: sentence_phonemes.phonemes,
            gram_dictionary: gram_keyed_dictionary,
            morphemes,
            human_audio,
            pronunciation_audio,
            stories,
        };

        let language_pack = pack_builder::build(
            consolidated_data,
            *course,
            segment_ruby.map(|segment| segment as &pack_builder::RubySegmenter<'_>),
        );
        generate_data::sentence_phonemes::print_stats(&language_pack);

        let illustrations = generate_data::illustrations::build(*course, &language_pack)?;
        language_utils::language_pack::write_split_dir(
            &native_specific_dir,
            language_pack,
            &illustrations,
        )
        .context("Failed to write split language pack")?;
    }

    // Push any new cache entries (LLM responses, translations, TTS, …) to the bucket.
    cache_remote::flush().await;

    Ok(())
}

/// Sound inventory must precede guides, but neither depends on the corpus or
/// dictionary. Keep request construction inside the existing stage functions.
async fn pronunciation_guides(
    course: Course,
) -> anyhow::Result<(
    Vec<(String, language_utils::PatternPosition)>,
    Vec<(String, language_utils::PronunciationGuideThoughts)>,
)> {
    let sounds = if course.target_language.is_phonographic() {
        generate_data::pronunciation_patterns::generate_language_sounds(course.target_language)
            .await
            .context("Failed to generate language sounds")?
    } else {
        println!(
            "Skipping pronunciation guides for {:?}: its writing is not phonographic",
            course.target_language
        );
        Vec::new()
    };
    let guides = if sounds.is_empty() {
        Vec::new()
    } else {
        generate_data::pronunciation_patterns::generate_pronunciation_guides(course, &sounds)
            .await
            .context("Failed to generate pronunciation guides")?
    };
    Ok((sounds, guides))
}

fn export_tts(
    language: language_utils::Language,
    native_specific_dir: &Path,
    sentences: &[(
        String,
        language_utils::ReadingSentence<Gram<String>, String>,
    )],
    frequencies: &[language_utils::ReadingGramFrequencyEntry<String>],
    segment_ruby: Option<&generate_data::sentence_phonemes::RubySegmenter<'_>>,
) -> anyhow::Result<generate_data::sentence_phonemes::SentencePhonemes> {
    let phonemes_timer = std::time::Instant::now();
    let sentence_phonemes =
        generate_data::sentence_phonemes::phonemize_sentences(language, sentences, segment_ruby);
    println!(
        "sentence phonemes[{}]: {} of {} sentences phonemized in {:.0}s; without phonemes: {:?}",
        language.code(),
        sentence_phonemes.phonemes.len(),
        sentences.len(),
        phonemes_timer.elapsed().as_secs_f64(),
        sentence_phonemes.missing
    );
    // TTS training reads these (lexide/tts); every run rewrites them.
    let tts_rows = native_specific_dir.join("tts_sentences.jsonl");
    let mut pending = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        pending.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let pending = pending.tempfile_in(native_specific_dir)?;
    let (written, with_readings) = generate_data::sentence_phonemes::write_tts_rows(
        pending.path(),
        sentences,
        &sentence_phonemes.phonemes,
        frequencies,
    )?;
    pending.persist(&tts_rows)?;
    println!(
        "sentence phonemes[{}]: wrote {written} TTS rows ({with_readings} with readings) to {}",
        language.code(),
        tts_rows.display()
    );

    Ok(sentence_phonemes)
}

/// The main binary intentionally uses a small manual parser, not clap.
#[derive(Debug, Default)]
struct Args {
    lang_filter: BTreeSet<String>,
    cache_only: bool,
    sync_cache_only: bool,
    pronunciation_audio_only: bool,
    tts_only: bool,
    readings_sample: Option<generate_data::readings::sample_run::Sample>,
    measure_cache: Option<PathBuf>,
    measure_allow_modal: bool,
    measure_cache_from: Option<PathBuf>,
}

impl Args {
    fn parse(args: impl IntoIterator<Item = String>) -> anyhow::Result<Self> {
        let mut parsed = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--readings-sample" => {
                    anyhow::ensure!(
                        parsed.readings_sample.is_none(),
                        "duplicate --readings-sample"
                    );
                    let percent = args
                        .next()
                        .context("--readings-sample requires a percent")?
                        .parse::<f64>()
                        .context("--readings-sample requires a numeric percent")?;
                    parsed.readings_sample =
                        Some(generate_data::readings::sample_run::Sample::new(percent)?);
                }
                "--measure-cache-from" => {
                    anyhow::ensure!(
                        parsed.measure_cache_from.is_none(),
                        "duplicate --measure-cache-from"
                    );
                    parsed.measure_cache_from = Some(
                        args.next()
                            .context("--measure-cache-from requires a prior preparation directory")?
                            .into(),
                    );
                }
                "--measure-allow-modal" => parsed.measure_allow_modal = true,
                "--measure-cache" => {
                    anyhow::ensure!(parsed.measure_cache.is_none(), "duplicate --measure-cache");
                    parsed.measure_cache = Some(
                        args.next()
                            .context("--measure-cache requires an output directory")?
                            .into(),
                    );
                }
                "--tts-only" => parsed.tts_only = true,
                "--cache-only" => parsed.cache_only = true,
                "--sync-cache" => parsed.sync_cache_only = true,
                "--pronunciation-audio-only" => parsed.pronunciation_audio_only = true,
                s if s.starts_with("--") => anyhow::bail!("unknown flag: {s}"),
                _ => {
                    parsed.lang_filter.insert(arg);
                }
            }
        }
        anyhow::ensure!(
            !(parsed.pronunciation_audio_only && parsed.sync_cache_only),
            "--pronunciation-audio-only conflicts with --sync-cache"
        );
        anyhow::ensure!(
            parsed.measure_cache_from.is_none()
                || (parsed.measure_cache.is_some() && parsed.lang_filter.len() == 1),
            "--measure-cache-from requires --measure-cache and exactly one target language"
        );
        anyhow::ensure!(
            !parsed.measure_allow_modal || parsed.measure_cache.is_some(),
            "--measure-allow-modal requires --measure-cache; it permits only Lexide and token-embedding inference"
        );
        anyhow::ensure!(
            !parsed.tts_only
                || (!parsed.sync_cache_only
                    && !parsed.pronunciation_audio_only
                    && parsed.readings_sample.is_none()
                    && parsed.measure_cache.is_none()),
            "--tts-only conflicts with sync/audio/sample/measurement modes"
        );
        if parsed.measure_cache.is_some() {
            anyhow::ensure!(
                !parsed.lang_filter.is_empty()
                    && !parsed.sync_cache_only
                    && !parsed.pronunciation_audio_only
                    && parsed.readings_sample.is_none(),
                "--measure-cache requires explicit languages and conflicts with sync/audio/sample modes"
            );
        }
        if parsed.readings_sample.is_some() {
            anyhow::ensure!(
                !parsed.sync_cache_only && !parsed.pronunciation_audio_only,
                "--readings-sample conflicts with --sync-cache and --pronunciation-audio-only"
            );
            anyhow::ensure!(
                !parsed.lang_filter.is_empty(),
                "--readings-sample requires explicit language codes"
            );
        }
        let known: BTreeSet<&str> = COURSES.iter().map(|c| c.target_language.code()).collect();
        let unknown: Vec<&str> = parsed
            .lang_filter
            .iter()
            .map(String::as_str)
            .filter(|code| !known.contains(code))
            .collect();
        anyhow::ensure!(
            unknown.is_empty(),
            "unknown language code(s): {}\nknown codes: {}",
            unknown.join(", "),
            known.into_iter().collect::<Vec<_>>().join(", ")
        );
        Ok(parsed)
    }
}

#[cfg(test)]
mod args_tests {
    use super::*;

    #[test]
    fn measurement_is_explicit() {
        let parsed = parse(&["--measure-cache", "scratch", "zho-hans"]).unwrap();
        assert_eq!(parsed.measure_cache, Some(PathBuf::from("scratch")));
        assert!(!parsed.measure_allow_modal);
        assert!(parse(&["--measure-allow-modal", "jpn"]).is_err());
        assert!(
            parse(&["--measure-cache", "scratch", "--measure-allow-modal", "jpn"])
                .unwrap()
                .measure_allow_modal
        );
        assert!(parse(&["--measure-cache-from", "prior", "jpn"]).is_err());
        assert_eq!(
            parse(&[
                "--measure-cache",
                "scratch",
                "--measure-cache-from",
                "prior",
                "jpn"
            ])
            .unwrap()
            .measure_cache_from,
            Some(PathBuf::from("prior"))
        );
        assert!(
            parse(&[
                "--measure-cache",
                "scratch",
                "--measure-cache-from",
                "prior",
                "jpn",
                "zho-hans"
            ])
            .is_err()
        );
        for args in [
            vec!["--measure-cache"],
            vec!["--measure-cache", "scratch"],
            vec!["--measure-cache", "scratch", "--sync-cache", "jpn"],
            vec![
                "--measure-cache",
                "scratch",
                "--pronunciation-audio-only",
                "jpn",
            ],
        ] {
            assert!(parse(&args).is_err());
        }
    }

    fn parse(args: &[&str]) -> anyhow::Result<Args> {
        Args::parse(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn readings_sample_validates_percent_languages_and_conflicts() {
        assert!(
            parse(&[
                "--readings-sample",
                "2.5",
                "jpn",
                "zho-hans",
                "--cache-only"
            ])
            .unwrap()
            .readings_sample
            .is_some()
        );
        for args in [
            vec!["--readings-sample"],
            vec!["--readings-sample", "NaN", "jpn"],
            vec!["--readings-sample", "0", "jpn"],
            vec!["--readings-sample", "101", "jpn"],
            vec!["--readings-sample", "-1", "jpn"],
            vec!["--readings-sample", "inf", "jpn"],
            vec!["--readings-sample", "5"],
            vec!["--readings-sample", "5", "jpn", "--sync-cache"],
            vec![
                "--readings-sample",
                "5",
                "jpn",
                "--pronunciation-audio-only",
            ],
            vec!["--readings-sample", "5", "jpn", "--readings-sample", "5"],
        ] {
            assert!(parse(&args).is_err(), "accepted {args:?}");
        }
    }

    #[test]
    fn pronunciation_only_combines_with_cache_only_and_language_filters() {
        let args = parse(&[
            "eng",
            "--pronunciation-audio-only",
            "--cache-only",
            "por",
            "eng",
        ])
        .unwrap();
        assert!(args.pronunciation_audio_only && args.cache_only);
        assert_eq!(
            args.lang_filter,
            BTreeSet::from(["eng".into(), "por".into()])
        );
        assert_eq!(
            COURSES
                .iter()
                .filter(|c| args.lang_filter.contains(c.target_language.code()))
                .count(),
            3
        );
    }

    #[test]
    fn rejects_conflicts_unknown_flags_and_unknown_languages() {
        for args in [
            vec!["--pronunciation-audio-only", "--sync-cache"],
            vec!["--tts-only", "--pronunciation-audio-only"],
            vec!["--tts-only", "--measure-cache", "scratch", "rus"],
            vec!["--wat"],
            vec!["en"],
        ] {
            assert!(parse(&args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn no_filter_means_all_courses_and_existing_modes_still_parse() {
        assert!(
            parse(&["--pronunciation-audio-only"])
                .unwrap()
                .lang_filter
                .is_empty()
        );
        assert!(parse(&["--sync-cache"]).unwrap().sync_cache_only);
        assert!(parse(&["--cache-only"]).unwrap().cache_only);
        assert!(parse(&["--tts-only", "spa-es"]).unwrap().tts_only);
        assert!(!parse(&[]).unwrap().pronunciation_audio_only);
    }
}
