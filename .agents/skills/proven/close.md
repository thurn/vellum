# Close a day

1. Take the day's numbers and record them:

   ```sh
   just sprint report --day <n>
   ignite ticket comment <ticket> "<the report>"
   ```

   Record a report headed `NOT GREEN` as it is, with what it did not measure.

2. Find what slipped:

   ```sh
   ignite ticket children <day epic>
   ```

   A card that still has its line needs nothing: the next
   `just sprint plan` places it on a later day. A card that lost its line must
   have a row in `data/proven/day-<nn>/`; for one without, run
   `just set check "<card>"`, then
   `just sprint record "<card>" --day <n> --batch <m> --level <level>` with its
   batch and level, and land the row. Move each open repair or
   build to the next day's epic, and name the day in your note:

   ```sh
   ignite ticket update <id> --parent <next day epic>
   ```

3. `ignite close -m "Day <n>: <cards reached>, slipped: <what, to which day>"`,
   or `ignite land` with the same note when you landed a row.
