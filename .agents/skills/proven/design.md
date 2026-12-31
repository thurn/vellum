# Design a family

You settle everything that the builders must not decide: feel, timing, sound,
where the player clicks and what each prompt says. No ticket of the family may
have "work out the design" left in it.

1. List the family's mechanics. They are the ones your day's epic names, plus
   those of its cards that have no record yet:

   ```sh
   just sprint days
   just client mechanics        # mechanics without a record, by level and day
   ```

2. Find what Arena does, cheapest first:

   ```sh
   ignite ticket search "<mechanic> Arena"   # closed tickets give recording and second
   just video find <id> "<words on screen>"  # then the arena-video skill
   just video film <id> <mm:ss> --span 3 --fps 8
   ```

3. Give each mechanic a level: **signature** (an event in itself, with its own
   prompt, animation, light, particles and sound), **family** (shares the
   family's animation and prompt, with its own icon, color and sound) or
   **quiet** (an icon and a short reaction). About 60 of all mechanics are
   signature.
4. Write each mechanic's record in the format of [build.md](build.md), with
   every choice made. The builder lands the file, because its `shown` recording
   does not exist yet.
5. Where Arena shows a flow, keep its flow, order and wording. Added sound,
   light or shortcuts are fine. Where Arena shows nothing, decide, add the entry
   under "Not seen in Arena" in `data/ui-conventions.json`, run
   `just conventions` and land both. If a better design would contradict Arena,
   design Arena's way and put a line `arena-idea: <text>` in your landing note.
6. File the build tickets, one to three mechanics each. Give two builds that
   edit the same file a dependency between them. Each body follows
   `tools/src/vellum_tools/sprint/templates/build.md` and holds the records, the
   files to edit and the card that shows each mechanic.

   ```sh
   ignite ticket create "Build <mechanics>" --parent <day epic> --release \
     --labels sprint:build,tier:light,design:principles --deps <your ticket> \
     --estimate-minutes 90 --body-file <file> --acceptance "<moments that work>"
   ```

7. File one judge ticket that depends on all the builds, with the body from
   `templates/judge.md` and this line of the owner in it: "with Opus used only
   for design of novel UI interactions or complex rules engine modifications".

   ```sh
   ignite ticket create "Judge <family>" --parent <day epic> --release \
     --labels sprint:judge,tier:high,operator-tier,design:critic --deps <build,build> \
     --estimate-minutes 60 --body-file <file> --acceptance "<a score line each>"
   ```

   The day's close waits for the judge. `ignite ticket children <day epic>`
   names the close.

   ```sh
   ignite ticket dep add <close> <judge>
   ```

8. `ignite land`, or `ignite close` when you changed no file.
