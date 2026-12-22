use anyhow::Context;
use language_utils::{
    Course, DictionaryEntry, Gram, PhrasebookDefinitionEntry, TaggedGram, TargetToNativeWord,
};
use std::collections::BTreeMap;
use std::path::Path;

/// A card's meaning or note, or its example with the example's translation.
#[derive(Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(untagged)]
enum Text {
    Field(String),
    Example([String; 2]),
}

/// Applies corrections found by reviewing finished cards. They live in
/// `<target language>/card_corrections_for_<native language>.jsonl`, one
/// `["front", old, new]` per line. `old` is the exact text the card showed: a
/// meaning, a note, or an example as `["sentence", "translation"]`. Quoting it
/// says which of a word's senses is meant, and retires the correction by itself
/// once that text is regenerated.
pub fn apply(
    data_path: &Path,
    course: Course,
    phrasebook: &mut BTreeMap<TaggedGram<Gram<String>>, PhrasebookDefinitionEntry>,
    dictionary: &mut BTreeMap<TaggedGram<Gram<String>>, DictionaryEntry>,
) -> anyhow::Result<()> {
    let path = data_path.join(course.target_language.code()).join(format!(
        "card_corrections_for_{}.jsonl",
        course.native_language.code()
    ));
    if !path.exists() {
        return Ok(());
    }
    let mut corrections: BTreeMap<String, Vec<(Text, Text, bool)>> = BTreeMap::new();
    for line in std::fs::read_to_string(&path)?.lines() {
        let (front, old, new): (String, Text, Text) = serde_json::from_str(line)
            .with_context(|| format!("Failed to parse {}: {line}", path.display()))?;
        corrections
            .entry(front)
            .or_default()
            .push((old, new, false));
    }

    let mut correct = |gram: &Gram<String>, fields: Vec<&mut String>, example: [&mut String; 2]| {
        let Some(corrections) =
            corrections.get_mut(&gram.to_display_string(course.target_language))
        else {
            return;
        };
        let replacement = |current: Text, corrections: &mut Vec<(Text, Text, bool)>| {
            let (_, new, used) = corrections.iter_mut().find(|(old, ..)| *old == current)?;
            *used = true;
            Some(new.clone())
        };
        for field in fields {
            if let Some(Text::Field(new)) = replacement(Text::Field(field.clone()), corrections) {
                *field = new;
            }
        }
        let [target, native] = example;
        let current = Text::Example([target.clone(), native.clone()]);
        if let Some(Text::Example(new)) = replacement(current, corrections) {
            [*target, *native] = new;
        }
    };
    for (gram, entry) in phrasebook {
        let PhrasebookDefinitionEntry {
            meaning,
            additional_notes,
            target_language_example,
            native_language_example,
            ..
        } = entry;
        correct(
            &gram.gram,
            vec![meaning, additional_notes],
            [target_language_example, native_language_example],
        );
    }
    for (gram, entry) in dictionary {
        for definition in &mut entry.definitions {
            let TargetToNativeWord {
                native,
                note,
                example_sentence_target_language,
                example_sentence_native_language,
                ..
            } = definition;
            correct(
                &gram.gram,
                std::iter::once(native).chain(note).collect(),
                [
                    example_sentence_target_language,
                    example_sentence_native_language,
                ],
            );
        }
    }

    let stale: Vec<&String> = corrections
        .iter()
        .flat_map(|(front, corrections)| {
            let unused = corrections.iter().filter(|(.., used)| !used);
            unused.map(move |_| front)
        })
        .collect();
    if !stale.is_empty() {
        println!(
            "{}: {} corrections no longer match their card's text: {stale:?}",
            path.display(),
            stale.len()
        );
    }
    Ok(())
}
