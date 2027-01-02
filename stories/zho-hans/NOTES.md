# Chinese (simplified) conventions

**Variety.** Everyday Mandarin as people in mainland cities speak it today. The word list comes largely from subtitles, many of them Taiwanese or dubbed: never `妳`, `喔` (write `哦`), `囉`, `计程车`, `伙计`, `老兄`, `该死`, `上帝啊`, `亲爱的` to a friend, or `我很抱歉`. No swearing. Historical stories stay in plain modern speech.

**Punctuation.** Full-width `，。？！：、`, `……`, `——`. No spaces. Speech in `“ ”`, one speaker per entry, a quote inside a quote in `‘ ’`. Numbers in characters. Tags are cheap here (`我说` 58, `他说` 220, `问` 303, `她说` 478): `“你是谁？”他问。` or `他说：“你好。”` When the same person goes on after the tag, it takes a comma: `“好，”他说，“走吧。”` Plain `说` and `问` are never tiresome; with two speakers use one only when it's needed.

**Who says what.** Settle each pair in advance and keep it on every route, answers included.
- `你`: family (parents and grandparents too), friends, colleagues, children, people of about the same age, thieves, animals.
- `您`: to an old stranger, a customer, a doctor, a client, someone much senior. It is usually one-way: the old lady says `你` back. A child says `你` or the title to an adult, rarely `您`.
- People are addressed by what they are: `妈`, `奶奶`, `老师`, `师傅` (drivers, repairmen), `阿姨`, `叔叔`, `老板`. Not `先生` or `女士` outside service talk. Couples and friends use the name, or nothing.
- The narrator is `我`. Don't show a gender unless the story needs it.

**Not translated English**
- Drop the pronoun once it's clear who. `他走过来，坐下，看着我。` has one `他`. Not `我的妈妈` but `我妈`, not `把我的手放在我的口袋里`.
- `一个` isn't "a". `他是医生`, `有人来了`, `我有个朋友`. Two in a sentence is nearly always one too many. A thing already on stage is `那只猫`, or comes first: `猫来了`, not `一只猫来了`.
- Break up `的` chains: `我朋友家`, `这孩子`. No `……的那个人` where a second clause would do.
- `了` marks a change or a completed step, not the past. None with `没`, none after `是/想/喜欢/觉得/在/会` for a past state, none after `说/问` before a quotation, and never one per clause. Conversely `下雨了`, `我走了`, `太好了`, `不想去了` need it. Narrate as Chinese does, following events in order, with time words where they matter; there is no tense to keep.
- `被` only for bad news. `和` doesn't join sentences. `当……的时候`, `如果……的话`, `因为……所以……` in full sound written; one half, or neither, is normal: `你去我就去。`
- Results carry the verb: `看见`, `听懂`, `找到`, `吃完`, `拿走`. When the complement is outside the limit, say something else.
- Measure words must be right: `一只猫`, `一把钥匙`, `一张票`. If the right one is out, avoid the number, or let `个` stand only where people say `个`.
- A finished quote keeps its own full stop before the tag: `“我不去。”他说。` The comma is only for speech that goes on after the tag: `“好，”他说，“我去。”`
- The next morning is `第二天早上`; bare `早上` after a night's events reads as mornings in general. Unlisted at every limit, so teach `第二天`.
- Particles do the tone: `吧` (suggest, guess), `呢`, `啊`, `嘛`, `啦`. One a line, and not every line.
- "Yes" repeats the verb: `“去吗？”“去。”` `是的` is for formal confirmation. To `你不去？` agreeing is `对，不去`. "Please" is mostly `……吧` or `帮我……`; `请` is for service. Family hardly say `谢谢`.
- "It's OK" to an apology is `没事` or `没关系`; "I'm fine" is `我没事`; `好的` accepts. `我爱你` is a big thing to say; people show it by asking whether you've eaten.

**What the checker can't see: words.** It matches character by character, so any word made of allowed characters passes: `好看` passes on `好` + `看`, `手机` once `手` and `机` are in. Its `?` lines are real problems, and it misses many. A word is allowed only if the *word* is on the list or taught. Two listed words side by side (`不去`, `没有`, `看看`, `很快`, `有人`, `好人`) are fine when each keeps its own meaning. Also unseen: senses, `他/她/它` (keep the characters right; in speech they sound the same), and `的/得/地`.

**Tools.** `T=/tmp/claude-1000/-home-andrep/e0a99b7d-a521-4e99-b92d-2675d067faff/scratchpad/ed/zho-hans`
- Word lists: `story_material/zho-hans/vocab-<grams>.txt` has the words only, since the course has no glosses for Chinese. `$T/lists/vocab-<grams>.txt` is the same list with rank, pinyin, and glosses or examples.
- `python3 $T/words.py stories/zho-hans/<slug>.json` splits lines into words and prints those outside the limit; `python3 $T/words.py --grams 200 --extra 猫,床 --names 豆豆 < lines.txt` does it for candidate lines. Run it on every story along with `story_check`. It splits wrongly now and then, so judge each line.

**Answers.** One to three that learners would really type: with and without `我/你`, `吗` and `V不V` questions (`你去吗？`, `你去不去？`), `想` and `要` when both mean it, with and without `吧`, `这里/这儿` when both are inside. All inside the choice limit, all in the pair's `你` or `您`. A choice that says "tell her" is answered with what you say to her.

**Length.** The checker counts characters. Per playthrough, about: 100 grams 90–135, 150–200 120–200, 250–300 150–270, 400–500 225–450, 750–1500 375–675, from 2000 up 450–900.

**Names.** Only those in `PREMISES.md`. List them bare (`豆豆`, `陈`), and use them as people do: `小杰`, `老郭`, `陈奶奶`, `郑老师`, full name for someone distant. A name in `names` is no way to smuggle in a word.

**English.** American (`Mom`), straight apostrophes, curly quotes.

**Used up by the stories below 400.** `看了看我` as a reaction, `真的吗？` as the reply to everything, `X来了` / `过来了` for every entrance, `很快就`, `啊，` before a discovery, `我也想……`, `现在……` opening the last paragraph, and endings where everybody ends up content in one place or where there's none left. Also `然后……` to open a line, `走啊走` / `说啊说` / `一下，又一下`, two people swapping roles, a second person who turns out exactly like the first, and a last line that repeats what someone said at the start. Use each once at most, and let people answer with something of their own. Three to five endings, and stay inside the length: a scene that only repeats the argument can go. From 500 up there are words enough for narration that sounds told: where we are, what someone is like, how it felt, in sentences of different lengths.

**Used up by 400–1000.** An ending told over the phone (`X打电话告诉我：……`), `一个月后`, `想了想` / `看看A，又看看B` before every answer, Mom at the centre or Mom with a secret, someone inviting everyone to eat, `怎么现在才……`, `我怎么不知道？`, a last line where a side character only cares about the food, and `舍不得`-style goodbyes at a table. From here on, look first for another way to end.
