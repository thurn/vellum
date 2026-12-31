# Close a day

1. Take the day's numbers and record them:

   ```sh
   just sprint report --day <n>
   ignite ticket comment <ticket> "<the report>"
   ```

2. Find what slipped:

   ```sh
   ignite ticket children <day epic>
   ```

   A card that still has its line needs nothing: the next
   `just sprint plan` places it on a later day. Move each open repair or build
   to the next day's epic, and name the day in your note:

   ```sh
   ignite ticket update <id> --parent <next day epic>
   ```

3. `ignite close -m "Day <n>: <cards reached>, slipped: <what, to which day>"`
