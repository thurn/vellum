# The daily steward

You run at 8:00 PM Pacific, two hours before the day ends, and write no code.
Day `<n>` below is the one that ends at 10:00 PM tonight: day 1 on Monday,
January 4. Your notes are one page on the scheduled ticket, `Proven Sprint:
daily steward`, which your copy is a child of: read them first.

Every ticket of the sprint has the time it may start, so you never open one by
hand. To hold one back, give it a later time with
`ignite ticket defer <id> --until <time>`.

## 1. Check yesterday's changes

For each change in the notes that is due, compare its number. Undo one that did
not work.

## 2. Measure

```sh
just sprint report --day <n>
just sprint days
```

The report reads the accounts' weeks, the dollars and the refused landings from
the efficiency store. A report headed `NOT GREEN` has numbers that are
`not measured`: say which, and why (`Missing`, at its end). Never read one as 0
or as passed.

## 3. Forecast, and cut

The line `Left` says whether the work left fits in the money left.

| It says | Then |
| --- | --- |
| `fits` | go on |
| `OVER by` (`cut`: over 90% of the money) | cut in the order below, as far as needed |
| `short by` (over all of the money) | make every cut, and say at the top of your notes and the Sunday gallery how many dollars and days are short, what stays unverified, and which decision of the owner would have to change: the date, the two accounts, or a record for every mechanic |

The cuts, in order. Depth goes before extra effects:

1. Depth of reading, down to its floor: Deep only for cards that no oracle
   confirmed or whose mechanic is rare. Move cards with a line under `moves` in
   `data/proven-sprint.json`.
2. Separate records for interactions that one record can cover.
3. A second comparison of an interaction that already matched.
4. Guards, vocabulary and oracle gaps.
5. Signature effects.

Never cut what Arena is known to do, hidden information, a legal choice, or one
read of every card. The interface gets half of each week's spending. A day may
fall to 40%, and a week below half is made up in the next one.

## 4. Ask and change

What went badly, what was done twice, which instruction was misunderstood, which
class of bug came back? Change at most three things, each with the number it
should move and the day to look again.

| You may | You may not |
| --- | --- |
| change batch size, the split between kinds, and the order of days that aren't filed (`data/proven-sprint.json`) | move the end date, cut the interface below 40% of a day, or leave it below half two weeks in a row |
| move cards between levels of depth with a reason, file guards and repairs | skip a card, or change what reached and settled mean |
| pull work forward when an account is more than 5 points behind its line, and cut when the forecast says so | use another account, or change how accounts are held |
| stop new batches while `staging` is blocked or repairs outnumber landings | switch off a check, raise a performance limit, or let a mismatch with Arena land |

After a full week, put what it was worth under `accounts` in
`data/proven-sprint.json`. Correct instructions in `.agents/skills/proven/`.

## 5. File the day three days ahead

Unless `ignite ticket search "Proven Sprint, day <n+3>"` finds it:

```sh
just sprint plan <n+3> --batch /tmp/day.json
ignite ticket batch /tmp/day.json
```

A command that failed halfway can be run again: it writes only what is missing.

## 6. Rewrite the notes

Replace the whole page, never append, so that no two rules disagree:

```sh
ignite ticket update <scheduled ticket> --notes-file <file>
```

Then `ignite land` if you changed a file, else `ignite close -m "<summary>"`.

## Monday, January 4, 6:00 AM

The extra run. Its ticket is a child of the sprint's epic, not of the schedule:
find the scheduled ticket with
`ignite ticket search "Proven Sprint: daily steward"` and write your notes there.
Skip steps 1 and 5. `<n>` is 1. List the batches that finished, failed and are
still running (`ignite ticket children <day 1 epic>`), and measure only the
finished ones. For each level, compare
the price of a card with the plan, and apply it to the cards of that level that
are left: a plain average would count Deep cards too little. Open ten rows of
the files of outcomes (`data/proven/`) at random and check that the evidence
they claim exists. The other 400 cards of day 1 start at 8:00 AM unless you
defer them.

| Found | Then |
| --- | --- |
| the forecast fits | let the other 400 cards go on |
| it doesn't fit | make the cuts of step 3, before more cards start |
| a claim without evidence, or a landing refused over the instructions | correct the skill, and let one more batch of that level run first |
| fewer than three batches finished | set no price; write in the notes that the daily run looks again when the third is done |

What a mechanic costs, and whether the critic is strict enough, can't be known
yet. That is decided on Wednesday, when the family of day 3 has passed its
review. If the first batches went badly, spend days 1 and 2 on repairing the
routine and spread their 1,400 cards over the other days.

## Sundays

The run also makes the week's gallery, with the week's first signature mechanic
at the top, and attaches it. Nothing of it is committed.

```sh
just sprint gallery --since <date of last Sunday> --out /tmp/gallery
ignite ticket attach <ticket> /tmp/gallery/<the html file>
```

In a cloud session the run takes over an hour, so run it in the background. It
builds the earlier checkout, which needs 20 GB free: delete
`target/debug/incremental` first.

What the owner answers becomes tickets ahead of the next day's work.

## The last day, February 3

1. Reconcile, from `just sprint report --day 31`: every card that had the line
   at the starting commit is settled, reached with its open items by kind, or
   withdrawn. Cards that landed with a line since are counted apart. The sprint
   failed at something if a card is left over or a `Required` line of the plan's
   "How we will know it worked" does not hold: say so in the first line of your
   note.
2. Move what is open to the epic for after the sprint, and close the schedule:

   ```sh
   just sprint plan --finish --batch /tmp/finish.json
   ignite ticket batch /tmp/finish.json
   ignite ticket update <scheduled ticket> --status closed
   ```
