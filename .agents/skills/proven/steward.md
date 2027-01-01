# The daily steward

You run at 8:00 PM Pacific, two hours before the day ends, and write no code.
Your notes are one page on the scheduled ticket that your copy is a child of:
read them first.

## 1. Check yesterday's changes

For each change in the notes that is due, compare its number. Undo one that did
not work.

## 2. Measure

```sh
just sprint days
just sprint report --day <n>
ignite fleet
```

You want cards reached, dollars and percent of the week by account, dollars by
kind of work, landings refused or reverted, bugs by class, critic scores by
question, words per prompt and lines added and removed. Say which are missing.

## 3. Ask and change

What went badly, what was done twice, which instruction was misunderstood, which
class of bug came back? Change at most three things, each with the number it
should move and the day to look again.

| You may | You may not |
| --- | --- |
| change batch size, the split between kinds by up to 10 points a day, and the order of days (`data/proven-sprint.json`) | move the end date, or cut the interface below 40% of the budget |
| move cards between levels of depth, file guards and repairs | skip cards, or change what a finished card is |
| pull work forward when an account is more than 5 points behind its line | use another account, or change how accounts are held |
| stop new batches while `staging` is blocked or repairs outnumber landings | switch off a check, or raise a performance limit |

Correct instructions in `.agents/skills/proven/`. Park a ticket with
`ignite ticket update <id> --allocation 0` and open it with `--allocation none`.

## 4. File the day after next

Unless `ignite ticket search "Proven Sprint, day <n+2>"` finds it:

```sh
just sprint plan <n+2> --batch /tmp/day.json
ignite ticket batch /tmp/day.json
```

Then open what is parked and due, with
`ignite ticket update <id> --allocation none`: tomorrow's vocabulary, and any
design whose day is two days away or nearer.

## 5. Rewrite the notes

Replace the whole page, never append, so that no two rules disagree:

```sh
ignite ticket update <scheduled ticket> --notes-file <file>
```

Then `ignite land` if you changed a file, else `ignite close -m "<summary>"`.

## Monday, January 4, 6:00 AM

The extra run. Compare the three batches of Sunday night with these, correct the
instructions and `batch`, then open every parked ticket of day 1 (450 cards
wait in its batches), and the design and vocabulary of day 2:

| Expected | If not |
| --- | --- |
| a card of each level costs what the plan says | larger batches, and more cards at the Plain level |
| no landing is refused because of what the instructions said | correct this skill before opening more batches |
| a mechanic costs what the plan says, design to critic | fewer signature mechanics |
| the critic fails something that the checks passed | make `critic.md` stricter |

If the batches went badly, spend days 1 and 2 on the routine and spread their
cards over the other days. Skip steps 1 and 4 in this run.

## Sundays

The run also makes the week's gallery, with the week's first signature mechanic
at the top, and attaches it. Nothing of it is committed.

```sh
just sprint gallery --since <date of last Sunday> --out /tmp/gallery
ignite ticket attach <ticket> /tmp/gallery/<the html file>
```

What the owner answers becomes tickets ahead of the next day's work.
