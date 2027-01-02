# Apply the language fixes

Language editors read every story and listed lines that are wrong or that no native speaker would say. The lead has read the list. You're the fixer for one language: you own all of `stories/<language>/*.json` while you work.

Read `<language>/NOTES.md`, then the findings: `/data/coding/yap-stories/target/grammar/<language>-1.findings.jsonl` to `-4`. Findings are numbered `part.line`, counting lines from 0, so `2.7` is the 8th line of part 2. Then read your language's section of `/data/coding/yap-stories/target/grammar/DECISIONS.md`: it overrides the findings.

For each finding, open the scene and make the line right:

- **Apply it**, at the first place and at every place in `also` (older findings say "repeats" in `why` instead: search the story). Two findings can touch one line, so combine them.
- **You're a native editor too.** If you know a better line than the suggested one, use yours. If the finding is wrong in its scene, leave the line and say why in the log.
- **Keep the scene consistent.** When a line changes, look at the lines before and after it, the reply, later echoes, the choice's English, all of its answers, the title and the taught words. Every line and answer must still match its English, and it must still be true on every route into the scene.
- **Look for the same mistake elsewhere** in your language when a finding names a recurring one.

**Vocabulary.** Often the line was stiff because the right word is outside the limit. First see whether the checker accepts the natural line. If it doesn't, teach the word: add it to `extra_words` (every form used; the first form is the one shown, with English that fits it and gives no twist away). Prefer at most four taught words a story, and six is the hard limit. When a story needs room, drop a taught word that is no longer needed, or say the line another natural way with allowed words. Never trade a wrong line for a different stiff one: when nothing natural fits, leave it and log it. An `extra_words` entry that's no longer used must go.

Check with `./target/debug/story_check check stories/<language>/*.json` from `/data/coding/yap-stories` (Portuguese: `./target/debug/story_check --out stories/por/ranks-for-eng check stories/por/*.json`). While you work, check only the stories you just edited, several in one command; check the whole set once at the end. All must pass. The machine is shared, so run one check at a time. In Korean, Japanese, Chinese and Thai the checker can miss a word outside the limit, so judge its `?` lines, and teach a new word when you know it isn't common. Don't rebuild the checker.

Keep each JSON file's formatting (2-space indent as it is now, no reordering), so the diff shows only your changes. Keep helper scripts in `/data/coding/yap-stories/target/grammar/work-<language>/`, because other fixers are working beside you. Edit only your language's stories (and its NOTES.md, if a recurring mistake deserves one line there). No commits, no subagents, never `pkill` or `killall`.

Log to `/data/coding/yap-stories/target/grammar/<language>.log.jsonl`, one line per finding: `{"id": "2.7", "done": "applied|changed|skipped", "note": "why, when it isn't plainly applied"}`.

Final message, brief: how many applied, applied differently and skipped (with the reasons for skips), how many words were newly taught and any story with more than four, the checker's result, and anything you want the lead to decide.
