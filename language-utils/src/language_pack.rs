use crate::indexmap::IndexMap;
use crate::minimal_pairs::MinimalPairs;
use crate::sentence_codec::{self, GramKey, Symbol};
use crate::{
    Atom, Audio, BookMetadata, Course, Frequency, Gram, GramDefinition, Heteronym,
    HomophonePractice, HomophoneWordPair, Lexeme, Literal, MorphemeInfo, MorphemeSegment,
    MovieMetadata, PatternPosition, PronunciationClip, PronunciationData, ProperNounDefinition,
    SentenceGram, SentenceGrams, SpurGram, SpurReadingGram, TaggedGram, VoiceActor, WordType,
};
use lasso::{Key, Spur};
use rustc_hash::FxHashMap;
use std::collections::BTreeMap;
use std::hash::Hash;
use std::sync::Arc;

/// Sentence identities are independent of shared vocabulary strings.
#[derive(Debug)]
pub enum SentenceText {}
pub type SentenceSpur = Spur<SentenceText>;

/// Native translation identities are independent of sentence and vocabulary keys.
#[derive(Debug)]
pub enum TranslationText {}
pub type TranslationSpur = Spur<TranslationText>;

/// Text stored in the core's definition table, independent of sentence data.
#[derive(Debug)]
pub enum DefinitionText {}
pub type DefinitionTextSpur = Spur<DefinitionText>;

#[derive(Debug)]
pub enum DefinitionList {}
#[derive(Debug)]
pub enum MorphologyList {}
#[derive(Debug)]
pub enum SegmentList {}
pub type DefinitionListSpur = Spur<DefinitionList>;
pub type MorphologyListSpur = Spur<MorphologyList>;
pub type SegmentListSpur = Spur<SegmentList>;
pub type DefinitionLists =
    lasso::RodeoResolver<Vec<crate::TargetToNativeWord<DefinitionTextSpur>>, DefinitionListSpur>;
pub type DefinitionMorphologies =
    lasso::RodeoResolver<Vec<crate::features::Morphology>, MorphologyListSpur>;
pub type DefinitionSegments =
    lasso::RodeoResolver<Vec<MorphemeSegment<DefinitionTextSpur>>, SegmentListSpur>;
pub type StoredGramDefinition =
    GramDefinition<DefinitionTextSpur, DefinitionListSpur, MorphologyListSpur, SegmentListSpur>;
pub type DefinitionMetadata<'a> = GramDefinition<
    DefinitionTextSpur,
    &'a [crate::ArchivedTargetToNativeWord<DefinitionTextSpur>],
    &'a [crate::features::ArchivedMorphology],
    &'a [MorphemeSegment<DefinitionTextSpur>],
>;

/// Variable-length lists indexed by dense sentence keys: N+1 offsets into
/// one flat array, with no per-sentence allocation or hash table.
#[derive(Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct SentenceLists<T> {
    starts: Vec<u32>,
    keys: Vec<T>,
}

impl<T> Default for SentenceLists<T> {
    fn default() -> Self {
        Self {
            starts: vec![0],
            keys: Vec::new(),
        }
    }
}

impl<T> SentenceLists<T> {
    pub fn new(rows: impl IntoIterator<Item = impl IntoIterator<Item = T>>) -> Self {
        let mut starts = vec![0];
        let mut keys = Vec::new();
        for row in rows {
            keys.extend(row);
            starts.push(u32::try_from(keys.len()).unwrap());
        }
        Self { starts, keys }
    }
}

impl<T: rkyv::Archive> ArchivedSentenceLists<T> {
    pub fn get(&self, sentence: SentenceSpur) -> &[rkyv::Archived<T>] {
        let i = sentence.into_usize();
        &self.keys[self.starts[i].to_native() as usize..self.starts[i + 1].to_native() as usize]
    }
}

/// IDs are interned separately from metadata: some corpus sources have no
/// visible movie or reader-book entry, but their provenance must survive.
#[derive(Debug, Default, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct SourceIds {
    pub ids: Vec<String>,
    pub sentences: SentenceLists<u16>,
}

impl ArchivedSourceIds {
    fn get(&self, sentence: SentenceSpur) -> impl Iterator<Item = &str> {
        self.sentences
            .get(sentence)
            .iter()
            .map(|i| self.ids[i.to_native() as usize].as_str())
    }
}

#[derive(Debug, Default, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct SentenceSources {
    pub flags: Vec<u8>,
    pub movies: SourceIds,
    pub books: SourceIds,
}

impl ArchivedSentenceSources {
    fn get(&self, sentence: SentenceSpur) -> SentenceSourceRef<'_> {
        let flags = self.flags[sentence.into_usize()];
        SentenceSourceRef {
            from_anki: flags & 1 != 0,
            from_tatoeba: flags & 2 != 0,
            from_manual: flags & 4 != 0,
            from_song: flags & 8 != 0,
            sources: self,
            sentence,
        }
    }
}

pub struct SentenceSourceRef<'a> {
    pub from_anki: bool,
    pub from_tatoeba: bool,
    pub from_manual: bool,
    pub from_song: bool,
    sources: &'a ArchivedSentenceSources,
    sentence: SentenceSpur,
}

impl<'a> SentenceSourceRef<'a> {
    pub fn movie_ids(&self) -> impl Iterator<Item = &'a str> {
        self.sources.movies.get(self.sentence)
    }

    pub fn book_ids(&self) -> impl Iterator<Item = &'a str> {
        self.sources.books.get(self.sentence)
    }
}

/// Build-time index, easiest first (descending ease, then ascending key),
/// independent of the pack's frequency ordering.
#[derive(Clone, Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct EaseOrder<K: Eq + Hash> {
    pub entries: Vec<(K, f32)>,
    pub ranks: FxHashMap<K, u32>,
}

impl<K: Copy + Eq + Hash + rkyv::Archive<Archived = K>> ArchivedEaseOrder<K> {
    pub fn rank(&self, key: &K) -> Option<u32> {
        self.ranks.get(key).map(|rank| rank.to_native())
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn ease_at(&self, rank: u32) -> Option<f32> {
        self.entries
            .get(rank as usize)
            .map(|entry| entry.1.to_native())
    }

    pub fn iter_from(&self, rank: u32) -> impl Iterator<Item = K> + '_ {
        self.entries[rank as usize..].iter().map(|entry| entry.0)
    }

    pub fn partition_point(&self, mut predicate: impl FnMut(f32) -> bool) -> u32 {
        self.entries
            .partition_point(|entry| predicate(entry.1.to_native())) as u32
    }
}

/// A frequency list with its total count (interned version for the language pack).
#[derive(Clone, Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct FrequencyList<K: Clone + Eq + Hash = GramKey> {
    pub entries: IndexMap<K, Frequency>,
    /// Total gram count from unfiltered data (for accurate percentage calculations)
    pub total_count: u64,
}

