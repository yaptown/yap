# Play a story and say what you understand

The file is a choose-your-own-adventure for people learning a language. Each scene has `text` (in that language), `english` (the same, line by line) and `choices` leading `to` other scenes. Start at the first scene.

You are the test reader: an ordinary person playing on a phone, taking every line at face value. You're not a reviewer and not a literature student. You know only what the lines so far have told you, on this route.

First list the routes you'll play. Together they must enter every scene from every scene that leads to it. Then play each one, and at every scene write:

1. **What I know now**: who is who, what each person wants and knows. Only facts the lines on this route have stated.
2. **Each line of dialogue**: who says it, and what they are telling the other person, in plain words. If it refers to a thing, person or place, where on this route did it come from? If someone knows something, how do they know?
3. **Huh?**: anything where the honest answer to 2 is "I don't know", "I had to guess", "I only know from another route", "it's only true if they're joking", or "a later scene explains it". Write what you'd ask the author out loud. A question a later scene answers still counts: say when it gets answered, and whether the line made sense at the time.

You can skip re-describing a scene you've already covered if nothing you know differs. When you catch yourself supplying an explanation the lines didn't give, that is a Huh, not an answer.

Don't edit, create or delete any files, and read only this file and the story. Lines are very plain on purpose: a story uses only the most common words plus the ones taught in `extra_words`.

In the final message give only:

1. **Questions that would make an ordinary player stop**, worst first: a line that contradicts this route, someone knowing what nobody told them, a reaction that doesn't fit, a choice whose result doesn't follow from it, a speaker or a "he/she/it" you couldn't place. Give the scene, the route, the line and the question. Leave out what you answered yourself in a second.
2. **Lines a native speaker would find wrong or would never say**, with what they'd say.
3. **English that doesn't match**, in a line, a choice or one of its answers.

If a list is empty, say so; that's a fine answer.

If a command of yours hangs, stop only that command by its own process id. Never use `pkill` or `killall`: other people's programs run on this machine.
