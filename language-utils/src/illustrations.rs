//! A course's drawings: story covers, and pictures for flashcards.
//!
//! Each drawing is its own zstd frame over one shared dictionary, so the part
//! stays small in memory as well as on the wire and any drawing unpacks alone.
use crate::{Gram, TaggedGram};
use std::collections::BTreeMap;

#[derive(Default, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct Illustrations {
    /// The zstd dictionary every drawing was compressed with.
    pub dictionary: Vec<u8>,
    /// SVG files, zstd-compressed.
    pub drawings: Vec<Vec<u8>>,
    /// Story id to its cover in `drawings`.
    pub stories: BTreeMap<String, u32>,
    /// [`card_key`] to that card's picture in `drawings`; cards share pictures.
    pub cards: BTreeMap<u64, u32>,
}

/// Names a card without the pack's spurs, so a rebuilt course whose drawings
/// didn't change keeps the same archive and nobody downloads it again.
pub fn card_key(card: &TaggedGram<Gram<String>>) -> u64 {
    xxhash_rust::xxh3::xxh3_64(&serde_json::to_vec(card).unwrap())
}

impl ArchivedIllustrations {
    pub fn story_cover(&self, story: &str) -> Option<String> {
        self.stories.get(story).map(|i| self.drawing(i.to_native()))
    }

    pub fn card_picture(&self, card: &TaggedGram<Gram<String>>) -> Option<String> {
        self.cards
            .get(&card_key(card).into())
            .map(|i| self.drawing(i.to_native()))
    }

    fn drawing(&self, index: u32) -> String {
        let mut decoder = ruzstd::decoding::FrameDecoder::new();
        decoder
            .add_dict(ruzstd::decoding::Dictionary::decode_dict(&self.dictionary).unwrap())
            .unwrap();
        let mut svg = Vec::new();
        let frame = &self.drawings[index as usize];
        svg.reserve(frame.len() * 8);
        decoder
            .decode_all_to_vec(frame, &mut svg)
            .expect("drawings are checked when the pack is built");
        String::from_utf8(svg).expect("SVG is UTF-8")
    }
}
