# Review a family

All the family's builds have landed and each was judged alone. You look at films
from `staging` for what no single build can show:

- two mechanics that look alike;
- effects that pile up;
- a prompt that changed for cards outside the family.

1. Film the family in your tree, as step 1 of "Judge before you land" in
   [build.md](build.md) says. The records say which moments show each mechanic
   (`shown`). Add boards where several mechanics of the family act at once, and
   one card outside the family for each prompt the builds changed.
2. Start one new subagent with the Agent tool (`model: "opus"`,
   `run_in_background: false`). Give it the folder of films and the three points
   above, and no code, ticket or intent. Ask for each fault with its file.
3. File each fault as a repair ([SKILL.md](SKILL.md)) with its words. Arena's
   wording, prompts and order are never a fault. Fix nothing here.
4. End the landing or closing note with `review: <family>: <n> faults`.