impl FrequencyList<SpurReadingGram> {
    pub fn sense_entries<'a>(
        entries: impl Iterator<Item = (&'a SpurReadingGram, &'a Frequency)>,
    ) -> IndexMap<TaggedGram<SpurGram>, Frequency> {
        let mut senses: IndexMap<TaggedGram<SpurGram>, Frequency> = IndexMap::new();
        for (key, frequency) in entries {
            senses
                .entry(key.sense)
                .and_modify(|total| {
                    total.count += frequency.count;
                    total.direct_count += frequency.direct_count;
                    total.ease = total.ease.max(frequency.ease);
                })
                .or_insert(*frequency);
        }
        let mut senses: Vec<_> = senses
            .iter()
            .map(|(key, frequency)| (*key, *frequency))
            .collect();
        // Keep the canonical list's order for ties, including dictionary indices.
        senses.sort_by_key(|(_, frequency)| std::cmp::Reverse(frequency.count));
        let mut sense_entries = IndexMap::new();
        for (key, frequency) in senses {
            sense_entries.insert(key, frequency);
        }
        sense_entries
    }
}

/// Count-ordered source frequencies. Separate arrays avoid padding each u8
/// count to the alignment of a GramKey; all other frequency data is global.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct SourceFrequencyList {
    pub keys: Vec<GramKey>,
    pub counts: Vec<u8>,
    pub total_count: u64,
}

impl ArchivedSourceFrequencyList {
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn resolved<'a>(
        &'a self,
        pack: &'a LanguagePack,
    ) -> impl DoubleEndedIterator<Item = (&'a SpurReadingGram, Frequency)> {
        self.keys
            .iter()
            .zip(self.counts.iter())
            .map(|(key, &count)| {
                (
                    pack.reading_gram(*key),
                    Frequency {
                        count: u32::from(count),
                        ..*pack.gram_frequencies.entries.get(key).unwrap()
                    },
                )
            })
    }
}

/// The written order owns each reading-tagged gram once. Learnable keys form
/// the prefix whose indices are ease ranks; sentence-only keys follow it.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct WrittenEaseOrder {
    pub grams: lasso::RodeoReader<SpurReadingGram, GramKey>,
    pub ease: Vec<f32>,
}

impl ArchivedWrittenEaseOrder {
    pub fn rank(&self, gram: &SpurReadingGram) -> Option<u32> {
        let key = self.grams.get(gram)?;
        (key.into_usize() < self.ease.len()).then_some(key.index())
    }
    pub fn len(&self) -> usize {
        self.ease.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ease.is_empty()
    }
    pub fn ease_at(&self, rank: u32) -> Option<f32> {
        self.ease.get(rank as usize).map(|ease| ease.to_native())
    }
    pub fn iter_from(&self, rank: u32) -> impl Iterator<Item = SpurReadingGram> + '_ {
        (rank as usize..self.ease.len())
            .map(|i| *self.grams.resolve(&GramKey::try_from_usize(i).unwrap()))
    }
    pub fn partition_point(&self, mut predicate: impl FnMut(f32) -> bool) -> u32 {
        self.ease
            .partition_point(|ease| predicate(ease.to_native())) as u32
    }
}

impl ArchivedFrequencyList {
    pub fn resolved<'a>(
        &'a self,
        pack: &'a LanguagePack,
    ) -> impl DoubleEndedIterator<Item = (&'a SpurReadingGram, &'a Frequency)> {
        self.entries
            .iter()
            .map(|(key, frequency)| (pack.reading_gram(*key), frequency))
    }
}

type CoreArchive<'a> = &'a ArchivedLanguagePackCore;
type SentencesArchive<'a> = &'a ArchivedLanguagePackSentences;
type IllustrationsArchive<'a> = &'a crate::illustrations::ArchivedIllustrations;

self_cell::self_cell! {
    pub struct CoreBytes {
        owner: rkyv::util::AlignedVec,
        #[covariant]
        dependent: CoreArchive,
    }
}
self_cell::self_cell! {
    pub struct PackSentences {
        owner: rkyv::util::AlignedVec,
        #[covariant]
        dependent: SentencesArchive,
    }
}

self_cell::self_cell! {
    pub struct PackIllustrations {
        owner: rkyv::util::AlignedVec,
        #[covariant]
        dependent: IllustrationsArchive,
    }
}

macro_rules! pack_part {
    ($owner:ty, $archive:ty) => {
        impl $owner {
            pub fn from_bytes(bytes: rkyv::util::AlignedVec) -> Result<Self, rkyv::rancor::Error> {
                Self::try_new(bytes, |bytes| {
                    rkyv::access::<$archive, rkyv::rancor::Error>(bytes)
                })
            }
            pub fn bytes(&self) -> &[u8] {
                self.borrow_owner()
            }
        }
        impl std::ops::Deref for $owner {
            type Target = $archive;
            fn deref(&self) -> &Self::Target {
                self.borrow_dependent()
            }
        }
        impl std::fmt::Debug for $owner {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($owner))
                    .field("bytes", &self.bytes().len())
                    .finish()
            }
        }
    };
}
pack_part!(CoreBytes, ArchivedLanguagePackCore);
pack_part!(PackSentences, ArchivedLanguagePackSentences);
pack_part!(
    PackIllustrations,
    crate::illustrations::ArchivedIllustrations
);

/// Validated core bytes and the frequency view derived once from that core.
#[derive(Debug)]
pub struct PackCore {
    archive: CoreBytes,
    pub sense_frequencies: IndexMap<TaggedGram<SpurGram>, Frequency>,
}

impl PackCore {
    pub fn from_bytes(bytes: rkyv::util::AlignedVec) -> Result<Self, rkyv::rancor::Error> {
        CoreBytes::from_bytes(bytes).map(Self::from)
    }
}

impl From<CoreBytes> for PackCore {
    fn from(archive: CoreBytes) -> Self {
        let sense_frequencies =
            FrequencyList::sense_entries(archive.gram_frequencies.entries.iter().map(
                |(key, frequency)| (archive.written_ease_order.grams.resolve(key), frequency),
            ));
        Self {
            archive,
            sense_frequencies,
        }
    }
}

impl std::ops::Deref for PackCore {
    type Target = CoreBytes;
    fn deref(&self) -> &Self::Target {
        &self.archive
    }
}

/// How closely a sentence matches the wording of a gram it contains, best
/// first. Phrases are attached to sentences by lemma, so "ça va" counts as an
/// occurrence of "ça ira".
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GramFit {
    /// The gram's own words, side by side.
    Exact,
    /// Other forms of its words, or a small gap between them.
    Close,
    /// Scattered words that may not be the phrase at all.
    Loose,
}

