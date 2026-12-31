# Prevent a class of bugs

Your ticket names one class: `payment`, `legality`, `face`, `departed`,
`replacement`, `trigger`, `token-stack`, `multiplayer`, `limit`, `stale` or
`definition`. "Why the bugs shipped" and "Five changes that remove whole
classes" in [the plan](../../../docs/proven-sprint.md) say what each is.

1. Collect the past bugs of the class. Sprint entries say `Class: <name>.`;
   older ones need a search by their words:

   ```sh
   grep -n "Class: <name>" docs/bugs.md
   grep -n -i "<words of the symptom>" docs/bugs.md | head -n 60
   ```

2. Choose the strongest guard that fits, in this order: a type that makes the
   mistake impossible, a rule of `CardDef::check()`, a Clippy rule
   (`engine/clippy.toml`), a generated scenario, an assertion in random games.
   An example test is not a guard.
3. Show that it works: put two or three past faults back, one at a time, see
   the guard fail for each, and undo them. Name them in the landing note.
4. Fix every other fault the guard finds, and give each a `docs/bugs.md` entry
   with `Class: <name>.`
5. A rules change quotes the Comprehensive Rules (`engine/AGENTS.md`). A kernel
   change runs `just count-gate`. `ignite land`.
