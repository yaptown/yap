# Writing the beginner stories (below 500 grams)

Read `PHILOSOPHY.md` before this.

These are for people who have just started the language. You know it like a native, and that is what this needs.

Read, in order:
1. `WRITING.md`: how the stories work. Take "It's simple" seriously. The person who asked for these said: "it's okay for these stories to be very simple. you don't have to show off".
2. `<language>/NOTES.md`: the conventions for your language.
3. `<language>/PREMISES.md`: your premises are the rows for your level.
4. Two finished stories: `spa/hay-sopa.json` (100 grams) and `fra/il-n-y-a-plus-de-soupe.json` (200 grams). Match their size and plainness, not their plots.
5. `../target/story_material/<language>/vocab-<grams>.txt`, all of it. Then a few hundred lines of `sentences-<grams>.txt`, picked at random, then search it whenever a line comes out stiff. This is the quickest way to feel what can be said.

Then write each story to `<language>/<slug>.json`. Generating the JSON from a small script in your scratch folder is easiest.

**What works at this size**
- Find the ten or fifteen things people can really say with these words first, and let the plot come from those. Put candidate lines through the checker in one batch before you build scenes. A premise is a starting point: bend it to what can be said.
- Matching is by exact form and by chunk. When a line fails, say something else. Never bend the language to fit.
- Spend the taught words (four at most) on what the story is about. With two speakers you often need no dialogue tags at all.
- The reader always knows who is speaking, who "he", "she" and "it" are, why someone wants what they want, and how anyone knows what they know.
- Something the narrator noticed hasn't been said aloud. If another person reacts to it, someone has to tell them first.
- When someone changes their mind, one line shows it.
- Every scene is true for every way into it. When a line only works on some routes in, give that route its own scene. After writing, play every route and read only what that route has said.
- The register between two people (familiar or polite) is right and constant.
- `english` is natural English, entry by entry, with curly quotes “ ”. A choice's English and each of its `answers` say the same thing, no more and no less.
- `answers` are what a learner would type; give the common variants when they fit the limit.
- Names: only the ones given to you.

Check with `./target/debug/story_check check stories/<language>/<slug>.json` from the repo root (don't rebuild it). Everything must pass. Edit or create only your own story files and your own scratch folder. Don't commit.

When all are written, read them once more as an editor who hates unnatural lines, and once as a slow beginner who takes every line at face value.

Final message: per story, the title, the plot in two sentences, the endings, words per route, and any line you're not sure about.
