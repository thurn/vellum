# The rollout cost index

The rollout cost index is one number for how much work the engine does to play
an AI rollout, across every format Vellum cares about. It starts at 100 and
lower is better. It replaces the count gate (`just count-gate`) as the number
that performance work tries to improve.

A rollout is one fast simulated game, played from a position by a cheap policy.
The champion AI spends about 73% of its engine steps in rollouts, and whatever
AI Vellum ships will probably use them too. The index therefore measures
rollouts themselves, not one search built on them.

This page is a design. None of it is built yet.

## Decisions by the owner

These were settled on December 31, 2026.

| Question                                                        | Decision                                                                                                            |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| How much does the slow tail count against a typical rollout?    | Three quarters tail, one quarter typical                                                                            |
| How is the number split between formats?                        | Legacy 25%, Commander 25% (casual and cEDH split evenly), Dandân 20%, Cube 10%, Modern 10%, Pauper 5%, set draft 5% |
| May rollouts give up exactness to keep the worst cases bounded? | Yes, inside rollouts, when the benchmark reports how often and fails past a small limit                             |
| May search stop a rollout that has done a fixed amount of work? | Yes, at about 100 million instructions, and it evaluates the position the rollout reached                           |
| What happens when a change makes the number worse?              | A landing is refused only for an explosion. Everything else is measured daily and gets a ticket                     |

## What is wrong with the count gate

The count gate adds up the instructions of 72 champion decisions, two for each
pairing of eight Legacy decks. Adding four decks on December 31, 2026 broke it,
and the reasons are in its design:

- **The slowest case hides everything else.** With twelve decks the total was
  9.62 billion instructions, and Lands against Goblin Welder was 5.63 billion of
  it. A 10% gain everywhere else would have moved the total by 4%.
- **The total depends on which positions were picked.** The same 36 pairings
  count 0.74 billion on today's positions and counted 1.92 billion on
  regenerated ones.
- **Cost grows with the square of the deck list.** Eight decks make 36 pairings,
  twelve make 78 and twenty would make 210.
- **It covers one format.** Dandân and four-player Commander are counted, but
  neither affects the result.
- **The sample is too small to contain the slow cases.** It spends about 46,000
  engine steps in all. A rollout that runs out of room in the compact `Small`
  state is played again in the roomier `Large` state, and no rollout in the gate
  does that today. In a sample of 61,296 rollouts with twelve decks, those
  replays were 49% of the work.
- **Its pinned tests break often.** `corpus_never_changes` and
  `decisions_never_change` fail when any rules fix changes a game. They have
  caused at least seven urgent tickets.

## The number

Each format has two costs, both in instructions per rollout:

- **Typical cost** `T` is the geometric mean over all of the format's rollouts.
  Making any rollout 10% cheaper counts the same, whether it is short or long.
