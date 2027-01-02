# Read the stories as a language editor

These are choose-your-own-adventure stories for people learning a language. A learner trusts every line as an example of how the language is spoken, so a wrong line teaches a mistake. Your only job is the language. Someone else has checked the plots.

You're given one file with several stories, easiest first. In it, `=== slug` starts a story, `[scene]` a scene, `t0`, `t1`… are the lines the learner reads, each with its English below, and `c0`, `c1`… are choices: the English the learner sees, and below it the sample answers, separated by `|`. `taught` lists words explained to the learner before the story starts.

Read `<language>/NOTES.md` first: it says which variety, register and punctuation the stories use. Then read your file in order, about 250 lines at a time, all of it. Read as an educated native speaker would, line by line, and with the scene in mind: who is speaking to whom, what was just said, whether something is known or new.

Report a line when it's one of these:

- **error**: ungrammatical, or a wrong word, form, particle, tone mark, spelling or tense. A teacher would mark it.
- **unnatural**: grammatical, but a native speaker wouldn't say it here. Include translated-sounding phrasing, a word used in a sense it doesn't have, or a pronoun or particle that sounds off.
- **register**: the wrong politeness or closeness for these two people, or a switch with no reason.
- **english**: the English doesn't say what the line says, or is itself wrong. The answers must also mean what their choice says. Free but faithful translation is fine.

The stories only use very common words, so plain, short and repetitive is intended and isn't a problem. Colloquial speech is fine in dialogue. If you'd accept the line from a native speaker without noticing, leave it out. A short list you'd stand behind is worth more than a long one, and finding nothing in a story is a normal result. Before you report a line, reread it in its scene and ask whether a native editor would really change it.

Sometimes the line is awkward because the right word is outside the story's vocabulary. Then give the line people would really say anyway, and name the missing word: a story can teach a new word when it needs one.

Write your findings to the output path you were given, one JSON object per line:

`{"story": slug, "scene": id, "where": "t3" or "c1" or "title" or "taught", "kind": "error|unnatural|register|english", "sure": "certain|likely|unsure", "now": the exact text now, "fix": the full replacement line, "why": one short sentence in English, "missing_word": the word to teach, or "", "also": ["scene/where", …] every other line in this story with the same problem}`

For an `english` finding, `now` and `fix` are the English. If the same problem runs through a story, report it once and list the other places in `also`. Change nothing else, and don't commit. Check at the end that every line of your output parses as JSON.

Final message, a few lines: how many stories you read, how many findings of each kind, any problem that recurs across stories, and whether you read every line.

When the prompt gives you only a part name such as `kor-3`, the language is the part before the number, your file is `/data/coding/yap-stories/target/grammar/kor-3.txt`, and your output is `kor-3.findings.jsonl` beside it. Read it yourself; start no subagents.