/// The assembled runtime pack. Never serialized itself — the on-disk/wire
/// format is the [`LanguagePackCore`] + [`LanguagePackSentences`] pair, put
/// back together by [`LanguagePack::from_parts`].
#[derive(Debug)]
pub struct LanguagePack {
    pub core: Arc<PackCore>,
    pub sentences: PackSentences,
}

impl std::ops::Deref for LanguagePack {
    type Target = PackCore;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl LanguagePack {
    /// Listening cards represent the sound of a bare gram across all senses.
    /// Use the maximum sense ease, retain leading flags, and sum occurrence counts.
    pub fn gram_frequency_total(&self, gram: SpurGram) -> Option<Frequency> {
        let mut frequencies = self
            .senses_of(gram)
            .iter()
            .filter_map(|entry| self.sense_frequencies.get(entry));
        let mut total = *frequencies.next()?;
        for frequency in frequencies {
            total.count += frequency.count;
            total.direct_count += frequency.direct_count;
            total.ease = total.ease.max(frequency.ease);
        }
        Some(total)
    }

    /// The gram a card stands for in this pack. Older packs taught the capital
    /// of "¿Qué…" as a word of its own; those cards now mean "qué".
    pub fn current_gram(&self, gram: &Gram<String>) -> Option<SpurGram> {
        let taught = |gram: &Gram<String>| {
            self.intern_gram(gram)
                .filter(|&gram| !self.senses_of(gram).is_empty())
        };
        taught(gram).or_else(|| {
            let mut lowercase = gram.clone();
            let first = lowercase.0.iter_mut().find_map(|atom| match atom {
                crate::Atom::Tok(word) => Some(word),
                crate::Atom::Control(_) => None,
            })?;
            first.text = crate::lowercase_first_letter(&first.text).0;
            taught(&lowercase)
        })
    }

    /// The requested vocabulary entry, falling back to the most frequent sense
    /// for untagged or stale identities. Foreign grams have no entry.
    pub fn resolve_entry(&self, entry: &TaggedGram<Gram<String>>) -> Option<TaggedGram<SpurGram>> {
        let gram = self.current_gram(&entry.gram)?;
        let requested = TaggedGram {
            gram,
            sense: entry.sense,
        };
        self.sense_frequencies
            .contains_key(&requested)
            .then_some(requested)
            .or_else(|| self.senses_of(gram).first().copied())
    }

    /// Resolve definition text only when a caller needs a display/UI value.
    pub fn gram_definition(&self, gram: &TaggedGram<SpurGram>) -> Option<GramDefinition<String>> {
        let definition: GramDefinition<DefinitionTextSpur> =
            self.definition_metadata(gram)?.map_lists(
                |definitions| {
                    definitions
                        .iter()
                        .map(|value| rkyv::deserialize::<_, rkyv::rancor::Error>(value).unwrap())
                        .collect()
                },
                |morphology| {
                    morphology
                        .iter()
                        .map(|value| rkyv::deserialize::<_, rkyv::rancor::Error>(value).unwrap())
                        .collect()
                },
                |segments| segments.to_vec(),
            );
        Some(definition.map_text(|text, _| self.definition_text(text)))
    }

    /// Borrow archived lists without allocating or decoding their elements.
    pub fn definition_metadata(
        &self,
        gram: &TaggedGram<SpurGram>,
    ) -> Option<DefinitionMetadata<'_>> {
        self.gram_definitions.get(gram).map(|definition| {
            rkyv::deserialize::<StoredGramDefinition, rkyv::rancor::Error>(definition)
                .unwrap()
                .map_lists(
                    |key| self.definition_lists.resolve(&key),
                    |key| self.definition_morphology.resolve(&key),
                    |key| self.definition_segments.resolve(&key),
                )
        })
    }

    pub fn definition_text(&self, text: &DefinitionTextSpur) -> String {
        self.definition_texts.resolve_string(text)
    }

    /// Canonical front prefix: the most frequent sense, independent of deck eligibility.
    pub fn word_prefix(
        &self,
        gram: SpurGram,
        language: crate::Language,
    ) -> Option<crate::features::WordPrefix> {
        let readings = match self.definition_metadata(self.senses_of(gram).first()?)? {
            GramDefinition::Dictionary(entry) => entry
                .taught_readings
                .iter()
                .map(|value| {
                    rkyv::deserialize::<crate::features::Morphology, rkyv::rancor::Error>(value)
                        .unwrap()
                })
                .collect(),
            GramDefinition::Phrasebook(_) => vec![],
        };
        crate::compute_word_prefix(&self.resolve_gram(&gram), &readings, language)
    }

    pub fn reading_gram(&self, key: GramKey) -> &SpurReadingGram {
        self.written_ease_order.grams.resolve(&key)
    }

    pub fn reading_keys(&self, sense: &TaggedGram<SpurGram>) -> &[GramKey] {
        self.reading_keys
            .get(sense)
            .map(|values| values.as_slice())
            .unwrap_or_default()
    }

