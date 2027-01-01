---
name: proven
description: Work a ticket of the Proven Sprint, the month that settles every provisional card. Holds the rules all its tickets share and the steps for each kind - design, vocabulary, build, family review, card batch, oracle gaps, scenario coverage, audit, guard, repair, close of a day and the daily steward. Use for any ticket with a label that starts with `sprint:`, and for a repair filed under the sprint.
---

# The Proven Sprint

The sprint takes the cards whose file has a `// Provisional` line and gives each
a usable interface, correct rules and the same spelling for the same idea.
[The plan](../../../docs/proven-sprint.md) gives the reasons; this skill has the
steps.

## Which file to read

Your ticket has one `sprint:` label. Read that file, and only that one.

| Label | Read |
| --- | --- |
| `sprint:design` | [design.md](design.md) |
| `sprint:vocabulary` | [vocabulary.md](vocabulary.md) |
| `sprint:build` | [build.md](build.md) |
| `sprint:review` | [review.md](review.md) |
| `sprint:cards` | [cards.md](cards.md) |
| `sprint:oracle`, `sprint:coverage`, `sprint:audit` | `oracle.md` beside this file |
| `sprint:guard` | [guard.md](guard.md) |
| `sprint:repair` | [repair.md](repair.md) |
| `sprint:close` | [close.md](close.md) |
| `sprint:steward` | [steward.md](steward.md) |

## Rules for every ticket

- Fix what is in your own files. File everything else as a repair under the
  same day (below). One cause is one ticket, however many cards show it.
- The interface comes before rules when both wait, and repairs come before new
  cards.
- A card for which `just card pairs "<name>"` prints a difference is not done.
- No ticket waits for a person. Make any choice the plan leaves open, and record
  it with `ignite ticket comment <ticket> "Chose ... because ..."`.
- When the work has taken twice its expected cost (the estimate that
  `ignite start` printed), land what works and file the rest. That never lands a
  mismatch with Arena, a lost choice, hidden information that shows, or a
  control that can't be reached.
- Where Arena asks, Vellum asks, except in the cases that exception 17 of
  `data/ui-conventions.json` names.
- Random games, all windows and long oracle runs belong to the nightly checks.
- Deliver with `ignite land -m "<note>"`, or `ignite close -m "<note>"` when
  there is nothing to land.

## Filing a repair

Your day's epic is the parent that `ignite ticket show <ticket>` names. Search
for the cause first, and add your case to an open ticket that has it
(`ignite comment <id> "..."`).

```sh
ignite ticket search "<words of the cause>"
ignite ticket create "<what a player sees>" --type bug --parent <day epic> \
  --labels sprint:repair,tier:light --priority <1 or 2> --estimate-minutes 45 \
  --independent --release --body-file <file> --acceptance "<what is true after>"
```

Use priority 1 for an interface fault and 2 for a rules fault. The body follows
`tools/src/vellum_tools/sprint/templates/repair.md`: the card, what a player
saw, what the rules or the design require, and how to reproduce it. Choose
`tier:high` only as [ticket-tiers.md](../../../docs/ticket-tiers.md) says.
