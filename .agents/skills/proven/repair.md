# Repair

1. Reproduce what your ticket describes before you change anything: a scenario
   for a rules fault, a spec moment or story for an interface fault.
2. Fix the cause.
3. Answer four questions, on the ticket:
   1. Which class is it: `payment`, `legality`, `face`, `departed`,
      `replacement`, `trigger`, `token-stack`, `multiplayer`, `limit`, `stale`
      or `definition`? An interface fault has none; say so.
   2. Which existing check looked at this code, and why did it pass?
   3. Which other cards or code can have the same fault? Search
      (`just code uses <name>`) and fix those too.
   4. What now stops the class: a type, a rule of the card check, a lint, a
      generated scenario or an assertion? If only an example test was possible,
      why?

   ```sh
   ignite ticket comment <ticket> "Class: <name>. Check: ... Others: ... Guard: ..."
   ```

4. For a rules or multiplayer link bug, add the entry to `docs/bugs.md`, with
   the guard and `Class: <name>.`
5. If this is the sprint's third bug of its class
   (`grep -c "Class: <name>\." docs/bugs.md`), file a guard over the whole class
   unless `ignite ticket search "guard <name>"` finds one:

   ```sh
   ignite ticket create "Guard the <name> class" --parent <day epic> --release \
     --labels sprint:guard,tier:high,operator-tier --priority 1 --independent \
     --estimate-minutes 90 --body-file <file> \
     --acceptance "The past bugs of the class would fail the guard."
   ```

   The body follows `tools/src/vellum_tools/sprint/templates/guard.md` and
   quotes the owner: "with Opus used only for design of novel UI interactions or
   complex rules engine modifications".
6. A repair that settles something for a card measures it again before it lands:
   `just set check "<card>"`, then `just sprint record "<card>"`, with
   `--open <ticket> "<card>"` for each ticket that still holds something of it.
   The row keeps no ticket that you don't name.
7. `ignite land`.