    pub fn reading_ranks(
        &self,
        sense: &TaggedGram<SpurGram>,
    ) -> impl ExactSizeIterator<Item = (SpurReadingGram, u32)> + '_ {
        self.reading_keys(sense)
            .iter()
            .map(|key| (*self.reading_gram(*key), key.index()))
    }

    /// Exact lookup of already-cleaned text, verified against the decoded row.
    pub fn sentence_key(&self, text: &str) -> Option<SentenceSpur> {
        self.sentences
            .encoded_sentences
            .get(&self.render_context(), text)
    }

    fn render_context(&self) -> crate::sentence_text::RenderContext<'_> {
        crate::sentence_text::RenderContext {
            grams: &self.written_ease_order.grams,
            gram_rodeo: &self.gram_rodeo,
            strings: &self.string_rodeo,
            language: self.sentences.target_language,
        }
    }

    pub fn sentence_text(&self, key: SentenceSpur) -> String {
        let mut text = String::new();
        let _ = crate::sentence_text::render(
            &self.render_context(),
            self.sentences.encoded_sentences.resolve(&key).copied(),
            |piece| {
                text.push_str(piece);
                std::ops::ControlFlow::Continue(())
            },
        );
        text
    }

    pub fn sentence_keys(&self) -> impl Iterator<Item = SentenceSpur> + '_ {
        (0..self.sentences.encoded_sentences.len())
            .map(|i| SentenceSpur::try_from_usize(i).unwrap())
    }

    pub fn translations_of(&self, sentence: SentenceSpur) -> &[TranslationSpur] {
        self.sentences.translations.get(sentence)
    }

    pub fn source_of(&self, sentence: SentenceSpur) -> SentenceSourceRef<'_> {
        self.sentences.sentence_sources.get(sentence)
    }

    pub fn decoded_sentences(
        &self,
    ) -> impl Iterator<Item = (SentenceSpur, SentenceGrams<SpurReadingGram>)> + '_ {
        self.sentence_keys()
            .map(|key| (key, self.sentence_grams(key).unwrap()))
    }

    pub fn sentence_grams(&self, sentence: SentenceSpur) -> Option<SentenceGrams<SpurReadingGram>> {
        Some(self.decode_sentence(sentence)?.sentence)
    }

    fn decode_sentence(&self, sentence: SentenceSpur) -> Option<sentence_codec::DecodedSentence> {
        Some(sentence_codec::decode(
            self.sentences
                .encoded_sentences
                .try_resolve(&sentence)?
                .copied(),
            &self.written_ease_order.grams,
        ))
    }

    /// The sentence's grams and, when the pack has them, each word gram's
    /// phoneme sequence (parallel to `grams`; format in [`crate::sentence_phonemes`]).
    pub fn sentence_grams_with_phonemes(
        &self,
        sentence: SentenceSpur,
    ) -> Option<(SentenceGrams<SpurReadingGram>, Option<Vec<String>>)> {
        let decoded = self.decode_sentence(sentence)?;
        let table = &self.sentences.gram_phonemes;
        let phonemes = decoded.phoneme_variants.map(|variants| {
            variants
                .into_iter()
                .map(|(key, variant)| table.text(&table.sequence(key, variant)))
                .collect()
        });
        Some((decoded.sentence, phonemes))
    }

    pub fn senses_of(&self, gram: SpurGram) -> &[TaggedGram<SpurGram>] {
        self.senses
            .get(&gram)
            .map(|values| values.as_slice())
            .unwrap_or_default()
    }

    /// The senses of `gram` worth showing in a dictionary: every sense that is not
    /// in a redundancy set, plus the most frequent member of each set. Frequency
    /// order, like `senses_of`.
    pub fn visible_senses(
        &self,
        gram: SpurGram,
        language: crate::Language,
    ) -> Vec<TaggedGram<SpurGram>> {
        self.senses_of(gram)
            .iter()
            .copied()
            .filter(|sense| self.is_visible(*sense, language))
            .collect()
    }

    /// Show the most frequent set member on each unprefixed dictionary page.
    /// A sense outside a redundancy set is its own representative.
    pub fn is_visible(&self, sense: TaggedGram<SpurGram>, language: crate::Language) -> bool {
        let set = self.redundant_with(sense);
        if set.len() == 1 {
            return true;
        }
        let display = self.resolve_gram(&sense.gram).to_display_string(language);
        // A redundancy set may span pages (est and il est); never hide a page.
        set.into_iter()
            .filter(|member| self.resolve_gram(&member.gram).to_display_string(language) == display)
            .min_by_key(|member| self.sense_frequencies.get_index_of(member))
            == Some(sense)
    }

    /// All members of this sense's redundancy set, or just the sense itself.
    pub fn redundant_with(&self, sense: TaggedGram<SpurGram>) -> Vec<TaggedGram<SpurGram>> {
        if let Some(text) = self.sentences.prefixed_text.get(&sense.gram)
            && let Some(sets) = self.sentences.redundant_senses.get(text)
            && let Some(set) = sets.iter().find(|set| set.contains(&sense))
        {
            return set.to_vec();
        }
        vec![sense]
    }

    /// The guide teaching `pattern` at `position`, if this pack has one. A
    /// deck can hold a pronunciation card the pack no longer teaches (the
    /// guide lost every verified example, or the pack was rebuilt), so
    /// callers must treat `None` as "nothing to show".
    pub fn pronunciation_guide(
        &self,
        pattern: Spur,
        position: PatternPosition,
    ) -> Option<&crate::ArchivedPronunciationGuide> {
        let pattern = self.string_rodeo.resolve(&pattern);
        self.pronunciation_data
            .guides
            .iter()
            .find(|guide| guide.pattern == pattern && guide.position == position)
    }

    /// Intern a resolved gram back into this pack's rodeos. Returns None if
    /// any token, or the gram itself, was never interned.
    pub fn intern_gram(&self, gram: &Gram<String>) -> Option<SpurGram> {
        gram.get_interned(&self.string_rodeo)?
            .get_interned(&self.gram_rodeo)
    }

    /// Whether a gram is a real entry in this course. The rodeos intern more
    /// grams than the course actually teaches; the master frequency list is
    /// the canonical set.
    pub fn is_course_gram(&self, gram: &TaggedGram<SpurGram>) -> bool {
        self.sense_frequencies.contains_key(gram)
    }

    /// Resolve an interned gram back to its owned string form.
    pub fn resolve_gram(&self, gram: &SpurGram) -> Gram<String> {
        self.gram_rodeo.resolve(gram).resolve(&self.string_rodeo)
    }

    /// Sentences containing a course sense, in ascending key order without duplicates.
    pub fn sentences_containing(
        &self,
        sense: &TaggedGram<SpurGram>,
    ) -> impl Iterator<Item = SentenceSpur> + '_ {
        let keys = self.reading_keys(sense);
        let (single, merged) = if let [key] = keys {
            (
                Some(self.sentences.sentence_index.sentences(*key)),
                Vec::new(),
            )
        } else {
            let mut sentences: Vec<_> = keys
                .iter()
                .flat_map(|key| self.sentences.sentence_index.sentences(*key))
                .collect();
            sentences.sort_unstable();
            sentences.dedup();
            (None, sentences)
        };
        single.into_iter().flatten().chain(merged)
    }

    /// How closely `sentence`, which must contain `gram`, matches its wording.
    pub fn gram_fit(&self, sentence: SentenceSpur, gram: &TaggedGram<SpurGram>) -> GramFit {
        let words_of = |gram: SpurGram| {
            self.gram_rodeo
                .resolve(&gram)
                .iter()
                .filter_map(|atom| match atom {
                    // Words keep their capital after an opening "¿" or quote.
                    Atom::Tok(word) => Some(self.string_rodeo.resolve(&word.text).to_lowercase()),
                    Atom::Control(_) => None,
                })
        };
        let wanted: Vec<String> = words_of(gram.gram).collect();
        // A single word is only ever attached to sentences with that exact form.
        if wanted.len() <= 1 {
            return GramFit::Exact;
        }
        let Some(grams) = self.sentence_grams(sentence) else {
            return GramFit::Loose;
        };
        let words: Vec<String> = grams
            .grams
            .iter()
            .flat_map(|entry| {
                let (SentenceGram::Learnable(entry) | SentenceGram::Obvious(entry)) = entry;
                words_of(entry.sense.gram)
            })
            .collect();
        if words.windows(wanted.len()).any(|window| window == wanted) {
            GramFit::Exact
        } else if grams
            .multiword_terms
            .iter()
            .any(|term| term.gram.sense == *gram)
        {
            GramFit::Close
        } else {
            GramFit::Loose
        }
    }

    /// Sentences containing the required sense (if any) whose other learnable
    /// symbols pass the caller's rank-bitset test. Translations are a build invariant.
    pub fn comprehensible_sentences(
        &self,
        required_gram: Option<&TaggedGram<SpurGram>>,
        known_rank: impl Fn(u32) -> bool,
    ) -> Vec<SentenceSpur> {
        let required_keys = required_gram.map_or(&[][..], |gram| self.reading_keys(gram));
        // Both indexed and full-corpus candidates are in sentence-key order.
        let candidate_sentences: Box<dyn Iterator<Item = SentenceSpur> + '_> =
            if let Some(required) = required_gram {
                Box::new(self.sentences_containing(required))
            } else {
                Box::new(self.sentence_keys())
            };
        candidate_sentences
            .filter(|&sentence| {
                self.sentence_is_comprehensible(sentence, required_keys, &known_rank)
            })
            .collect()
    }

    /// Decode lazily, stopping at the first unknown learnable symbol. The symbol
    /// itself carries its rank: no gram resolution, hashing, or grammar allocation.
    pub fn sentence_is_comprehensible(
        &self,
        sentence: SentenceSpur,
        required_keys: &[GramKey],
        known_rank: &impl Fn(u32) -> bool,
    ) -> bool {
        let Some(mut symbols) = self.sentences.encoded_sentences.try_resolve(&sentence) else {
            return false;
        };
        symbols.all(|symbol| {
            !symbol.is_learnable()
                || known_rank(symbol.key().index())
                || required_keys.contains(&symbol.key())
        })
    }

    /// Get all lexemes for words that share a pronunciation
    /// Returns an iterator over (word, lexeme) pairs
    pub fn pronunciation_to_lexemes(
        &self,
        pronunciation: &Spur,
    ) -> impl Iterator<Item = (Spur, Lexeme<Spur>)> + '_ {
        self.pronunciation_to_words
            .get(pronunciation)
            .into_iter()
            .flat_map(|words| words.iter())
            .flat_map(move |word| {
                self.words_to_heteronyms
                    .get(word)
                    .into_iter()
                    .flat_map(|heteronyms| heteronyms.iter())
                    .map(move |heteronym| {
                        (
                            *word,
                            Lexeme::Heteronym {
                                heteronym: *heteronym,
                            },
                        )
                    })
            })
    }

    /// Derive flat literals for a sentence from its encoded gram representation.
    /// This computes the literals on-the-fly from `encoded_sentences` rather than
    /// storing a separate precomputed map.
    pub fn sentence_to_literals(
        &self,
        sentence: &SentenceSpur,
        language: crate::Language,
    ) -> Option<Vec<Literal<String>>> {
        Some(
            self.sentence_grams(*sentence)?
                .without_readings()
                .to_literals(&self.string_rodeo, &self.gram_rodeo, language)
                .into_iter()
                .flat_map(|gram| match gram {
                    SentenceGram::Learnable((_, literals))
                    | SentenceGram::Obvious((_, literals)) => literals,
                })
                .collect(),
        )
    }

    /// Get the maximum frequency for any word with this pronunciation
    pub fn pronunciation_max_frequency(&self, pronunciation: &Spur) -> Option<Frequency> {
        self.pronunciation_max_freq_cache
            .get(pronunciation)
            .copied()
    }

    /// Native-language gloss for a single heteronym: finds its most-frequent
    /// gram, looks up the dictionary entry, and returns the first definition.
    pub fn heteronym_gloss(&self, heteronym: &Heteronym<Spur>) -> Option<String> {
        let gram = self.heteronym_to_grams.get(heteronym)?.first()?;
        let gram = self.senses_of(*gram).first()?;
        match self.definition_metadata(gram)? {
            GramDefinition::Dictionary(d) => d
                .definitions
                .first()
                .map(|td| self.definition_text(&td.native)),
            GramDefinition::Phrasebook(_) => None,
        }
    }

    /// Get a learner-facing gloss for a morpheme.
    ///
    /// - `Root` morphemes are glossed by looking up the heteronym's first
    ///   dictionary entry and joining its native-language definitions.
    /// - `Bound`, `Derivation`, and `Inflection` return their stored `meaning`.
    ///
    /// Returns `None` if no gloss is available (e.g. a `Root` whose heteronym
    /// has no dictionary entry, or an affix with `meaning: None`).
    pub fn morpheme_gloss(&self, info: &crate::ArchivedMorphemeInfo<Spur>) -> Option<String> {
        let info = rkyv::deserialize::<MorphemeInfo<Spur>, rkyv::rancor::Error>(info).unwrap();
        match &info {
            MorphemeInfo::Root { heteronym } => self.heteronym_gloss(heteronym),
            MorphemeInfo::Bound { meaning }
            | MorphemeInfo::Derivation { meaning }
            | MorphemeInfo::Inflection { meaning } => {
                meaning.map(|spur| self.string_rodeo.resolve(&spur).to_string())
            }
        }
    }

    /// Break a heteronym's word into its constituent morphemes. Each entry is
    /// `(surface, canonical, gloss)`. The gloss is required for a morpheme-level
    /// breakdown (all-or-nothing); `canonical` is `Some` only when it differs
    /// from the surface (and from the full word).
    fn compute_morpheme_breakdown(
        &self,
        heteronym: &Heteronym<Spur>,
    ) -> Option<Vec<(String, Option<String>, String)>> {
        let rodeo = &self.string_rodeo;

        // The segmentation lives on the DictionaryEntry, reached via the
        // heteronym's first (most frequent) gram.
        let gram = self.heteronym_to_grams.get(heteronym)?.first()?;
        let gram = self.senses_of(*gram).first()?;
        let dict_entry = match self.gram_definition(gram)? {
            GramDefinition::Dictionary(d) => d,
            GramDefinition::Phrasebook(_) => return None,
        };

        if dict_entry.segments.len() < 2 {
            return None;
        }

        let full_word = rodeo.resolve(&heteronym.word);

        dict_entry
            .segments
            .iter()
            .map(|segment| {
                let key = MorphemeSegment {
                    surface: rodeo.get(&segment.surface)?,
                    canonical: rodeo.get(&segment.canonical)?,
                    tag: match &segment.tag {
                        Some(t) => Some(rodeo.get(t)?),
                        None => None,
                    },
                };
                let info = self.morphemes.get(&key)?;
                let gloss = self.morpheme_gloss(info)?;
                let canonical =
                    if segment.canonical == segment.surface || segment.canonical == full_word {
                        None
                    } else {
                        Some(segment.canonical.clone())
                    };
                Some((segment.surface.clone(), canonical, gloss))
            })
            .collect()
    }

    /// Learner-facing breakdown of a gram. Each entry is
    /// `(surface, canonical, gloss)`; `canonical` is `Some` only when it differs
    /// from the surface.
    ///
    /// - Single-heteronym grams → **morpheme-level** decomposition (all glosses
    ///   required, all-or-nothing), unless `breakdown_glosses` replaces them.
    /// - Multi-atom grams → **word-level** decomposition with the glosses
    ///   chosen for this phrase, punctuation left out, but only when the
    ///   phrase has a `Phrasebook` entry flagged `compositional` (for idiomatic
    ///   phrases, per-word glosses are misleading).
    #[allow(clippy::type_complexity)]
    pub fn compute_breakdown(
        &self,
        gram_spur: SpurGram,
    ) -> Option<Vec<(String, Option<String>, Option<String>)>> {
        let glosses = self.sentences.breakdown_glosses.get(&gram_spur);
        if glosses.is_some_and(|glosses| glosses.is_empty()) {
            return None;
        }
        let gram = self.gram_rodeo.resolve(&gram_spur);
        if let [Atom::Tok(word)] = gram.atoms() {
            let WordType::Heteronym(heteronym) = &word.word_type else {
                return None;
            };
            let mut breakdown = self.compute_morpheme_breakdown(heteronym)?;
            for ((_, _, gloss), custom) in breakdown
                .iter_mut()
                .zip(glosses.into_iter().flat_map(|glosses| glosses.iter()))
            {
                *gloss = custom.to_string();
            }
            return Some(
                breakdown
                    .into_iter()
                    .map(|(surface, canonical, gloss)| (surface, canonical, Some(gloss)))
                    .collect(),
            );
        }
        let is_compositional = matches!(
            self.gram_definitions.get(self.senses_of(gram_spur).first()?),
            Some(crate::ArchivedGramDefinition::Phrasebook(entry)) if entry.compositional
        );
        if !is_compositional {
            return None;
        }
        let words = gram.atoms().iter().filter_map(|atom| match atom {
            Atom::Tok(word) => Some(word),
            _ => None,
        });
        let pieces: Vec<_> = words
            .zip(glosses?.iter())
            .filter(|(word, _)| {
                !matches!(
                    &word.word_type,
                    WordType::Other(other) if other.other_tag == crate::OtherWordType::Punct
                )
            })
            .map(|(word, gloss)| {
                let surface = self.string_rodeo.resolve(&word.text);
                let canonical = match &word.word_type {
                    WordType::Heteronym(heteronym) => {
                        Some(self.string_rodeo.resolve(&heteronym.lemma))
                            .filter(|lemma| *lemma != surface)
                    }
                    _ => None,
                };
                (
                    surface.to_string(),
                    canonical.map(str::to_string),
                    Some(gloss.to_string()).filter(|gloss| !gloss.is_empty()),
                )
            })
            .collect();
        (pieces.len() > 1).then_some(pieces)
    }
}

