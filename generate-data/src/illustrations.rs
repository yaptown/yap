//! Packs the course's drawings: each story's cover, `stories/<slug>.svg`, and
//! the pictures `card_drawings.jsonl` gives its flashcards, which come from
//! the set all languages share, `illustrations/drawings.jsonl`.
use anyhow::{Context, ensure};
use language_utils::{
    Course, Gram, GramDefinition, TaggedGram,
    illustrations::{Illustrations, card_key},
    language_pack::LanguagePack,
};
use serde::{Deserialize, de::DeserializeOwned};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Deserialize)]
struct Drawing {
    name: String,
    svg: String,
}

#[derive(Deserialize)]
struct CardDrawing {
    #[serde(flatten)]
    card: TaggedGram<Gram<String>>,
    /// What the card meant when the drawing was chosen for it.
    meaning: String,
    drawing: String,
}

fn jsonl<T: DeserializeOwned>(path: &Path) -> anyhow::Result<Vec<T>> {
    std::fs::read_to_string(path)
        .with_context(|| path.display().to_string())?
        .lines()
        .map(|line| serde_json::from_str(line).with_context(|| path.display().to_string()))
        .collect()
}

fn meaning(pack: &LanguagePack, card: &TaggedGram<Gram<String>>) -> Option<String> {
    let card = TaggedGram {
        gram: pack.current_gram(&card.gram)?,
        sense: card.sense,
    };
    Some(match pack.gram_definition(&card)? {
        GramDefinition::Dictionary(entry) => entry
            .definitions
            .into_iter()
            .map(|definition| definition.native)
            .collect::<Vec<_>>()
            .join(" | "),
        GramDefinition::Phrasebook(entry) => entry.meaning,
    })
}

pub fn build(course: Course, pack: &LanguagePack) -> anyhow::Result<Illustrations> {
    let data = Path::new("generate-data/data");
    let language = data.join(course.target_language.code());
    let mut svgs: Vec<String> = Vec::new();
    let mut stories = BTreeMap::new();
    for story in pack.sentences.stories.iter() {
        let id = story.story.id.as_str();
        let path = language.join(format!("stories/{id}.svg"));
        let svg = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        stories.insert(id.to_owned(), svgs.len() as u32);
        svgs.push(svg);
    }

    let mut cards = BTreeMap::new();
    let links = language.join("card_drawings.jsonl");
    // The drawings were chosen by what the cards mean in English.
    if links.exists() && course.native_language == language_utils::Language::English {
        let mut shared: HashMap<String, String> =
            jsonl::<Drawing>(&data.join("illustrations/drawings.jsonl"))?
                .into_iter()
                .map(|drawing| (drawing.name, drawing.svg))
                .collect();
        let mut indices: HashMap<String, u32> = HashMap::new();
        let links: Vec<CardDrawing> = jsonl(&links)?;
        let chosen = links.len();
        for link in links {
            // A rebuilt course can number its senses differently.
            if meaning(pack, &link.card).as_ref() != Some(&link.meaning) {
                continue;
            }
            let index = match indices.get(&link.drawing) {
                Some(index) => *index,
                None => {
                    let svg = shared
                        .remove(&link.drawing)
                        .with_context(|| format!("no drawing named {}", link.drawing))?;
                    svgs.push(svg);
                    let index = svgs.len() as u32 - 1;
                    indices.insert(link.drawing, index);
                    index
                }
            };
            ensure!(
                cards.insert(card_key(&link.card), index).is_none(),
                "a card has two drawings: {:?}",
                link.card
            );
        }
        println!(
            "Illustrations: {} of {chosen} cards still mean what was drawn",
            cards.len()
        );
    }
    println!(
        "Illustrations: {} drawings, {} story covers",
        svgs.len(),
        stories.len()
    );
    if svgs.is_empty() {
        return Ok(Illustrations::default());
    }

    const LEVEL: i32 = 19;
    let dictionary = zstd::dict::from_samples(&svgs, 112 * 1024)?;
    let mut compressor = zstd::bulk::Compressor::with_dictionary(LEVEL, &dictionary)?;
    let drawings = svgs
        .iter()
        .map(|svg| compressor.compress(svg.as_bytes()))
        .collect::<Result<_, _>>()?;
    Ok(Illustrations {
        dictionary,
        drawings,
        stories,
        cards,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use language_utils::language_pack::{ILLUSTRATIONS_FILENAME, PackIllustrations};

    /// The app unpacks drawings with another zstd implementation than wrote them.
    #[test]
    fn every_drawing_in_the_shipped_packs_unpacks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut drawings = 0;
        for course in language_utils::COURSES {
            let code = course.target_language.code();
            let dir = format!("out/{code}_for_{}", course.native_language.code());
            let mut bytes = rkyv::util::AlignedVec::<16>::new();
            bytes.extend_from_slice(
                &std::fs::read(root.join(dir).join(ILLUSTRATIONS_FILENAME)).unwrap(),
            );
            let pack = PackIllustrations::from_bytes(bytes).unwrap();
            for index in 0..pack.drawings.len() {
                assert!(pack.drawing(index as u32).starts_with("<svg"));
            }
            for story in pack.stories.keys() {
                let path = root.join(format!("generate-data/data/{code}/stories/{story}.svg"));
                let cover = pack.story_cover(story).unwrap();
                assert_eq!(cover, std::fs::read_to_string(path).unwrap());
            }
            drawings += pack.drawings.len();
        }
        assert!(drawings > 1000);
    }
}
