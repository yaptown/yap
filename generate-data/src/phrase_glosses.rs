//! The gloss shown under each piece of a phrase card, chosen for that phrase:
//! "suis" is "am" in "je suis" (I am) but "follow" in "je suis" (I follow).
use anyhow::Result;
use itertools::Itertools;
use language_utils::{Atom, Course, Gram, PhrasebookDefinitionEntry, TaggedGram};
use std::collections::BTreeMap;

const SYSTEM_PROMPT: &str = "You help a language-learning app show how a phrase is built. A card teaches the phrase as a whole, and under it we list the phrase's pieces, each with a short gloss in the learner's language. You get the phrase, what it means, an example, and its pieces in order.\n\nGloss each piece by the job it does in this phrase, so that a learner who reads the glosses side by side can see how they add up to the meaning. A word's most common meaning is only right when it is the meaning used here: in French \"je suis\" meaning \"I am\", \"suis\" is \"am\", while in \"je suis\" meaning \"I follow\" it is \"follow\". Match the form as well, so a past participle reads \"seen\" rather than \"to see\". A literal gloss is good when it helps show how the phrase is put together. For a word with no translation of its own, describe its job briefly in parentheses, such as \"(question marker)\". Give punctuation an empty gloss.\n\nKeep glosses to a few words, as in a small dictionary, and return exactly one per piece, in order.";

#[derive(serde::Serialize)]
struct Meaning<'a> {
    meaning: &'a str,
    example: &'a str,
    translation: &'a str,
}

#[derive(serde::Serialize)]
struct Request<'a> {
    #[serde(skip)]
    gram: &'a Gram<String>,
    language: String,
    gloss_language: String,
    phrase: String,
    meanings: Vec<Meaning<'a>>,
    pieces: Vec<&'a str>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Answer {
    glosses: Vec<String>,
}

/// One gloss per token for every phrase whose words add up to its meaning.
/// Phrases the model answered badly are left out and show no breakdown.
pub async fn gloss_phrases(
    course: Course,
    phrasebook: &BTreeMap<TaggedGram<Gram<String>>, PhrasebookDefinitionEntry>,
) -> Result<BTreeMap<Gram<String>, Vec<String>>> {
    let requests: Vec<_> = phrasebook
        .iter()
        .chunk_by(|(key, _)| &key.gram)
        .into_iter()
        .filter_map(|(gram, senses)| {
            let senses = senses.map(|(_, entry)| entry).collect_vec();
            let pieces = gram
                .atoms()
                .iter()
                .filter_map(|atom| match atom {
                    Atom::Tok(word) => Some(word.text.as_str()),
                    _ => None,
                })
                .collect_vec();
            (pieces.len() > 1 && senses.iter().any(|entry| entry.compositional)).then(|| Request {
                gram,
                language: format!("{:?}", course.target_language),
                gloss_language: format!("{:?}", course.native_language),
                phrase: gram.to_display_string(course.target_language),
                meanings: senses
                    .iter()
                    .map(|entry| Meaning {
                        meaning: &entry.meaning,
                        example: &entry.target_language_example,
                        translation: &entry.native_language_example,
                    })
                    .collect(),
                pieces,
            })
        })
        .collect();
    let client = crate::apply_cache_only(
        crate::base_chat_client("gpt-6-luna").with_reasoning_effort("medium"),
    );
    let answers =
        crate::readings::batch::<_, Answer>(&client, SYSTEM_PROMPT, &requests, |request| {
            serde_json::to_string(request).unwrap()
        })
        .await?;
    let glosses: BTreeMap<_, _> = answers
        .into_iter()
        .filter_map(|(request, answer)| {
            let glosses = answer.ok()?.glosses;
            (glosses.len() == request.pieces.len()).then(|| (request.gram.clone(), glosses))
        })
        .collect();
    println!(
        "phrase-glosses[{}]: {} phrases, {} without a usable answer",
        course.target_language.code(),
        requests.len(),
        requests.len() - glosses.len()
    );
    Ok(glosses)
}
