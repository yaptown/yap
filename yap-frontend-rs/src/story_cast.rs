//! Offline casting for the existing story packs, keyed by manuscript scene ID
//! (the pack builder can drop scenes but preserves line order within each one).
use language_utils::Language;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(serde::Deserialize)]
struct StoryCast<'a> {
    #[serde(borrow)]
    actors: Vec<(&'a str, &'a str)>,
    scenes: BTreeMap<&'a str, &'a str>,
}

type Catalog = BTreeMap<&'static str, BTreeMap<&'static str, StoryCast<'static>>>;
static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("story_cast.json")).expect("invalid story cast catalog")
});

/// Each scene has one character per source line: `.` for narration, `1` for
/// the player, `2` onward for the story's actors in stable voice order.
pub fn cast(
    language: Language,
    id: &str,
    scene: &str,
    line: usize,
) -> Option<(&'static str, &'static str, u32)> {
    let story = CATALOG.get(language.code())?.get(id)?;
    match *story.scenes.get(scene)?.as_bytes().get(line)? {
        b'1' => Some(("You", "🙂", 1)),
        code @ b'2'..=b'9' => {
            let &(name, portrait) = story.actors.get(usize::from(code - b'2'))?;
            Some((name, portrait, u32::from(code - b'0')))
        }
        _ => None,
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cast_matches_manuscript_lines() {
    use std::path::Path;

    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../generate-data/data");
    for (language, stories) in CATALOG.iter() {
        for (id, story) in stories {
            let path = data.join(format!("{language}/stories/{id}.json"));
            let manuscript: serde_json::Value =
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let scenes = manuscript["scenes"].as_array().unwrap();
            assert_eq!(scenes.len(), story.scenes.len(), "{language}/{id}");
            for scene in scenes {
                let key = scene["id"].as_str().unwrap();
                let codes = story.scenes[key];
                let lines = scene["english"].as_array().unwrap();
                assert_eq!(lines.len(), codes.len(), "{language}/{id}/{key}");
                for (line, code) in lines.iter().zip(codes.bytes()) {
                    let valid = match code {
                        b'.' => !line.as_str().unwrap().starts_with('“'),
                        b'1' => true,
                        b'2'..=b'9' => usize::from(code - b'2') < story.actors.len(),
                        _ => false,
                    };
                    assert!(valid, "{language}/{id}/{key}: {line}");
                }
            }
        }
    }
}
