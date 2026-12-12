# Ignite Checks 2.0: a design proposal

This is one independent proposal for the next version of Ignite's checks and
landing workflow. It was written without reading any other proposal. It changes
Ignite in place, one step at a time, and every step names the measurement that
says whether it worked.

Ignite's current design is `docs/ignite.md`. This document uses its terms: the
**gate** is the set of checks `ignite land` runs before a change reaches
`staging`, a **tip round** is one run of tip verification, and a **regression**
is a check that passed at the last verified commit and fails at the tip.

All figures come from the hub's database and `git log` on 2026-12-12. Unless a
section says otherwise, "last week" is December 5 at 2:00 PM to December 12 at
2:00 PM Pacific, and "the last three days" is December 9 at 2:00 PM to December
12 at 2:00 PM Pacific. CPU is measured in CPU-hours: one core busy for one hour.

## Summary

The workflow is limited by CPU, and most of that CPU is the compiler. Last week
the fleet spent 2,765 CPU-hours in commands Ignite ran. 61% of it compiled Rust
and 39% ran checks. Agents spent 16% of their time thinking and 56% waiting for
a build, a check or a core.

Three findings shape the proposal:

1. **The amount of test execution is already at the level the owner wants. The
   cost is elsewhere.** A landing runs about 18 CPU-minutes of checks in its
   gate, which is three minutes on six cores. A tip round runs about 25
   CPU-minutes of checks. What costs is that every landing compiles about 1.4
   CPU-hours, that the same change is built and checked in three places (the
   author's tree, the gate and the tip), and that the tip is verified about 90
   times a day.
2. **`master` stalls because failures are found one at a time, not because
   landings are too fast.** During the six landing freezes of December 9 to 12,
   new regression tickets were filed at 1.09 an hour. Outside the freezes the
   rate was 0.90 an hour. The freeze stopped product work and did not slow the
   arrival of failures, because the failures were already on `staging` waiting
   to be found.
3. **Tests grow faster than the CPU that runs them.** The number of `#[test]`
   functions in `engine/` and `client/` rose from 3,829 to 6,133 in ten days. Of
   the regression tickets that closed last week, 52% did not fix product code.

The proposal:

- **Four stages, each with a fixed CPU budget and a rule for completing.** A
  check lives in exactly one stage: the author's own run, the gate, the
  candidate round, or the nightly run. A stage always finishes its set, so no
  check is ever "unverified for three days".
- **Candidate rounds replace continuous tip verification.** Every two hours one
  fixed commit of `staging` is verified completely: every check in the stage, on
  every required platform, with every failure reported at once. `master` moves
  to the newest commit that the round shows to be clean.
- **A regression is reverted or its check is switched off.** A failure with one
  confirmed culprit ends in one of two automatic actions within the round. No
  separate regression ticket is filed for it, and `master` does not wait for a
  fix.
- **No automatic landing freeze.** With the two changes above, the model below
  puts `master` 2.6 hours behind `staging` on average and not more than six.
- **Builds count against the gate's budget.** The gate compiles the packages the
  change edits and type-checks the workspace. Everything downstream is built
  once per candidate round, for everyone.
- **A fixed CPU budget per check family.** A new test displaces the least
  valuable test of its family from its stage. Tests that have only ever failed
  for non-product reasons are deleted in weekly batches.

**The estimate is 6.3 product landings promoted to `master` an hour, about 150 a
day, within a range of 5.2 to 8.2.** The fleet recorded 4.1 an hour from
December 9 to 12. The figure is today's rate without freezes (4.9) times the
saving in CPU per landing (1.29).
[Estimated throughput](#estimated-throughput) derives it, and compares it with
stricter landing, an exhaustive gate, a daily release cut and epics on a branch
at the same CPU.

## What last week shows

### Where the CPU goes

CPU-hours of commands Ignite ran last week, on all machines including cloud
containers:

| Work                                                 | Building | Running checks | Total | Share |
| ---------------------------------------------------- | -------: | -------------: | ----: | ----: |
| In the author's tree (`ignite test`, `ignite check`) |      665 |            450 | 1,115 |   40% |
| In the gate (`ignite land`)                          |      561 |            362 |   923 |   33% |
| Tip verification and culprit searches                |      429 |            261 |   690 |   25% |
| Idle work and the rest                               |       31 |              6 |    37 |    1% |
| Total                                                |    1,686 |          1,079 | 2,765 |       |

About 1,230 tickets landed in that week, so one landing cost 2.25 CPU-hours: 82
minutes of compiling and 53 minutes of running checks.

The three machines ran 2,330 of those CPU-hours and cloud containers 434. Each
machine's whole CPU was 57% to 75% busy on average, with 4 to 14 cores' worth of
commands queued on jarvis and cygnus. Commands waited 640 hours for cores, which
is 44% on top of the 1,450 hours they ran. Each machine had only three to five
workers working at a time: the fleet carries about ten concurrent workers.

Agents' time over the same week, from the efficiency store (51,774 agent
minutes):

| Activity                                                         | Share |
| ---------------------------------------------------------------- | ----: |
| Waiting for `ignite test`, `ignite land`, `ignite wait` or cores |   56% |
| The model working                                                |   16% |
| Everything else (reads, edits, other commands)                   |   28% |

Compile time by crate, over the last three days (860 CPU-hours recorded by the
compiler wrapper):

| Crate                        | Compiles | CPU-seconds each | CPU-hours |
| ---------------------------- | -------: | ---------------: | --------: |
| `vellum_scenario`            |    3,467 |               79 |        79 |
| `vellum_search_frozen`       |    3,089 |               87 |        77 |
| `vellum_rules` (test binary) |    1,343 |              107 |        42 |
| `vellum_session`             |    3,486 |               38 |        38 |
| `vellum_search`              |    3,149 |               38 |        34 |
| `vellum_inspect`             |    1,824 |               57 |        30 |
| `app_client`                 |    1,842 |               44 |        23 |
| `game_probe`                 |    1,725 |               44 |        22 |
| `vellum_cli`                 |    3,132 |               24 |        21 |

The first two crates took 18% of all compile time. Both sit downstream of the
kernel, the rules and the cards, so any engine change recompiles them.
`vellum_search_frozen` is 1,051 lines of source and takes 87 CPU-seconds each
time.

### What one product ticket costs

The 370 tickets with no repair or upkeep label that landed on the fleet's
machines in the last three days:

| Per ticket                            | Median | Mean | 90% |
| ------------------------------------- | -----: | ---: | --: |
| Minutes from claim to landing         |     36 |   60 | 152 |
| Builds started                        |      6 |  9.4 |  21 |
| CPU-minutes building                  |     17 |   42 | 100 |
| CPU-minutes running checks            |     11 |   24 |  55 |
| Minutes its commands waited for cores |      7 |   20 |  47 |
| Files in the landing                  |      8 |   17 |  37 |

The mean ticket's commands built for 19 minutes, ran checks for 16 and waited
for cores for 20, out of 60 minutes from claim to landing.

A ticket has a fixed cost that does not depend on its size:

| Files in the landing | Tickets | CPU-minutes | Median minutes to land |
| -------------------- | ------: | ----------: | ---------------------: |
| 1                    |      31 |          22 |                     17 |
| 2 to 3               |      64 |          29 |                     20 |
| 4 to 7               |      80 |          34 |                     24 |
| 8 to 15              |      76 |          73 |                     51 |
| 16 or more           |     119 |         114 |                     61 |

A one-file ticket costs 22 CPU-minutes and 17 minutes. Each further file adds
about 3 CPU-minutes. Of last week's 1,583 `feat`, `fix`, `perf` and `refactor`
commits, 35% changed 30 lines or fewer.

The gate's budget is 60 seconds of checks chosen by score. The gate's real cost
was a median of 31 and a mean of 63 CPU-minutes per landing, because builds, the
always set, edited checks, recent catches and checks of a change's own inputs
are all outside the budget. 90% of the gate's build time was spent in the
ticket's own tree, building products the author's own tests had not needed.

### `master` and the landing freeze

From December 8 at midnight to December 12 at 1:00 PM Pacific:

| `master` behind `staging` by | Share of the time |
| ---------------------------- | ----------------: |
| Nothing                      |                1% |
| More than 1 hour             |               72% |
| More than 2 hours            |               61% |
| More than 6 hours            |               25% |

The average was 3.7 hours. In the week, 117 tips were verified, 193 failed and
116 were overtaken by a newer tip.

Six landing freezes ran between December 9 at 12:36 PM and December 12 at 12:36
PM Pacific. They lasted 2.5 to 6.0 hours each and 22 hours together, which is
27% of that period.

| December 9 at 4:00 AM to December 12 at 1:00 PM | Frozen | Not frozen |
| ----------------------------------------------- | -----: | ---------: |
| Hours                                           |     22 |         59 |
| Landings an hour                                |    1.5 |       10.5 |
| Product landings an hour                        |      0 |        5.6 |
| CPU-hours used an hour                          |   13.0 |       18.9 |
| Regression tickets filed an hour                |   1.09 |       0.90 |

The last row is the important one. A freeze removes six of every seven landings
and failures are found no more slowly. The failures found during a freeze were
already on `staging`. In the two hours after each freeze the rate fell to 0.25
an hour, because the freeze had found what there was to find, and in the
remaining hours it was 1.06. They were hidden because a tip round stops at its
first failure, chooses a different slice of checks for each tip, and leaves the
checks past its budget for later. A freeze works because the tip stands still
long enough for rounds to find everything. It buys that at the price of all
product work.

Freezes also leave the fleet partly idle and waste work that was already done.
The fleet used 13.0 CPU-hours an hour while frozen against 18.9 otherwise. 149
claims ended in a release because a freeze refused the landing, and another
worker later had to pick each ticket up again.

### Regressions

Ignite filed about 20 regression tickets a day, one for every nine landings. A
regression ticket took a median of 26 minutes of work, and was open for a median
of 37 minutes, but the mean was 5.6 hours: a few stay open for most of a day.

What the 152 regression tickets that closed last week turned out to be, by the
rule in `docs/ignite.md` ("Regression tickets"):

| Outcome                                   | Tickets | Share |
| ----------------------------------------- | ------: | ----: |
| Product: the fix changed product code     |      73 |   48% |
| Test only: the fix changed only tests     |      33 |   22% |
| Harness: the fix changed shared test code |      16 |   11% |
| None: closed with nothing landed          |      30 |   20% |

Why did the culprit's own gate not catch these? For the 57 pairs of a culprit
ticket and a check family that the hub recorded, the family had run in the
culprit's gate in 42 (74%). The product was built, the family was listed, and
the failing check was not chosen. Only 18% of the week's failing checks were
attributed to a culprit ticket at all.

`ignite gate replay` over the same week says how well a score can choose. To
keep 95% of the week's product catches, a gate would have to run every check
down to a score of 6.3e-8, which costs 3.3 million billion instructions per
gate, about 50 CPU-hours. The current threshold is 2.85e-4. A check's past
failure rate does not predict which check a given change will break. Choosing by
score alone cannot make a cheap gate catch most regressions, so the design must
make late catches cheap rather than rare.

### Tests grow faster than the CPU

| Date        | `#[test]` functions in `engine/` and `client/` | Rust lines there |
| ----------- | ---------------------------------------------: | ---------------: |
| December 2  |                                          3,829 |          628,000 |
| December 8  |                                          4,923 |          769,000 |
| December 12 |                                          6,133 |          910,000 |

Test functions grew 60% in ten days, which doubles them every 15 days. In last
week's commits, files under test paths gained 139,000 lines and lost 25,000.
That is 34% of all the code added. 551 of the 939 `fix` commits and 335 of the
428 `feat` commits edited a test file. The interface family lists 216,000
checks.

The fleet's CPU did not grow. Without a cap, a doubling of tests every two weeks
becomes a doubling of check time, and check time is already 39% of the CPU.

### Which families catch product bugs

Last week's check CPU by family, across the author's runs, the gate and the tip,
against what each family's regression tickets turned out to be:

| Family                 | CPU-hours | Product | Test only | Harness or none |
| ---------------------- | --------: | ------: | --------: | --------------: |
| `client-interface`     |       281 |      29 |         2 |               6 |
| `client-test`          |       204 |      15 |        14 |              10 |
| `script`               |       155 |       0 |         0 |               0 |
| `oracle`               |        91 |       2 |         1 |              13 |
| `rust`                 |        72 |      15 |        13 |               7 |
| `recording-references` |        52 |       0 |         0 |               0 |
| `client-autoplay`      |        36 |      13 |         0 |               3 |
| `counts`               |        17 |       5 |         0 |               2 |
| `pytest`               |        10 |       5 |         4 |               5 |

Three families take 60% of the check CPU. `client-autoplay` and `counts` are the
best value: 18 product catches for 53 CPU-hours and no test-only repairs.
`client-test` and `rust`, the hand-written unit tests, produce almost as many
test-only repairs as product catches. `script` and `recording-references` cost
207 CPU-hours and produced no regression ticket. Most of their cost is listing:
the `script` family's listing plays every card moment whenever an engine file
changes.

This table has a blind spot. It counts only failures found after landing. A
check that fails in the author's gate and makes the author fix a product bug
never appears, and neither does one that fails in the gate and makes the author
update the test. Ignite records that a gate command failed and not what the
author then changed. The design adds that record, because it is the missing half
of the answer to "which tests matter".

### One epic worked by one session

On December 11 and 12, one interactive session on multivac implemented the
rebuild of the out-of-game menus: 27 tickets, landed one by one through
`ignite land`, usually with two tickets in flight. It began at 3:49 PM and
landed its last ticket at 8:51 AM Pacific. A landing freeze stopped it for six
of those 17 hours.

| Per landed ticket      | That session | Pool, client-only tickets of 8 or more files |
| ---------------------- | -----------: | -------------------------------------------: |
| Tickets                |           27 |                                           11 |
| Files (median)         |           16 |                                              |
| Minutes (median)       |           44 |                                           30 |
| CPU-minutes building   |           19 |                                           16 |
| CPU-minutes of checks  |           11 |                                           11 |
| Regressions attributed |            0 |                                              |

The session's tickets cost the same CPU as comparable pool tickets. Against all
pool tickets of 16 or more files, which average 114 CPU-minutes, the session
looks four times cheaper, but that comparison is unfair: client-only changes are
cheap to build, and the expensive tickets are the ones that touch the engine.
What the session did better was land about 2.5 tickets an hour of unfrozen time
from one conversation, with twice the files per ticket and no regressions. The
pool lands about one ticket per worker-hour. This is one sample and one kind of
work, so it supports a trial and not a conclusion.

### What the simulator can answer

The Ignite simulator (`ignite-sim`) was run in `--fast` mode on its baseline and
on four variants: no freeze, revert on a product regression, revert on every
regression with no freeze, and `land.report = "stream"`. Every difference
between scenarios was inside the spread between seeds, and the `stream` variant
was identical to the baseline.

The baseline shows why. Its simulated workers are idle 64% of the time and wait
for commands 3% of the time, where real agents wait 56%. Its total is right: it
lands 86 product tickets a day and the fleet landed 88 by the same
classification. But CPU does not limit the simulated fleet, so a policy that
saves CPU changes nothing in it, and its freezes cost almost nothing because
idle workers lose nothing by waiting.

The simulator is still the right tool for questions about which checks to
delete, since it replays real checks and real defects. For the questions here it
first needs a baseline in which commands queue for cores as they really do.
Until then the analysis below uses direct arithmetic on the recorded figures and
one small model of promotion.

## The model

### Throughput is CPU divided by CPU per landing

The fleet delivers a nearly fixed amount of CPU, about 395 CPU-hours a day. Each
landing consumes 2.25 CPU-hours. Product landings per day are therefore

```text
landings = CPU available / CPU per landing
```

and every proposal below is judged by what it removes from the denominator. The
second effect is on queues. Commands wait for cores for 45% as long as they run.
Waiting grows as `load / (1 - load)`, so it falls faster than the load does: the
same saving that lowers CPU per landing by a third lowers the time each command
waits by more than half, until the pool starts more work to use the room.

### Why `master` stalls

Call `a` the rate at which regressions reach `staging` and `S` the time from a
bad landing until its repair is verified. A tip can be promoted only when no
regression is outstanding. If regressions arrive at random and are repaired
independently, the share of time with none outstanding is

```text
P(tip is clean) = exp(-a × S)
```

and the mean length of a stall, once one starts, is `(exp(a × S) - 1) / a`.

Last week `a` was about one an hour. `S` is the time to find the failure, wait
for a worker, fix it, land the fix and verify the new tip. With a mean of 5.6
hours from filing to close alone, `a × S` is about 6 and `exp(-6)` is 0.2%,
which agrees with `master` being level with `staging` 1% of the time.

The formula gives two ways out, and only two:

- **Lower `S`.** At `S` of 45 minutes, `exp(-a × S)` is 45% and a stall lasts a
  mean of 1.1 hours. A fix written by an agent cannot be that fast. A revert
  can.
- **Lower `a`.** Halving the regressions that reach `staging` squares the
  figure: 0.2% becomes 4% at today's repair times. It helps, but not enough by
  itself.

A freeze lowers `a` to zero for ordinary landings, which is why it works, and
why it costs all product work while it lasts.

### Policies compared

A small simulation in one-minute steps compares policies. Landings arrive at
10.3 an hour. Each breaks a check with probability 0.103. A repair written by an
agent takes a log-normal time with a median of 36 minutes and a 90th percentile
of 3.2 hours, as recorded. The appendix gives the rules in full. The first row
is what the model says about today's policy, to compare with what was recorded.

| Policy                                                       | Landings an hour | Mean lag, hours | 90% lag | Time over 6 hours | Time frozen | Promotions a day | Rounds a day |
| ------------------------------------------------------------ | ---------------: | --------------: | ------: | ----------------: | ----------: | ---------------: | -----------: |
| Recorded, December 8 to 12                                   |              8.0 |             3.7 |         |               25% |         27% |               10 |     about 90 |
| Today: continuous rounds, fix forward, freeze at 6 hours     |              7.4 |             5.5 |    12.4 |               33% |         33% |                9 |           46 |
| Today without the freeze                                     |             11.4 |            14.3 |    36.4 |               60% |          0% |                4 |           46 |
| Today with half the regressions                              |              8.9 |             3.7 |     9.2 |               18% |         18% |               17 |           46 |
| Round every 1 hour, revert or switch off                     |             10.8 |             3.8 |     8.0 |               18% |          0% |                8 |           24 |
| Round every 1 hour, and promote the clean prefix             |             10.8 |             2.1 |     3.2 |                0% |          0% |               18 |           24 |
| Round every 2 hours, and promote the clean prefix            |             10.8 |             2.6 |     3.9 |                0% |          0% |               12 |           12 |
| Round every 3 hours, and promote the clean prefix            |             10.8 |             3.9 |     5.7 |                6% |          0% |                8 |            8 |
| Round every 2 hours, clean prefix, every regression reverted |             11.4 |             3.1 |     4.2 |                0% |          0% |               12 |           12 |

"Lag" is how far `master` is behind `staging`. "Promote the clean prefix" means
that a round which finds failures still moves `master` to the last commit before
the first culprit.

What the table says:

- The model of today's policy lands 7.4 an hour with 33% of the time frozen. The
  record is 8.0 and 27%. The model is close enough to compare policies with. It
  has one verifier where the fleet has two, so it counts half the recorded
  rounds.
- Switching the freeze off without changing anything else is worse for `master`,
  as the December 4 experiment found.
- A scheduled round with automatic repair removes freezes and keeps the lag
  where it is today. Promoting the clean prefix is what makes the lag small and
  bounded: without it, most rounds of 15 to 20 landings contain at least one
  failure and promote nothing.
- A round every two hours gives a mean lag of 2.6 hours with 12 rounds a day. A
  round every hour gains half an hour for twice the rounds. Every three hours is
  where the lag starts to pass six hours.
- The result does not depend on how many failures end with the check switched
  off. Reverting every one gives nearly the same lag.

The model's landing rate rises from 7.4 to 10.8 an hour because it treats frozen
hours as lost. The record is more cautious. Some of the work done during a
freeze lands after it, so [Estimated throughput](#estimated-throughput) counts
the loss from the CPU the fleet actually used, not from whole hours.

### How large a batch should be

A verification round has a fixed cost `F` (its builds and the checks whose
inputs changed), so verifying `k` landings together costs `F / k` each. A larger
batch needs a longer search for each culprit, about `log2(k)` probes, and delays
the news of a failure by the round's interval.

Today a tip round that runs checks costs about 1.1 CPU-hours and covers about
two landings: 34 CPU-minutes per landing. A candidate round every two hours
covers 15 to 20 landings. It costs about 5.5 CPU-hours: 1.7 building, 3 running
its whole budget of checks, and 0.8 searching. One search per round, which runs
every failing check at each commit it probes, needs about five builds whatever
the number of failures.

So batches of two hours cut the cost of verifying `staging` from 34 to about 23
CPU-minutes per landing, while running a complete set of checks instead of a
slice. Three hours makes it 15. The lag grows by the interval, and
[Estimated throughput](#estimated-throughput) sets the two against each other.
This is the empirical answer to "is it more efficient to gather a batch, fix
everything and then promote": yes, with batches of hours, not days, and provided
that repair is automatic.

### What a late catch costs

A check belongs in the gate when the chance that this change breaks it, times
the extra cost of finding the failure late, is more than the cost of running it.
Today a late catch costs a regression ticket (about 100 CPU-minutes and 26
minutes of a worker), a culprit search, and a share of a stall. A check that
costs 10 CPU-seconds is then worth running in the gate if it fails for one
change in 600.

With automatic revert the late catch costs one search and one resumed session.
That is cheaper, and it removes the stall, so fewer checks earn a place in the
gate. This is the opposite of the usual instinct to make the gate stricter after
every escape. The gate replay above explains why the instinct fails: no
affordable gate catches most of what breaks.

## The design

### The objective

Ignite's objective is **product landings promoted to `master` per hour, at a
fixed level of checking**. A product landing is one the efficiency measures
already classify as product: it changes a file under `engine/`, `client/` or
`data/` that is not a test, its commits are not `style`, `test`, `docs` or
`chore` commits, and its ticket is not a regression, a flaky check, upkeep or
documentation. By that rule 619 of last week's 1,219 landings were product
landings.

The count can be inflated by splitting work, so three figures are reported
beside it and a change to the workflow counts as an improvement only if none of
them gets worse:

- **Product lines changed per day**, which does not rise when tickets are split.
- **Reverts and regressions per 100 product landings**, which is the quality of
  what lands.
- **Bug reports from play per week that trace to a landing**, which is the
  quality of what the checks let through.

The "fixed level of checking" is the two budgets below. They are settings. They
change only by a deliberate commit, never as a side effect of a new test.

### Four stages

Every check belongs to exactly one stage. Each stage has a CPU budget for one
run, a rule for what it does when its checks cost more than the budget, and a
guarantee that a run completes.

| Stage     | When                                           | Budget for one run                            | Who waits for it | A failure                                     |
| --------- | ---------------------------------------------- | --------------------------------------------- | ---------------- | --------------------------------------------- |
| Author    | `ignite test`, as the author chooses           | None                                          | The author       | Is the author's to fix                        |
| Gate      | `ignite land`, before `staging`                | 12 CPU-minutes of checks and the builds below | The author       | Refuses the landing                           |
| Candidate | Every 2 hours, before `master`                 | 180 CPU-minutes of checks                     | Nobody           | Reverts the culprit or switches the check off |
| Nightly   | Once a day, on idle cores and cloud containers | 60 CPU-hours                                  | Nobody           | Files one product ticket once confirmed       |

The budgets are the owner's starting figures in CPU terms. Twelve CPU-minutes is
two minutes on the six cores a landing gets. 180 CPU-minutes is about ten
minutes on the cores of the machines that verify. A check that must pass on each
platform counts once for each. Twelve candidate rounds a day spend 36 CPU-hours
on checks, which is what tip verification spends today.

A family is assigned to a stage in its manifest, and gets a share of that
stage's budget (see [A budget per family](#a-budget-per-family)). When a
family's checks cost more than its share, the most valuable run and the rest
move to the next stage. At the nightly stage the rest are sampled in rotation.
So every check has a stated place and a stated age: the status page shows, for
each family, its stage and the commit and time of its last complete run.

This answers the question about "macOS checks have been unverified for three
days". That line exists because today a family too expensive for the tip budget
is owed after `master` moves, and every new tip cuts its run short. In this
design a family is either in the candidate stage, where it is complete at every
promotion, or in the nightly stage, where the page says how old its last
complete run is, or it is deleted. No check is owed.

### The gate

The gate keeps its job: stop a change that is broken on its own. It changes in
three ways.

**Builds are inside the budget.** The gate builds two things: the type check of
every workspace the change touches, which stays in the always set, and the test
binaries of the packages the change edits. It does not build a product that only
checks downstream of the change need, such as the client's binary for an engine
change. Those checks run in the next candidate round, where the product is built
once for all 20 landings of the batch. Today 61% of the gate's CPU is building.

**The budget covers everything.** The 12 CPU-minutes include the always set, the
tests the change edits, the checks of the change's own inputs and recent
catches. They are taken in that order, and what does not fit is listed in the
landing's output and left to the candidate round. Today those four groups are
outside the budget and are most of what the gate runs.

**A family lists only what the change can affect.** The `script` family plays
every card moment to list its checks whenever an engine file changes. In the
gate it plays the moments of the cards the change edits. The full play of every
moment happens once per candidate round.

Reporting changes slightly. `ignite land` still returns at the first confirmed
failure, so the author starts on the fix at once. The family that failed runs to
its end in the background, within the budget, and the next `ignite land` or
`ignite check` of the change begins by printing what else failed. Other families
stop. A regression ticket holds 3.5 failing checks on average, and a family's
checks read mostly the same inputs, so finishing the family saves round trips.
Finishing the other families would not, because the fix changes their inputs and
they run again anyway.

The recheck of a landing replayed onto a newer tip (`[land] recheck_builds`)
stays. It costs about 3% of the fleet's CPU and keeps `staging` compiling.

### Candidate rounds

A **candidate round** verifies one fixed commit of `staging`. Other projects
call this a release train.

1. Every two hours the hub names the newest commit of `staging` as the
   candidate, and each platform's verifier works on that commit. With no new
   landings there is no round. A candidate that does not compile is handled as
   today: the landing that broke the build is reverted.
2. It builds each product once and runs every check of the candidate stage whose
   inputs changed since the last promoted commit. It does not stop at a failure,
   and a newer tip does not interrupt it. Results are cached by input hash as
   today.
3. If any check failed, the round runs one culprit search for all of them. At
   each commit it probes, it runs every failing check that has no culprit yet.
   The candidates are the batch's landings that changed a failing check's
   inputs.
4. Each failure with one confirmed culprit is repaired automatically (next
   section). A failure is confirmed when the check fails at the culprit, passes
   at the commit before it, and fails again on a second run.
5. `master` moves to the candidate if no check failed. Otherwise it moves to the
   last commit before the earliest culprit. A failure with no single culprit
   holds `master` before the earliest landing it could be.

Step 5 promotes a commit on which the round did not run every check. The
reasoning is that every check passed at the candidate except the failing ones,
and each failing check passed just before its own culprit. The only way the
promoted commit can be wrong is a check that was broken and repaired again
inside the batch, before the first culprit. That fault is already repaired on
`staging`, and the next round's promotion passes it.

The round is the only thing that moves `master`. Tip verification after each
landing, the split of checks into "before `master` moves" and "after", carried
checks, owed families, sweeps and stale-check rules all exist to approximate a
complete run under a moving tip. A round on a fixed commit is the complete run,
so those rules go.

`green`, the ref new work starts from, no longer needs a round of its own. A
landing's gate, or its recheck after a replay, already runs the build checks on
the exact commit it pushes, so `green` moves to that commit when the landing is
pushed. A build that fails only on another platform is found by the next round
and reverted.

### Revert, or switch the check off

When a round confirms that one landing broke a check, Ignite does one of two
things, chosen by the check's record:

- **Switch the check off** when the check has shown that it detects change
  rather than bugs: in the last 30 days it has at least one test-only, harness
  or no-change outcome and no product catch, or it is flaky. The check stops
  holding anything. It joins that week's deletion batch for its family.
- **Revert the landing** otherwise. Ignite pushes a revert to `staging`, reopens
  the culprit's ticket with the failure, and resumes the session that wrote it
  where it can. The ticket's next gate runs the check that failed.

A protected check (the oracle families, lints and formatters) is never switched
off. A revert that does not apply cleanly, or that does not compile, is not
pushed: the failure gets a regression ticket and is fixed forward, as every
regression is today. So does a failure with no single culprit.

Reverting is the default because its mistakes are cheap. If the check was a good
one, the product bug is off `staging` within the round. If the check was a bad
one, the author updates the test and lands again, which is the work today's
test-only regression ticket gives to a stranger. Either way it costs about one
resumed session, and `master` does not wait.

This removes most regression tickets. Last week they were 11% of all landings.

### No landing freeze

The automatic freeze at six hours is removed. The operator's emergency pause
stays.

The freeze exists to make the tip stand still so that rounds can finish, and to
stop new failures from arriving while old ones are fixed. A candidate round
already verifies a commit that stands still, and automatic repair means that
failures leave `staging` within the round that finds them. In the model the lag
passes six hours only when rounds are three hours apart.

A lag that does grow now means Ignite itself is failing: a machine cannot build,
a round cannot finish, or failures have no culprit. That is worth one ticket.
When three rounds in a row promote nothing, Ignite files a single incident
ticket that names which of those it is, and the next round's commands run ahead
of agents' commands until `master` moves.

The tickets titled "Landings frozen: master has not moved for 6 hours" and the
postmortem filed with each go away with the freeze. Last week there were seven
of each. Three of the seven freeze tickets closed with nothing landed: their
work was to wait. The postmortems each produced a change to tip verification,
and the sections of `docs/ignite.md` on tip verification and the freeze now
describe more than a dozen dated incidents, each with the rule added for it.
They are evidence that the mechanism needed replacing, not tuning. The record of
each round (what it ran, what failed, what it reverted, where `master` went) is
the postmortem, kept for every round.

### A budget per family

Each family has a share of its stage's budget in its manifest:

```toml
[family.client-autoplay]
stage = "candidate"
cpu_minutes = 25     # of the candidate stage's 180
```

The shares of a stage add up to its budget, and a check of the manifests fails
when they exceed it. Within a family, checks are ordered by value and run until
the share is spent.

```text
value(check) = (product catches in 30 days + its family's rate × 20) / CPU per run
```

This is today's score with the area term removed. A check that has never run
takes its family's median, so a new test starts in the middle and not at the
top.

The consequence is the cap the workflow lacks. Adding a test does not add CPU.
It pushes the least valuable test of the family past the share and into the next
stage, and from the nightly stage's rotation toward deletion. The gate's output
says so when a change adds tests:

```text
tests    this change adds 14 checks to client-test, 96 CPU-seconds a run;
         the family is at 131% of its share, so 9 checks move to nightly
```

A new test still runs in the gate of the change that adds it, as today.

**What gets recorded.** Each check's record gains the half it lacks. When a gate
fails on a check and the ticket later lands, Ignite compares the landing with
the failure: a landing that edits the check's own file or its expected output is
a `test-updated` outcome, and any other is `product-fixed`. With the outcomes
already recorded for regressions, every check then has four counts: product
catches before landing, product catches after, and test repairs before and
after.

**What gets deleted.** Once a week, for each family, upkeep files one ticket
that lists the checks to delete, with `tier:light`:

- every check switched off by a candidate round that week,
- every check with two or more test repairs and no product catch in 30 days,
- every check that has rotated in the nightly stage for 60 days and never
  failed.

The ticket's acceptance is that the listed tests are gone and nothing was added.
A worker may keep a test only by stating the product bug it would catch and
showing it fail on that bug. Protected checks are never listed. This replaces
the per-check ticket to "delete or redesign", whose usual result was a repaired
change detector.

**Replacing slow checks with fast ones.** A family's share makes the trade
explicit: a check that costs 50 CPU-seconds occupies the place of fifty that
cost one. The dashboard ranks checks by CPU per product catch, and an
improvement ticket to replace a slow check names the faster check that must
catch the same recorded failures. The generic checks of what a player sees
(overlap, off-screen, reachability, duplicates, motion) already work this way:
`client-autoplay` caught 13 product bugs for 36 CPU-hours.

### The interface matrix

`client-interface` has 216,000 checks: each story, from each seat, at each
window size. It is the most valuable family (29 product catches) and the most
expensive (281 CPU-hours). Its checks fail together. A layout change that breaks
a story usually breaks it at several sizes.

- The gate runs the stories of the feature crates the change edits, at two
  sizes: the smallest phone and the default desktop window.
- The candidate round runs every story at three sizes (the smallest phone, a
  tablet and the largest desktop), and at any size where that story failed in
  the last 30 days.
- The nightly run covers the whole matrix.

A failure found only by the nightly run is a product ticket, not a revert: by
then the culprit is a day old. If the nightly run finds failures that the three
sizes miss, the size that found them joins the candidate set for that story.

### Finding bugs by exploration

The nightly stage is where new bugs are looked for. It keeps the existing rule
that idle cores are divided between exploration families by what each has found
per CPU-hour, and adds two things:

- **A schedule and a budget.** 60 CPU-hours a night, shown on the status page
  with what was run and what was found. Portable families run in cloud
  containers so that the night's budget does not come from the fleet (see
  [Cloud](#cloud)).
- **A way into the candidate stage.** A scenario, seed or story that finds a
  product bug in exploration becomes a candidate-stage check with a product
  catch on its record. Exploration is how good tests are found. The budget is
  how they displace bad ones.

Exploration findings never hold `master` and never revert.

### Compile less

Compiling is 61% of the CPU. Four changes, in order of confidence:

1. **Candidate rounds build once per batch.** Tip verification built for about
   90 rounds a day last week, 429 CPU-hours. Twelve rounds a day on two
   platforms is about a quarter of the builds.
2. **The gate builds only the edited packages and the type check**, as above.
3. **Fewer, larger tickets.** See the next section.
4. **The two most expensive crates.** `vellum_scenario` and
   `vellum_search_frozen` took 156 of 860 compile CPU-hours in three days. Each
   gets one ticket whose measure is the `kernel-body` rebuild count
   (`ignite rebuild kernel-body`), with the target of halving that crate's part.
   The first thing to measure is each crate's cost at `opt-level = 0` in the
   `test` profile, which those crates build with `opt-level = 1`: a 1,051-line
   crate that takes 87 CPU-seconds is spending them optimizing code instantiated
   from the engine. If tests of those crates then run slower than the compile
   time saved, the setting stays.

Making tests themselves faster is the smaller lever. Running checks is 39% of
the CPU, and the family budgets cap it.

### Larger units of work

**Bundles.** A one-file ticket pays 22 CPU-minutes and 17 minutes before any
work, and a third of product commits are 30 lines or fewer. Dispatch may hand a
worker up to three ready `tier:light` tickets that name files in the same area
as one claim. The worker makes one commit per ticket and lands them together
through one gate. A revert still takes out one ticket's commit.

**Chains.** A worker that finishes a ticket of an epic takes the next ticket of
the same epic in the same tree and the same conversation when one is ready.
While its landing runs, it may start that next ticket on top of its own commit.
A gate takes a median of 20 minutes of commands, so this recovers most of that
wait. If the landing is refused, the worker fixes it first and rebases its new
work in the same tree. Speculation stays inside one worker's tree. Starting a
ticket on another worker's unlanded commit is not allowed, because a refusal
there would discard two workers' work.

**Epics on a branch, merged at the end: no.** The session that worked the menu
epic did not do this either. It landed each ticket through `ignite land`. A
whole epic merged at once is a single landing of 27 tickets. At one regression
per nine landings, the chance that it breaks nothing is about 4%, the culprit
cannot be searched for inside it, and it conflicts with everything that landed
meanwhile. The measured CPU per ticket was the same as the pool's, so nothing is
saved to pay for those risks.

**One session per epic: a trial.** What that session had was one conversation
holding the whole epic, larger tickets and two in flight. A trial takes the next
two epics whose tickets share crates, works one through the pool and one through
a single chained session per lane, and compares product lines landed per
worker-hour and per CPU-hour, and regressions. The `model-trial` skill's method
of blind comparison applies.

### Cloud

The fleet is fixed at three machines, so more CPU can only come from cloud
containers. They ran 434 of last week's 2,765 CPU-hours. Three kinds of work fit
a Linux container that has no display and starts from a snapshot:

- **The nightly stage's portable families** (`oracle`, `script`, `rust`,
  `pytest`). Nothing waits for them.
- **Card tickets.** A card is one file in the engine, its checks are portable,
  and the engine's crates are the expensive ones to compile. Dispatch offers a
  ticket whose files are all under `engine/cards/` to a cloud worker first.
- **A candidate round's portable families**, once the two above are measured.

Each depends on a container starting with an engine build no older than the last
promoted commit. Without it a container spends its first hour compiling. The
measure for all three is CPU-hours per landing in a container against the same
kind of ticket on the fleet. If a container costs more than twice the fleet's
figure, the work stays on the fleet.

## Estimated throughput

**6.3 product landings promoted to `master` an hour, about 150 a day, within a
range of 5.2 to 8.2.** The fleet recorded 4.1 an hour from December 9 to 12, and
3.7 an hour over the whole week.

### How the estimate is built

**Step 1: what was recorded.** Product landings, by the rule under
[The objective](#the-objective). Every one of them reached `master` later, so
landed and promoted are the same count over a week.

| Period                                              | Hours | Product landings | An hour |
| --------------------------------------------------- | ----: | ---------------: | ------: |
| Last week                                           |   168 |              619 |     3.7 |
| December 9 at 4:00 AM to December 12 at 1:00 PM     |    81 |              332 |     4.1 |
| The hours of that period with no freeze             |    59 |              332 |     5.6 |
| The hours of that period with landings frozen       |    22 |                0 |       0 |

The shorter period is the base for the estimate, because the pool worked through
all of it. Earlier in the week it was not always given work.

**Step 2: today's process without freezes, 4.9 an hour.** The 5.6 an hour of the
unfrozen hours overstates it, because some of the work that landed then was done
during a freeze. The fleet used 1,113 CPU-hours in the unfrozen hours and 286 in
the frozen ones. Of the 286, 77 went to tickets that landed later and 80 to tip
verification, which runs in any case. The other 129 went to repairs, to tickets
that never landed and to commands with no ticket. Counting the 157 as useful,
the 332 product landings cost 1,270 CPU-hours, 3.83 each. That figure carries
the whole workflow: half of all landings are tests, repairs, documentation and
upkeep, and their CPU is in it. At the 18.9 CPU-hours an hour the fleet delivers
when it is not frozen, 3.83 CPU-hours each is 4.9 product landings an hour. If
all 286 frozen CPU-hours were useful the figure is 4.5, and if none were it is
5.6.

**Step 3: less CPU per landing, 1.29 times as many.** CPU-hours a week, against
last week's 2,765 for the same 1,219 landings:

| Change                                                                              |   Now | After | Saved | Confidence                                                                                                     |
| ----------------------------------------------------------------------------------- | ----: | ----: | ----: | -------------------------------------------------------------------------------------------------------------- |
| Candidate rounds every 2 hours, in place of tip verification                        |   690 |   462 |   228 | Medium. 140 building, a quarter of today's rounds; 252 running checks at the full budget; 70 searching.       |
| The gate builds no client binary or client tests for a change with no client file   |   561 |   391 |   170 | Medium. Measured: last week's gates spent 170 CPU-hours building `client` and `client-tests` for such changes. |
| The gate's checks within 12 CPU-minutes, everything included                        |   362 |   245 |   117 | Medium.                                                                                                        |
| Authors' runs of `script` and `recording-references` play only the edited cards     | 1,115 | 1,065 |    50 | Low.                                                                                                           |
| Regressions reverted or switched off, not ticketed                                  |   217 |   162 |    55 | Medium. Assumes a quarter end with the check switched off, and a revert costs what a fix costs today.          |
| Total                                                                               | 2,765 | 2,144 |   621 | 22% less CPU per landing, so 1.29 times the landings.                                                          |

The interface matrix at fixed sizes is not a row of its own. It is how that
family fits inside the two budgets above.

The low end counts only the first, third and fifth rows: 400 CPU-hours, 1.17
times. The high end adds two changes that still need their measurement: bundles
of small tickets (about 100 CPU-hours) and the two most expensive crates at half
their cost (about 150). That is 871 CPU-hours, 1.46 times.

| Estimate | Without freezes | Times | Product landings promoted an hour |
| -------- | --------------: | ----: | --------------------------------: |
| Low      |             4.5 |  1.17 |                               5.2 |
| Central  |             4.9 |  1.29 |                               6.3 |
| High     |             5.6 |  1.46 |                               8.2 |

### Against other models

Each row is a way to run the workflow, costed at the same 18.9 CPU-hours an
hour. "Lag" is how far `master` is behind `staging`, from the promotion model
where a figure is not recorded.

| Model                                                             | CPU-hours per product landing | Product landings promoted an hour | Mean lag, hours | Time landings are refused |
| ----------------------------------------------------------------- | ----------------------------: | --------------------------------: | --------------: | ------------------------: |
| Today, as recorded                                                |                           4.2 |                               4.1 |             3.7 |                       27% |
| Today without the freeze                                          |                           3.8 |                               4.9 |              14 |                         0 |
| Strict landing: every landing checked on the exact tip            |                           6.1 |                               3.1 |        as today |                  as today |
| Exhaustive gate: the candidate stage's checks before each landing |                           6.1 |                               3.1 |         under 1 |                         0 |
| A daily release cut, fixed forward while landings stop            |                           3.0 |                               5.3 |              16 |                       17% |
| An epic on a branch, merged at the end                            |                           3.8 |                               4.9 | the epic's length |                       0 |
| This design, promotion only: rounds and automatic repair          |                           3.4 |                               5.5 |             2.6 |                         0 |
| This design in full                                               |                           3.0 |                               6.3 |             2.6 |                         0 |
| This design with bundles and the two crates                       |                           2.6 |                               7.2 |             2.6 |                         0 |

Why each alternative comes out where it does:

- **Today without the freeze** recovers the frozen hours and nothing else. Its
  lag has no bound: 14 hours on average in the model, and 60% of the time over
  six. On December 4, with the freeze off, `master` stalled for 16 hours.
- **Strict landing** makes every landing repeat its gate when the tip moves
  under it. A landing needs `exp(r × g)` passes, where `r` is the landings an
  hour that touch its checks and `g` is the length of a pass
  (`docs/ignite.md`, "Why a landing checks once"). At half of 10.3 landings an
  hour and a 20-minute pass that is 5.5 passes. With each later pass at 40% of
  the first, the gate costs 2.8 times as much and a product landing 6.1
  CPU-hours. It does not remove the stalls either: in 74% of last week's
  regressions the failing check's family ran in the culprit's gate and the check
  was not chosen, which an exact tip does not change.
- **An exhaustive gate** buys a `master` that never lags by running the
  candidate stage's 180 CPU-minutes of checks, and the builds they need, for
  every landing instead of once for twenty. With half of that set affected by
  an average change, each landing costs 1.5 CPU-hours more and each product
  landing 6.1. This is the direction every postmortem pushes in, and it halves
  throughput.
- **A daily release cut** is the cheapest verification: one exhaustive run a
  day. A day's batch of about 250 landings holds about 27 regressions. Fixed
  forward, they need landings to stop until the last repair is verified, about
  four hours at the recorded repair times, and `master` is 16 hours behind on
  average. With automatic reverts and no stop it becomes this design with a
  24-hour interval, which the next table covers.
- **An epic on a branch** saves no CPU: the session that worked the menu epic
  used the same CPU per ticket as the pool. Its merge is one landing of 27
  tickets, with about a 4% chance of breaking nothing.
- **Promotion only** is this design's rounds and automatic repair with the gate
  left alone. It already beats every alternative above while keeping `master`
  within three hours. The gate's two changes add the rest.

The interval between rounds is the one setting that trades throughput against
lag inside this design:

| Hours between rounds | Rounds' CPU-hours a week | Product landings an hour | Mean lag, hours | 90% lag | Time over 6 hours |
| -------------------: | -----------------------: | -----------------------: | --------------: | ------: | ----------------: |
|                    1 |                      924 |                      5.2 |             2.1 |     3.2 |                0% |
|                    2 |                      462 |                      6.3 |             2.6 |     3.9 |                0% |
|                    3 |                      308 |                      6.8 |             3.9 |     5.7 |                6% |
|                    4 |                      231 |                      7.1 |             5.2 |     7.5 |               35% |

A round every hour costs more than tip verification does today. From two hours
to three buys 0.5 product landings an hour for 1.3 more hours of lag. Past
three, `master` is more than six hours behind for a third of the time. The
proposal starts at two hours because everything the model leaves out lengthens
the lag: a revert that does not apply, a round that runs slowly under load, a
failure with no single culprit. Two costs that grow with the interval are also
outside the CPU figures: a revert of an older landing applies less often, and an
undiscovered failure on `staging` fails the gates of other agents who did not
cause it. If the recorded mean lag stays under three hours and reverts apply,
the interval moves to three hours and the estimate to 6.8.

### What the estimate assumes

- The fleet keeps delivering 18.9 CPU-hours an hour. The estimate is of landings
  per unit of CPU, so it scales with whatever CPU cloud containers add.
- The pool has ready tickets and model capacity to use the freed CPU: about 11
  workers working at a time where there were 9.
- The mix of work stays as it was, with half of all landings being product
  landings. Fewer regression tickets and fewer test-only commits would raise the
  product share, and the estimate takes no credit for that.
- A reverted landing lands again at the cost of today's regression fix.
- The number of tests does not change what the gate and the rounds cost, because
  the family shares hold it. Without the shares, the 60% growth in tests of the
  last ten days would take the saving back within weeks.

## The questions, answered briefly

- **What should the test and land process look like?** Four stages with fixed
  budgets. The gate checks the change. A round every two hours checks the batch
  and moves `master`.
- **Stream failures or stop at the first?** Return at the first, and finish the
  failing family in the background.
- **What runs at landing and what later?** At landing: the type check, the
  edited packages' tests and the change's own inputs, within 12 CPU-minutes. In
  the round: everything downstream. Nightly: full matrices and exploration.
- **Revert or fix forward?** Revert when one landing is confirmed as the
  culprit, unless the check has only ever needed test repairs, in which case
  switch it off. Fix forward only when a revert does not apply or there is no
  single culprit.
- **Which tests matter?** `client-autoplay`, `counts` and `client-interface`
  catch product bugs. Hand-written unit tests in `rust` and `client-test` need a
  test repair almost as often as they catch one. The record is missing what
  happens after a failure in the gate, and the design adds it.
- **How are bad tests deleted and good ones promoted?** A CPU share per family,
  ordered by value. New tests displace the least valuable. A weekly batch per
  family deletes what was switched off or only ever repaired.
- **How are slow tests replaced with fast ones?** The share prices them, and the
  dashboard ranks checks by CPU per product catch.
- **How are issues found by exploration?** A nightly budget, mostly on cloud
  containers, whose finds become candidate-stage checks.
- **The "master has not moved" tickets?** They mostly wait. They are removed
  with the freeze. One incident ticket is filed when three rounds promote
  nothing.
- **When should landings freeze?** Never automatically. Freezes found failures
  no faster and stopped product work for 27% of three days.
- **"macOS checks unverified for three days"?** A check is complete at every
  promotion, or on a nightly schedule with its age shown, or deleted.
- **Epics built as one batch and merged at the end?** No. One session per epic
  that lands ticket by ticket is worth a trial.
- **Speculative work on blocked tickets?** Inside one worker's own chain, yes.
  Across workers, no. Without freezes the only blocked time left is the gate.
- **Is batching into releases more efficient?** Yes, in batches of about two
  hours, and only with automatic repair and promotion of the clean prefix.

## Order of work

Each step lands on its own and is kept only if its measure moves.

1. **Record what is missing.** The outcome of each gate failure (`test-updated`
   or `product-fixed`), and for each gate build whether an edited package or a
   downstream check needed it. Measure: both appear in `ignite why <check>` and
   on the checks page. This turns the low-confidence rows of the saving table
   into measured ones.
2. **Candidate rounds.** A scheduled round on a fixed commit, complete, with one
   search per round and promotion of the clean prefix. Run it beside tip
   verification for two days and compare what each promotes. Measure: mean lag
   under three hours, tip build CPU under 150 hours a week.
3. **Revert or switch off**, then remove the automatic freeze and its tickets.
   Measure: regression tickets under five a day, no claim released by a refused
   landing.
4. **The gate's budget covers builds and every check.** Measure: the gate's CPU per landing under 32 minutes, from 45 last week, with reverts per 100 landings no
   higher than in step 3.
5. **Family shares, the value order and the weekly deletion batch.** Measure:
   check CPU per landing flat while the test count grows.
6. **The interface matrix at fixed sizes, and listing by edited card.** Measure:
   those families' CPU halves and the nightly run finds no more than one failure
   a week that the round missed.
7. **Bundles, chains and the epic trial.** Measure: CPU per product line landed.
8. **The two crates.** Measure: the `kernel-body` rebuild count.

Steps 2 and 3 remove the freezes and are the most certain. Step 4 is the largest
saving and depends on step 3, because a leaner gate is only safe once a late
catch is cheap.

The simulator becomes useful again after step 1 if its baseline is fixed first:
its workers should wait for commands about half the time, as real ones do, and a
candidate round should be a policy it can simulate.

## Appendix: the promotion model

The model runs in one-minute steps for 60 simulated days, averaged over six
seeds.

- Landings arrive at random at 10.3 an hour, the recorded rate outside freezes
  and the hour after each. Each introduces one failing check with probability
  0.103, the ratio of the regression tickets filed an hour (1.06) to the
  landings an hour in those hours.
- **Continuous policy.** Rounds of 30 minutes run back to back on the tip as it
  stood when each began. A round finds each failure present in its tip with
  probability `d`. The results barely depend on `d` between 0.3 and 1, because
  repair time dominates. A found failure is repaired by a landing after a
  log-normal time with a median of 36 minutes and a sigma of 1.3, which gives
  the recorded 90th percentile of 3.2 hours. A round promotes its tip when no
  known failure is present in it. Landings freeze when the oldest landing not on
  `master` is six hours old, and resume when `master` holds every landing made
  before the freeze.
- **Candidate rounds.** Every `H` minutes a round takes the tip. After 40
  minutes it has found every failure in it. Attribution takes 15 more minutes.
  Half the failures end with the check switched off, which stops them holding
  anything. The others are reverted by a landing 10 minutes later. The round
  promotes its candidate if it held no reverted failure. With promotion of the
  clean prefix it otherwise promotes the last landing before the earliest
  culprit.
- Lag is the age of the oldest landing not on `master`, sampled every minute.

What the model leaves out: failures that interact, reverts that do not apply,
rounds that take longer under load, and the CPU that rounds and repairs take
from agents. The first three make the candidate policy somewhat worse than the
table says. The last makes today's policy worse, since it runs four to eight
times as many rounds.
