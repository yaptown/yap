# Making a language's stories

Three roles, each a different person: the **editor** plans and judges the whole set, a **writer** makes one level's stories, and a **test reader** plays one story knowing nothing about it. Keep them apart. A writer can't see their own holes, and a reader who has been told the plot can't either.

A full set is 51 stories: 3 each at 100, 150, 200, 250, 300, 400, 500, 750, 1000, 1250, 1500, 2000, 2500, 3000, 4000 and 5000 grams, with one or two extra where the level is rich in ideas (Spanish has 4 at 500, 1000 and 2000). From 1250 up, `choice_grams` is lower than `grams`, as in `spa/PREMISES.md`.

## The editor (one per language)

1. **Read** `PHILOSOPHY.md`, `WRITING.md`, `BEGINNER.md`, `spa/PREMISES.md`, `fra/PREMISES.md`, and play `spa/esta-carmen.json` and `fra/il-n-y-a-plus-de-soupe.json`.
2. **See what can be said.** Skim the word lists and a few hundred random sentences at 100, 200, 400, 1000 and 3000 grams in `../target/story_material/<language>/`.
3. **Write `<language>/NOTES.md`** if it isn't there: punctuation and dialogue style, register (who is polite to whom), which variety of the language, how to handle dialogue tags, and what the checker can't see. Look at `spa/NOTES.md` and `fra/NOTES.md`. Keep it under a page.
4. **Write `<language>/PREMISES.md`** for the whole set: slug (short, ASCII), level, choice level, genre, names, one-sentence premise. Premises from the Spanish and French tables have proven themselves, so borrow freely, and bring your own where your language or its everyday life suggests something better. Within the set, vary who it's about, where, what they want, and the feeling it leaves. Give every story its own names, each used once in the set.
5. **Start one writer per level** at most four running at once, lowest levels first. Launch each batch in one message with `run_in_background: false`, so their reports come back to you. If your turn ends while writers are running, you may not be woken up again. Prompt: "You're a writer. Follow the writer section of /data/coding/yap-stories/stories/PROCESS.md. Language: <code>. Level: <grams>. Stories: <slugs>. Scratch folder: <folder>." Add a level-specific tip only if you have one. Don't tell them about lines you worry about; whether they catch them is information.
6. **After the first level comes back, read its stories closely.** If something would repeat at every level (an odd register, a stiff habit, a gap in the notes), fix `NOTES.md` before the later writers start.
7. **Judge the whole set.** When all levels are in, read every story in order, as a learner would meet them. List repeated plots, openings, endings, jokes, props and stock lines. Send the ones that repeat back to their writers with what to change, and have those rechecked.
8. **Finish.** Write `<language>/ORDER.txt` (by level, similar stories apart). Run the checker on all of them.

Final message, brief: how many pass, plots in one line each, the three best and the three weakest stories and why, and what you'd want a native speaker to look at.

## The writer (one per level)

You own these stories from plot to finished.

1. **Read** `PHILOSOPHY.md`, `WRITING.md`, `<language>/NOTES.md`, and below 500 grams `BEGINNER.md`. Then your rows in `<language>/PREMISES.md`, and the finished Spanish stories nearest your level (`spa/ORDER.txt` is in level order). At least read `spa/esta-carmen.json` (500), which Andre called perfect.
2. **Listen.** Read `../target/story_material/<language>/vocab-<grams>.txt` and a few hundred random lines of `sentences-<grams>.txt`. Search the sentences whenever a line comes out stiff.
3. **Write natively.** A premise that exists in another language is shared on purpose. Write it fresh from what people say in yours, with your own names, details and turns. Never translate another language's story.
4. **Check** with `./target/debug/story_check check stories/<language>/<slug>.json` from the repo root. It must pass. A `?` line is advice: judge it. Don't rebuild the checker, and skip `--lexide`: it's slow, and mostly noise.
5. **Replay** every way into every scene yourself, and fix what you see.
6. **Test readers.** For each story, start one fresh subagent (one story each, all in one message, with `run_in_background: false`) with exactly this prompt: "Follow /data/coding/yap-stories/stories/TEST_READER.md for the story <absolute path>." Tell them nothing about the plot or your worries; what they don't know is the point.
7. **Fix** every real hole and every line they're right about. Skip pure taste. Replay every way into each scene you touched, because a fix often opens a hole next door.
8. **Second reader.** For each story where you changed more than wording, start one more fresh reader the same way, then fix what they find.
9. **Last look** as a native editor, then run the checker on all your stories.

Edit only your own story files and your scratch folder. Don't commit, and don't touch other languages' files.

Final message, brief. Per story: the plot in one sentence, words per route, names used, and anything still open, honestly. No scene-by-scene list of changes.