/// The word-level half of a language pack: dictionary, frequency,
/// pronunciation and morphology data, plus all shared strings and grams.
/// Downloaded first so the placement test can run before sentence data arrives.
///
/// The core owns every shared string and gram referenced by either half.
/// Sentence texts and native translations have independent typed interners in
/// [`LanguagePackSentences`]. The halves must come from the same
/// pack-builder invocation and be versioned and shipped as one unit.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct LanguagePackCore {
    /// Fingerprint of this core's string, gram and reading-key spaces.
    /// [`LanguagePack::from_parts`] refuses a sentences half whose
    /// fingerprint differs, so halves from different builds can't be
    /// silently combined.
    pub spur_space_fingerprint: u64,
    pub string_rodeo: lasso::RodeoReader,
    pub gram_rodeo: lasso::RodeoReader<Gram<Spur>>,
    pub written_ease_order: WrittenEaseOrder,
    pub listening_ease_order: EaseOrder<SpurGram>,
    pub reading_keys: FxHashMap<TaggedGram<SpurGram>, Vec<GramKey>>,
    pub senses: FxHashMap<SpurGram, Vec<TaggedGram<SpurGram>>>,
    pub words_to_heteronyms: FxHashMap<Spur, Vec<Heteronym<Spur>>>,
    pub word_to_pronunciation: FxHashMap<Spur, Spur>,
    pub pronunciation_to_words: FxHashMap<Spur, Vec<Spur>>,
    pub minimal_pairs: MinimalPairs,
    pub pronunciation_data: PronunciationData,
    pub pattern_frequency_map: FxHashMap<(Spur, PatternPosition), u32>,
    pub pronunciation_max_freq_cache: FxHashMap<Spur, Frequency>,
    pub proper_noun_definitions: BTreeMap<Spur, ProperNounDefinition>,
    pub gram_frequencies: FrequencyList,
    pub definition_texts:
        lasso::CompressedRodeoReader<DefinitionTextSpur, lasso::RunTable, lasso::Text>,
    pub gram_definitions: FxHashMap<TaggedGram<SpurGram>, StoredGramDefinition>,
    pub definition_lists: DefinitionLists,
    pub definition_morphology: DefinitionMorphologies,
    pub definition_segments: DefinitionSegments,
    pub heteronym_to_grams: FxHashMap<Heteronym<Spur>, Vec<SpurGram>>,
    pub string_to_grams: FxHashMap<String, Vec<TaggedGram<SpurGram>>>,
    pub morphemes: FxHashMap<MorphemeSegment<Spur>, MorphemeInfo<Spur>>,
}

