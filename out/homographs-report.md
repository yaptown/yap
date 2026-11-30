# Context-dependent pronunciation in yap

## Inventory

The entries below are whole-word hints for yap’s pinned g2p revision 77023b4. Counts are explicit table entries. There are 69 new entries covering 39 spellings and 68 distinct spelling–pronunciation pairs. Russian до́ма has two entries that share a pronunciation, one for the adverb and one for the genitive singular noun. Where the table specifies only the exceptional pronunciation, other occurrences use the ordinary sentence phonemizer. The same occurrence resolver handles singleton words and words inside multiword grams.

| Target | Added readings | New manual lines | How the reading is chosen |
|---|---:|---:|---|
| [English](../generate-data/data/eng/heteronyms.json) | 0 | 1,310 | Existing 339-spelling table. Added examples include rare noun plurals (compresses, consoles, aggregates, recalls), verbs (conjugate, survey, misprints), proper names (Reading, Nice, Job) and same-POS contrasts (bass, bow, lead, tear). |
| [French](../generate-data/data/fra/heteronyms.json) | 9 | 16 | The noun lemma distinguishes fils “threads” from fils “son.” POS and lemma enable directional est and the third-person plural verbs couvent, content, violent, président, excellent and résident. French stress stays under the sentence engine’s control. |
| [German](../generate-data/data/deu/heteronyms.json) | 10 | 11 | POS distinguishes Weg/weg and modern “modern/rot.” Montage uses the Montag/Montage lemma. An adjacent article can distinguish feminine Band (music group) from neuter/masculine Band (ribbon or volume). Ambiguous articles such as der leave the choice open. The Batch API resolves remaining Band cases and the two infinitive senses of umfahren (run over/drive around). |
| [Italian](../generate-data/data/ita/heteronyms.json) | 14 | 16 | POS distinguishes ancora (still/anchor), legge (law/reads), subito (immediately/undergone), capitano (captain/they happen) and venti (twenty/winds). The noun lemma distinguishes principi (principles/princes). For pesca, pescare as a verb has closed e. For the noun the model distinguishes peach (open) from fishing (closed). |
| [Portuguese (Brazil)](../generate-data/data/por/heteronyms.json) | 12 | 12 | POS/lemma distinguishes gosto (taste/I like), jogo (game/I play), olho (eye/I look), acordo (agreement/I wake) and colher (spoon/to harvest). The noun sede needs a meaning decision between headquarters and thirst. |
| [Russian](../generate-data/data/rus/heteronyms.json) | 21 | 22 | Lemmas distinguish плачу (weep/pay), стоит and стою (cost/stand). POS/lemma distinguishes дорога (road/dear) and потом (later/with sweat). Adverb дома is до́ма. For the noun forms дома, города and воды, genitive prepositions and inflected determiners resolve singular versus plural. Residual ambiguities go to the model. Same-tag nouns замок (castle/lock) and мука (torment/flour) require a decision from context. |
| [Spanish (Latin America and Spain)](../generate-data/data/spa/heteronyms.json) | 3 shared | 12 shared | The note names mi, la and si carry stress as nouns; their common function-word uses retain sentence-level phonemization. Tests with the pinned engine found default unstressed labels even when the notes were named in a musical context. Vino, cura, llama and banco provide controls where the meaning changes without a segmental pronunciation change. |

