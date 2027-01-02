# Thai conventions

**Variety.** Everyday Central Thai of today. The corpus is mostly dubbed film, so being on the list doesn't make a line right. Never `กู มึง ไอ้ แม่ง เหี้ย วะ ว่ะ เว้ย`. `ข้า เจ้า เอ็ง ขอรับ` only in the old-time and fairy stories, whose narrator is `ข้า` too. `นาย` for "you", `หล่อน`, `พวกมัน` about people, `พระเจ้า`, `ให้ตาย`, `ที่รัก` and `ได้โปรด` are dub Thai.

**Who says what to whom.** Settled per story in `PREMISES.md`, constant within a pair. Thai mostly leaves pronouns out once it's clear who is meant; a string of `ฉัน… ฉัน… คุณ…` is what a translation sounds like.
- "I": a man is `ผม`, a woman `ฉัน`, in narration and with strangers. An open narrator tells the story as `ฉัน`. `เรา` is "we", and "I" only between friends if the table says so.
- Family: kinship words are both "I" and "you": `แม่ พ่อ ลูก พี่ น้อง ยาย ตา`. A small child is `หนู` or its own name; an older boy `ผม`.
- Friends: the friend's nickname for "you", or `แก` between close friends where the table says so. `เธอ` is "you" to a friend or partner. It is never "she" in these stories: use the name, the role or `เขา` (he or she). `มัน` is for animals and things.
- Strangers: `พี่ น้อง ลุง ป้า น้า ยาย คุณ` by age, `คุณ` when formal, `หมอ ครู` by job. An older person drops the particles or says `จ้ะ / จ๊ะ`.

**Particles.** `ครับ` for a man, `ค่ะ` (statement) and `คะ` (question, `นะคะ`, calling) for a woman; never `ค่ะ` after a question. To strangers, elders and at work, one closes nearly every turn, not every clause. Friends, couples and parents to children do without. A man or boy says `ครับ` to his parents, a girl or woman `ค่ะ`. `คะ` comes in at 370 and `นะคะ` at 318: below that nobody female asks a polite question, unless you teach it. `นะ สิ ล่ะ เลย ก็ แล้ว น่ะ หรอก` make a line sound spoken, one or two per line.

**The player's gender.** The "I" column decides. *man* / *woman*: the text and every answer agree. *open*: the text never shows it, so the player's own lines on the page carry no `ครับ/ค่ะ/ผม`, which only works with family, friends and children, or when narration reports what "I" said. Answers to a stranger then come as both `…ครับ` and `…ค่ะ/คะ`.

**Spelling** as in the word lists: `ไหม` (not `มั้ย`), `เหรอ`, `หรือเปล่า`, `ฉัน`, `เขา`, `อย่างนี้/แบบนี้`, `ยังไง` in speech, `จริงๆ` with no space before `ๆ` and one after it. Casual spellings only in a chat message.

**Punctuation.** No spaces between words, one space between clauses or sentences, and around a quotation. No full stop, no comma. No `?` where a question word or particle does the job; use it only when nothing else shows the question (`แม่?`). `!` for real shouting, `…` for trailing off. Speech in “ ”, one speaker per entry, inner quotes ‘ ’. Tags: `“ไปไหน” แม่ถาม` or `แม่บอกว่า “…”` (`พูด` 88, `บอกว่า` 95, `ถาม` 197, `ตอบ` 531), so no taught word is needed. Mostly two speakers need none. Numbers in words: digits don't pass.

**Time.** Thai has no tenses, so `แล้ว จะ กำลัง เมื่อ ตอนนี้` and the order of events carry it. Don't put `แล้ว` or `ตอนนี้` in every sentence. English narration is in the present.

**Stiff Thai to avoid.** `มัน` as an empty "it" (`มันเป็นเรื่องยาก`), `การ-/ความ-` nouns where a verb does, `ถูก` + verb for harmless things, `ทำการ`, `มีความสุข` for "glad", `ของฉัน` after everything (`แม่`, not `แม่ของฉัน`), a plain adjective with `เป็น` (`เขาเป็นดี`), `หนึ่ง` for "a", a missing classifier (`หมาตัวนี้`, `หมาสองตัว`). Yes is the verb repeated (`ไปไหม – ไป`), or `ครับ/ค่ะ`; `ใช่` only answers `ใช่ไหม` or "is it…?". A negative question is answered by agreeing (`ไม่ไปเหรอ – ครับ ไม่ไป`), so repeat the verb.