/// The sentence half of a language pack: sentence texts, translations,
/// per-sentence gram encodings and indexes, source metadata and human audio.
/// See [`LanguagePackCore`] for the spur-space contract between the halves.
#[derive(Debug, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub struct LanguagePackSentences {
    /// Canonical phrase reading first, then unique token readings ordered by
    /// observed frequency (lexical ties); computed at build time.
    pub gram_readings: FxHashMap<TaggedGram<SpurGram>, Vec<Spur>>,
    /// Exact displayed text + reading; only segmentations differing from the fallback.
    pub ruby_segmentations: BTreeMap<(String, String), Vec<crate::readings::RubySegment>>,
    /// Cross-gram redundancy sets keyed by exact prefixed text, judged per course.
    pub redundant_senses: FxHashMap<Spur, Vec<Vec<TaggedGram<SpurGram>>>>,
    /// A gloss for each piece of a gram's breakdown, in order. Phrases have no
    /// others; for single words they replace the generated ones. Empty hides
    /// the breakdown.
    pub breakdown_glosses: FxHashMap<SpurGram, Vec<String>>,
    pub prefixed_text: FxHashMap<SpurGram, Spur>,
    pub grams_with_prefixed_text: FxHashMap<Spur, Vec<TaggedGram<SpurGram>>>,
    /// Downloaded stroke forms; not needed by the placement-test core.
    pub strokes: crate::StrokeTable,
    /// Fingerprint of the core spur space this half was built against.
    pub spur_space_fingerprint: u64,
    pub target_language: crate::Language,
    pub translation_rodeo:
        lasso::CompressedRodeoReader<TranslationSpur, lasso::RunTable, lasso::Text>,
    pub translations: SentenceLists<TranslationSpur>,
    pub source_gram_frequencies: FxHashMap<crate::FrequencySourceId, SourceFrequencyList>,
    pub homophone_practice: FxHashMap<HomophoneWordPair<Spur>, HomophonePractice<SentenceSpur>>,
    pub movies: FxHashMap<String, MovieMetadata>,
    pub books: FxHashMap<String, BookMetadata>,
    pub sentence_sources: SentenceSources,
    pub encoded_sentences: lasso::CompressedRodeoReader<SentenceSpur, Vec<Symbol>, SentenceText>,
    /// Each gram's phoneme sequences, which `encoded_sentences` pick from.
    pub gram_phonemes: crate::sentence_phonemes::GramPhonemes,
    pub sentence_index: crate::sentence_index::SentenceIndex,
    pub human_audio: FxHashMap<VoiceActor, FxHashMap<String, Audio>>,
    pub pronunciation_audio: FxHashMap<String, PronunciationClip>,
    pub stories: Vec<crate::story::PackStory>,
}

