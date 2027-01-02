# Russian conventions

**Only the listed form is allowed.** The checker matches exact spelling. `подарок` doesn't give you `подарка`, `я хочу` doesn't give you `хотим`, `у меня есть` doesn't give you `есть у Лены` unless `есть` is there too, and `пойду` doesn't give you `пойдёшь`. Before you plan a line around a noun or verb, look up the case or person you need in the word list. When it's missing, say something else; never put a noun in the wrong case or a verb in the infinitive to pass.
- A name declines too, and every form counts as its own word: `"names": ["Лена", "Лены", "Лене", "Лену"]`. So does a taught word: list each form you use in `forms`, the dictionary form first, and keep to two or three so it stays one word to a learner.

**Who "I" is.** Past-tense verbs and words like `рад`, `должен`, `готов`, `один`, `сам` show the narrator's gender. It's in the "I" column of `PREMISES.md`; keep it on every route, in the text and in every answer. Where the column says "not shown", use nothing that gives it away. Masculine forms come much earlier in the list than feminine ones (`сказал` 181, `сказала` 721; `должен` 128, `должна` 1239), so a low-level story with a woman as "I" lives in the present tense. The same goes for whoever "I" speaks to: `ты был` or `ты была`, never both. With `вы` the verb is always plural.

**Dialogue.** A line opens with an em dash and a space: `— Кто там?` A tag follows as `— Привет, — говорит Лена.` or, after `?` and `!`, `— Кто там? — говорит Лена.` A tag before speech ends in a colon: `Лена говорит:`, with the speech as the next entry. Quotes inside a line are `«»`.

**Narration is in the present**, with the past for what happened before. `говорит` is inside from 432 and `говорю` from 1016 (`я говорю` from 306), so below that a story with tags spends one taught word on `говорит` / `говорю`. `сказал он` in a present-tense story is a tense slip. With two speakers you often need no tags.

**Register.** `ты` in the family, with friends, with children and between young people who are getting on; `вы` to strangers, older neighbours, bosses, doctors, teachers and customers, with a small letter. A child says `вы` to a strange adult. The pair stays the same for the whole story, unless someone suggests `ты` aloud. Adults who are addressed politely by name get a name and patronymic (`Анна Петровна`).

**Language.** Everyday spoken Russian of today, no obscenity and no slang. Much of the corpus is dubbed film: `сэр`, `мистер`, `детка`, `приятель` and `о боже` aren't how people here talk.
- Always write `ё`: `ещё`, `всё`, `её`, `идёт`. If only the spelling with `е` is inside, choose another word.
- No `есть` in "I have" when the point is what or whose it is: `у меня торт`, but `у меня есть деньги`.
- Leave out a pronoun a speaker would leave out: `Не знаю.` `Хочешь чай?` A string of `я` and `это` is what the limit does to a line, so vary it. Same with starting every line with `А` or `Ну`.
- Aspect carries meaning: `не делай` (don't), `не сделал` (didn't get it done).
- `Да` and `нет` answer a negative question by the fact: `— Его нет? — Нет, его нет.`

**Answers.** Give the variants people really type: with and without `я`, `надо` and `нужно`, both natural word orders. All of them must be inside the choice limit.

**What the checker can't see.** Wrong case or gender where both forms are inside (`на стол` / `на столе`), stress and homographs (`все` for `всё`, `уже`), a word used in a sense that isn't listed, chunks joined into something nobody says, and a feminine narrator who slips into the masculine because that form passed.

**Tics from the first twelve stories.** `Теперь…` opening the last paragraph, `А вот и мама.` to bring someone in, `И вот…`, `И тут…`, `Но что это?`, `И всё.`, `Ну и что?`, `больше нет`, and an ending where somebody asks for the same thing once more. Use each at most once in a story. Say plainly in the first scene who the people are to "I" (`моя дочь`, `мой сосед`), even if it costs a taught word. Keep a route inside the length and the number of choices that `WRITING.md` gives for the level.

**From 500 to 750.** The set has plenty of coffee now, so give people something else to drink, cook or talk over. No more birthdays, lost homes, keys, phones that ring at the right moment, or "tomorrow the same again" endings unless the premise asks for it. A confession needs a reason to come now. Names taken so far besides those in `PREMISES.md`: Нюра, Рита. If you add a name, check the other stories for it first (`grep`).

**From 2500 up.** The middle levels keep coming back to the same few things: the choice "you must tell the truth" and the regret `надо было сразу сказать правду`; everything lasting `три года` or `три дня`, or happening `год назад`; a helper who offers a job; a relative in hospital; somebody who gives money to keep a secret; `И вот…`, `Скоро…`, `тихо говорит`. Build the choices on something else (what to risk, what to give up, whom to side with, how to do a thing), use other numbers, and use the bigger vocabulary for concrete things people see and do. `спрашивает` is outside the limit for a long time, so vary by leaving tags out when the speaker is clear. More names taken: Николай, Ульяна, Кузьма, «Аврора».
