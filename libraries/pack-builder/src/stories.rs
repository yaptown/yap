use language_utils::SentenceSpur;
use language_utils::sentence_codec::Symbol;
use language_utils::story::{PackStory, Story};

/// Key each story's sentences and collect the grams a learner needs for them.
pub fn pack_stories<I: Iterator<Item = Symbol>>(
    stories: Vec<Story<String>>,
    sentence_key: impl Fn(&str) -> SentenceSpur,
    symbols: impl Fn(SentenceSpur) -> I,
) -> Vec<PackStory> {
    stories
        .into_iter()
        .map(|story| {
            let story = story.map_sentences(|text| sentence_key(&text));
            // Keys are ranked by ease, so this order is easiest first.
            let grams: std::collections::BTreeSet<_> = story
                .sentences()
                .flat_map(|sentence| symbols(*sentence))
                .filter(|symbol| symbol.is_learnable())
                .map(Symbol::key)
                .collect();
            PackStory {
                story,
                grams: grams.into_iter().collect(),
            }
        })
        .collect()
}