The Académie describes the pronounced final consonant in French *fils*, and Gramota gives both stress patterns for *замок* and *мука*. The Brazilian *sede* transcriptions follow the two distinct stressed vowels in the recorded dictionary examples. The Spanish note names appear as lexically stressed nouns in the RAE bulletin’s discussion of monosyllables. [Académie française](https://dictionnaire-academie.fr/article/A9F0794), [Gramota](https://gramota.ru/spravka/vopros/292752), [Ciberdúvidas](https://ciberduvidas.iscte-iul.pt/consultorio/perguntas/a-transcricao-fonetica-de-sede-e-seda/31138), [Boletín de la Real Academia Española](https://revistas.rae.es/brae/article/view/159/356).

For example, the saved Russian vocabulary counted 229 occurrences of стоит under стоить and 181 under стоять as singleton grams. Плачу had counts of 26 for платить and 25 for плакать. Italian principi had 19 for principio and 8 for principe. Counts from the singleton vocabulary omit occurrences encoded inside multiword grams.

For English, the previous learnable-gram frequency export had 51 distinct spelling/reading pairs with no direct occurrences, counting reading segments inside multiword grams too. In the first 134 new sentences, 93 distinct spelling/reading pairs matched the table exactly in the emitted phones. Of those, 43 had a previous direct count of zero and 15 had a count of one. An exact match is a lower bound because connected-speech phones can differ from the dictionary hint. Names are also excluded from learnable-gram frequency counts.

## Scope and limits

The saved NLP data contains surface, POS, lemma, dependency relation and head, but no case, number, gender or tense feature bundle. In Russian, the noun дома can be до́ма (genitive singular) or дома́ (nominative/accusative plural). The same issue occurs with воды, города and руки. For the first three implemented nouns, position-specific cues share one rule. Руки remains open because the pinned voice rejects the palatalized /kʲ/ hint. Also deferred were Russian вести (the voice rejected a required palatalized hint token) and German separable prefixes beyond the pilot umfahren. Elided French and Italian words can be a single engine word. The resolver skips a suffix after an attached apostrophe because enforcing that suffix alone can discard the whole sentence.

Many inflections change pronunciation, particularly with Russian mobile stress. The sampled lexical contrasts show no reason to assign multiple readings to every conjugation in any target. Restricting explicit alternatives to a repeated *surface spelling* makes the inventory tractable. This is a bounded inventory of observed contrasts, not a completeness estimate. Italian open/closed vowels follow the standard reference variety; local realizations vary. [Treccani on Italian homographs](https://www.treccani.it/enciclopedia/omografi_%28La-grammatica-italiana%29/) and [Duden on Montage](https://www.duden.de/rechtschreibung/Montage).

A corpus screen counted recurring written verb forms in each saved singleton vocabulary. A surface qualifies at five verb or auxiliary occurrences. The second count requires two different verb lemmas with at least five occurrences each.

| Vocabulary | Recurring verb surfaces | Surfaces with two frequent verb lemmas |
|---|---:|---:|
| English | 4,276 | 20 (0.5%) |
| French | 7,563 | 19 (0.3%) |
| German | 6,084 | 138 (2.3%) |
| Italian | 8,272 | 26 (0.3%) |
| Brazilian Portuguese | 6,726 | 33 (0.5%) |
| Russian | 9,293 | 42 (0.5%) |
| Latin American Spanish | 9,650 | 45 (0.5%) |

Different lemmas can share one pronunciation. The screen also misses same-lemma ambiguities such as English *read* and German *umfahren*, and it omits multiword grams. It quantifies one source of possible extra readings. The Spanish count uses the Latin American course’s shared corpus vocabulary and the Portuguese count uses the English-native course.

French plus has final /s/, silent s or liaison /z/ depending on phrase structure, negation and the following word. A pair of context-free whole-word hints would mishandle liaison. German übersetzen has separable and inseparable uses like umfahren, but a correct separability inventory extends beyond this pilot. Portuguese molho also has noun-sense ambiguity. Russian все can stand for всё when the writer omits the dots. The saved tags for все include both всё and все as pronoun lemmas, and весь as a determiner; this needs a dedicated audit of spelling normalization. The two Spanish voices retain their native segmental differences.

Of the 51 previously unattested English inventory pairs, eight additional pairs appeared in the new rows with their expected contrast but a phonetic difference from the exact hint string (for example secondary stress on the last syllable of noun overhangs). Two new sentences apiece produced the exact noun readings of conducts, degenerates and purports, and the verb reading of surrogate. A second pass counted exact phone strings in the full course export. For each of the 376 spelling–pronunciation pairs with fewer than five exact matches, it added enough distinct contexts to reach five if realized exactly, 1,176 sentences in all. An independent structured Batch review screened drafted examples for naturalness and the intended reading. Manual editing supplied the final 25 contexts. Connected speech can still yield fewer than five exact phone strings.

## Verification and regeneration

The generator’s release test suite passed 381 library tests and five binary tests, including g2p hints for every table entry and both Spanish voices. Seven integration tests were marked ignored. The source files add 1,399 unique manual sentences across the seven corpora. The first English pass emitted all 134 initial additions. The second added 1,176 English contexts. All model requests for heteronym decisions used the Batch API.

The TTS course export reads the routed app corpus, segments it, assigns senses, resolves readings, and emits gram phones and counts. The source-specific restricted corpus is excluded from the training export. The command used was `YAP_BATCH_ONLY=1 YAP_NO_BATCH=0 cargo run --release --bin generate-data -- --tts-only <target>` under the repository’s direnv environment.

The learner-app rebuild runs the regular dictionary, guide-audio synthesis and verification stages. For this run, uncached text requests from archive stages that ordinarily issue individual calls are queued by model for the provider’s Batch API. The model, prompt, response schema and response-cache key are preserved. Acoustic verification uses the existing wav2vec2 batch client. The training files below use the full eligible training corpus.

| Course output relative to this report | Verified rows | New manual sentences present | Raw / previous → exported, paired contexts |
|---|---:|---:|---|
| [eng_for_fra/tts_sentences.jsonl](eng_for_fra/tts_sentences.jsonl) | 537,523 | 1310/1310 | 26/26 → 26/26 |
| [fra_for_eng/tts_sentences.jsonl](fra_for_eng/tts_sentences.jsonl) | 681,655 | 16/16 | 29/34 → 32/34 |
| [deu_for_eng/tts_sentences.jsonl](deu_for_eng/tts_sentences.jsonl) | 526,762 | 11/11 | 21/29 → 28/29 |
| [ita_for_eng/tts_sentences.jsonl](ita_for_eng/tts_sentences.jsonl) | 523,207 | 16/16 | 32/45 → 45/45 |
| [por_for_eng/tts_sentences.jsonl](por_for_eng/tts_sentences.jsonl) | 533,017 | 12/12 | 27/28 → 28/28 |
| [por_for_fra/tts_sentences.jsonl](por_for_fra/tts_sentences.jsonl) | 373,272 | 12/12 | 15/15 → 15/15 |
| [rus_for_eng/tts_sentences.jsonl](rus_for_eng/tts_sentences.jsonl) | 499,533 | 22/22 | 25/41 → 40/41 |
| [spa_for_eng/tts_sentences.jsonl](spa_for_eng/tts_sentences.jsonl) | 615,983 | 12/12 | 12/18 → 17/18 |
| [spa-es_for_eng/tts_sentences.jsonl](spa-es_for_eng/tts_sentences.jsonl) | 613,448 | 12/12 | 11/17 → 16/17 |

All verified rows were parsed and checked for unique sentence text, word/POS alignment, phone strings and nonnegative integer gram counts. Paired scores count annotated targets present in the course export whose phones can be isolated within the original multiword grams. English uses the previous course export as its paired baseline. Other voices use the previous unhinted engine behavior.

Across the nine courses, the files contain 4,904,400 sentence rows and 24,746,629 gram instances. Counts include shared texts in different courses.

#### English inventory coverage

Counts below group the spelling–pronunciation pairs from the English table by how often their exact phone string appeared in each export. A match requires an unambiguous word-to-phone alignment inside the exported gram. The last column includes every pair with at least five matches.

| English course export | 0 | 1 | 2 | 3 | 4 | 5 or more |
|---|---:|---:|---:|---:|---:|---:|
| Previous archive-era export | 79 | 130 | 89 | 56 | 40 | 283 |
| Regenerated full training export | 38 | 0 | 0 | 1 | 0 | 638 |

The expanded English training export contains all 1,310 new manual sentences. Of the 1,176 second-pass additions, 1,174 have an isolatable target and 984 realize its exact table string. The comparison covers 677 distinct spelling–pronunciation pairs. Differences in connected-speech stress can prevent an exact string match even when the lexical contrast is correct. The coverage change also includes the full training mode’s broader sentence eligibility.

All 677 English pairs have at least five distinguishable contexts after checking connected-speech realizations. For each of the 38 pairs with zero exact matches, five new contexts realized the intended contrast. In 100 occurrences the only difference was added secondary stress. The other 90 showed a rhotic vowel in *arithmetic*, nasal assimilation before /ɡ/ in *conglomerate(s)*, rhotic transcription differences in *correlate(s)* and *overuse(s)*, or American flapping of /t/ in *precipitate*, *protest(s)* and *retake(s)*. Applying only the observed word-specific variation left exactly one matching table reading in all 190 cases. The remaining pair, disyllabic adjective *legged*, had three exact word matches and two independently verified compound endings. The exported phones for *four-legged* and *long-legged* both end in `l ˈɛ ɡ ə d`.

On the 1,176 second-pass English sentences, unhinted g2p chose the intended lexical contrast on 560/1,176 (47.6%). The exported labels chose it on 1,176/1,176. On 904 rows, the unhinted target matched one reading forced in the same sentence, allowing secondary stress differences. For the other 272, the audit scored the distinguishing sound or stress directly, such as /s/ versus /z/ in *overuse*, final /ət/ versus /eɪt/ in *aggregate*, or first-syllable versus later primary stress in *abstract*. This measures the existing English resolver on newly authored, reading-balanced training examples. The 26-row historical comparison above measures stability on previously exported contexts.

The initial Russian run emitted 499,527 rows. After the dictionary-phrase handling change, the generator’s reading and phoneme stages reprocessed its twelve refusals from the saved source segmentation. Six more rows met the same-phone check, including the manual example “На этой улице построили новые дома.” Thirty previously emitted control rows matched field for field. The other six refusals remain excluded.

### Learner-app archives and audio

The normal course build produces the core and sentences archives and their two-line hash manifest. The archive check uses the learner’s split-pack loader, which validates both archives and their shared vocabulary fingerprint, then recomputes each content hash and byte size. The audio counts below come from the loaded sentences archive.

| Course | Archived sentences, previous → rebuilt | Distinct phone sequences | Pronunciation-guide clips | Voice-actor clips |
|---|---:|---:|---:|---:|
| [eng_for_fra](eng_for_fra/language_data.hash) | 490,053 → 491,729 | 70,999 | 533 | 0 |
| [fra_for_eng](fra_for_eng/language_data.hash) | 613,867 → 615,448 | 96,813 | 463 | 223 |
| [deu_for_eng](deu_for_eng/language_data.hash) | 430,049 → 430,714 | 60,287 | 275 | 0 |
| [ita_for_eng](ita_for_eng/language_data.hash) | 450,670 → 452,383 | 57,714 | 251 | 0 |
| [por_for_eng](por_for_eng/language_data.hash) | 475,195 → 476,391 | 73,451 | 302 | 0 |
| [por_for_fra](por_for_fra/language_data.hash) | 317,759 → 319,443 | 63,671 | 286 | 0 |
| [rus_for_eng](rus_for_eng/language_data.hash) | 366,141 → 368,585 | 73,917 | 302 | 0 |
| [spa_for_eng](spa_for_eng/language_data.hash) | 531,797 → 533,369 | 77,695 | 181 | 0 |
| [spa-es_for_eng](spa-es_for_eng/language_data.hash) | 529,278 → 530,803 | 77,531 | 231 | 0 |

The learner’s phoneme dump was compared with the regular generator export for 9 course archives. It reproduced 4,218,719 complete sentence rows with the same text and the same phonemes for every gram. There were 0 missing, extra or mismatched rows. The decoded rows include 1,423 new manual sentence instances, counting each course separately.

Together the nine rebuilt archives contain 4,218,865 learner sentences, 2,824 verified pronunciation-guide clips and 223 voice-actor clips. Of the learner sentences, 146 have no phoneme sequence. All 1,423 expected course instances of the 1,399 new manual sentences appear with phonemes in both the learner archives and the full training exports.

Before final archive assembly, the production verifier checked the saved guides for all nine courses using the course-specific sound inventory and pronunciation dictionary. Counting each cue once per course, 2,891 were checked and 2,824 yielded verified clips. The nine runs made five Gemini synthesis calls and reused cached audio for the rest. With those saved inputs, Brazilian Portuguese for English speakers produced 303 clips and Spain’s Spanish produced 230. The fresh Portuguese course selected a different set of examples for the spelling “xc” and verified 302 clips. The fresh Spain course also verified “u con diéresis como en lingüística,” for a total of 231 clips. The archive table uses the freshly generated guides. French verification checked 474 distinct cues using the full sound inventory and word pronunciations. It accepted 463 timed clips across 151 guides. All pass/fail decisions matched the preceding verification, and the synthesis counters recorded zero Gemini and zero Chirp3 requests.

The first Spain Spanish build returned zero model-aligned etymologies and would have continued with 687 seed words. It was stopped before archive publication. The generator now propagates failed etymology batches. A retry of the regular pipeline yielded 24,140 aligned entries, 21,965 distinct words with a segmentation and 8,690 morphemes. The learner loader found all 8,690 in the rebuilt archive, compared with 8,537 in the previous archive.

One optional Latin American Spanish card check initially returned the wrong JSON field. A Gemini Batch retry using the provider’s structured response schema confirmed that “the hand” needs no extra learner note. The generator’s typed client reloaded the decision from its cache.

A local scheduling script errored after the generator had written the English archive files. The learner loader validated their hashes and sizes, and a complete comparison with the corresponding generator exports checked every phonemized row before restoring the full training exports.

## Annotated context audit

The reference is the distinguishing syllable stress, vowel or consonant for the marked word in its sentence. Candidates were sampled within spelling/POS/lemma groups (seed 307), then their pronunciation was annotated from the text. Inconclusive contexts and foreign-language quotations were excluded before scoring. Both Spanish samples include targeted music examples. These are contrast-enriched development samples.

The first column scores unhinted yap-pinned g2p in the full sentence. The second runs yap’s canonicalized source tokens through the production occurrence resolver, Batch decisions where needed, and sentence phonemizer. For this part of the audit each token is a gram, to read back the marked word’s emitted phones unambiguously. A missing or unalignable output counts as incorrect. English’s unhinted score is a reference point for the existing resolver; adding English sentences changes coverage.

| Voice | Unhinted g2p | Contextual labels |
|---|---:|---:|
| eng | 28/41 | 41/41 |
| fra | 37/46 | 41/46 |
| deu | 24/32 | 31/32 |
| ita | 33/48 | 48/48 |
| por | 30/35 | 35/35 |
| rus | 28/51 | 50/51 |
| spa | 14/20 | 19/20 |
| spa-es | 14/20 | 19/20 |

On the 26 English sample sentences with an independently alignable target in the November 25 course export, the prior course scored 26/26 and the current occurrence audit scored 26/26. Its other 15 contexts are represented in the raw-engine comparison above.

Five French misses were directional *est*, including four elisions. German *Montage* in a sentence about abolishing Mondays received the assembly lemma. Russian *дорога* in a sentence about a route into films received the adjective tag. Both Spanish voices missed a musical *mi* analyzed as a function word. The Portuguese sample was used to refine the sense glosses for *sede*: its first pass scored 33/35 and the refined pass scored 35/35. These are development results.

References below are regular expressions over the phones of the marked word, with spaces removed. In a stress reference, `!` accepts primary or secondary sentence stress. French ignores stress. Spanish uses the same reference sentences for both voices.

<details>
<summary>eng · 41 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| bass | The bass twang of two shipbows boomed across the deck. | `eɪ` | b ˈeɪ s | b ˈeɪ s |
| bass | Turn down the bass, please; the dishes are rattling. | `eɪ` | b ˈeɪ s | b ˈeɪ s |
| bass | Tom plays the bass guitar in our band. | `eɪ` | b ˈeɪ s | b ˈeɪ s |
| bass | I know that Tom plays the bass. | `eɪ` | b ˈeɪ s | b ˈeɪ s |
| bows | No more pulling off our caps, making bows. | `aʊ` | b ˈoʊ z | b ˈaʊ z |
| bows | Deepest of bows. | `aʊ` | b ˈoʊ z | b ˈaʊ z |
| bows | All the presents had bows except mine, which came in a grocery bag. | `oʊ` | b ˈoʊ z | b ˈoʊ z |
| bows | He bows to no one. | `aʊ` | b ˈaʊ z | b ˈaʊ z |
| bows | Every actor bows at the end, even the one who played the horse. | `aʊ` | b ˈoʊ z | b ˈaʊ z |
| closer | To someone closer to us. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | Let's get a little closer. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | Closer, Marco Antonio, please. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | Come closer to me. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | She has kept her head lowered, to give him a chance to come closer. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | The deadline is inching closer, and we're still not ready. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | She has kept her head lowered to give him a chance to come closer. | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | Can you come closer? | `sɚ` | k l ˈoʊ s ɚ | k l ˈoʊ s ɚ |
| closer | The closest I ever came to being famous was the day a closer for the Yankees used my pen. | `zɚ` | k l ˈoʊ s ɚ | k l ˈoʊ z ɚ |
| closer | Being a Closer has been in my family for generations. | `zɚ` | k l ˈoʊ s ɚ | k l ˈoʊ z ɚ |
| closer | The team's best closer sold four houses in one week. | `zɚ` | k l ˈoʊ s ɚ | k l ˈoʊ z ɚ |
| does | How does it help us? | `[ʌə]` | d ˈʌ z | d ˈʌ z |
| does | When does that start? | `[ʌə]` | d ˈʌ z | d ˈʌ z |
| does | Does the name Michael Mason ring any bells? | `[ʌə]` | d ˈʌ z | d ˈʌ z |
| does | Two does and a fawn crossed the road in front of our headlights. | `oʊ` | d ˈʌ z | d ˈoʊ z |
| does | Hunters were not permitted to shoot does that season. | `oʊ` | d ˈʌ z | d ˈoʊ z |
| does | Two does stepped out of the mist, looked at our tent, and, finding nothing worth their time, stepped back in. | `oʊ` | d ˈʌ z | d ˈoʊ z |
| does | I think Tom does a fantastic job. | `[ʌə]` | d ˈʌ z | d ˈʌ z |
| does | Everybody talks about the weather, but nobody does anything about it. | `[ʌə]` | d ˈʌ z | d ˈʌ z |
| does | Lyndon’s Yard mostly does skiffs, sometimes repairs a dory or two-master. | `[ʌə]` | d ˈʌ z | d ˈʌ z |
| sow | A sow with nine piglets has the right of way on this road, as a number of truckers have learned. | `aʊ` | s ˈoʊ | s ˈaʊ |
| sow | Did I hear you call me an "old sow"? | `aʊ` | s ˈoʊ | s ˈaʊ |
| sow | His sow is farrowing. | `aʊ` | s ˈoʊ | s ˈaʊ |
| sow | Rumors like that only sow distrust among the staff. | `oʊ` | s ˈoʊ | s ˈoʊ |
| sow | Never sow carrots in fresh manure. | `oʊ` | s ˈoʊ | s ˈoʊ |
| sow | Who ploughs the earth to sow the seeds? | `oʊ` | s ˈoʊ | s ˈoʊ |
| tear | Are you one of those single-tear people? | `ɪɹ` | t ˈɪɹ | t ˈɪɹ |
| tear | A tear fell onto the page and blurred the ink. | `ɪɹ` | t ˈɪɹ | t ˈɪɹ |
| tear | What's the point of patching such a big tear? | `ɛɹ` | t ˈɪɹ | t ˈɛɹ |
| tear | Developers want to buy it, to tear it down. | `ɛɹ` | t ˈɛɹ | t ˈɛɹ |
| tear | I'd like to tear his gizzard out. | `ɛɹ` | t ˈɛɹ | t ˈɛɹ |
| tear | Do not tear my heart away. | `ɛɹ` | t ˈɛɹ | t ˈɛɹ |

</details>

<details>
<summary>fra · 46 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| content | Tom était très content d'entendre que Marie allait l'aider à déménager. | `ɑ̃` | k ɔ̃ t ɑ̃ | k ɔ̃ t ɑ̃ |
| content | Je suis content qu'on se voie. | `ɑ̃` | k ɔ̃ t ɑ̃ | k ɔ̃ t ɑ̃ |
| content | Je suis content qu'on ait pu le faire. | `ɑ̃` | k ɔ̃ t ɑ̃ | k ɔ̃ t ɑ̃ |
| content | Ne croyez pas à tout ce que les gens vous content. | `ɔ̃t$` | k ˈɔ̃ t | k ˈɔ̃ t |
| content | Ne crois pas à tout ce que les gens te content. | `ɔ̃t$` | k ˈɔ̃ t | k ˈɔ̃ t |
| couvent | Elle porte ses vêtements du couvent. | `ɑ̃` | k u v ˈɑ̃ | k u v ˈɑ̃ |
| couvent | Avec cette neige et ce vent, qui frappe au couvent ? | `ɑ̃` | k u v ˈɑ̃ | k u v ˈɑ̃ |
| couvent | On l'a sortie du couvent. | `ɑ̃` | k u v ˈɑ̃ | k u v ˈɑ̃ |
| est | Ici le comité central du parti socialiste est-allemand. | `ɛst` | ɛ t | ˈɛ s t |
| est | Dans les bois du quartier Est, je vais le surprendre. | `ɛst` | ˈɛ | ˈɛ s t |
| est | Dépêchons, ils vont atteindre la rive est. | `ɛst` | ˈɛ | ˈɛ s t |
| est | Direction est, vers Sheepshire ! | `ɛst` | ˈɛ | ˈɛ |
| est | Il est passé à la banque. | `^ɛ(t)?$` | ɛ | ɛ |
| est | Un évènement inoubliable s'est produit. | `^ɛ(t)?$` | ɛ | ɛ |
| est | Mais ma femme est tombée malade. | `^ɛ(t)?$` | ɛ | ɛ |
| est | La lune se lève à l'est. | `ɛst` | ˈɛ | ˈɛ |
| est | Nous avons des montagnes à l'ouest, des forêts à l'est. | `ɛst` | ˈɛ | ˈɛ |
| est | Chani, avec tes Fedaykin, attaquez par l'est, à l'intérieur du bassin. | `ɛst` | ˈɛ | ˈɛ |
| est | Amélie arrive au photomaton de la gare de l'Est. | `ɛst` | ˈɛ | ˈɛ |
| est | Quel animal est grand ? | `^ɛ(t)?$` | ɛ | ɛ |
| est | Ce thé n'est pas assez sucré pour moi. | `^ɛ(t)?$` | ɛ | ɛ |
| est | Moi, c'est ça, mon problème ! | `^ɛ(t)?$` | ɛ | ɛ |
| excellent | Il a su anticiper une situation périlleuse et a pris un excellent départ. | `ɑ̃` | ɛ k s ɛ l ɑ̃ | ɛ k s ɛ l ɑ̃ |
| excellent | Excellent, M. Lau ! | `ɑ̃` | ɛ k s ɛ l ˈɑ̃ | ɛ k s ɛ l ˈɑ̃ |
| excellent | Je veux être un excellent instituteur. | `ɑ̃` | ɛ k s ɛ l ɑ̃ | ɛ k s ɛ l ɑ̃ |
| excellent | Excellent, les gars. | `ɑ̃` | ɛ k s ɛ l ˈɑ̃ | ɛ k s ɛ l ˈɑ̃ |
| fils | Nos fils du Temps étaient décalés ? | `il` | f i s | f i l |
| fils | Je ne te pardonnerai jamais ce que t'as fait à mon fils. | `is` | f ˈi s | f ˈi s |
| fils | Les seules fois où mon fils me parle sont quand il a besoin d'argent. | `is` | f i s | f i s |
| fils | Je t'en prie, épargne mon fils. | `is` | f ˈi s | f ˈi s |
| président | Dont un du Président. | `ɑ̃` | p ʁ e z i d ˈɑ̃ | p ʁ e z i d ˈɑ̃ |
| président | Bill Clinton était votre président, et on dansait la Macarena. | `ɑ̃` | p ʁ e z i d ˈɑ̃ | p ʁ e z i d ˈɑ̃ |
| président | Le président Mao en avait rêvé et vous en avez fait une réalité ! | `ɑ̃` | p ʁ e z i d ɑ̃ | p ʁ e z i d ɑ̃ |
| résident | Appelez un assistant résident. | `ɑ̃` | ʁ e z i d ˈɑ̃ | ʁ e z i d ˈɑ̃ |
| résident | Vous êtes le prêtre résident ? | `ɑ̃` | ʁ e z i d ˈɑ̃ | ʁ e z i d ˈɑ̃ |
| résident | Au plus, un résident de Richmond gagnera le loto. | `ɑ̃` | ʁ e z i d ɑ̃ | ʁ e z i d ɑ̃ |
| résident | Deux familles résident dans la maison. | `id` | ʁ e z i d ɑ̃ | ʁ e z i d |
| résident | Ils résident de l'autre côté du fleuve. | `id` | ʁ e z i d | ʁ e z i d |
| résident | Les gens qui résident là sont nos amis. | `id` | ʁ e z i d | ʁ e z i d |
| violent | Tu sais pour mon mariage violent ? | `ɑ̃` | v j o l ˈɑ̃ | v j o l ˈɑ̃ |
| violent | Vous vous sentez en colère, violent, lésé. | `ɑ̃` | v j o l ˈɑ̃ | v j o l ˈɑ̃ |
| violent | Apres tout, ce n'etait pas violent. | `ɑ̃` | v j o l ˈɑ̃ | v j o l ˈɑ̃ |
| violent | Et puis, je suis un violent ! | `ɑ̃` | v j o l ˈɑ̃ | v j o l ˈɑ̃ |
| violent | Et si les Japonais les violent ? | `[ɔo]l` | v j o l ˈɑ̃ | v j ˈɔ l |
| violent | Ceux qui violent les lois seront punis. | `[ɔo]l` | v j o l | v j ɔ l |
| violent | Les médecins les violent en secret. | `[ɔo]l` | v j o l ɑ̃ | v j ɔ l |

</details>

<details>
<summary>deu · 32 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| modern | Modern ist gut. | `d[!]?ɛ` | m oː d ˈɛ ɾ n | m oː d ˈɛ ɾ n |
| modern | Ja, ich versuche zumindest modern zu sein. | `d[!]?ɛ` | m oː d ˈɛ ɾ n | m oː d ˈɛ ɾ n |
| modern | Diese Stadt ist modern. | `d[!]?ɛ` | m oː d ˈɛ ɾ n | m oː d ˈɛ ɾ n |
| modern | Die Äpfel modern im Keller. | `!oː` | m oː d ˈɛ ɾ n | m ˈoː d ɜ n |
| modern | Die Blätter modern langsam. | `!oː` | m oː d ˈɛ ɾ n | m ˈoː d ɜ n |
| montage | Ich will in ein Land ohne Montage gehen. | `[ɡk]ə` | m ˈoː n t ɑː k ə | m ˈoː n t ɑː ɡ ə |
| montage | Ich kann Montage nicht ausstehen. | `[ɡk]ə` | m ˈoː n t ɑː k ə | m ˈoː n t ɑː ɡ ə |
| montage | Ich hasse Montage. | `[ɡk]ə` | m ˈoː n t ɑː k ə | m ˈoː n t ɑː ɡ ə |
| montage | Sie müßten nur Montage abschaffen. | `[ɡk]ə` | m ˈoː n t ɑː k ə | m ɔ n t ˈɑː ʒ ə |
| montage | Der Monteur auf Montage. | `ʒ` | m ˈoː n t ɑː k ə | m ɔ n t ˈɑː ʒ ə |
| umfahren | Unfälle muss man eben umfahren. | `fˈɑ` | ˈʊ m f ˌɑː r ə n | ʊ m f ˈɑː r ə n |
| umfahren | Die Fahrräder darf man nicht umfahren. | `ˈʊ` | ˈʊ m f ˌɑː r ə n | ˈʊ m f ˌɑː r ə n |
| weg | Er ging sofort weg. | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Warum sind Sie so weit weg? | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Während Sie weg waren, habe ich das Wohnzimmer aufgeräumt. | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Weg mit Ihnen! | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Schnell weg hier! | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Weg da, alter Knacker. | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Aus dem Weg, hab ich gesagt! | `eːk` | v ˈeː k | v ˈeː k |
| weg | Der Wind macht Rillen in den Weg. | `eːk` | v ˈeː k | v ˈeː k |
| weg | Ich weiß nicht, ob ihr diesen langen gewundenen Weg schon erblickt habt. | `eːk` | v ˈeː k | v ˈeː k |
| weg | Schmeißt die Waffen weg, sonst reißen wir ihn auseinander. | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Geh doch endlich mit deiner Strippe weg! | `ɛk` | v ˈɛ k | v ˈɛ k |
| weg | Odile, nimm diese Flasche weg! | `ɛk` | v ˈɛ k | v ˈɛ k |
| band | Tom überredete Mary, unserer Band beizutreten. | `b!?ɛ` | b ˈa n t | b ˈɛ n t |
| band | Die Band spielt ohne Schlagzeug weiter. | `b!?ɛ` | b ˈa n t | b ˈɛ n t |
| band | Die Band spielt einen imposanten Schlussakkord. | `b!?ɛ` | b ˈa n t | b ˈɛ n t |
| band | Ich spiele in einer Band. | `b!?ɛ` | b ˈa n t | b ˈɛ n t |
| band | Ich benutzte ein Band, um mein Haar zu einem Pferdeschwanz zu binden. | `b!?a` | b ˈa n t | b ˈa n t |
| band | Ein Band des Vertrauens. | `b!?a` | b ˈa n t | b ˈa n t |
| band | Das Band kann man nicht so umrollen. | `b!?a` | b ˈa n t | b ˈa n t |
| band | Ich habe mir einen Film auf Band angesehen. | `b!?a` | b ˈa n t | b ˈa n t |

</details>

<details>
<summary>ita · 48 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| ancora | Tom non ha ancora riscaldato la sua macchina. | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Sami ha ancora un'opportunità. | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Manca ancora qualcosa, signora? | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Tiri su l'ancora! | `!ank` | ˈa n k o r a | ˈa n k o r a |
| ancora | Tira su l'ancora! | `!ank` | ˈa n k o r a | ˈa n k o r a |
| ancora | Gettammo di nuovo l’ancora a Spencerport. | `!ank` | ˈa n k o r a | ˈa n k o r a |
| ancora | Se tu fossi davvero mia amica, non staresti ancora conversando con lui. | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Grazie a te, posso ancora avere fede nell'uomo. | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Io non penso che Tom e Mary non abbiano ancora uno di questi. | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Non si sta ancora divertendo? | `k!o` | a n k ˈo r a | a n k ˈo r a |
| ancora | Oh tu non puoi ancora sentirlo intero quest'affetto. | `k!o` | a n k ˈo r a | a n k ˈo r a |
| capitano | Sotto quale capitano servi ? | `t!a` | k a p i t ˈa n o | k a p i t ˈa n o |
| capitano | E il vostro attuale capitano. | `t!a` | k a p i t ˈa n o | k a p i t ˈa n o |
| capitano | Scegliere un sostituto per un Capitano come me non è facile come sembra. | `t!a` | k a p i t ˈa n o | k a p i t ˈa n o |
| capitano | Capitano Min, Siamo al sicuro, vero? | `t!a` | k a p i t ˈa n o | k a p i t ˈa n o |
| capitano | Cose del genere capitano. | `k!a` | k a p i t ˈa n o | k ˈa p i t a n o |
| capitano | I disaccordi capitano a tutti. | `k!a` | k a p i t ˈa n o | k ˈa p i t a n o |
| capitano | Sono cose che capitano. | `k!a` | k ˈa p i t a n o | k ˈa p i t a n o |
| legge | Non credo che SP Wong avesse voluto vederti infrangere la legge. | `l!?e` | l ˈe dʒː e | l ˈe dʒː e |
| legge | Questa è la mia parola e la mia parola è legge! | `l!?e` | l ˈe dʒː e | l ˈe dʒː e |
| legge | Conosci la legge Kida. | `l!?e` | l ˈe dʒː e | l ˈe dʒː e |
| legge | Perché non fai il test di ammissione alla Scuola di Legge? | `l!?e` | l ˈe dʒː e | l ˈe dʒː e |
| legge | Legge spesso dei libri che sono in francese? | `l!?ɛ` | l ˈe dʒː e | l ˈɛ dʒː e |
| legge | Rivendiamo libri, così la gente viene e legge. | `l!?ɛ` | l ˈe dʒː e | l ˈɛ dʒː e |
| legge | Legge il Corano molto rapidamente. | `l!?ɛ` | l ˈe dʒː e | l ˈɛ dʒː e |
| pesca | Sta andando a pesca. | `p!?e` | p ˈɛ s k a | p ˈe s k a |
| pesca | La pastura viene usata nella pesca. | `p!?e` | p ˈɛ s k a | p ˈe s k a |
| pesca | Il mio corpo fu scosso alla vista di lei come una pesca spaccata. | `p!?ɛ` | p ˈɛ s k a | p ˈɛ s k a |
| pesca | Mio zio pesca ogni domenica. | `p!?e` | p ˈɛ s k a | p ˈe s k a |
| pesca | Il gatto pesca i pesci rossi. | `p!?e` | p ˈɛ s k a | p ˈe s k a |
| pesca | Oggi pesca mio padre con gli amici. | `p!?e` | p ˈɛ s k a | p ˈe s k a |
| principi | Dividi il resto dell'esercito in parti uguali tra i principi! | `r!int` | p r ˈi n tʃ i p i | p r ˈi n tʃ i p i |
| principi | Guardate, miei principi, questi tre inglesi mostruosi. | `r!int` | p r ˈi n tʃ i p i | p r ˈi n tʃ i p i |
| principi | Loro hanno incontrato i principi ereditari di Svezia e Danimarca. | `r!int` | p r ˈi n tʃ i p i | p r ˈi n tʃ i p i |
| principi | La sua famiglia, lui, suo padre, tutti hanno seguito certi principi. | `tʃ!i` | p r ˈi n tʃ i p i | p r i n tʃ ˈi p i |
| principi | Ha dei forti principi. | `tʃ!i` | p r ˈi n tʃ i p i | p r i n tʃ ˈi p i |
| subito | Andiamo subito a casa. | `s!u` | s ˈu b i t o | s ˈu b i t o |
| subito | Preferisco dirvi subito "Vi amo". | `s!u` | s ˈu b i t o | s ˈu b i t o |
| subito | Alcuni devono ritornare subito in Giappone. | `s!u` | s ˈu b i t o | s ˈu b i t o |
| subito | Ha subito un'aggressione sessuale? | `b!i` | s u b ˈiː t o | s u b ˈi t o |
| subito | Abbiamo subito pesanti perdite. | `b!i` | s u b ˈiː t o | s u b ˈi t o |
| subito | La signora sa che avete subito un'ingiustizia. | `b!i` | s u b ˈiː t o | s u b ˈi t o |
| venti | Mi chiedo cosa accada al tempo a Fuoshan, con i suoi venti freddi e caldi. | `v!?ɛ` | v ˈɛ n t i | v ˈɛ n t i |
| venti | Le nostre stradine erano tortuose e spazzate da venti gelidi. | `v!?ɛ` | v ˈɛ n t i | v ˈɛ n t i |
| venti | Sì, ho sentito parlare dei venti contrari. | `v!?ɛ` | v ˈɛ n t i | v ˈɛ n t i |
| venti | Ha venti bambine. | `v!?e` | v ˈɛ n t i | v ˈe n t i |
| venti | Tom ha fatto venti piegamenti. | `v!?e` | v ˈɛ n t i | v ˈe n t i |
| venti | Venti anni fa feci Stella con un gruppo di dilettanti. | `v!?e` | v ˈɛ n t i | v ˈe n t i |

</details>

<details>
<summary>por · 35 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| acordo | Tu assinaste o acordo. | `k!?o` | ˌa k ˈo ɾ d ʊ | ˌa k ˈo ɾ d ʊ |
| acordo | O salário é fixo de acordo com a idade e a experiência. | `k!?o` | ˌa k ˈo ɾ d ʊ | ˌa k ˈo ɾ d ʊ |
| acordo | Estou de acordo. | `k!?o` | ˌa k ˈo ɾ d ʊ | ˌa k ˈo ɾ d ʊ |
| acordo | Eu o acordo todos os dias às seis. | `k!?ɔ` | ˌa k ˈo ɾ d ʊ | ˌa k ˈɔ ɾ d ʊ |
| acordo | Todas as manhãs eu acordo antes do amanhecer. | `k!?ɔ` | ˌa k ˈɔ ɾ d w | ˌa k ˈɔ ɾ d w |
| acordo | Quando eu acordo, meu cabelo foi cortado. | `k!?ɔ` | ˌa k ˈɔ ɾ d ʊ | ˌa k ˈɔ ɾ d ʊ |
| colher | Hoje ela quis me bater com a colher de pau. | `ʎ!?ɛ` | k o ʎ ˈɛ ɾ | k o ʎ ˈɛ ɾ |
| colher | Ela lambeu a colher. | `ʎ!?ɛ` | k o ʎ ˈɛ ɾ | k o ʎ ˈɛ ɾ |
| colher | A colher deve ser colocada do lado direito da faca. | `ʎ!?ɛ` | k o ʎ ˈɛ ɾ | k o ʎ ˈɛ ɾ |
| colher | Quantas maçãs você consegue colher em dez minutos? | `ʎ!?e` | k o ʎ ˈe ɾ | k o ʎ ˈe ɾ |
| colher | Iria colher sua abóbora lá pelo início da Vila. | `ʎ!?e` | k o ʎ ˈe ɾ | k o ʎ ˈe ɾ |
| colher | Quando eu fui colher cogumelos com meu pai, eu era muito pequena. | `ʎ!?e` | k o ʎ ˈe ɾ | k o ʎ ˈe ɾ |
| gosto | Aquilo tem um gosto horrível. | `ɡ!?o` | ɡ ˈo s t w | ɡ ˈo s t w |
| gosto | Ele tem bom gosto para arte. | `ɡ!?o` | ɡ ˈo s t ʊ | ɡ ˈo s t ʊ |
| gosto | O sucesso não tem gosto nem cheiro. | `ɡ!?o` | ɡ ˈo s t ʊ | ɡ ˈo s t ʊ |
| gosto | Gosto do sol. | `ɡ!?ɔ` | ɡ ˈo s t ʊ | ɡ ˈɔ s t ʊ |
| gosto | Eu não gosto de quem fala assim. | `ɡ!?ɔ` | ɡ ˈɔ s t ʊ | ɡ ˈɔ s t ʊ |
| gosto | Gosto de comida chinesa em geral. | `ɡ!?ɔ` | ɡ ˈo s t ʊ | ɡ ˈɔ s t ʊ |
| jogo | Vocês perderam o jogo. | `ʒ!?o` | ʒ ˈo ɡ ʊ | ʒ ˈo ɡ ʊ |
| jogo | Você gostava deste jogo. | `ʒ!?o` | ʒ ˈo ɡ ʊ | ʒ ˈo ɡ ʊ |
| jogo | Que jogo vocês estão jogando? | `ʒ!?o` | ʒ ˈo ɡ ʊ | ʒ ˈo ɡ ʊ |
| jogo | Não jogo cartas. | `ʒ!?ɔ` | ʒ ˈɔ ɡ ʊ | ʒ ˈɔ ɡ ʊ |
| jogo | Se achar o cabo, jogo pravocê?. | `ʒ!?ɔ` | ʒ ˈo ɡ ʊ | ʒ ˈɔ ɡ ʊ |
| olho | Batesse o olho no capixaba ali né? | `oʎ` | ˈo ʎ ʊ | ˈo ʎ ʊ |
| olho | Ele é cego de um olho. | `oʎ` | ˈo ʎ ʊ | ˈo ʎ ʊ |
| olho | Mantenha um olho aberto, é tudo o que eu digo, companheiro. | `oʎ` | ˈo ʎ w | ˈo ʎ w |
| olho | Se eu não estiver enganado, o Olho quer que a gente desmascare os Vanderberg. | `oʎ` | ˈo ʎ ʊ | ˈo ʎ ʊ |
| olho | Entendo por que o Olho me mandou procurar vocês. | `oʎ` | ˈo ʎ ʊ | ˈo ʎ ʊ |
| olho | O que o Olho ordenou? | `oʎ` | ˈo ʎ w | ˈo ʎ w |
| olho | Nenhum lugar onde olho está claro! | `ɔʎ` | ˈɔ ʎ w | ˈɔ ʎ w |
| olho | Eu realmente não olho para isso desse jeito. | `ɔʎ` | ˈɔ ʎ ʊ | ˈɔ ʎ ʊ |
| olho | Poderia bater em mim mesmo enquanto me olho no espelho. | `ɔʎ` | ˈɔ ʎ ʊ | ˈɔ ʎ ʊ |
| sede | Estou com tanta sede. | `s!?e` | s ˈe dʒ ɪ | s ˈe dʒ ɪ |
| sede | Tentaram explodir a sede do governo, mas fracassaram. | `s!?ɛ` | s ˈe dʒ ɪ | s ˈɛ dʒ ɪ |
| sede | Deixem a Antonia beber, ela está com sede. | `s!?e` | s ˈe dʒ ɪ | s ˈe dʒ ɪ |

</details>

<details>
<summary>rus · 51 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| дома | Я изучаю английский дома. | `d!o` | d ˈo m a | d ˈo m a |
| дома | Тому надо сегодня остаться дома? | `d!o` | d ˈo m a | d ˈo m a |
| дома | Он не дома, а в школе. | `d!o` | d ˈo m a | d ˈo m a |
| дома | Я попала внутрь их дома. | `d!o` | d ˈo m a | d ˈo m a |
| дома | Несколько дней спустя я стала новой владелицей Дома Харборвью. | `d!o` | d ˈo m a | d ˈo m a |
| дома | Том припарковался напротив дома Мэри. | `d!o` | d ˈo m a | d ˈo m a |
| дома | Я больше не клиент Дома Пеона. | `d!o` | d ˈo m a | d ˈo m a |
| дорога | Мне теперь дорога только в поганые итальянские фильмы! | `r!o` | d ʌ r ˈo ɡ a | d ʌ r a ɡ ˈɑ |
| дорога | Если вам дорога его жизнь, всем советую слушаться меня. | `ɡ![ɑa]` | d ʌ r ˈo ɡ a | d ʌ r a ɡ ˈɑ |
| дорога | Неужели я тебе хоть чуть-чуть не дорога? | `ɡ![ɑa]` | d ʌ r ˈo ɡ a | d ʌ r a ɡ ˈɑ |
| дорога | Там недалеко железная дорога. | `r!o` | d ʌ r ˈo ɡ a | d a r ˈo ɡ a |
| дорога | Дорога туда не очень хорошая, но могло быть хуже. | `r!o` | d ʌ r ˈo ɡ a | d a r ˈo ɡ a |
| дорога | Перед глазами вдруг открылась новая, нескончаемая дорога. | `r!o` | d ʌ r ˈo ɡ a | d a r ˈo ɡ a |
| замок | Каменный замок внушал страх врагам. | `z![ɑa]` | z a m ˈo k | z ˈɑ m ʌ k |
| замок | Том разрушил замок из песка, построенный детьми. | `z![ɑa]` | z a m ˈo k | z ˈɑ m ʌ k |
| мука | Мука делается из пшеницы. | `k![ɑa]` | m ˈu k a | m u k ˈɑ |
| мука | Мука превращается в хлеб. | `k![ɑa]` | m ˈu k a | m u k ˈɑ |
| мука | А где мука? | `k![ɑa]` | m ˈu k a | m u k ˈɑ |
| плачу | Плачу без причины, просто накатило. | `ɫ![ɑa]` | p ɫ ˈɑ tʃʲ u | p ɫ ˈɑ tʃʲ u |
| плачу | Чёрт, почему я плачу? | `ɫ![ɑa]` | p ɫ ˈɑ tʃʲ u | p ɫ ˈɑ tʃʲ u |
| плачу | Я плачу, когда режу лук. | `ɫ![ɑa]` | p ɫ ˈɑ tʃʲ u | p ɫ ˈɑ tʃʲ u |
| плачу | Плачу половину от обычной суммы. | `tʃʲ![uʉ]` | p ɫ ˈɑ tʃʲ u | p ɫ a tʃʲ ˈʉ |
| плачу | Я хорошо плачу Тому. | `tʃʲ![uʉ]` | p ɫ ˈɑ tʃʲ u | p ɫ a tʃʲ ˈʉ |
| плачу | Плачу за обед в столовой. | `tʃʲ![uʉ]` | p ɫ ˈɑ tʃʲ u | p ɫ a tʃʲ ˈʉ |
| потом | Потом меня перевили в отдел внутренних расследований. | `t!o` | p ˈo t ʌ m | p a t ˈo m |
| потом | Десять минут, а потом танцуем! | `t!o` | p ˈo t ʌ m | p a t ˈo m |
| потом | Потом я узнал что у пареня которого мы встрехнули.. | `t!o` | p ˈo t ʌ m | p a t ˈo m |
| потом | Вечно вы жалуетесь, что построили её своими работой и потом? | `p!o` | p ˈo t ʌ m | p ˈo t ʌ m |
| потом | Он был покрыт потом. | `p!o` | p ˈo t ʌ m | p ˈo t ʌ m |
| потом | Том был покрыт потом. | `p!o` | p ˈo t ʌ m | p ˈo t ʌ m |
| стоит | Детей не стоит излишне баловать. | `t!o` | s t ʌ ˈi t | s t ˈo ˈi t |
| стоит | Сколько стоит этот платок? | `t!o` | s t ʌ ˈi t | s t ˈo ˈi t |
| стоит | Думаю, тебе стоит скачать это приложение. | `t!o` | s t ʌ ˈi t | s t ˈo ˈi t |
| стоит | Вот эта картина стоит три штуки? | `t!o` | s t ʌ ˈi t | s t ˈo ˈi t |
| стоит | В Айзенахе рядом с дворцом стоит статуя Баха. | `^[^o]*!it` | s t ʌ ˈi t | s t a ˈi t |
| стоит | Он стоит и ждёт автобус. | `^[^o]*!it` | s t ʌ ˈi t | s t a ˈi t |
| стоит | В холодильнике стоит полбутылки вина. | `^[^o]*!it` | s t ʌ ˈi t | s t a ˈi t |
| стою | Я тебе говорил, что я дорого стою, думаю это приемлемая цена. | `t!o` | s t ˈo j u | s t ˈo j u |
| стою | Я покажу, чего стою. | `t!o` | s t ˈo j u | s t ˈo j u |
| стою | "Я этого стою." | `t!o` | s t ˈo j u | s t ˈo j u |
| стою | Я просто стою тут. | `j!u` | s t ˈo j u | s t a j ˈu |
| стою | Это потому, что я стою против света. | `j!u` | s t ˈo j u | s t a j ˈu |
| стою | Когда я стою на станции, та еще работенка ее удержать! | `j!u` | s t ˈo j u | s t a j ˈu |
| воды | У нас много воды, но она не питьевая. | `d!ɨ` | v ʌ d ˈɨ | v ʌ d ˈɨ |
| воды | Рыба без воды умирает, да? | `d!ɨ` | v ˈo d ɨ | v a d ˈɨ |
| воды | Шеф, сточные воды залили Кизаки-чо. | `v!o` | v ˈo d ɨ | v ˈo d ɨ |
| воды | У меня воды отошли! | `v!o` | v ˈo d ɨ | v ˈo d ɨ |
| города | Как только мы возьмём банк, я исчезну из города. | `ɡ!o` | ɡ ˈo r ʌ d a | ɡ ˈo r ʌ d a |
| города | Башни замка были видны из города. | `ɡ!o` | ɡ ˈo r ʌ d a | ɡ ˈo r ʌ d a |
| города | Все цены устанавливают крупные города. | `d![ɑa]` | ɡ ʌ r ˈo d a | ɡ ʌ r a d ˈɑ |
| города | Многие города были разрушены бомбами. | `d![ɑa]` | ɡ ʌ r ˈo d a | ɡ ʌ r a d ˈɑ |

</details>

<details>
<summary>spa · 20 scored contexts</summary>

| Word | Sentence | Reference | Before | After |
|---|---|---|---|---|
| si | Afínalo en si bemol. | `s!i` | s i | s ˈi |
| la | Goossens se pone de pie, toca un la. | `l!a` | l ˈa | l ˈa |
| si | ¿Me das un si bemol? | `s!i` | s i | s ˈi |
| mi | El pianista tocó un mi bemol. | `m!i` | m i | m ˈi |
| mi | Ese mi agudo desafina un poco. | `m!i` | m i | m i |
| la | El oboe da un la antes del concierto. | `l!a` | l a | l ˈa |
| si | Canta un si bemol antes de volver al estribillo. | `s!i` | s i | s ˈi |
| mi | Mi hermana llama a sus hijos desde la ventana. | `^mi$` | m i | m i |
| la | La encontraste. | `^la$` | l a | l a |
| la | Ayer la pasé verdaderamente bien. | `^la$` | l a | l a |
| la | La invité a una cita. | `^la$` | l a | l a |
| mi | Quiero mi dinero. | `^mi$` | m i | m i |
| mi | Él es mi amigo. | `^mi$` | m i | m i |
| mi | Mi padre siguió cantando. | `^mi$` | m i | m i |
| la | Ella limpió la pieza. | `^la$` | l a | l a |
| la | Fuimos a la playa. | `^la$` | l a | l a |
| la | Me robaron la bicicleta. | `^la$` | l a | l a |
| si | Si solo pudierais verme ahora. | `^si$` | s i | s i |
| si | Si lo rompes, lo pagas. | `^si$` | s i | s i |
| si | Si yo caigo, todos caeremos. | `^si$` | s i | s i |

</details>
