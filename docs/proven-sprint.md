# The Proven Sprint

The Proven Sprint raises the quality of every card that landed provisionally. It
runs for 31 days, from Sunday, January 3, 2027 at 10:00 PM to Wednesday,
February 3, 2027 at 10:00 PM, and takes about 1,000 cards a day in groups that
share mechanics, after two smaller days at the start. On the last day no card
file has a `// Provisional` line.

The work has three aims, in this order:

1. **An interface that plays like MTG Arena, and is beautiful and usable.**
   Whether an interaction does what Arena does is the first test of its quality.
   Polish is the second, and can't make up for the first. Experience so far says
   that the interface is ten times harder than correct rules, so it gets half of
   the budget.
2. **Correct rules**, and for every bug an answer to "why did this ship, and
   what stops the next one like it?"
3. **Less code**, because the same idea is written one way and reads like the
   card.

Speed is not an aim. The sprint only must not make the engine, the AI or the
client slower.

This plan replaces the "Proven" epics that were filed set by set. No ticket of
the sprint is filed yet. [Tickets](#tickets) describes how they will be filed.

The plan was reviewed from outside on the evening of December 31. The review
found that it could call the sprint a success without evidence, that it had lost
the Arena research of the old epics, and that its two cost limits together
allowed more than the budget holds. This version answers that review. The tools
and the worker instructions still follow the earlier version, and
[Changes before the launch](#changes-before-the-launch) lists what each of them
needs.

## Decisions by the owner

These were settled on December 31, 2026.

| Question                                                 | Decision                                                                                                                        |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| What gives when a day's budget is too small?             | Depth, by risk, before extra effects and sounds. The end date, the daily budget and the card count stay fixed                   |
| When does a card lose its `// Provisional` line?         | When the sprint has reached it. Problems that remain are tickets                                                                |
| Who works on it?                                         | Only `claude-b` and `claude-c`, only in cloud sessions, and those two accounts do nothing else                                  |
| Which models?                                            | Sonnet 5.6 by default. Opus 5.6 for the design of new interactions, for complex engine changes and for the critic               |
| Who judges whether a design is good before it lands?     | A fresh Opus session that sees only films and pictures                                                                          |
| May the interface differ from MTG Arena?                 | Freely where Arena shows nothing, and by adding effects that keep Arena's flow. Contradicting Arena still needs the owner's yes |
| Which choices may Vellum make silently?                  | Only those where nothing is lost. Any real trade-off shows a prompt with the best choice selected                               |
| What if Arena asks a question whose answer can't matter? | Vellum may answer it, where nothing is lost. Exception 17 in `data/ui-conventions.json` names each case                         |
| Who adds the missing Arena recordings?                   | Another account, on a Mac, outside the sprint: about 16, the first by Tuesday, January 5, and five by Friday, January 8         |
| Where do sounds and effects come from?                   | Visuals are built in code. Sounds come from CC0 (public domain) packs                                                           |
| In what order are the mechanics done?                    | Shared pieces first, then a mix of widespread and rare mechanics each day                                                       |
| How does the owner follow the work?                      | A gallery every Sunday. Nothing waits for his answer                                                                            |
| What is tried before the start?                          | Nothing. The tools and infrastructure are built this week, and the first days of the sprint take the place of a trial           |
| What happens to the specific bugs the old epics found?   | All 311 were kept, taken out of the epics, labelled `proven-bug` and released to the other accounts                             |

## What the sprint can claim on February 3

The owner decided that a card loses its `// Provisional` line when the sprint
has reached it, and that what is left becomes tickets. So the line says that a
card was read. It doesn't say that the card is right. The sprint keeps two
counts and never reports one without the other:

- **Reached**: the card was read at its level, its line is gone, and everything
  that is left has a ticket.
- **Settled**: the card is reached, and nothing is left.

What is left can't be worked out later, because the line that holds it is
deleted. Each batch therefore lands a small file,
`data/proven/day-<nn>/batch-<nn>.tsv`, with a row for each card. A file for each
batch keeps parallel batches from editing the same list.

| Column      | Says                                                                                               |
| ----------- | -------------------------------------------------------------------------------------------------- |
| `read`      | the level at which the card was read                                                               |
| `scenarios` | enough, or the mistakes they would miss                                                            |
| `rulings`   | all in the ledger, or how many are missing                                                         |
| `oracle`    | confirmed by XMage or Forge, partly, or not at all                                                 |
| `pairs`     | how many [paired games](#token-stacks) ended alike, or that none could be played, or what differed |
| `open`      | the tickets that hold what is left                                                                 |

Each open item has a reason, a case that reproduces it, a ticket (or one shared
ticket for a common cause) and the condition under which it goes away. A card
has one row in all these files. When a batch is retried, a card moves to another
day, or a repair settles something, the tool measures the card again and
rewrites its row where it stands.

Whether the interface of a card was reviewed isn't in the file. The report works
it out from the records of the card's mechanics, so a record that lands late
needs no change to any batch's file. Until then the card counts as "interface
pending".

The sprint's epic closes on a reconciliation, and not on a count of lines. It
starts from the commit at which the sprint was filed and accounts for every card
that had the line then: settled, reached with its open items by kind, or
withdrawn. Cards that landed with a line after that commit are counted apart.

"Passed" needs a measurement. Today `just sprint report` already prints "passed"
for "no landing is refused because of the instructions" on a day without
landings. A line with no data must say "not measured", and a report with such a
line can't be green.

## Where things stand

Measured on December 31, 2026.

- 30,588 of the 31,670 card files have a `// Provisional` line. The words on it
  say what the card owes, and most cards owe several things:

  | Word         |  Cards | Meaning                                                 |
  | ------------ | -----: | ------------------------------------------------------- |
  | `ui`         | 30,066 | nobody has looked at the card in play from both seats   |
  | `rulings`    | 26,292 | an official ruling has no entry in the ledger           |
  | `unread`     | 14,986 | a tool wrote the definition and nobody has read it      |
  | `proof`      | 11,960 | the card's scenarios would miss some mistakes           |
  | `oracle-gap` |  1,171 | neither XMage nor Forge confirmed some of its scenarios |
  | `no-oracle`  |    325 | neither XMage nor Forge confirmed any of them           |

- Magic's catalogs (`data/catalogs.json`) list 378 mechanics: 224 keyword
  abilities, 80 keyword actions and 74 ability words. About 338 of them occur in
  Vellum's card data. 51 occur on 100 or more provisional cards, and 232 on
  fewer than 30.

- The client has 21 ability icons, 20 designation marks, 8 captions for special
  ways to use a card, 55 effect looks and about 13 mechanics with an animation
  of their own. `data/client/mechanics-missing.txt` lists the 337 mechanics
  without a record of their presentation. Crew and earthbend have one.

- `docs/bugs.md` holds 1,570 bugs. [Rules correctness](#rules-correctness) says
  what they have in common.

## Budget

Both accounts are paid by the week. Ignite reports how much of the week each has
used, and comparing that with what the same days cost at API prices gives each
account a size. These are estimates: the mix of models, the cache and sessions
still running at the cutoff all move them.

| Account    | Week starts         | A week's worth | How it was measured                                                       | Share of each day | Sessions at once |
| ---------- | ------------------- | -------------: | ------------------------------------------------------------------------- | ----------------: | ---------------: |
| `claude-b` | Sunday at 10:00 PM  |         $2,400 | one full week, used up at about $2,490                                    |              $340 |               28 |
| `claude-c` | Thursday at 7:00 AM |         $1,200 | two short spans that suggest $1,090 and $1,260. This is the weaker number |              $170 |               10 |

`claude-c` has little left before its reset on Thursday, January 7 at 7:00 AM,
so days 1 to 3 are planned on `claude-b` alone. That gives 3 × $340 + 28 × $510,
or **$15,300** for the sprint. If `claude-c` turns out much smaller, and a day
has $400 in place of $510, it is $12,220.

### What the money buys

One tenth is held back, because every price below is a guess until the first
days are measured. The reserve is spent on what the forecast got wrong, and not
on new plans.

| Work                        | Dollars | What it has to cover                                   | Price to plan with                       |
| --------------------------- | ------: | ------------------------------------------------------ | ---------------------------------------- |
| Interface                   |   6,900 | about 290 records for the 337 mechanics that have none | **$23.80 a record**, everything included |
| Reading and settling cards  |   3,420 | 30,588 cards in about 670 batches                      | **$0.11 a card**, over all three levels  |
| Rules, vocabulary, planning |   3,450 | see below                                              |                                          |
| Reserve                     |   1,530 | errors of the forecast                                 |                                          |
| **Together**                |  15,300 |                                                        |                                          |

| Interface                                                 | Number |  Each | Dollars |
| --------------------------------------------------------- | -----: | ----: | ------: |
| Design a family, with its Arena evidence (Opus)           |     30 |   $50 |   1,500 |
| A Signature record: build, films, critic, parity, repairs |     60 |   $38 |   2,280 |
| A Family record, the same                                 |    130 |   $16 |   2,080 |
| A Quiet record, the same                                  |    100 | $5.50 |     550 |
| Review a whole family after its builds landed (Opus)      |     30 |   $12 |     360 |
| Galleries, the critic's calibration, shared conventions   |        |       |     130 |

| Cards                     | Batches | Each batch | Dollars |
| ------------------------- | ------: | ---------: | ------: |
| Deep, 25 cards to a batch |     259 |      $6.00 |   1,554 |
| Standard, 50 cards        |     330 |      $5.00 |   1,650 |
| Plain, 100 cards          |      77 |      $2.80 |     216 |

| Rules, vocabulary, planning                   | Dollars |
| --------------------------------------------- | ------: |
| One spelling for each idea, 31 tickets at $25 |     775 |
| Guards over a class of bugs, 10 at $40 (Opus) |     400 |
| Oracle gaps and scenario coverage, $20 a day  |     620 |
| Repairs of rules faults, $35 a day            |   1,085 |
| Steward, closing a day, the weekly page       |     570 |

A record is counted once. Nine kinds of landwalk share one record, and so do
eleven kinds of landcycling, which is how 337 names become about 290. A repair
of an interface belongs to the price of its record, and is not in the line for
repairs.

These prices are targets that fit the money. None was measured on this kind of
work. The nearest facts are 23 setup tickets on Sonnet, which cost $1.85 on
average and $4.99 at most, and they wrote tools and read no cards. An error of
$1 in the price of a record is $290 over the sprint. The same error in a Deep
batch is $259, and in a Standard batch $330.

**The smallest sprint that is still worth having costs about $10,500** at these
prices: every card read, Deep only for cards that no oracle confirmed or whose
mechanic is rare, 30 Signature records in place of 60, and half the money for
vocabulary, guards and oracle gaps. It fits even in $12,220, with a tenth held
back. Fleet machines' computing, the indexing of recordings on a Mac and the
owner's time are not in any of these numbers.

### The forecast

The earlier plan had two limits, $0.15 a card and $25 a mechanic. Both could
pass while the sprint cost $17,350, or $2,050 more than it has. They are
replaced by one question, which the daily report answers: **does the work that
is left fit in the money that is left?**

- **The money that is left** is worked out for each account: the days to its
  reset and the weeks after it, its stop percentage, its hold on the 5-hour
  window, and what running sessions have already used.
- **The work that is left** is each card batch by level, each record by level,
  each family that is not designed, each open repair and each shared ticket,
  counted once, at the price of its kind. After three finished units of a kind,
  their average replaces the planned price. A family's price counts only when
  its review is done, with everything that was spent on it on any day.
- Money that no ticket accounts for is shown, and added to the work that is left
  at the same share.

| The work that is left costs    | Then                                                                                                                                                                                                                                                     |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| up to 90% of the money left    | go on                                                                                                                                                                                                                                                    |
| 90% to 100%                    | cut in this order, as far as needed: depth of reading, down to its floor; separate records for interactions that one record can cover; a second comparison of an interaction that already matched; guards, vocabulary and oracle gaps; Signature effects |
| more than 100%, after all cuts | say so at the top of the report and the Sunday gallery, in dollars, in days and in what stays unverified, and name the decision of the owner that would have to change: the date, the two accounts, or a record for every mechanic                       |

`just sprint report` works this out from the efficiency store, which holds each
account's weekly reading and the dollars of each cloud request, so that it also
runs in a cloud session. Each account's week and stop percentage are in
`data/proven-sprint.json`: the steward puts a measured week there. A reading
older than two hours is `not measured`, and the money left still counts what it
says was used. Without a reading of an account there is no forecast. A record
has no level until it lands, so its $23.80 rises and falls with what the
finished records cost against their planned prices.

These are never cut: what Arena is known to do, hidden information, a legal
choice, and one read of every card. A lower count of removed lines never makes
the forecast look better, because the forecast counts cards and not lines.

The interface gets half of what each week spends. On a single day it may fall to
40%, when builds wait for a design. A week that ends below half is made up in
the next one. The steward reads the forecast every day, and decides on it after
the first family has passed its review, after `claude-c`'s first reset on
January 7, and at each Sunday gallery.

### Spending evenly

Each account should spend about 14% of its week each day, spread over the day.
This week `claude-b` was used up about 17 hours after its reset, at 3:10 PM on
December 28.

Ignite can now pace an account. With the **pace** setting it draws an even line
from 0% at the start of the account's week to its stop percentage at the end,
and gives the account no new ticket while its use is more than 3 points above
that line. Work then spreads over the day by itself, both reset times are
respected, and nobody has to edit a number each morning. `claude-c` also keeps
its stop at 85% of its 5-hour window.

When an account falls more than 5 points behind the line, the daily review pulls
work forward from the next day. Unused quota is lost at the reset.

### Reserving the two accounts

Until Sunday both accounts take any work that no other provider can take. Two
parts then keep the sprint and everything else apart:

- **The sprint stays on these accounts.** Ignite can do this today. The sprint's
  epic carries `machine:cloud` and a `no-provider:` label for each of `claude`,
  `claude-api`, `codex`, `agy-claude` and `agy-gemini`. Every ticket under it
  inherits them. A `provider:` label can't name two accounts, because only the
  first one on a ticket counts. One ordinary setup ticket carried the whole set
  and ran in a cloud session on `claude-c`.
- **Everything else stays off them.** A provider setting of Ignite names a
  label, `sprint:proven`, and refuses any ticket that neither has nor inherits
  it. A regression that Ignite traces to a landing of the sprint gets the label
  too, so that the sprint pays for its own repairs.

The setting is in the hub that runs, and the owner switches it on, with the pace
of both accounts, on Sunday evening. From then on neither account takes any
other ticket, including what is left of the setup:

```sh
git -C ~/vellum pull --ff-only
ignite fleet provider claude-b --reserve-for sprint:proven --pace on --stop-percent 99
ignite fleet provider claude-c --reserve-for sprint:proven --pace on --stop-percent 97 --five-hour-stop-percent 85
ignite fleet    # both accounts show the reservation, the pace and the stops
```

Then, at 8:00 PM, in the main checkout:

```sh
just sprint plan --start --batch /tmp/sprint-start.json
ignite ticket batch /tmp/sprint-start.json
```

The account limits of cloud sessions, 28 and 10, are set already. If the
reservation fails, both accounts go to share 0, so that they take only tickets
that name them:

```sh
ignite fleet provider claude-b --share 0
ignite fleet provider claude-c --share 0
just sprint plan --start --pin-accounts --batch /tmp/sprint-start.json
ignite ticket batch /tmp/sprint-start.json
```

`--pin-accounts` names an account on each ticket that it files, two for
`claude-b` to one for `claude-c`. Tickets filed later, such as builds, repairs
and new days, get a `provider:` label by hand.

## Calendar

A card belongs to the day of its **rarest** mechanic among those that a day
names. Haste occurs on 1,288 provisional cards and says little about any of
them, so a card with morph and haste goes with morph. The other cards fill each
day up to its size. They are chosen to fit the day's themes: cards that destroy
things go with targeting, and cards that make tokens go with token stacks. A
card whose day is past or full fills a later day, and what fits no day is shared
among all the days that are left.

A day runs from 10:00 PM to 10:00 PM Pacific. Day 1 ends on the evening of
Monday, January 4. `data/proven-sprint.json` holds the calendar, and
`just sprint days` prints it with today's counts. It assigns all 30,588 cards.
`just sprint plan` (see [Setup](#setup-before-sunday)) makes the exact lists,
and the daily review may swap days.

| Day | Ends   | Family                               | Mechanics that lead the day                                              | Cards that carry them | Cards |
| --: | ------ | ------------------------------------ | ------------------------------------------------------------------------ | --------------------: | ----: |
|   1 | Jan 4  | Creatures at large                   | defender, and creatures with no leading mechanic                         |                   217 |   600 |
|   2 | Jan 5  | Everyday combat                      | first strike, double strike, vigilance, menace, deathtouch, ascend       |                    24 |   800 |
|   3 | Jan 6  | Acting on the card                   | morph, disguise, manifest, suspend, foretell, plot, level up, the Licids |                   478 | 1,007 |
|   4 | Jan 7  | "Why can't I?"                       | hexproof, protection, ward, shroud, split second, cards that say "can't" |                   393 | 1,007 |
|   5 | Jan 8  | Targets and removal                  | fight, strive, heroic, valiant, radiance, then "destroy"                 |                   229 | 1,007 |
|   6 | Jan 9  | Optional choices                     | extort, exploit, soulbond, imprint, champion, then "sacrifice"           |                   147 | 1,007 |
|   7 | Jan 10 | Stacks of tokens                     | populate, squad, embalm, encore, myriad, fabricate, Roles                |                   211 | 1,007 |
|   8 | Jan 11 | Dungeons, Attractions and commanders | venture, Attractions, stickers, Backgrounds, partner, lieutenant         |                   317 | 1,007 |
|   9 | Jan 12 | Counters                             | proliferate, adapt, monstrosity, persist, undying, modular, graft        |                   422 | 1,007 |
|  10 | Jan 13 | Attack rewards                       | exalted, battle cry, melee, annihilator, raid, boast, exert, mentor      |                   304 | 1,007 |
|  11 | Jan 14 | Evasion                              | fear, shadow, landwalk, flanking, bushido, banding, then flying          |                   232 | 1,007 |
|  12 | Jan 15 | Poison and shrinking                 | infect, toxic, wither, corrupted, blight, then lifelink and reach        |                   125 | 1,007 |
|  13 | Jan 16 | Equipment and Auras                  | equip, bestow, reconfigure, living weapon, umbra armor                   |                   569 | 1,007 |
|  14 | Jan 17 | Vehicles, Mounts and Spacecraft      | crew, saddle, station, exhaust, max speed, prototype                     |                   332 | 1,007 |
|  15 | Jan 18 | Treasure, Food and Clues             | treasure, food, investigate, incubate, amass, bargain                    |                   697 | 1,007 |
|  16 | Jan 19 | Casting from the graveyard           | flashback, escape, disturb, unearth, aftermath, dredge, scavenge         |                   431 | 1,007 |
|  17 | Jan 20 | What the graveyard counts            | threshold, delirium, descend, morbid, mill, delve, revolt                |                   745 | 1,006 |
|  18 | Jan 21 | Paying more                          | kicker, buyback, overload, spree, replicate, casualty, gift, splice      |                   476 | 1,006 |
|  19 | Jan 22 | Paying differently                   | convoke, improvise, affinity, evoke, dash, emerge, ninjutsu, converge    |                   535 | 1,006 |
|  20 | Jan 23 | Free and repeated spells             | cascade, discover, storm, rebound, madness, miracle, prowess, magecraft  |                   374 | 1,006 |
|  21 | Jan 24 | Library work                         | scry, surveil, clash, explore, learn, connive                            |                   689 | 1,006 |
|  22 | Jan 25 | Two faces and Sagas                  | transform, day and night, meld, craft, prepared, mutate                  |                   414 | 1,006 |
|  23 | Jan 26 | Cycling and the hand                 | cycling and its variants, channel, transmute, forecast, bloodrush        |                   447 | 1,006 |
|  24 | Jan 27 | Time on the battlefield              | cumulative upkeep, echo, fading, vanishing, phasing, regenerate          |                   390 | 1,006 |
|  25 | Jan 28 | Lands                                | landfall, domain, awaken, earthbend                                      |                   270 | 1,006 |
|  26 | Jan 29 | Votes and politics                   | goad, votes, tempting offer, join forces, parley, detain                 |                   164 | 1,006 |
|  27 | Jan 30 | Bending and guest worlds             | airbend, waterbend, firebending, warp, web-slinging, power-up            |                   202 | 1,006 |
|  28 | Jan 31 | Counting the board                   | metalcraft, constellation, coven, enrage, behold, changeling             |                   272 | 1,006 |
|  29 | Feb 1  | Surprise                             | flash, and the timing of what you cast in another player's turn          |                   426 | 1,006 |
|  30 | Feb 2  | Taking, copying and swapping         | control changes, exchange, fuse, soulshift, ingest                       |                    50 | 1,006 |
|  31 | Feb 3  | What is left                         | doubling, planar cards, and whatever slipped                             |                   109 | 1,006 |

Days 1 and 2 are smaller, and their mechanics need little new design. That
leaves room to learn how the routine works, and to design the families that
follow. Days 3 to 7 build the pieces that every later day uses: acting by
clicking the card, showing why something is refused, targeting, defaults, and
stacks of tokens. Day 8 brings the first large showpieces, Attractions and
stickers. Days 29 to 31 introduce few mechanics on purpose, so that interface
work that slips has a place to land before the end.

**Each mechanic has one design owner**, the day that names it. The cards of day
3 carry 42 mechanics without a record, but the day names only 13 of them, and
its designer writes those 13. Six mechanics have no day yet. They go to the day
of their nearest relative: nightbound to 22, "start your engines!" to 14, "for
Mirrodin!" to 13, typecycling to 23, endure to 9 and heal to 24. Everyday
keywords that a day only lists as a theme go to the first such day from day 3
on: flying to 11, trample to 10, haste to 14, and lifelink, reach and
indestructible to 12. Seven belong to days 1 and 2 alone: defender, ascend,
first strike, double strike, vigilance, menace and deathtouch. They share one
design, which starts on Thursday, January 7 at 7:00 AM, when `claude-c` begins
its week. Until their records land, the cards of days 1 and 2 count as
"interface pending". A card that also carries a mechanic of a later day is read
on its own day. Its interface stays pending until that mechanic's record lands,
and the card isn't read again for it.

**A filed day is frozen.** Its card list is the one in its epic, and every tool
that works on the day reads that list: `just sprint spellings <day>`,
`just sprint days` and the report. Working the calendar out again from the cards
that still have a line would let a vocabulary ticket rewrite another set of
cards than its day reads. A card that a closed day lists and that still has its
line is placed again on a day without an epic.

**Days are sized by price, not by count.** A day holds about 1,000 cards, and
its Deep, Standard and Plain batches at their prices come to about $110. A day
that would cost over $140 gives cards to the cheapest days after it.

**What slips is spread over all days that are left**, each in proportion to the
room it has. If days 1 and 2 are lost, no later day gets more than 1,100 cards.

### What a day looks like

Three days are in work at once, so that nobody waits for a design:

| Two days before                                                                     | The day before                                                                                              | The day itself                                    |
| ----------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| An Opus session gathers the Arena evidence of the family's mechanics and designs it | Sonnet sessions build the vocabulary, prompts, effects and sounds, and each build is judged before it lands | Sonnet sessions read and settle about 1,000 cards |

Each ticket carries the time at which it may start (`defer_until`): the design
at 10:00 PM two days before, the vocabulary and the builds one day before, and
the card batches at the start of their day. The steward files a day three days
ahead, because a day filed two days ahead in the evening would lose its first
design day. No ticket is parked and opened by hand, so a steward's run that
fails delays nothing that is already filed.

Card batches wait only for the vocabulary. So a batch usually meets a finished
interface, but not always. Where a build is late, the batch reads its cards all
the same, and the report counts their interface as pending.

**Shared files.** Four files are touched by many tickets, and each has one
writer at a time:

| File                                                           | Who writes it                                                                               |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `data/ui-conventions.json` and `data/client/conventions/`      | the designer, in one landing for the whole family. A builder who learns more files a repair |
| `data/client/mechanics-missing.txt`                            | each build deletes its own lines                                                            |
| `data/client/corpus.txt`                                       | each build or batch adds its own lines                                                      |
| an existing effect, sound or prompt that two builds would edit | one of them, and the other depends on it                                                    |

### Depth by risk

Every card is read. How much more it gets depends on its risk, which
`just sprint plan` computes, so that no session argues about it:

| Level        |  Cards | Which cards                                                                                                                                                                                                                                            | What they get                                                                                      |
| ------------ | -----: | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------- |
| **Deep**     |  6,472 | no oracle confirmed any of its scenarios, its mechanic is on fewer than 10 cards, it uses a vocabulary entry that no other card uses, or it uses one of the nine entries with more than one known bug for each 100 cards that use them                 | its own scenarios for the risky cases, every ruling checked, its moments looked at from both seats |
| **Standard** | 19,031 | any other card that asks a choice, triggers, replaces something, reveals or hides information or has an X, one whose generated text differs from the Oracle text, one with a scenario that no oracle confirmed, and one whose vocabulary isn't checked | read against the Oracle text, the rulings and the [questions](#reading-a-card)                     |
| **Plain**    |  5,085 | every other card                                                                                                                                                                                                                                       | one read of the definition beside the Oracle text, many cards at a time                            |

The earlier rule made 16,353 cards Deep. It counted an entry as risky when three
bugs named it, however common the entry is. `Filter::Whose` has three bugs and
is on 7,052 of the cards, and such entries alone made 11,044 cards Deep. The new
rule divides the bugs by the cards. It also takes 120 cards with an unconfirmed
scenario out of Plain.

The table's counts are those of the rule as `just sprint plan` applies it. The
choices, triggers and replacements are read from the card file, where many are
written as a function such as `when_enters` or `sacrifice_chosen` and not as a
vocabulary entry. An estimate that left those functions out gave 16,472 Standard
and 7,644 Plain, and the dollar figures below still count those.

- **Checked vocabulary.** An entry counts as checked when a card that was
  finished before the sprint uses it. That list is frozen at the start, because
  a card that is read at Plain and loses its line proves nothing about its
  vocabulary. A Deep or Standard card whose scenarios an oracle confirmed adds
  its entries.
- **Moves are written down.** The steward may move a card between levels. Each
  move is a line in `data/proven-sprint.json` with the card, both levels and the
  reason.
- **The new rule is tested.** In the first two weeks, 200 of the roughly 9,900
  cards that are no longer Deep are read at Deep after their ordinary read. If
  more than 10 show a fault that the ordinary read missed, the faults decide
  what the rule adds.

## Interface quality

### The problem to avoid

Calming Licid shows a button above Pass, "{W} End this effect (Calming Licid)",
for the rest of the game. No check fails. The button is reachable, large enough
and in the right language. It is there because `Priority::reword`
(`engine/crates/vellum_view/src/prompt/pick/priority.rs`) turns each payment
that belongs to no card into a button, and the ticket asked for a card that
works.

The sprint's standard is not "it can be played". It is "a player who has never
seen this card knows what happened, what they can do and why, without reading".

### Arena comes first

Every interaction gets its behavior from the first line here that says
something:

1. A request of the owner that names this case, the latest first.
2. A numbered exception in `data/ui-conventions.json`.
3. What the recordings show Arena doing: the wording, the kind of prompt, the
   order of events, the default, cancel and decline, when a player gets
   priority, highlights and arrows, where things stand, how they move, and what
   stays still.
4. Where Arena has the mechanic but no recording shows this moment: the closest
   interaction that a recording does show. Nothing new is invented, because
   Arena's answer exists and may turn up.
5. Where Arena has nothing of the kind: for a Signature mechanic, a design of
   its own, as the owner allows. For all others, the prompts and motions that
   Vellum already has.

Vellum's own look stays: colors, fonts, icons, card frames and full-size cards
that tap.

The principles below fill what this order leaves open. They never overrule it.
Fewer words, a selected default, a remembered answer, a reaction for each
mechanic and a shortcut all give way where Arena does something else. An added
sound, outline or light is fine when it changes nothing about what the player
reads, chooses, presses or waits for.

### Principles

01. **Act on the object.** An action belongs to a card, a player or a pile, and
    the player acts by clicking it. The area above Pass holds only what ends the
    decision, such as Pass, Submit and Cancel. No action of one card ever stands
    there.
02. **Words come last.** To tell the player something, try these in order and
    stop at the first that works: position, motion, light or outline, sound,
    icon, number, a word on the object, a sentence. A ticket that adds a word
    says why the earlier ones failed. Card names, rules text and Arena's own
    wording are exempt.
03. **Show the cause.** Each change on the table starts visibly at what caused
    it. Each refusal points at what forbids it.
04. **Decide what is obvious.** Vellum decides silently when every other option
    is the same or worse and deciding reveals nothing. Otherwise it asks with
    the best option selected, so that one press confirms it. Every silent
    decision can be taken back by the player with Full Control, like the
    automatic trigger and replacement orders today. Where Arena asks, Vellum
    asks too, except in the cases that exception 17 of
    `data/ui-conventions.json` names. The change that builds a new case adds it
    there, with the recording that shows Arena asking.
05. **Keep the table quiet.** Information has three levels: the table shows that
    something is special, hovering or a long press shows what, and a browser or
    the inspector shows everything. A new mechanic starts at the deepest level
    that works.
06. **Save presses.** Repeated identical choices can be answered once for all of
    them. The last way a player paid or answered is offered first. Every
    frequent action has a key.
07. **Effects explain, then get out of the way.** An effect never delays the
    next input, never hides a card that is being chosen, and grows with how rare
    and important the event is. A mechanic that fires each turn is subtle, and
    one that decides games may fill the table.
08. **The phone is not a smaller desktop.** Everything pressed is at least 40 by
    40 points. A group that can't keep that size becomes one target that opens a
    browser, as `client/AGENTS.md` describes. Text is never cut off or shrunk.
09. **It must read without the extras.** With Baseline graphics, no sound or
    reduced effects, the game must still be clear.
10. **Every seat sees it.** An opponent sees what was done and by whom, and in
    games of three or more, which opponent was meant.

A design that would contradict Arena isn't built. The worker builds Arena's way
and lists the idea in the Sunday gallery, where the owner can say yes.

### Evidence from Arena

**The old research is kept and is a lead, not a proof.** The 134 closed Proven
epics hold sections named `arena-<mechanic>` in their Design fields, with
recordings and times. 386 comparison tickets under them were closed as "replaced
by the sprint, nothing was verified". `ignite ticket search` doesn't read Design
fields, so a search misses most of this. The launch adds
`just sprint evidence <mechanic>`, which prints in one page:

- the matching sections of the old epics, and what the set's Playable tickets
  found;
- the entries of `data/ui-conventions.json` that the mechanic touches;
- every recording in which a card with the mechanic is cast, with the time;
- for each recording it names, whether it can still be filmed. Of the 140 that
  have an index, 134 can. Six were deleted to save space, and only their text
  and stills are left.

**What counts as evidence** is a moment that somebody looked at, frame by frame.
For each moment the designer notes the recording, the start and end, whose seat
it shows, the exact words and buttons, the order of events, what is shown
directly, what is only similar, and what stays unknown. One moment answers only
for what it shows. That a player pressed "Yes" says nothing about "No", and a
desktop recording says nothing about a phone. Two sets that share a payment
prompt share its evidence. Two recordings of one set may both miss the moment.

An entry moves from "Not seen in Arena" to "Settled as Arena" under the rule of
the `arena-video` skill: two recordings, three where they exist, one of them
with the opponent acting.

### Where the recordings fall short

For each of the 337 mechanics without a record, this counts the recordings in
which a card with it is cast or has an ability on the stack. Whether the
mechanic itself was used still needs a look.

| Mechanics | On Arena? | Recordings     |
| --------: | --------- | -------------- |
|       147 | yes       | two or more    |
|        40 | yes       | one            |
|        74 | yes       | none           |
|        76 | no        | none to be had |

33 of the 74 are on five or more of Arena's cards. Sixteen recordings, one of
each of these sets, could show 28 of those. Partner, landwalk, regenerate, heal
and seek are the other five, and no single set shows them well.

| Needed for the design of    | A draft or a game with cards of                                                                   | For                                                                                                  |
| --------------------------- | ------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| day 5, from Jan 5, 10:00 PM | Pioneer Masters                                                                                   | heroic, and later monstrosity and battalion                                                          |
| day 6, from Jan 6, 10:00 PM | Innistrad: Crimson Vow                                                                            | exploit, and later training, disturb and cleave                                                      |
| day 7, from Jan 7, 10:00 PM | Ravnica Allegiance; Amonkhet Remastered                                                           | afterlife and addendum; embalm and afflict                                                           |
| day 8, from Jan 8, 10:00 PM | Adventures in the Forgotten Realms                                                                | venture into the dungeon, and rolling dice                                                           |
| days 10 and 11              | Dominaria United; Shadows over Innistrad Remastered                                               | enlist; skulk                                                                                        |
| days 16 to 19               | Marvel's Spider-Man; The Lost Caverns of Ixalan; Teenage Mutant Ninja Turtles; Throne of Eldraine | mayhem; fathomless descent; disappear and sneak; adamant                                             |
| days 26 to 28               | The Hobbit; Star Trek; Avatar: The Last Airbender; Innistrad: Midnight Hunt; Rivals of Ixalan     | recruit and storied; dilemmas, beaming up, new worlds and the Federation; firebending; coven; enrage |

Two more gaps are known. The closed epic for Forgotten Realms cites the
recordings `QijTBGmUyTY` and `HXmInwcWZVY`, which have videos but were never
indexed. What it says about dungeons and dice can be checked by filming the
moments it names, but no search finds others in them. Five settled entries rest
only on deleted recordings: a card discarded with mayhem, a waterbend cost on
the stack, airbend, firebending and web-slinging. Their stills are enough for
words and layout. For timing and motion their verdict is "evidence missing"
until a new recording shows it.

**Who adds recordings.** Filming a moment works from a cloud session, because
`just video` runs on a fleet machine for it. Adding a recording does not: it
needs a Mac, which the sprint's accounts never use. The owner agreed that
another account does it. Two tickets outside the sprint, on a fleet Mac, add the
recordings in the order of the table with the `arena-recordings` skill: first
the five that the designs of days 5 to 8 need, then the other eleven. Each
recording takes 0.5 to 2 GB on three machines, of which jarvis has 44 GB free,
multivac 40 and cygnus 76. If a search finds nothing usable within an hour, the
ticket writes that down and goes on. A recording that a comparison uses may be
retired only after the last repair of that interaction has landed.

**When a moment can't be found**, the designer spends at most 15 minutes of
search on it, records "evidence missing" with the searches made, and takes the
closest interaction that is known. One failed search never becomes "Arena
doesn't have this". Only a mechanic that no card on Arena has, or a prompt that
Arena's rules can't produce, is "no equivalent".

### A verdict for each interaction

An interaction is one moment at which a player is asked something, or something
visibly happens. Foretell has five: choosing how to use the card, foretelling
it, the card while it waits, casting it later, and all of this from the
opponent's seat. Each gets one verdict in the mechanic's record:

| Verdict              | Means                                                                                | May it land?                                 |
| -------------------- | ------------------------------------------------------------------------------------ | -------------------------------------------- |
| **Match**            | it does what the evidence shows, in every line that the evidence covers              | yes                                          |
| **Exception**        | it differs under a numbered exception, which is named                                | yes                                          |
| **No equivalent**    | Arena has nothing of the kind. The entry under "Not seen in Arena" says how it works | yes                                          |
| **Evidence missing** | Arena has it, and no recording shows it or shows enough. What is unknown is listed   | yes, with the closest known interaction      |
| **Mismatch**         | it differs, and no exception says so                                                 | **no**. The last version that conforms stays |

Each verdict names the Arena moments, the Vellum recording and moment, the steps
that reproduce it, and the commit that was filmed. Both games are filmed from
the same state of the table, so far as the cards allow: the player who acts and
the one who watches, on a desktop and a phone, and a third seat where it isn't
clear who is meant. What a phone or a game of three or more does is an
adaptation, because the recordings show two players on a desktop. It is listed
as such and never as a match.

**How close is a match?** Both are filmed from the same event at the frame rate
of the recording, and compared in this order:

1. **What appears, and in which order.** It is the same, word for word and step
   for step.
2. **Where things are and how large**, measured against the same neighbor, such
   as the hand, the stack or the prompt line. They agree within 3% of the width
   of the table, apart from what follows from Vellum's card sizes.
3. **The route**: where a motion starts, how it curves, how the card is turned,
   and how it lands.
4. **The time** from the event to the start, to the end, and to the moment when
   the player can act again. Each agrees with the median of Arena's samples
   within two frames of the recording, or within the spread of the samples where
   that is wider. With a single sample, the time is "evidence missing".

The time that a player spent thinking is left out.

### Two worked comparisons

Both were checked frame by frame on December 31. They are the first two
acceptance tests, for days 3 and 4, and the model for all others.

**Foretell**, in `ZHtP28qXqKs`, from the acting player's seat:

| At              | Arena shows                                                                                                                                                                                                                                                                                                                                                                     | So Vellum must                                                                                          |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| 36:02 and 43:51 | "Choose One", under it "Click an option below to select it.", and "View Battlefield" at the top right. Two cards: the card itself, and a gray card titled "Foretell" with cost {2}, a symbol as its picture, and "During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost {X}{X}{W}." Below them "Cancel" | show the same words, the cost on the Foretell card, and the sentence with this card's own foretell cost |
| 36:03.5         | the normal cast was chosen: the card goes to the stack's place at the right, and the lands pay                                                                                                                                                                                                                                                                                  | go on with the ordinary cast, with no second question                                                   |
| 43:52 to 43:54  | Foretell was chosen: nothing goes on the stack and the player keeps priority. The card goes to the right end of the hand, apart from the other cards, with {X}{X}{W} above it and a violet and blue flash                                                                                                                                                                       | put the foretold card there for its owner, with its foretell cost                                       |
| 44:36 to 44:40  | on a later turn it is cast from that place. "Select a value for X." stands over the table, with -5, -, "Pay X = 2", + and +5 under the card, and "Cancel"                                                                                                                                                                                                                       | offer it there, and ask for X as exception 11 says                                                      |

Two entries of "Not seen in Arena" are therefore wrong today. "Special actions
from the hand" says that no recording shows foretell used from the hand, and
"Foretold cards in exile" says that it is seen only in the deck builder. The
designer of day 3 corrects both. This one recording doesn't show what the
opponent sees, a suspended card, or "Cancel" being pressed. Those stay "evidence
missing". Vellum's side is `casting-foretell`, `foretold-cards` and
`kayas-onslaught/foretold-for-2-is-cast-for-w-on-a-later-turn`.

**Ward**, in `kQSea5k5YQs`, where Sink into Stupor is aimed at Ulamog, the
Defiler:

| At           | Arena shows                                                                                                                                                    | Test on its own                                                                                |
| ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| 9:41.5       | "Are You Sure?", "This target has Ward. Your spell will be countered unless you pay the Ward cost.", "Yes", "No" and "View Battlefield"                        | the warning comes before the target is settled                                                 |
| 9:45.5       | after "No", the target prompt is back, with its arrow                                                                                                          | the way back: nothing was paid or lost, and another target can be chosen                       |
| 9:52         | the second time, "Yes"                                                                                                                                         | the same question is asked again                                                               |
| 9:53.5       | the ward ability stands on the stack above the spell                                                                                                           | the order on the stack                                                                         |
| 9:56 to 9:57 | "Sacrifice two permanents?" with "Decline" and a dark "Submit 1" after the first pick. What can be picked has a blue outline, and what is picked an orange one | the payment: the count, both outlines, a button that can't be pressed too early, and "Decline" |

A test that only looks for "Are You Sure?" misses four of the five rows.
"Decline" is offered but never pressed in this recording, and the other seat
isn't shown, so both need evidence of their own. Vellum's side starts from
`target-ward-asks` and the two settled entries about ward in
`data/client/conventions/settled.json`.

### A record for each mechanic

Each mechanic gets a file, `data/client/mechanics/<name>.json`. One file each
keeps parallel tickets from editing the same list. It names:

- the **level** of its presentation (below);
- the **icon** or mark on the card, and when it shows;
- where the player **acts**, and what a click does;
- the **prompt** it uses, and the default it selects;
- the **effect** (`data/client/effects/`) and **sound** for each event;
- what it does when it is **refused**, and which object it points at;
- what Vellum decides **silently**, and the reason nothing is lost;
- its **interactions**, each with its
  [verdict](#a-verdict-for-each-interaction), its evidence and Vellum's own
  moment. Where an entry of `data/ui-conventions.json` already settles one, the
  record names that entry and repeats nothing.

| Level         | For                                                                                                          | Has                                                                                             |
| ------------- | ------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| **Signature** | mechanics that are events in themselves: Attractions, stickers, dungeons, meld, storm, voting, day and night | a prompt, animation, light, particles and sound of its own                                      |
| **Family**    | mechanics that vary one idea: casting from the graveyard, paying more, growing with counters                 | the family's shared animation and prompt, with its own icon, color and sound variant            |
| **Quiet**     | abilities that matter only at one moment: reach, menace, defender                                            | an icon, and a short reaction at that moment, such as a flash of the icon when it stops a block |

About 60 mechanics should be Signature. Every mechanic has at least an icon, a
reaction and a sound, added without changing what Arena does. A check compares
the mechanics in the card data with the records and lists those without one.
That list may only shrink, and it is meant to be empty on day 31. Today the
record holds one recording and one time, or "not seen", and the check can't tell
a match from a guess. The launch replaces that field with the list of
interactions.

### Worked examples

These show the kind of result that is wanted. The Licids and Teferi are requests
of the owner. For the others, the order under "Arena comes first" still decides:
what a recording shows holds over what is written here.

**Licids.** While the Licid is an Aura that its controller could pay to end, the
Licid itself has the same glow as any card with an ability to activate. Clicking
it pays {W}, and it lifts off the creature and turns back. The offer never stops
the game by itself. The same rule removes every other payment without a card: a
payment to stop a delayed trigger and life paid for mana both move to the object
that offers them.

**Teferi, Time Raveler.** Today a refused click plays a sound, opens the
inspector with "Sorcery speed: Teferi, Time Raveler" and puts a notice under
Teferi. It should instead play a short, dull sound, give Teferi a red outline
that pulses once, and let the clicked card rise and drop back into the hand. The
sentence stays in the inspector for a player who looks for it. The engine
already names the permanent for timing, "can't attack" and "can't block". Day 4
extends `Refusal` (`engine/crates/vellum_kernel/src/decision.rs`) to abilities
on the battlefield, casting from other zones, and every permanent that forbids
or taxes an action.

**Attractions.** Opening one should feel like a fairground opening: the card
drops from its deck, stands up and its six numbers light one by one. The die to
visit rolls across the table where all players see it. The matching number
lights on each Attraction, and those that match open one after the other. A
prize flies to its winner. Today there is a pile, an inspector row and a flight,
without a sound for the Attraction deck.

**Stickers.** The sheet opens as a sheet. The player peels a sticker and drops
it on the card, and tickets are paid by tearing them off a strip. The sticker
then stays visible on the card on the table, where today an art sticker is only
a line of text. A name sticker changes the name on the card where the player
would look for it.

**Token stacks.** A stack is one object with a count. Clicking it takes one,
holding or dragging takes more, and the count splits visibly into the taken and
the remaining. One prompt for "how many?" replaces the ways that exist today.

### How a design is judged

Three questions are answered apart from each other, because a good answer to one
says nothing about the others:

- **Can it be used?** Automated checks measure it: 24 frame checks over 10
  desktop and 5 phone windows, two of them also in Japanese and with text at
  150%, a check that no action of a card stands beside Pass, and a count of the
  words on each prompt.
- **Does it do what Arena does?** Each interaction has its parity verdict.
- **Is it good?** The **critic** says so: a new Opus session that gets films and
  pictures, and no code, ticket or description of the intent.

All three come **before a build lands**:

1. The builder commits the candidate in its tree, without landing it, and films
   each interaction from that commit: both seats, a desktop and a phone in
   portrait, in Baseline and Enhanced graphics.
2. A new critic gets Vellum's films alone. It writes what it believes happened,
   what caused it and what each player could do. That account is kept as it is.
3. Only then does the same critic get Arena's clips of the same moments. It
   names every difference it sees, and scores the eight lines below.
4. The builder explains each difference with evidence, an exception or "no
   equivalent", or fixes it. A fix means new films from the new commit, and a
   new critic, because one that remembers its own advice approves it.
5. It lands with the verdicts, the scores of the first round and of the last,
   the results of the frame checks, and the commit that was filmed.

The critic scores each line pass, note or fail:

1. It understood the event and its cause without reading.
2. The player decides only what matters, and the selected default is right.
3. No control is on screen when it isn't useful.
4. Everything can be reached and pressed, in every window.
5. All text is legible and complete, and none could be removed.
6. Motion is readable, has one focus, and ends when the player needs the table.
7. Effects fit the event's importance.
8. It looks like Vellum, and like its family.

Arena's wording, prompts and order are never a fault under lines 2, 3 and 5. For
line 4 the critic sees two windows, so its score goes with the results of the
frame checks over all 15.

**After two rounds** the better version lands, a line that still fails becomes a
repair ticket, and the Sunday gallery shows it. That holds for taste and polish
only. These never land, whatever the round: a mismatch with Arena, hidden
information that shows, a choice that is lost, and a control that can't be
reached. The last version without the fault stays, and the change goes into a
repair ticket.

**Sound isn't judged by the critic**, which can't hear. A check measures that
each sound plays at its event, its loudness and its length. Whether it sounds
right is reported as "not assessed" until the owner has heard it in a gallery.

**A family is reviewed once more as a whole**, when all its builds have landed.
A new Opus session looks at films from `staging` for what no single build can
show: two mechanics that look alike, effects that pile up, a prompt that changed
for cards outside the family.

**The critic itself is tested** before the first build, and again whenever its
instructions change. It gets three packets and isn't told that they are a test:
one that is right, one with a plain mismatch (the Licid's old button above
Pass), and one with a fault that is easy to miss (the ward payment without
"Decline"). It passes when it names both faults and accepts the good one.

### Sounds and effects

Visuals are procedural: shaders, particles, light and motion in
`client/crates/kit_fx/` and `client/crates/vellum_render/`. Sounds come from the
staged CC0 packs through `just audio`. The setup built a palette: about 40 base
sounds by material and gesture (paper, metal, water, bell, crowd, dice), which a
mechanic's record layers and pitches. That keeps 338 mechanics distinct without
338 unrelated sounds.

## Rules correctness

### Why the bugs shipped

`docs/bugs.md` was read as a whole for this plan. The counts come from keyword
rules and are good to about a third either way.

| What went wrong                                        | About | What would have stopped it                   |
| ------------------------------------------------------ | ----: | -------------------------------------------- |
| An action was offered that couldn't be paid, or hidden |   276 | comparing with a slow, simple payment solver |
| A wrong choice, order or legality                      |   210 | a generated scenario, XMage or Forge         |
| Copies, faces, face-down and merged cards              |   166 | a type or lint on which face is read         |
| Information about something that has left              |   143 | one way to read it, and no other             |
| Replacement and prevention effects                     |   122 | a scenario with two of them                  |
| Triggers that fired twice, late or never               |   103 | a scenario, and the static card check        |
| Stacks of identical tokens                             |   100 | playing the same game without stacks         |
| Three or more players, or one who has left             |    90 | playing the same scenario with more seats    |
| Limits, hangs and slowness                             |    79 | an assertion in random games                 |
| Values that were out of date                           |    77 | an assertion in random games                 |
| The definition itself was wrong                        |    61 | comparing with the Oracle text               |

Three findings shape the plan:

- **Only about 4% were wrong definitions.** Most were interactions in the engine
  that a card happened to reveal. Reading definitions is necessary, but it is
  not where most bugs are.
- **Most guards are one example.** About half of the entries were closed with a
  scenario or test, and only about one in six with a type, lint, card check or
  invariant that covers the class. A test for the card that failed leaves the
  next card free to fail the same way. Token stacks, departed sources and games
  of three or more each came back several times after a guard was added.
- **No entry mentions teams.** That is more likely untested than correct. The
  epic for team games, which is in work outside the sprint, brings Two-Headed
  Giant. The sprint then runs its cards in it.

### Five changes that remove whole classes

Each is one Opus ticket, or a short chain. The first has landed, and the others
belong to the first two weeks:

1. **The count can't be forgotten.** Code that walks over objects gets each with
   its number of tokens, and must say "each token" or "one of them". Clippy
   refuses the bare walk where stacks can occur. This is the most frequent
   repeat. "Token stacks" below has the rest of that audit.
2. **One way to read what has left.** A single accessor returns an object as it
   is, or as it last was, with its controller and owner. Clippy refuses the
   direct reads.
3. **One table of what a clause may refer to.** The static card check
   (`CardDef::check()`, `engine/crates/vellum_card/src/check.rs`) and the
   interpreter each keep their own idea of which player, object or amount "that
   player" or "it" is bound to. Both should read one table.
4. **Nothing is skipped when an effect is examined.** Code that searches a
   definition for its players, targets or amounts goes through one exhaustive
   walk, so that a new instruction can't be left out of a hand-kept list. It
   uses `macro_rules!` or a `const fn`, because the repository has no procedural
   macros.
5. **More seats by default.** A card whose text mentions opponents, "each
   player", attacked players or control gets its generated scenarios with three
   seats as well as two, and with two teams once team games land. Three places
   in `engine/crates/vellum_cards/src/derive/` do this today.

### Token stacks

In a large game, one slot can hold many identical tokens. A wrong count is only
one of the ways that goes wrong. Of the 102 bugs with stacks so far, many came
from code that changed a whole stack where the rules mean one token, or that
lost something when a token left its stack. The present check compares games
with and without stacks, but only for a scenario that makes a stack itself, and
few do. So the owner asked for an audit of all of it.

**The cards are audited by playing them in pairs.** A paired game takes a card's
scenario and puts three alike tokens in place of one permanent, once in a shared
slot and once in a slot each. It then plays both games with the same random
choices and stops at the first difference in what a player is offered or sees. A
prototype played 790 cards, chosen evenly from all of them. 41 differed, and by
their rules text at least 21 of those are bugs. "Sacrifice another creature",
for example, isn't offered when the other creature is a twin in the same stack.
On that sample, several hundred cards have a bug of this kind today, from
perhaps twenty causes.

**The code is audited by making the safe thing the default.** About 160 calls in
the rules engine took tokens off a stack by hand, each because someone
remembered. Four rules replace that, and all four have landed:

1. Code that counts says which tokens it counts (the first change above).
2. A player's answer names one token. The engine takes it off its stack in the
   two places that every answer goes through, before any rule reads it.
3. An effect, event or ability acts on one token at a time, unless a list says
   that it may act on a whole stack. Before, the lists named the exceptions, so
   whatever nobody added was wrong. A list that is short of an entry then costs
   speed and not correctness.
4. A token that leaves its stack takes a copy of everything. The code that parts
   them names every field of the game's state, and doesn't compile when a new
   one is missing.

When the known bugs are fixed, one run plays all 31,600 cards in pairs, about 35
hours of CPU on the fleet's machines. Its differences are sorted by cause, so
that each cause is fixed once and not again by every batch that meets it. The
cards that still differ then stand in a list,
`data/token-stack-differences.txt`, which only gets shorter, and the card check
plays every other card in pairs from then on.

| When                      | What a batch does                                                                                      |
| ------------------------- | ------------------------------------------------------------------------------------------------------ |
| until that run has landed | `just card pairs` on all its cards, once, after its last edit                                          |
| after it                  | nothing more: `just card check` plays them. A card on the list is played again when its cause is fixed |

A card that differs still loses its line, like any card with an open ticket. Its
`pairs` stay open, so it is reached and not settled. A difference that is not on
the list fails the check.

**Nothing played proves nothing.** A card gives no pair when its boards have no
permanent that could be a stack, or when a board can't be set up. So
`just card pairs` prints for each card the pairs played, the boards without a
permanent to stack, the boards that failed, and the differences, and `--json`
prints the same as a list. Only "alike, in so many pairs" counts as done. "No
pair possible" is its own result, and a card with a board that failed is
"failed" even when its other pairs were alike.

Random four-player games are played in pairs each night for what one card alone
doesn't show.

### The question after each bug

A repair closes only when its ticket answers four questions, and the entry in
`docs/bugs.md` records the last:

1. Which class of the table above is it?
2. Which existing check looked at this code, and why did it pass?
3. Which other cards or code can have the same fault? Search and fix those too.
4. What now stops the class: a type, a rule of the card check, a lint, a
   generated scenario or an assertion? If only an example test was possible,
   why?

The daily review counts bugs by class. The third bug of one class in the sprint
starts a ticket for a guard over the whole class, ahead of other rules work.

### Reading a card

Reading with edge cases in mind has found many bugs, so each batch does it the
same way. The session compares the definition with the Oracle text clause by
clause, then the rulings, then asks:

- What if the source, the target or its controller has left?
- What if the object is one token of a stack? Does "another" include its twins?
- What if the object is a copy, face down, or has another face?
- What if there are three players, two teams, or a player who has left? Whom
  does "they" mean?
- What if controller and owner differ?
- What if there are none, one or two of these? What if X is 0?
- What if the player declines, or can't do all of it?
- What if a replacement effect changes the event? What if two do?
- When does it end, and what remembers it?
- Who may see this information?

A doubt becomes a scenario, not an argument. Most cards need none.

### Oracles

- **Unconfirmed cards.** 1,496 cards lack a full confirmation: 1,171 have a
  scenario that neither XMage nor Forge confirmed, and 325 have none that either
  did. The reasons are in `data/oracle-exporter-gaps.json`, most often that
  Vellum can't yet translate the scenario. The causes are many and small: the
  3,022 recorded gaps have 2,011 different descriptions, 1,466 of them used
  once, and the largest, sticker sheets in Forge, is used 41 times.
- **One ticket each day closes causes**, beside one that adds missing scenario
  coverage. They belong to the shared epic, and the planner has to file them,
  which it doesn't yet. The ticket sorts the open causes by how many cards each
  one still holds back, takes the largest, and runs the oracles again on exactly
  those cards. Its note gives the cause, the cards it freed and the count that
  is left.
- **What $620 can do.** At about $4 a cause it closes about 155 causes. Getting
  from 1,496 to under 500 would take 997 cards, or more than six for each cause,
  and most hold back one or two. The target is therefore under 1,200. The
  steward reports the count against 1,425 on January 10, then 1,350, 1,275 and
  1,200 on the Sundays after it.
- **XMage's tests** are already translated into scenarios (`data/xmage-tests/`).
  Each day extends that to its mechanics.
- **Forge** is used only as the oracle that plays Vellum's scenarios, and to
  count mechanics. Its tests are under the GPL. A worker may read them for ideas
  about which case to try, and then writes the scenario from the Comprehensive
  Rules and the card. No code, names, comments or structure may be copied.
- **Neither oracle plays shared team turns.** Rulings, the examples in the rules
  and random games with checked invariants stand in for them there.

## Code quality

Each family has one ticket, before its cards are read, that makes its vocabulary
smaller:

- **One spelling for each idea.** `just sprint spellings` groups the cards of a
  family by Oracle clause, with names, numbers and mana costs removed, and lists
  the different definitions that say the same clause. These are candidates and
  not duplicates: two clauses can look the same once the numbers are gone and
  mean different things, and a card whose paragraphs and abilities don't pair up
  is left out. Before a rewrite the ticket shows that both spellings agree on
  costs, on what "it" and "that player" mean, on timing, and on controller and
  owner. It then keeps the clearest, rewrites the others with a script and
  deletes what is unused.
- **Close to the English.** A definition should read in the order and terms of
  the card's text. Where it can't, the vocabulary is missing a word. The
  allowlist of cards whose generated text differs from the Oracle text
  (`data/card-text-allowlist.json`) has 2,635 entries for wording alone. It is
  the list of places to start.
- **General over special.** An entry that one card uses is a sign that a more
  general one is missing.
- **Fewer lines.** The daily review reports the lines added and removed in
  `engine/cards/`, `vellum_card` and the client, without the deleted
  `// Provisional` lines. New effects and tests add lines. The card definitions
  and their vocabulary must end the sprint shorter.

A rewrite must not change behavior: the scenarios of every card it touches pass
before and after, and the pinned decisions of the AI stay as they are.

A change to the kernel runs `just count-gate`, and a change to drawing runs
`just client gate`. The usual limits apply. The sprint files no work whose aim
is speed.

## Removing the provisional line

A card batch deletes the `// Provisional` line of each of its cards when it
lands. A fault that the batch couldn't fix is a ticket by then.

The line is more than a note today. Two checks read it, and would fail if 30,588
lines simply disappeared:

- `card-scenarios` fails a card whose scenarios miss possible mistakes, unless
  its line says `proof`. That affects 11,960 cards. After the change, it also
  passes a card that `data/unproven-cards.txt` names, which
  `just set debt --write-unproven` fills. Whoever proves a card deletes its
  name. A card outside the list, such as a new one, must prove itself as today.
  Nothing is lost, because the check works the gaps out afresh each time it
  runs.
- The interface corpus (`tools/src/vellum_tools/client/corpus.py`) is decided by
  `data/client/corpus.txt` alone, not by the line. Expecting recordings of every
  finished card would make each run far too expensive: about six recordings for
  each of 30,000 cards. A card is in the corpus because the file names it, which
  happens when it shows a new kind of prompt, state or effect. All other cards
  are sampled at night, one in eight.

Both changes have landed.

On day 31 a last ticket confirms that no line is left on a card of the sprint.
It removes the machinery behind the line only where nothing needs it any more.
`just card ingest` writes the line on a draft that nobody has read, and borrows
only from cards without the word `unread`, and about ten modules of
`tools/src/vellum_tools/` read the line for other reasons. So ingest keeps the
word `unread` for its own drafts. The words for debts go, because the files of
outcomes hold them. Sets that come later land finished, by the standard of this
document, and the `set-epic` skill stops filing a separate Proven epic.

## Tickets

### Structure

- **The sprint's epic**, "Proven Sprint", carries the labels that keep it in the
  cloud and on the two accounts, `sprint:proven`, and the shared rules as design
  sections: the order of authority, the interface principles, how a design is
  judged, the reading questions and the four questions after a bug. Tickets name
  the sections they need with `design:` labels, so no ticket repeats them. It is
  done when every card of the starting commit is accounted for as
  [the claims](#what-the-sprint-can-claim-on-february-3) say, and every open
  item has a ticket.
- **One child epic for shared work**: the four changes that are left of the
  five, the daily oracle ticket, the daily coverage ticket and the weekly audit
  of depth.
- **One child epic for each day**, filed three days ahead. Its design section
  holds the day's card lists by batch and the family's design. It is done when
  each card on the list is reached or has moved to a named day. A filed repair
  doesn't stand in for reading a card.
- **One scheduled ticket**, the steward, whose copy runs once a day. A scheduled
  ticket has no parent, so it carries the sprint's labels itself. Its last run
  is on February 3, makes the reconciliation and closes the schedule.
- **What is open after day 31** moves to a standalone epic for the other
  accounts, with the label `proven-bug`, like the 311 bugs before it.

Later days are not filed early. A list of 31 days made now would be wrong by the
second week, and thousands of parked tickets are what this plan replaces.

`just sprint plan` writes these tickets as a file for `ignite ticket batch`:

- `--start --batch <file>` writes the sprint's epic, the shared work, the
  steward, its extra run on Monday and days 1 to 3. Nothing starts before 10:00
  PM. The steward's copies fall due at the time of day the file is filed, so
  file it on Sunday at 8:00 PM.
- `<day> --batch <file>` writes a later day. A day that has an epic takes no
  more cards, and a card that an open day lists stays there.
- Each command can be run again after a failure: it reads what is filed and
  writes only what is missing. A change of the batch size applies to days that
  are not filed yet.
- `--finish --batch <file>` writes the standalone epic for what is open after
  day 31. A batch can't move a ticket into an epic that the same batch creates,
  so the first run writes the epic, and the run after it moves the open tickets.
  The closes and the steward stay.
- Day 1 has no vocabulary ticket, because its cards start at once.
- A day's design holds its own copy of the shared sections, because a `design:`
  label names a section of a ticket's immediate parent. It holds each batch's
  card list too.
- The close waits for the design, the vocabulary, the builds, the family review
  and the batches.

### Kinds of ticket

| Kind                                                      | Tier                                            | Waits for        | Done when                                                                                                                                                  |
| --------------------------------------------------------- | ----------------------------------------------- | ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Design** a family                                       | `tier:high`                                     | nothing          | the evidence of each interaction is noted, every mechanic that the day owns has a record and level, and the build tickets are filed with their files named |
| **Vocabulary** of a family                                | `tier:light`, or `tier:high` for a complex rule | nothing          | each clause has one spelling, and the cards that used others are rewritten and behave as before                                                            |
| **Build** one to three mechanics                          | `tier:light`                                    | design           | each interaction has a verdict and none is a mismatch, and the critic judged the commit that lands                                                         |
| **Review** a family                                       | `tier:high`                                     | its builds       | the films of the whole family were judged from `staging`, and each fault is a repair ticket                                                                |
| **Card batch**, 25, 50 or 100 cards by level              | `tier:light`                                    | vocabulary       | each card is read at its level, its line is gone, and its row in the file of outcomes is complete                                                          |
| **Oracle gaps** and **scenario coverage**, one each a day | `tier:light`                                    | nothing          | the cause, the cards it freed and the count that is left are in the note                                                                                   |
| **Guard** for a class of bugs                             | `tier:high`                                     | nothing          | the past bugs of the class would now fail the guard                                                                                                        |
| **Repair**                                                | as `docs/ticket-tiers.md` says                  | nothing          | the four questions are answered                                                                                                                            |
| **Close the day**                                         | `tier:light`                                    | all of the above | the day's numbers are recorded, and what slipped has moved to a named day                                                                                  |

On these accounts `tier:light` runs Sonnet 5.6 and `tier:high` runs Opus 5.6.
The design, review and guard tickets carry the label `operator-tier`, because
the owner chose Opus for that work. A build runs on Sonnet and starts its critic
as an Opus subagent, which the owner's choice of an Opus critic covers.

### Rules for every ticket

- A worker fixes what is in its own files. It files everything else as a repair
  under the same day, after searching the open tickets for the same cause. One
  cause is one ticket, however many cards show it.
- Repairs come before new cards, and the interface comes before rules when both
  wait for a session.
- No ticket waits for a person. A choice the plan doesn't settle is made, and
  recorded on the ticket.
- A batch runs `just set check` over all its cards at once. Random games, all
  windows and long oracle runs stay with the nightly checks.
- When a ticket has used twice its expected cost, the worker lands what works
  and files the rest. That never lands a mismatch with Arena, a lost choice,
  hidden information that shows, or a control that can't be reached.

## Learning each day

The **steward** is a scheduled ticket on Sonnet that runs at 8:00 PM, two hours
before the day ends. It writes no code. It:

1. **Measures** the day, and says of each number that it couldn't read that it
   is not measured.
2. **Forecasts**: does the work that is left fit in the money that is left
   ([The forecast](#the-forecast))?
3. **Asks** what went badly, what was done twice, which instruction was
   misunderstood and which class of bug came back.
4. **Changes** at most three things, each with the number it should move and the
   day to look at it again. Next day it checks the earlier changes first and
   undoes those that didn't work.
5. **Files** the child epic of three days later with `just sprint plan`, and
   moves what slipped.
6. **Rewrites** its one page of notes. It never appends, so that no two rules on
   it disagree.

| The steward may                                                                                             | The steward may not                                                                                   |
| ----------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| change the size of batches, the split between kinds of work, and the order of days that aren't filed        | move the end date, cut the interface below 40% of a day, or leave it below half of two weeks in a row |
| move cards between levels of depth with a written reason, and file guards and repairs                       | skip a card, or change what reached and settled mean                                                  |
| pull work forward when an account is behind its line, and cut in the order of the forecast when it is ahead | use another account, or change how the accounts are held                                              |
| stop new card batches while `staging` is blocked or repairs outnumber landings                              | switch off a check, raise a performance limit, or let a mismatch with Arena land                      |

An example of its report. All numbers are invented, to show how a missing one
looks:

```text
Proven Sprint, day 3 (Jan 5, 10:00 PM to Jan 6, 10:00 PM)          NOT GREEN: 3 not measured
Cards       reached 2,312 of 2,407 due, settled 1,498, pending interface 611, other open items 203
            batches: 51 landed, 2 running (not in the averages), 1 failed
Prices      Deep $6.90 (plan $6.00, 19 batches)   Standard $4.60 (26)   Plain $2.50 (6)
            Signature not measured (0 reviewed)  Family $17.20 (4)     Quiet $4.10 (3)
Arena       interactions: 21 match, 2 exception, 3 no equivalent, 9 evidence missing, 0 mismatch
Critic      first round: 11 of 17 builds without a fail. After the last: 15, and 2 repairs filed
Pairs       1,961 alike, 318 no pair possible, 7 differ (2 causes), 26 not measured: the run stopped
Money       claude-b 43% of its week used, line 43%, $1,020 spent, $61 of it on no ticket
            claude-c not measured: no reading since 4:10 PM
Left        work $12,940, money $14,280 less 10% = $12,850: OVER by $90 -> cut depth first
Oracles     1,488 unconfirmed (-8), target for Jan 10 is 1,425: behind
```

### The Sunday gallery

Each Sunday the steward's run, before `claude-b` resets, gives the owner one
page. For each new prompt and effect of the week it shows a short film on
desktop and phone, its earlier state, and **the Arena moment beside it**, with
the verdict. Then come the forecast, the week's numbers, the critic's failures,
every interaction with "evidence missing", and any idea that would contradict
Arena. The first is on January 10. The films are attached to the steward's
ticket and are not committed to the repository. What the owner answers becomes
tickets that go ahead of the next day's work. Without an answer the work goes
on.

A wrong direction could last a week between galleries. The critic is the guard
against that. The steward also puts the week's first Signature mechanic at the
top of the page, since a style that spreads starts there.

## Setup before Sunday

This week builds tools and infrastructure only. No card is changed, no mechanic
is designed, and nothing of the sprint runs before Sunday, January 3 at 10:00
PM. The setup tickets are ordinary work. They carry none of the sprint's labels,
except the one ticket that tested them, and any account may take them.

### What exists

| What                                                                                  | State on December 31                                                                                                                                                                        |
| ------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Reserve an account for a label, and pace it along an even line                        | landed, and in the hub that runs. Neither setting is switched on: the owner does that on Sunday                                                                                             |
| The sprint's labels send a ticket to a cloud session on `claude-b` or `claude-c`      | tried with one ticket, which ran on `claude-c`                                                                                                                                              |
| The cost of each cloud session by account                                             | landed                                                                                                                                                                                      |
| `just sprint days`, `plan`, `record`, `evidence`, `spellings`, `report` and `gallery` | landed. The batch file of `plan --start` was read, and a test hub accepted it. `record` was tried on two cards by name, and `evidence` on morph and ward on a Mac, not from a cloud session |
| The `proven` skill                                                                    | landed, with the critic tested. Never used for a filed ticket                                                                                                                               |
| `card-scenarios` and the corpus without the provisional line                          | landed. 50 random cards passed in a copy whose lines were all deleted                                                                                                                       |
| Mechanic records and the check for missing ones                                       | landed, with a verdict for each interaction. Crew and earthbend are the examples                                                                                                            |
| Actions of a card on the card, the count of words on prompts, the sound palette       | landed                                                                                                                                                                                      |
| Tokens carry their count, and the other three rules for token stacks                  | landed, and the known stack bugs are closed                                                                                                                                                 |
| `just card pairs`                                                                     | landed. It prints a line for each card                                                                                                                                                      |
| The run over all cards in pairs                                                       | not run yet. Needed by day 7. Until then each batch plays its own cards                                                                                                                     |

**Only live work can answer** what a card of each level and a record of each
level cost, whether 38 sessions find enough work that doesn't collide, how large
`claude-c` is, whether the critic is strict enough on real builds, and whether
the new rule for depth misses faults.

### Changes before the launch

Each of these has a ticket of the setup. They bring the tools and instructions
to this version. The first eight were needed on Sunday at 8:00 PM, when the
owner files the first batch, and they are done, as is the ninth.

| Change                                                                                                                                                                                                                                                                                                                                                                                                                                                       | State on December 31                                              | Where                                                                                                                                       | If it is late                                                                                       |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| **1. Depth**: bugs for each 100 cards in place of a count, the frozen list of checked vocabulary, unconfirmed and choosing cards never Plain, batch sizes 25, 50 and 100, written moves                                                                                                                                                                                                                                                                      | done                                                              | `sprint/depth.py`, `data/proven-sprint.json`, `test_sprint_plan.py`                                                                         | -                                                                                                   |
| **2. Planning**: one owner for each mechanic, start times in place of parking, days filed three days ahead, frozen lists, what slips spread over all days left, safe to run again, the opening of ["Starting without a trial"](#starting-without-a-trial), "Arena comes first" and "A verdict for each interaction" copied into each day's epic, the epics' new conditions for being done, daily oracle and coverage tickets, the standalone epic at the end | done                                                              | `sprint/plan.py`, `calendar.py`, `spellings.py`, `templates/`, `test_sprint_plan.py`, `test_sprint_calendar.py`, `test_sprint_spellings.py` | -                                                                                                   |
| **3. Outcomes**: `just sprint record` writes a batch's file from the results of its checks, and looks up earlier rows                                                                                                                                                                                                                                                                                                                                        | done                                                              | new `sprint/outcomes.py` and its test, `data/proven/`, `cards.md`                                                                           | -                                                                                                   |
| **4. Evidence**: `just sprint evidence <mechanic>`                                                                                                                                                                                                                                                                                                                                                                                                           | done                                                              | new `sprint/evidence.py` and its test, on top of `video_cards.py`                                                                           | -                                                                                                   |
| **5. Verdicts**: a list of interactions in the record in place of one recording or "not seen". A mismatch fails the check                                                                                                                                                                                                                                                                                                                                    | done                                                              | `client/mechanics.py`, `test_client_mechanics.py`, `data/client/AGENTS.md`, the two records that exist                                      | -                                                                                                   |
| **6. Judging before landing**: the critic inside the build, first without and then with Arena's clips, the family review after it, the lines that never land                                                                                                                                                                                                                                                                                                 | done                                                              | `build.md`, `judge.md`, `critic.md`, `design.md` and `SKILL.md` of the `proven` skill, `templates/build.md` and `judge.md`                  | -                                                                                                   |
| **7. The critic's test**: three packets with known answers, kept outside the repository                                                                                                                                                                                                                                                                                                                                                                      | done                                                              | `$VELLUM_CACHE` and attached to the ticket, `judge.md`                                                                                      | -                                                                                                   |
| **8. Forecast and report**: the forecast, "not measured", reached and settled, interactions by verdict, pairs, first and last scores of the critic. The two old cost limits go                                                                                                                                                                                                                                                                               | done                                                              | `sprint/report.py`, `steward.md`, `close.md`, `test_sprint_report.py`                                                                       | -                                                                                                   |
| **9. Pairs for each card**: played, no pair possible, failed, differs                                                                                                                                                                                                                                                                                                                                                                                        | done                                                              | `engine/crates/vellum_scenario/src/run/pairs.rs`, `vellum_cards/src/command/pairs.rs`, `cards.md`                                           | -                                                                                                   |
| **10. Arena in the gallery**, and lines of `// Provisional` left out of the count of deleted code                                                                                                                                                                                                                                                                                                                                                            | the deleted lines are left out. Arena beside the films is in work | `sprint/gallery.py`, `sprint/report.py`, `test_sprint_gallery.py`                                                                           | needed by January 10. Until then the steward attaches the clips                                     |
| **11. Recordings**: two tickets, for the first five and the other eleven                                                                                                                                                                                                                                                                                                                                                                                     | not done: both tickets are open                                   | [the table of sets](#where-the-recordings-fall-short)                                                                                       | the mechanics without one get the closest interaction Arena is known to have, as "evidence missing" |

`sprint/` stands for `tools/src/vellum_tools/sprint/`, and the tests are in
`tools/tests/`. The planner's tests cover five restarts: a day that is open, a
card that slipped, a batch that is running, a batch file that was filed half,
and days 1 and 2 given up.

### Starting without a trial

There is no trial before the start. The first days measure what a trial would
have.

| Starts                   | What                                                                                                                                                                                                                                                     | Waits for                                                      | About |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- | ----: |
| Sunday, 8:00 PM          | the owner reserves and paces both accounts, and files days 1 to 3                                                                                                                                                                                        | changes 1 to 8                                                 |       |
| Sunday, 10:00 PM         | **The sample**, 200 cards: two Deep batches of 25, one Standard of 50 and one Plain of 100. Each Deep batch has five cards with a rare mechanic, five that no oracle confirmed and five that ask a choice, taken from later days where day 1 has too few | nothing                                                        |   $20 |
| Sunday, 10:00 PM         | **Design** of day 3                                                                                                                                                                                                                                      | nothing                                                        |   $50 |
| Monday, 6:00 AM          | the steward's extra run                                                                                                                                                                                                                                  | nothing                                                        |       |
| Monday, 8:00 AM          | the other 400 cards of day 1, and the vocabulary of day 2                                                                                                                                                                                                | nothing, unless the steward holds them back                    |   $65 |
| Monday, 10:00 PM         | day 2, 800 cards; **builds** of day 3, about 8 records for its 13 mechanics; vocabulary of day 3; design of day 4                                                                                                                                        | the builds on the design of day 3, and day 2 on its vocabulary |  $300 |
| Tuesday, 10:00 PM        | day 3, 1,007 cards; builds and vocabulary of day 4; design of day 5                                                                                                                                                                                      | the same, a day later                                          |  $275 |
| Wednesday, about 6:00 AM | the family review of day 3                                                                                                                                                                                                                               | all its builds                                                 |   $12 |
| Thursday, 7:00 AM        | `claude-c` starts its week, and the design of the seven everyday keywords of days 1 and 2 begins                                                                                                                                                         |                                                                |       |

With about $150 for repairs, the steward and the daily oracle tickets this comes
to about $870, of the $1,020 that `claude-b` has for three days. The interface
gets about four tenths of it, and the rest of the first two weeks makes up the
difference to half.

**On Monday at 6:00 AM** the steward lists the batches that finished, failed and
are still running, and measures only the first. For each level it compares the
price of a card with the plan, and applies it to the cards of that level that
are left, because a plain average of the sample would count Deep cards too
little. It opens ten rows of the files of outcomes at random and checks that the
evidence they claim exists. Then it decides:

| Found                                                                | Then                                                                |
| -------------------------------------------------------------------- | ------------------------------------------------------------------- |
| the forecast fits                                                    | the other 400 cards go on                                           |
| it doesn't fit                                                       | the cuts of [the forecast](#the-forecast), before more cards start  |
| a claim without evidence, or a landing refused over the instructions | the skill is corrected, and one more batch of that level runs first |
| fewer than three batches finished                                    | no price is set. The steward looks again when the third is done     |

**What a mechanic costs, and whether the critic is strict enough, can't be known
on Monday.** That is decided when the family of day 3 has passed its review, on
Wednesday. The first look at the whole forecast follows `claude-c`'s reset on
Thursday, and the next is on Sunday, January 10.

**If the first batches go badly**, days 1 and 2 are spent on repairing the
routine. Their 1,400 cards are spread over the other 29 days, about 48 more a
day.

## How we will know it worked

**Required.** The sprint failed at something if one of these doesn't hold on
February 3, and the last report says so in its first line.

| Required                                                           | December 31       | February 3             | Measured by                                        |
| ------------------------------------------------------------------ | ----------------- | ---------------------- | -------------------------------------------------- |
| Cards of the starting commit that are reached or withdrawn         | 0 of 30,588       | all                    | the files of outcomes, against the starting commit |
| Open items without a ticket, a reproducible case or a reason       |                   | 0                      | the same files                                     |
| Interactions changed by the sprint without a verdict               |                   | 0                      | the check of the mechanic records                  |
| Interactions that landed as a mismatch with Arena                  | not known         | 0                      | the same check, and the family reviews             |
| Hidden information that shows, lost choices, controls out of reach |                   | none open              | repairs of priority 1                              |
| Card actions that stand beside Pass                                | 0 since the setup | 0                      | the frame check                                    |
| AI and client speed                                                | the limits        | within the same limits | `just count-gate`, `just client gate`              |

**Targets.** These may be missed. The report gives the number, the trend and the
reason, and never counts a missed one as done.

| Target                                                     |          December 31 | February 3                                                                 |
| ---------------------------------------------------------- | -------------------: | -------------------------------------------------------------------------- |
| Cards that are settled, and not only reached               |            not known | reported each day. A number is set on January 10 from the first week       |
| Mechanics with a complete record                           |             2 of 339 | all                                                                        |
| Interactions with "evidence missing"                       |            not known | each listed with the search that was made. Fewer than a quarter of all     |
| Entries of "Not seen in Arena" that a recording can settle |   290 entries in all | each one that a family of the sprint touches was searched for              |
| Cards that no oracle fully confirmed                       |                1,496 | under 1,200                                                                |
| Cards whose text differs in wording from the Oracle text   |                2,635 | under 2,000                                                                |
| Cards that play differently with a stack of tokens         |            41 of 790 | 0 outside the list, and the list shorter than after the run over all cards |
| Bugs whose fix guards the class, and not the example       |               1 in 6 | 1 in 2, for the sprint's bugs                                              |
| Refusals that point at the object responsible              |              3 kinds | every one that has an object                                               |
| Prompts that take longer to understand than before         |         not measured | none of a fixed set of 40, chosen before the start                         |
| Lines of card definitions and vocabulary                   | counted at the start | fewer, without counting the 30,588 deleted `// Provisional` lines          |
| Quota used each day, by account                            |            0% to 86% | 12% to 16%                                                                 |

The fixed set of 40 prompts takes the place of "fewer words every week", which
would reward cutting words that Arena uses. Before the start and on January 31,
a new critic gets a picture of each and says what it asks and what each button
does. Arena's wording is never cut to improve the number. The target for wording
is lower than before for the same reason as the one for oracles: 2,635 cards
have almost as many different notes, and 31 vocabulary tickets can settle about
20 cards each.

## Risks

- **The prices are guesses.** Nobody has measured what a Deep batch costs with
  its rulings, scenarios, pictures from two seats and repairs. The sample of
  Sunday night measures two such batches, and the forecast carries every error
  forward. An error of a quarter in the price of a record alone uses up more
  than the reserve.
- **A mechanic that Arena has can't be seen.** 74 mechanics are on Arena and in
  no recording. Without new ones they ship as "evidence missing", and some will
  turn out wrong.
- **Nothing was tried first.** A flaw in the routine reaches real cards. The
  sample of Sunday night limits it to 200 cards, and the owner's first gallery
  comes after about 6,400.
- **Much changes just before the start.** Eight changes to the tools are needed
  by Sunday evening. Each has a way to go on without it, but if several are
  late, days 1 and 2 run mostly by hand.
- **Sonnet writes interfaces that work but aren't beautiful.** The design is
  therefore complete before Sonnet starts, with the feel, timing and sound
  decided, and the critic doesn't know who built it. If the critic fails more
  than a third of the builds in its first round in the first week, the steward
  moves money from card batches to design.
- **Effects pile up.** 338 mechanics with effects can make a noisy game. The
  critic's sixth and seventh lines, the family reviews and the Quiet level hold
  this back. The Sunday gallery also shows one ordinary full game turn, where
  the noise would show.
- **Landings collide.** Twenty batches a day edit different files, but the
  vocabulary and shared prompts are edited by all. Those tickets run the day
  before, one for each family, and the shared files have one writer each.
- **A removed line hides a weak card.** This follows from the decision that a
  line goes once the sprint has reached the card. The files of outcomes say what
  is left, and every report shows settled beside reached.

## Choices made while writing this plan

The owner didn't decide these. Each is a default that he can change at any time:

- The interface gets half of the budget, measured over a week.
- A tenth of the money is held back for errors of the forecast.
- The targets for oracles and wording are lower than in the first version,
  because the money for them can't reach the old ones.
- Deep is for about 6,500 cards in place of 16,400.
- A card goes with its rarest mechanic, and the calendar has the 31 families
  above.
- Mechanics have three levels of presentation, with about 60 at the top.
- Work on a family starts two days before its cards.
- The critic judges each build before it lands, and a second Opus session
  reviews each family after.
- The steward runs on Sonnet, because Opus is kept for design, complex engine
  work and the critic.
- The machinery behind the provisional line is removed at the end, except what
  `just card ingest` needs, and later sets land finished.
- Days 1 and 2 are smaller, and take the place of a trial.
- Setup tickets may run on any account.
