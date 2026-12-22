use anyhow::Context;
use language_utils::{Course, Gram};
use std::collections::BTreeMap;
use std::path::Path;

/// Hand-written breakdown glosses, for cards where glossing each piece by its
/// most common sense misleads ("je suis": suis = "have"). They live in
/// `<target language>/custom_breakdowns_for_<native language>.jsonl`, one
/// `[gram, ["I", "am"]]` per line with a gloss for each piece the card shows; an
/// empty list hides the breakdown. Keyed by gram rather than by text, because
/// "je suis" is also "I follow".
pub fn load(
    data_path: &Path,
    course: Course,
) -> anyhow::Result<BTreeMap<Gram<String>, Vec<String>>> {
    let path = data_path.join(course.target_language.code()).join(format!(
        "custom_breakdowns_for_{}.jsonl",
        course.native_language.code()
    ));
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    std::fs::read_to_string(&path)?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .with_context(|| format!("Failed to parse {}", path.display()))
}
