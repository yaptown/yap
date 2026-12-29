//! Who plays in each story, and who says each line. Kept beside the packs' stories
//! by scene ID, since packing can drop scenes but keeps the lines of the rest.
use language_utils::{CastVoice, Language, Sex};
use std::{collections::BTreeMap, sync::LazyLock};
use yap_frontend_reducers::{StoryCharacter, StoryPortrait, StorySpeaker};

#[derive(serde::Deserialize)]
pub struct StoryCast {
    player: Sex,
    actors: Vec<Actor>,
    /// Each scene has one character per line: `.` where nobody speaks, `1` for
    /// the player, and `2` onward for the actors.
    scenes: BTreeMap<String, String>,
}

#[derive(serde::Deserialize)]
struct Actor {
    name: String,
    sex: Sex,
    /// A square on a story's cover: that story, left, top and side.
    face: Option<(String, u32, u32, u32)>,
}

static CATALOG: LazyLock<BTreeMap<String, BTreeMap<String, StoryCast>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("story_cast.json")).unwrap());

impl StoryCast {
    pub fn find(language: Language, story: &str) -> &'static Self {
        &CATALOG[language.code()][story]
    }

    /// The player's voice and the other characters, a voice each.
    pub fn parts(&self) -> (CastVoice, Vec<StoryCharacter>) {
        let mut given = vec![];
        let mut voice = |sex| {
            let index = given.iter().filter(|other| **other == sex).count() as u8;
            given.push(sex);
            CastVoice { sex, index }
        };
        let player = voice(self.player);
        let characters = self.actors.iter().map(|actor| StoryCharacter {
            name: actor.name.clone(),
            portrait: actor.face.clone().map(|(story, x, y, size)| StoryPortrait {
                story,
                x,
                y,
                size,
            }),
            voice: voice(actor.sex),
        });
        (player, characters.collect())
    }

    pub fn speaker(&self, scene: &str, line: usize) -> StorySpeaker {
        match self.scenes[scene].as_bytes()[line] {
            b'.' => StorySpeaker::Narrator,
            b'1' => StorySpeaker::Player,
            code => StorySpeaker::Character {
                index: usize::from(code - b'2'),
            },
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn every_manuscript_is_cast() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../generate-data/data");
    for language in std::fs::read_dir(&data).unwrap() {
        let language = language.unwrap().file_name().into_string().unwrap();
        let directory = data.join(&language).join("stories");
        if !directory.exists() {
            continue;
        }
        let stories = &CATALOG[language.as_str()];
        for file in std::fs::read_dir(&directory).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|extension| extension != "json") {
                continue;
            }
            let id = path.file_stem().unwrap().to_str().unwrap();
            let cast = &stories[id];
            let manuscript: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            for scene in manuscript["scenes"].as_array().unwrap() {
                let scene_id = scene["id"].as_str().unwrap();
                let lines = scene["text"].as_array().unwrap();
                assert_eq!(
                    cast.scenes[scene_id].len(),
                    lines.len(),
                    "{language}/{id}/{scene_id}"
                );
                for (line, text) in lines.iter().enumerate() {
                    assert!(
                        cast.speaker(scene_id, line) == StorySpeaker::Narrator
                            || text
                                .as_str()
                                .unwrap()
                                .contains(crate::story_speech::is_mark),
                        "{language}/{id}/{scene_id}: nobody speaks in {text}"
                    );
                    if let StorySpeaker::Character { index } = cast.speaker(scene_id, line) {
                        assert!(index < cast.actors.len(), "{language}/{id}/{scene_id}");
                    }
                }
            }
            for (story, x, y, size) in cast.actors.iter().filter_map(|actor| actor.face.as_ref()) {
                assert!(x + size <= 320 && y + size <= 200, "{language}/{id}");
                assert!(directory.join(format!("{story}.svg")).exists(), "{story}");
            }
        }
    }
}
