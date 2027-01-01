# Design a family

You settle everything that the builders must not decide: feel, timing, sound,
where the player clicks and what each prompt says. No ticket of the family may
have "work out the design" left in it.

1. List the family's mechanics: the ones your day owns that have no record yet
   (`just client mechanics`). A day owns what its epic names under "Mechanics
   that lead the day", and a theme that no other day owns. This prints them for
   day `<n>`:

   ```sh
   uv run --project tools python -c 'from vellum_tools.sprint import calendar as c
   d = c.days()[<n> - 1]
   print([m for m in d.mechanics + d.themes if c.owner(m) == d.number])'
   ```

   The day's cards carry other mechanics too. Each of those belongs to another
   day, so don't design it. The design of the everyday keywords has its list in
   its ticket.
2. **Evidence first**, for each interaction (each moment at which a player is
   asked something, or something visibly happens):

   ```sh
   just sprint evidence <mechanic>
   just video film <id> <mm:ss> --span 3 --fps 8   # then the arena-video skill
   ```

   A moment counts only when you looked at it frame by frame, and answers only
   for what it shows. Note its recording, start and end, seat, exact words and
   buttons, order of events, what is direct, what is only similar and what stays
   unknown. Spend at most 15 minutes of search on one, then record
   `evidence-missing` with the searches and take the closest known interaction.
   A failed search never becomes "no equivalent".
3. Decide each interaction by the first of these that says something ("Arena
   comes first" in [the plan](../../../docs/proven-sprint.md)): the owner's
   latest request naming the case; a numbered exception; what the recordings
   show Arena doing (wording, prompt, order, default, cancel, priority, arrows,
   motion); the closest moment a recording shows; and only where Arena has
   nothing of the kind, a new design for a Signature mechanic, or Vellum's
   existing prompts and motions for the others. A better design that contradicts
   Arena is not built: put `arena-idea: <text>` in your note.
4. Give each mechanic a level: **signature** (its own prompt, animation, light,
   particles and sound), **family** (the family's animation and prompt, with its
   own icon, color and sound) or **quiet** (an icon and a short reaction). About
   60 of all mechanics are signature.
5. Write each record in the format of [build.md](build.md), with every choice
   made. The builder lands the file, because its `shown` recording doesn't exist
   yet.
6. Add all the family's entries to `data/ui-conventions.json` at once ("Not seen
   in Arena", or settled as the `arena-video` skill allows), run
   `just conventions` and land both.
7. File the builds, one to three mechanics each, and one review. Each build body
   follows `tools/src/vellum_tools/sprint/templates/build.md` and holds the
   records, the files to edit and the card that shows each mechanic. **Two
   builds that edit the same file get a dependency.**

   ```sh
   ignite ticket create "Build <mechanics>" --parent <day epic> --release \
     --labels sprint:build,tier:light,design:principles --deps <your ticket> \
     --estimate-minutes 90 --body-file <file> --acceptance "<moments that work>"
   ignite ticket create "Review <family>" --parent <day epic> --release \
     --labels sprint:review,tier:high,operator-tier,design:critic \
     --deps <build,build> --estimate-minutes 60 --body-file <file> \
     --acceptance "<the note ends with the review line>"
   ```

   The review's body follows `templates/review.md` and quotes the owner: "with
   Opus used only for design of novel UI interactions or complex rules engine
   modifications".
8. Give each build and the review the start time that your ticket prints. Then
   make the day's close wait for the review
   (`ignite ticket children <day epic>` names the close). The design of the
   everyday keywords files under the epic for shared work, which has no close.

   ```sh
   ignite ticket defer <id> --until <time>   # each build and the review
   ignite ticket dep add <close> <review>
   ```

9. `ignite land`, or `ignite close` when you changed no file.