impl ArchivedLanguagePackSentences {
    pub fn source_frequencies(
        &self,
        source: &crate::FrequencySourceId,
    ) -> Option<&ArchivedSourceFrequencyList> {
        self.source_gram_frequencies
            .get_with(source, |native, archived| {
                use crate::{ArchivedFrequencySourceId as A, FrequencySourceId as N};
                match (native, archived) {
                    (N::Movie(a), A::Movie(b)) => a.as_str() == b.as_str(),
                    (N::PimsleurLesson(a), A::PimsleurLesson(b)) => {
                        a.level == b.level.to_native() && a.lesson == b.lesson.to_native()
                    }
                    _ => false,
                }
            })
    }
}

impl LanguagePackSentences {
    /// Construct an empty sentence half for a core with this key-space fingerprint.
    pub fn empty(spur_space_fingerprint: u64) -> Self {
        Self {
            spur_space_fingerprint,
            target_language: crate::Language::English,
            translation_rodeo: lasso::CompressedRodeoReader::default(),
            gram_readings: FxHashMap::default(),
            ruby_segmentations: BTreeMap::new(),
            redundant_senses: FxHashMap::default(),
            breakdown_glosses: FxHashMap::default(),
            prefixed_text: FxHashMap::default(),
            grams_with_prefixed_text: FxHashMap::default(),
            strokes: crate::StrokeTable::default(),
            translations: SentenceLists::new(std::iter::empty::<Vec<TranslationSpur>>()),
            source_gram_frequencies: FxHashMap::default(),
            homophone_practice: FxHashMap::default(),
            movies: FxHashMap::default(),
            books: FxHashMap::default(),
            sentence_sources: SentenceSources::default(),
            encoded_sentences: lasso::CompressedRodeoReader::default(),
            gram_phonemes: Default::default(),
            sentence_index: crate::sentence_index::SentenceIndex::default(),
            human_audio: FxHashMap::default(),
            pronunciation_audio: FxHashMap::default(),
            stories: Vec::new(),
        }
    }
}

impl LanguagePack {
    pub fn readings_for_sense(&self, gram: TaggedGram<SpurGram>) -> impl Iterator<Item = &str> {
        self.sentences
            .gram_readings
            .get(&gram)
            .into_iter()
            .flat_map(|readings| readings.iter())
            .map(|s| self.string_rodeo.resolve(s))
    }

    /// Assemble a runtime pack from its halves. With `sentences: None`, the
    /// result has empty sentence-side maps — enough for the placement test
    /// and dictionary lookups, but no comprehensible-sentence search.
    pub fn from_parts(core: impl Into<Arc<PackCore>>, sentences: Option<PackSentences>) -> Self {
        let core = core.into();
        let sentences = sentences.unwrap_or_else(|| {
            let empty = LanguagePackSentences::empty(core.spur_space_fingerprint.to_native());
            PackSentences::from_bytes(rkyv::to_bytes::<rkyv::rancor::Error>(&empty).unwrap())
                .unwrap()
        });
        assert_eq!(
            core.spur_space_fingerprint, sentences.spur_space_fingerprint,
            "language pack halves are from different builds (core spur-space fingerprint \
             doesn't match the one the sentences half was built against)"
        );
        Self { core, sentences }
    }

    /// Add the sentence half while sharing the core's validated archive bytes.
    pub fn with_sentences(&self, sentences: PackSentences) -> Self {
        Self::from_parts(self.core.clone(), Some(sentences))
    }
}

/// Filenames of a split language pack's two halves and its illustrations,
/// relative to a course's data directory. Shared by the generator, the
/// backend and every native loader so they can't drift apart.
pub const CORE_FILENAME: &str = "language_data_core.rkyv";
pub const SENTENCES_FILENAME: &str = "language_data_sentences.rkyv";
pub const ILLUSTRATIONS_FILENAME: &str = "language_data_illustrations.rkyv";

/// Load and assemble a full language pack from a course directory holding
/// the split `language_data_core.rkyv` + `language_data_sentences.rkyv` pair.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_split_dir(dir: &std::path::Path) -> Result<LanguagePack, std::io::Error> {
    use std::io::Read as _;
    let read = |filename: &str| {
        let read_file = || -> std::io::Result<rkyv::util::AlignedVec> {
            let mut file = std::fs::File::open(dir.join(filename))?;
            let mut bytes = rkyv::util::AlignedVec::new();
            bytes.resize(usize::try_from(file.metadata()?.len()).unwrap(), 0);
            file.read_exact(&mut bytes)?;
            Ok(bytes)
        };
        read_file().map_err(|e| {
            std::io::Error::new(
                e.kind(),
                format!("failed to read {filename} in {}: {e}", dir.display()),
            )
        })
    };
    let rkyv_err = |e: rkyv::rancor::Error| std::io::Error::other(e.to_string());
    let core = PackCore::from_bytes(read(CORE_FILENAME)?).map_err(rkyv_err)?;
    let sentences = PackSentences::from_bytes(read(SENTENCES_FILENAME)?).map_err(rkyv_err)?;
    Ok(LanguagePack::from_parts(core, Some(sentences)))
}

