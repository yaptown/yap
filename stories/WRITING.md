# Writing a story

A story is a choose-your-own-adventure for a language learner. A native reader finishes one playthrough in about two or three minutes. The learner reads each scene in the target language, sees the choices **in English**, and types their choice in the target language. An LLM works out which choice they meant, so any phrasing that carries the meaning works.

The vocabulary limit is hard: everything the learner reads must be built from the course's N most frequent grams, and the choices from the same set or a smaller one. A gram is a word or a chunk learned as one unit, so `quién es` being on the list doesn't put `quién` on it.

## What makes one good

- **The situation does the work.** With few words you can't describe much, so pick a situation where somebody clearly wants something, and it's clear what is in the way.
- **It's simple.** Say what happens, in order: who is here, what they want, what they do about it. A small, ordinary story that everyone can follow beats a clever one. The reader is working hard on the language already, and when a line is indirect, sarcastic or figurative they can't tell it from a line they misread. So people say what they mean, a fact is stated before anything depends on it, and a story needs no twist, no hidden meaning and no memorable last line.
- **Choices are decisions.** Each one is something a person would actually want to do here, with a consequence the reader could have half-guessed. A reader who misunderstood the scene should be likely to choose badly. That is the comprehension test; there is no other.
- **Choices can be told apart.** The grader has only the learner's sentence to go on, so no two choices in a scene should have overlapping meanings.
- **Choices are worth typing.** Short, useful sentences of about 3 to 8 words, that a learner at this level could produce.
- **Endings differ in meaning**, not just in good or bad luck. The reader should be able to say what happened in each, and why.
- **It sounds native.** If the limit forces an odd phrasing, change what is said, not how grammatical it is. Read every line as a native editor would.
- **It holds together on every path.** When two branches meet, the shared scene must be true for both. Never mention something the reader may not have seen.

Names of characters and places are free once listed in `names`, one word per entry. Don't use them to smuggle in vocabulary.

A story can also teach a few words outside the limit (up to four as a rule, six when natural phrasing needs them), shown with their English before it starts. One is usually `dice` (with `digo`): a story told in the present needs it for its dialogue tags until `me dice` is inside the limit, and `me dijo` there is a tense slip. Spend the others on the things the story is about (the dog, the ship, the ring) instead of writing around a thing nobody can name. List every form used: `"extra_words": [{"forms": ["perro", "perros"], "english": "dog"}]`. They work in typed answers too. The first form is the one shown, so the English must fit it, and it mustn't give away a twist.

## Starting from real sentences

`story_check sentences` prints every sentence in the course's corpus (films, books, Tatoeba) that already fits the limit, and `--beyond M` keeps only those that need more than M grams. Read a few hundred before you plot anything. They show what people really say with these words, which is a better guide than the word list to what a scene at this level can sound like. An overheard line often suggests a character, a lie or a whole scene.

Keep going back while you write: when a line comes out stiff, search the sentences for its key word and see how speakers put it. Everyday lines can be used as they are. Leave out anything recognizable from its film or book, and don't string found sentences together: each line still has to be what this person would say here.

## Shape

- 4 to 6 choices per playthrough, 2 or 3 options each, 3 to 5 endings, branches that rejoin where natural. No loops.
- Below 500 grams, everything shrinks: 3 to 5 choices, 3 or 4 endings, about 60 to 90 words a playthrough at 100 grams, 80 to 130 at 200, and 100 to 180 at 300. One situation, two or three people, one thing somebody wants. Mostly dialogue.
- Playthrough length: about 150 to 300 words at 500 grams, 250 to 450 at 1000, 300 to 600 from 2000 up. 600 words is three minutes, so more vocabulary buys a richer story and not a longer one.

## File

`stories/<language>/<slug>.json`

```json
{
  "language": "spa",
  "grams": 1000,
  "choice_grams": 1000,
  "title": "¿Quién es?",
  "title_english": "Who is it?",
  "genre": "horror",
  "names": ["Carmen"],
  "scenes": [
    {
      "id": "door",
      "text": ["—¿Quién es?", "—Soy yo."],
      "english": ["“Who is it?”", "“It's me.”"],
      "choices": [
        {"english": "Ask what he wants.", "answers": ["¿Qué quieres?"], "to": "wants"}
      ]
    }
  ]
}
```

The first scene is the start, and a scene with no choices is an ending. `text` has one paragraph or line of dialogue per entry, and `english` translates it entry by entry. `answers` are one to three natural ways to type the choice, each inside the choice limit.

## Checking

`story_check vocab` prints the allowed grams, most frequent first, with the senses that are inside the limit. Matching is by exact form: `haber visto` doesn't allow `he visto`, `el gato` doesn't allow `mi gato`, and a word that never has a line to itself can only be used inside its chunks. Use a word only in a sense listed for it; no senses listed means its ordinary ones. The checker can't see senses, so that part is on you.

`story_check check` lists every word outside the limit and every structural mistake. It is fast and offline, so write a scene or two, run it, and adjust as you go. It sees spelling only. `--lexide` then lists, with a `?`, words whose tagged lemma or part of speech is outside the limit. Many are tagger noise, but some are a familiar spelling used as a rarer word (`solo` for "alone" when only "only" is inside), so an editor should judge each one.

## Editing

A second reader who hasn't seen the writer's notes then walks every route for continuity and unnatural language. The checker can't see that a shared scene is false on one of its routes, and the writer usually doesn't either.

## Habits to avoid

A reader goes through many of these in a row. In the first 33 Spanish stories, these came back often enough to be noticed:

- someone at the door (27 stories), and something in someone's hand that is never named (21)
- a silent pause before every revelation: nobody speaks, he looks at the door, for a moment he says nothing
- an ending that repeats the opening line, or swaps the roles in it. It works every time and stops surprising by the fourth
- "how long have you known?" "Always", and people who burst into tears
- stations with a train about to leave, money piled on a table, three in the morning, ten years ago
- an epilogue that opens with "that was a year ago"
- being taken for someone else, and confessing to protect somebody
- poison in the coffee, and a rival who turns out to be on your side
- "too fast" (answering too fast, saying it too fast), "I already know", and tags like "I don't. He does."
- a last line that rests on "tomorrow"

Use one only where the story can't do without it. Check the names in the other stories too, and pick unused ones.

Once a set is done, list it in `<language>/ORDER.txt` in the order it should be read: by level, with similar stories kept apart.

Last, a test reader who has seen none of this plays the story as `TEST_READER.md` describes and lists every line they couldn't explain. A reviewer who judges quality excuses a confusing line, because they can work out what it must have meant; a reader who has to write down what each line tells them doesn't. Each line on their list gets rewritten to say it plainly.