**What the checker can't see.** It matches letter by letter, so any word built from allowed pieces passes: `แม่น้ำ` on `แม่` + `น้ำ`. Every word must itself be on the list, or be plainly two listed words side by side with their own meanings (`ในบ้าน`, `แค่นี้`). A `?` line is a real problem unless it's that. It can't see a wrong particle, pronoun, tone mark or sense either.

**The helper** finds those. `H=/tmp/claude-1000/-home-andrep/e0a99b7d-a521-4e99-b92d-2675d067faff/scratchpad/ed/tha/th.py`
- `python3 $H try 150 --extra แมว --names มะลิ < lines.txt`: ✓ fits, ~ passes but has a word that isn't on the list itself, ✗ outside. Try lines in batches before building scenes.
- `python3 $H words <story.json>`: every such word in a finished story. Deal with each: only transparent pairs stay. It can cut wrongly, so judge.
- `python3 $H look คำ`: where a word comes in. `read` prints a story, `routes` its lengths.

**Answers.** One to four that a learner would type: with and without the pronoun, with and without the particle (`ไม่เอา` / `ไม่เอาครับ` / `ผมไม่เอาครับ`), `ไหม`. All mean what the English says, in the pair's register, inside the choice limit. "Tell her…" is what you say to her.

**Length.** The checker counts characters for Thai. Per playthrough, about: 100–150 grams 240–400, 200–250 320–560, 300–400 400–800, 500–750 600–1300, 1000–1500 1000–1800, from 2000 up 1200–2400. These are limits: the first stories ran over. Cut the scene that only repeats the argument, and don't re-tell in dialogue what the narrator just said.

**Names.** One word per entry in `names`. A name's letters are no excuse for a word. Older people have a title: `ลุงชัย`, `ยายสำลี` (`ลุง` 682, `น้า` 982, `ยาย` 1027, `ป้า` 2156), otherwise teach it.

**Taught words.** An entry is one word, plus fixed combinations of it (`หา`, `หาไม่เจอ`), each explained in its English. It isn't a place to park a second word.

**Tics from the first six stories**, each fine once in a story: `ตอนนี้…` opening the last paragraph, `แล้ว…ก็มา` to bring someone in, `ก็เลย` for every "so", `จริงๆ` to confirm, `X ก็… Y ก็…` with both people doing the same thing as the ending, `แล้ว…ล่ะ` as every reply. Below 197, where `ถาม` is out, leave a question untagged and let the line before it show who speaks.

**Seen in the stories up to 300 grams**, so look for something else from 400 up: going home and a parent who comments there, someone who says no and then "actually, yes", doing the same thing `แล้วก็…อีก แล้วก็…อีก`, everybody in the scene repeating `ฉันก็…`, people who eat together to make up, `เห็นไหม บอกแล้ว`, and "I don't know, but I won't say so". Someone who helps badly has been done (keys, haircut, directions).

**Seen in the stories up to 1000 grams**, so ration it from 1250 up: a side character's joke as the last line (most endings have one: let some end on what somebody does, decides or feels), `แล้วก็มี…คนหนึ่ง เดินมา` to bring someone in, a person who `มอง` somebody and `ไม่พูดอะไร`, `ไม่รู้จะตอบยังไง`, `…พูดถูก`, `อ้าว`, someone else getting the job or the money offered at the end, the player being taken for another person, and `ยังรออยู่`. Two things said by two people in the same words (`นี่แม่เอง`) is done. Stay at five endings at most, and within the length.

**พอ is only "enough"** in the word lists, so don't use it for "as soon as". `ตอน / ตอนที่`, `เมื่อ`, `เวลา` (whenever), `ถ้า`, `หลังจาก`, or `X แล้ว Y ก็` do the job.

**Seen in the stories up to 2500 grams**, so ration it from 3000 up: a guilty secret that's either told or hidden (most plots at 1000–2500 turn on it: let the choice be between two goods, two risks or two people), `ไม่กล้า` as the reason for everything, "…ปีก่อน / มา…ปีแล้ว", someone angry who then forgives in the same scene, people who `เงียบ`, `ไม่มีใครโกรธ…`, `ร้องไห้` to show feeling, and the last paragraph that sums up what became of everyone. A lie found out doesn't have to be the worst ending, or the truth the best.

**From the grammar check.** A mistaken belief is `นึกว่า`, not `คิดว่า` ("I thought you'd…"). `คิดถึง` is to miss someone, so a passing thought is `คิดเรื่อง` or `นึกถึง`. A skill is verb + `เป็น` (`วาดรูปไม่เป็น`). Going back indoors is `กลับเข้าบ้าน`, not `กลับมาในบ้าน`. And `นี้` on one thing wants its classifier (`แหวนวงนี้`, `กระเช้าใบนี้`).