/// Write every part of a course, plus the `language_data.hash` metadata file
/// (a `hash;size` line per part, in `PackPart::ALL` order), into its
/// directory, keeping the on-disk layout in one place.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_split_dir(
    dir: &std::path::Path,
    pack: LanguagePack,
    illustrations: &crate::illustrations::Illustrations,
) -> Result<(), std::io::Error> {
    use xxhash_rust::const_xxh3::xxh3_64;

    let illustrations = rkyv::to_bytes::<rkyv::rancor::Error>(illustrations).unwrap();
    let mut metadata = Vec::new();
    for part in PackPart::ALL {
        let bytes: &[u8] = match part {
            PackPart::Core => pack.core.bytes(),
            PackPart::Sentences => pack.sentences.bytes(),
            PackPart::Illustrations => &illustrations,
        };
        std::fs::write(dir.join(part.filename()), bytes)?;
        metadata.push(format!("{};{}", xxh3_64(bytes), bytes.len()));
    }
    std::fs::write(dir.join("language_data.hash"), metadata.join("\n"))
}

/// Public, immutable language-pack objects (no learner data).
pub const PACKS_ORIGIN: &str = "https://packs.yap.town";

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackPart {
    Core,
    Sentences,
    /// Drawings only; everything works without them.
    Illustrations,
}

impl PackPart {
    pub const ALL: [Self; 3] = [Self::Core, Self::Sentences, Self::Illustrations];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Sentences => "sentences",
            Self::Illustrations => "illustrations",
        }
    }

    pub fn filename(self) -> &'static str {
        match self {
            Self::Core => CORE_FILENAME,
            Self::Sentences => SENTENCES_FILENAME,
            Self::Illustrations => ILLUSTRATIONS_FILENAME,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartMeta {
    pub hash: u64,
    pub size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackMetadata {
    pub core: PartMeta,
    pub sentences: PartMeta,
    pub illustrations: PartMeta,
}

impl PackMetadata {
    pub fn part(self, part: PackPart) -> PartMeta {
        match part {
            PackPart::Core => self.core,
            PackPart::Sentences => self.sentences,
            PackPart::Illustrations => self.illustrations,
        }
    }
}

/// Exactly one `hash;size` line per part, in `PackPart::ALL` order. Reject malformed or
/// empty archives rather than manufacturing a URL from incomplete metadata.
pub fn parse_hash_metadata(metadata: &str) -> Result<PackMetadata, String> {
    let parse = |line: &str| -> Result<PartMeta, String> {
        let (hash, size) = line.trim().split_once(';').ok_or("expected hash;size")?;
        let hash = hash.parse().map_err(|_| "invalid pack hash")?;
        let size = size.parse().map_err(|_| "invalid pack size")?;
        if size == 0 {
            return Err("empty pack".into());
        }
        Ok(PartMeta { hash, size })
    };
    let mut lines = metadata.trim().lines();
    let core = parse(lines.next().ok_or("missing core metadata")?)?;
    let sentences = parse(lines.next().ok_or("missing sentences metadata")?)?;
    let illustrations = parse(lines.next().ok_or("missing illustrations metadata")?)?;
    if lines.next().is_some() {
        return Err("extra pack metadata".into());
    }
    Ok(PackMetadata {
        core,
        sentences,
        illustrations,
    })
}

pub fn course_directory_slug(course: Course) -> String {
    format!(
        "{}_for_{}",
        course.target_language.code(),
        course.native_language.code()
    )
}

pub fn course_from_directory_slug(slug: &str) -> Option<Course> {
    let (target, native) = slug.split_once("_for_")?;
    let course = Course {
        target_language: crate::Language::from_code(target)?,
        native_language: crate::Language::from_code(native)?,
    };
    (course_directory_slug(course) == slug).then_some(course)
}

/// Fixed raw-byte boundaries shared by publication, download and resume caches.
pub const LANGUAGE_DATA_CHUNK_SIZE: usize = 16 * 1024 * 1024;

pub fn language_data_chunk_count(total_size: usize) -> usize {
    total_size.max(1).div_ceil(LANGUAGE_DATA_CHUNK_SIZE)
}

pub fn language_data_chunk_len(total_size: usize, chunk_index: usize) -> usize {
    total_size
        .saturating_sub(chunk_index * LANGUAGE_DATA_CHUNK_SIZE)
        .min(LANGUAGE_DATA_CHUNK_SIZE)
}

pub fn pack_chunk_key(course: Course, part: PackPart, meta: PartMeta, index: usize) -> String {
    format!(
        "{}/language_data_{}_{}.chunk_{}_of_{}.rkyv",
        course_directory_slug(course),
        part.slug(),
        meta.hash,
        index,
        language_data_chunk_count(meta.size)
    )
}

pub fn pack_chunk_url(
    origin: &str,
    course: Course,
    part: PackPart,
    meta: PartMeta,
    index: usize,
) -> String {
    format!(
        "{}/{}",
        origin.trim_end_matches('/'),
        pack_chunk_key(course, part, meta, index)
    )
}

pub fn pack_key(course: Course, part: PackPart, hash: u64) -> String {
    format!(
        "{}/language_data_{}_{hash}.rkyv",
        course_directory_slug(course),
        part.slug()
    )
}

pub fn pack_url(origin: &str, course: Course, part: PackPart, hash: u64) -> String {
    format!(
        "{}/{}",
        origin.trim_end_matches('/'),
        pack_key(course, part, hash)
    )
}

#[cfg(test)]
mod pack_metadata_tests {
    use super::*;
    #[test]
    fn metadata_is_strict() {
        assert_eq!(
            parse_hash_metadata("12;34\n56;78\n9;10\n").unwrap(),
            PackMetadata {
                core: PartMeta { hash: 12, size: 34 },
                sentences: PartMeta { hash: 56, size: 78 },
                illustrations: PartMeta { hash: 9, size: 10 }
            }
        );
        for bad in [
            "",
            "1;2\n3;4",
            "1;0\n2;3\n4;5",
            "x;2\n3;4\n5;6",
            "1;2\n3;4\n5;6\n7;8",
            "1;2;3\n4;5\n6;7",
        ] {
            assert!(parse_hash_metadata(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn keys_are_canonical() {
        let course = course_from_directory_slug("fra_for_eng").unwrap();
        assert_eq!(
            pack_url("https://packs.yap.town/", course, PackPart::Core, 123),
            "https://packs.yap.town/fra_for_eng/language_data_core_123.rkyv"
        );
        for bad in ["../fra_for_eng", "fra_for_eng/", "fra_for_unknown"] {
            assert!(course_from_directory_slug(bad).is_none());
        }
    }
}