- **Tail cost** `P` is the mean of the costliest 1% of its rollouts. If more
  than 1% of them were cut short by
  [the work limit](#giving-up-inside-a-rollout), `P` is multiplied by that
  percentage: with 3% cut short, it is three times the mean.

Each cost is divided by its value at the baseline commit, `T₀` or `P₀`. With `w`
as the format's weight, the index is:

```text
index = 100 × product over formats of [ (T / T₀)^(1/4) × (P / P₀)^(3/4) ]^w
```

What some changes would do to an index of 100:

| Change                                                 | Index |
| ------------------------------------------------------ | ----: |
| Every rollout in every format is 10% cheaper           |  90.0 |
| Typical cost falls 10% in every format, tail unchanged |  97.4 |
| Tail cost falls 10% in every format, typical unchanged |  92.4 |
| Typical cost rises 10% and tail cost falls 10%         |  94.6 |
| Legacy's tail cost halves                              |  87.8 |
| Legacy's tail cost doubles                             | 113.9 |
| Pauper's tail cost doubles                             | 102.6 |

Costs are compared with the format's own baseline, so Commander doesn't dominate
because its rollouts are bigger, and no format can be swamped by another's worst
case.

### Why the tail is a mean and not the 99th percentile

The 99th percentile says where the costliest 1% begins and nothing about how bad
it gets. In twelve-deck Legacy it is 236 million instructions, while the mean
beyond it is 3,293 million and the worst rollout took 32,001 million, close to
three seconds. Search pays for all of that. The 99th percentile is still printed
beside the tail cost.

## What was measured

These figures come from a throwaway program run on jarvis, an Apple M5 Max, on
December 31, 2026. Games were played by the rollout policy. At the first real
choice of each even turn up to turn 16, four rollouts were played the way search
plays them. Costs are in millions of instructions.

| Format                       | Rollouts | Typical |   p99 | Tail (mean of top 1%) | Largest | Top 1%'s share of all work |
| ---------------------------- | -------: | ------: | ----: | --------------------: | ------: | -------------------------: |
| Dandân                       |    3,784 |     4.1 |  19.4 |                  20.7 |      24 |                         3% |
| Legacy, the eight decks      |   28,832 |     4.1 | 108.5 |                 394.9 |  18,507 |                        33% |
| Legacy, all twelve decks     |   61,296 |     7.2 | 236.1 |               3,292.5 |  32,001 |                        68% |
| Four-player casual Commander |    4,096 |    55.2 | 110.2 |                 155.7 |     333 |                         3% |

Three things follow:

- **Legacy's problem is its tail.** One rollout in a hundred does two thirds of
  the work. Dandân has almost no tail, so only typical speed can improve much
  there.
- **Commander's problem is its typical cost.** Its tail is short because search
  already stops a rollout after 1,000 engine steps when a game has more than two
  players.
- **The action limit is mostly one deck.** 7.7% of the Legacy rollouts stopped
  at the limit of 500 decisions in a turn, and 98% of those were in matchups
  with Cephalid Breakfast.

## What one measurement is

**A rollout as search plays it.** The benchmark calls the same function as the
champion's search, with the shipped rollout policy, card values and stopping
rule. A rollout that runs out of room in `Small` is played again in `Large`, and
both attempts are charged to it. The benchmark must not keep its own copy of the
rollout loop.

**Counted by the processor, not by Callgrind.** macOS reports the instructions
each thread has executed. Two runs of 34,500 rollouts, with the load average
near 18, gave totals 0.02% apart, and an index from them would also have moved
by 0.02%. One thread got through 11.3 billion instructions a second. Callgrind
manages about 0.14 billion, so the same minute covers about 80 times as much
play, with no virtual machine and no queue for it.

`thread_selfcounts`, the call that reads the count, is not documented by Apple.
If it disappears, run one single-threaded process per core and read
`ri_instructions` from `proc_pid_rusage`, as Ignite does.

**On the two fleet Macs.** Jarvis and multivac each have their own baseline,
because compilers and processors change a count slightly. The index is a ratio,
so the two should agree closely. Linux and cloud machines don't produce it: they
run the landing test below, and Callgrind stays available there as a profiler.

**Cycles beside instructions.** The same call returns processor cycles, which
see cache misses that instructions don't. Commander runs 2.9 instructions a
cycle against Dandân's 3.7, so its real cost is higher than its count suggests.
Cycle totals moved by 2.9% between the two runs, which is too noisy for the
index, so they are printed and never judged.

## The sample

Every format gets about 4,096 rollouts: 1,024 positions with four rollouts each.
**The sample size is fixed.** A new deck takes a share of the format's positions
and adds no run time, so a format can grow to fifty decks.

| Format           | Weight | Players | Decks                                                                |
| ---------------- | -----: | ------: | -------------------------------------------------------------------- |
| Legacy           |    25% |       2 | The twelve Lucca decks, all 78 matchups, 13 positions each           |
| Dandân           |    20% |       2 | The shared deck, `forgetful-fish`                                    |
| Casual Commander |  12.5% |       4 | The four `commander-*` decks and four more, seats rotated            |
| cEDH             |  12.5% |       4 | Eight tournament lists, seats rotated                                |
| Cube             |    10% |       2 | Sixteen 40-card decks built from the MTGO Vintage Cube list          |
| Modern           |    10% |       2 | The eight most-played decks of one large event                       |
| Pauper           |     5% |       2 | The eight most-played decks of one large event                       |
| Set draft        |     5% |       2 | Sixteen 40-card decks, two from each of eight sets of different eras |

- **Tournament lists** are real lists from one named event on MTGTop8, as the
  Lucca decks were. If a card isn't implemented, implement it. Never swap it
  out.
- **Cube and draft decks** are built by a seeded program: two colors, the 23
  best cards by the AI's own card values from a dealt pool, and 17 lands. They
  are also the broadest sample of cards in the index.
- **The index has its own deck list.** It is not `TEST_DECKS`, so adding a deck
  here doesn't lengthen the tests that play every pair of test decks.
- **Positions come from games the rollout policy plays against itself**, one
  position per game, at a turn drawn evenly from all of that game's turns. These
  games take seconds, where champion games take hours. They are an
  approximation. Eight-deck Legacy cost 20,600 instructions a step from such
  positions and 16,000 in the count gate. Commander cost 56,600 against 85,000,
  probably because the positions measured here stopped at turn 16, before the
  largest boards. Drawing from every turn is meant to close that gap.
- **Positions are saved as checkpoints**, which describe the board and not the
  moves that led to it, so a rules fix doesn't invalidate them. There is one
  compressed file per format, with no test that pins its results.

A full run is about 920 billion instructions if the five formats not yet
measured behave as assumed: cEDH like casual Commander, the others like
eight-deck Legacy. That is about 80 seconds on one thread and 20 to 30 seconds
on four. Most of the wait is the build, which took 9 minutes from cold on one
core.

## Giving up inside a rollout

The worst cases come from searches with no limit inside a single engine step.
The search for ways to pay a cost once grew to about 200 GB in a Commander game.

- **The limit.** In rollouts only, a payment search stops after a fixed number
  of search nodes. It then uses the best payment found so far, or treats the
  cost as unpayable if it found none. Real games, and the moves the AI considers
  at its own decision, always search fully.
- **Its value.** Record the nodes used by every payment search in the sample,
  and set the limit at the 99.9th percentile.
- **The guard.** In each format, at most 1% of rollouts may contain a payment
  search that gave up. The share of rollouts that stop at the 500-decision limit
  may not rise above its baseline. Past either limit the run reports no index
  and fails, so giving up more often can never look like an improvement.

### The work limit on a whole rollout

Search stops a rollout that has done about 100 million instructions of work and
evaluates the position it reached, as it already does after 1,000 engine steps
in games of more than two players. This is the largest single gain the
measurements show: the mean Legacy rollout falls from 48.7 to 15.9 million
instructions, about a third of the cost, and 2.9% of rollouts are cut short.

- **The unit.** The same seed must give the same move on any machine, so search
  can't count instructions. The limit is in work units: a weighted sum of the
  engine's counters (`Counts`), payment search nodes included, with weights
  fitted once so that a unit is about one instruction on jarvis.
- **Real games are unaffected.** The limit applies only inside rollouts. Games
  of more than two players keep their limit of 1,000 steps, which the index
  doesn't count as cutting short.
- **The test of strength.** It changes how the AI plays, so it lands when a
  match at equal thinking time shows the AI is no weaker.
- **The guard.** A run fails if more than 4% of a two-player format's rollouts
  are cut short.

The index charges for the share cut short because it would otherwise reward
giving up. Every rollout that is cut costs about the same, so without the charge
a lower limit would always look better. These are the twelve Legacy decks at
several limits, with the index as it would be if only Legacy changed. They are
worked out from the recorded costs, not from runs with a limit in place:

| Limit, in millions | Cut short | Mean rollout, in millions | Index without the charge | Index |
| -----------------: | --------: | ------------------------: | -----------------------: | ----: |
|               None |        0% |                      48.7 |                    100.0 | 100.0 |
|                400 |      0.6% |                      19.4 |                     66.0 |  66.0 |
|                200 |      1.2% |                      17.8 |                     59.1 |  61.3 |
|                100 |      2.9% |                      15.9 |                     51.8 |  63.1 |
|                 50 |      7.8% |                      13.6 |                     45.4 |  66.7 |
|                 25 |     19.9% |                      10.5 |                     39.7 |  69.5 |

With the charge, the index is nearly level between 100 and 200 million and gets
worse below that. Making a slow path faster still lowers the index, because
fewer rollouts reach the limit.

## When a change alters play

A rules fix or a new policy changes what happens in a rollout, and then its cost
changes by luck as well as by speed. If every Legacy rollout were replayed
differently, Legacy's tail cost would typically move by 39% and the index by
about 7%.

Each rollout therefore also records a hash of its choices. A comparison of two
commits prints two results:

- **Same play:** the change in cost over the rollouts whose choices are
  identical. This is exact, and it is what a change to the engine is judged on.
- **Changed play:** how many rollouts differ and what they cost before and
  after. This is a prompt to look at the most expensive ones.

**Linking.** Some changes alter the measurement itself: a new deck, a new
format, new positions or a new rollout policy. For these, the index is measured
before and after at the same point in history, and the new series starts at the
old one's value. The index stays continuous and nobody gains or loses credit. A
slower policy can't hide this way, because a policy is accepted only by a match
at equal thinking time, which already charges for its speed.

## Where it runs

| When                                  | What                                                   | On failure                 |
| ------------------------------------- | ------------------------------------------------------ | -------------------------- |
| Every landing that touches the engine | The explosion test                                     | The landing is refused     |
| Daily, on each fleet Mac              | The index                                              | A ticket                   |
| On demand, `just rollout-cost`        | The index for a checkout, and its change from its base | Nothing                    |
| Weekly                                | Real champion decisions, in seconds                    | Nothing, it is a report    |
| On idle cores                         | A search for new slow cards                            | A ticket for each new case |

**The explosion test** is an ordinary Rust test that needs no release build or
virtual machine. About 295 commits a day touch the engine, so nothing slower
could run on all of them. It plays one rollout from each of 64 positions per
format: the 32 costliest at the baseline and 32 spread evenly. It reads the
engine's own work counters (`vellum_rules::scratch::Counts`) and refuses a
landing when one step or one rollout passes its ceiling. A ceiling is twice the
largest value seen at the baseline, and a rollout stops as soon as it passes
one. Until the payment limit has landed, the costliest positions are picked from
rollouts under 100 million instructions, so that the test stays short. Its run
time has not been measured.

The counters need one addition, the nodes visited by the payment searches. The
existing ones can't see these explosions: across the costliest 1% of Legacy
rollouts, the median cost was 3.4 times what a fit of the existing counters
predicts, and one rollout in the whole sample cost 859 times its prediction.

**The daily run** files a ticket when same-play cost has risen more than 0.5%
above its lowest value, as the count gate does now. It also files one when the
index rises more than 5% for any reason, naming the format and matchups
responsible. The owner's rule for rises carries over: after three attempts, a
same-play rise under 1% lands without asking, and a larger one needs the owner's
yes.

**The weekly report** times the champion's whole decisions at its real budget,
eight positions per format, and prints the median and slowest in seconds. It
shows whether the index still tracks what a player waits for. It also covers the
27% of the champion's steps spent outside rollouts, which the index doesn't see.

**The search for slow cards** deals random decks from every implemented card,
plays rollouts and keeps the ones with the most work per step. The index can't
contain 50,000 cards, so this is how a slow card outside the sample is found.
Each new case gets a ticket and joins the explosion test. It never joins the
index, whose sample must stay representative.

## What the index doesn't tell you

- **How strong the AI is.** A cheaper rollout that plays worse is not an
  improvement. Only matches at equal thinking time settle that.
- **How formats compare.** Each format is measured against its own past. The
  costs per format are printed beside the index for that question.
- **Memory, and speed on phones.** The allocation test and the app's own timing
  cover those.

## Replacing the count gate

The index starts with Dandân, Legacy and casual Commander, using the four
Commander decks that exist. Their weights are scaled up to fill the total (35%,
43% and 22%), and each later format is linked in when its decks are ready.

1. **The index.** Add the sample, the positions and `just rollout-cost`, and
   record baselines on both Macs. Code goes in
   `engine/crates/vellum_bench/src/rollout_cost/`, and the formats, weights,
   baselines and links in `engine/crates/vellum_bench/rollout-cost.toml`.
2. **The explosion test.** Add the payment search counter to `Counts` and the
   test to `vellum_bench`.
3. **The two limits** inside rollouts, each with its guard, as separate changes:
   first the payment limit, then the work limit with its match. These are the
   first real use of the index.
4. **The daily check.** Move the trend and ticket code from `count_trend.py` to
   the new check in `ignite/checks/rest.toml`, and delete `count-gate.toml`,
   `lucca_counts`, the Lucca corpus and its two pinned tests. Update the count
   gate's rules in `AGENTS.md`, `engine/AGENTS.md`, `docs/benchmarking.md` and
   `docs/engine-architecture.md`, and the skills that mention it.
5. **The other five formats**, one change each, in order of weight: cEDH, Cube,
   Modern, Pauper, set draft.
6. **The weekly report and the search for slow cards.**

Steps 2 and 5 can proceed at the same time as the others once step 1 has landed.
Callgrind and `just bench-count` stay, for profiling and small before-and-after
comparisons.
