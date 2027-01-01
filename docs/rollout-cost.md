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
| Where must a change's cost be measurable?                       | In a cloud container, which builds and counts for itself. No worker's build or count is sent to a fleet machine     |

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
- **These Commander decks' problem is their typical cost.** Their tail is short
  partly because search already stops a rollout after 1,000 engine steps when a
  game has more than two players. They also play one color each, with 36 basic
  lands, so they hardly test paying for spells, which is where Legacy's worst
  cases come from. The index uses real decks of two to five colors, and their
  tail may be much longer.
- **The action limit is mostly one deck.** 7.7% of the Legacy rollouts stopped
  at the limit of 500 decisions in a turn, and 98% of those were in matchups
  with Cephalid Breakfast.

### How well instructions follow time

Two measurements on jarvis compare instructions with what the processor did.

**From one rollout to the next, instructions follow time closely.** Over 34,500
rollouts, each run twice, the correlation between instructions and processor
cycles was 0.994 on a log scale. That figure flatters the count, because
rollouts differ so much in length. Nine rollouts in ten ran between 2.6 and 4.5
instructions a cycle, so two rollouts with the same count can differ in time by
a factor of 1.7. Of the costliest 1% by instructions, 92% were also in the
costliest 1% by cycles.

**More than half of the processor's capacity is lost.** Apple's CPU Counters
instrument splits that capacity into four parts. This is its result for 8,628
rollouts, recorded twice on January 1, 2027:

| Share of the processor's capacity                         | First run | Second run |
| --------------------------------------------------------- | --------: | ---------: |
| Useful work                                               |       45% |        46% |
| Lost waiting for instructions to arrive                   |       27% |        27% |
| Lost to slow execution, data cache misses included        |       19% |        19% |
| Lost to mispredicted branches and other pipeline restarts |        8% |         8% |

About three quarters of the recorded time was rollouts, mostly Legacy. The rest
was the test program setting up positions. One matchup is left out, because its
setup took as long as everything else together.

The engine is built on the idea that a check for a rule this game doesn't use
costs almost nothing, because the processor predicts that the check will fail.
The 8% supports that. The 27% suggests that the code around those checks has a
cost of its own, since it still has to be fetched. The program held 32 MB of
code, and the fastest cores of this Mac hold 192 KB of it at a time. The
instrument doesn't say how much of the 27% is cache misses.

### What the engine's branches do

[The simulation of branches and caches](#branches-and-caches) was tried in a
Claude Code container on January 1, 2027. It played 8,592 rollouts, and this is
what it counted in every 1,000 instructions:

| Event                               | Commander | Dandân | Legacy |
| ----------------------------------- | --------: | -----: | -----: |
| Conditional branches                |       136 |    130 |    126 |
| Mispredicted conditional branches   |       0.7 |    1.6 |    1.0 |
| Level 1 instruction cache misses    |        21 |     40 |     36 |
| Level 1 data cache misses           |        55 |     13 |     16 |
| Level 2 cache misses, code and data |       1.8 |   0.03 |    0.3 |

- **Checks for unused rules are predicted well.** Over 99% of the conditional
  branches were predicted correctly. Of all the branches that ran, 41% were at
  places that went the same way every time. That is about 52 in every 1,000
  instructions, and not all of them are checks for rules. What they cost is the
  instructions themselves and the cache they fill, not mispredictions.
- **Mispredictions come from loops over sets of objects, and from mana.** The 15
  worst lines cause 19% of them. Half of that is in the loops of `bitboard.rs`,
  and most of the rest is in the mana code.
- **Commander waits for data.** Data misses and level 2 misses are about 41% of
  its simulated time, against 13% for Legacy.
- **The order of functions matters, and no count shows it.** Linking the same
  program with its functions shuffled made it 4% to 6% slower in three tries out
  of three. Commander became up to 10% slower, and Dandân didn't change. The
  instruction count was exactly the same each time. The usual order is therefore
  better than a random one, and one chosen on purpose might be better still. The
  profile-guided build that [the engine's architecture](engine-architecture.md)
  plans, and that nothing uses yet, can do that.

## What one measurement is

**A rollout as search plays it.** The benchmark calls the same function as the
champion's search, with the shipped rollout policy, card values and stopping
rule. A rollout that runs out of room in `Small` is played again in `Large`, and
both attempts are charged to it. The benchmark must not keep its own copy of the
rollout loop.

**The costliest step beside each rollout.** One engine step can cost more than a
whole ordinary rollout, and a limit on the number of steps doesn't bound it.
Among the costliest 1% of Legacy rollouts whose steps were recorded, the largest
step was typically 41% of the cost, and the worst one took at least 4.3 billion
instructions. (The recording was complete for 82% of Legacy rollouts, and for
fewer than half of the costliest 1%.) The benchmark prints the costliest steps
of each format with the card and matchup. They don't enter the index, which
already pays for them in `P`.

**Counted in full on every machine.** About two thirds of landings came from
cloud containers in the last two weeks of 2026, and that share is expected to
grow, so a container runs the same index as every other machine, not a smaller
version.

| Machine                     | How it counts                         | Baseline        |
| --------------------------- | ------------------------------------- | --------------- |
| Cloud containers and cygnus | DynamoRIO                             | One, shared     |
| jarvis and multivac         | The processor's own count, from macOS | One per machine |

- **DynamoRIO** is a free tool that adds counting code to a program as it runs.
  It was tried on December 31, 2026, on cygnus and in a Claude Code container,
  with 2,000 seeded games in the test build (134 billion instructions). In the
  container, the games had the same results with and without it.
- **It needs a small client of our own.** The counter that ships with DynamoRIO
  counts a whole program, and the index needs one count per rollout. The client
  tried in the container keeps a count for each thread, which one inline `add`
  updates. The program reads its own thread's count with a marker: a `nop` that
  has a fixed number in its address and does nothing outside DynamoRIO. Each
  region of a small two-thread test program gave the same count in every run. It
  hasn't been tried on rollouts inside the engine.
- **Containers get it from the hub**, as they get `gungraun-runner`:
  `tools/cloud/setup.sh` downloads an archive of a pinned version. The files a
  run needs are 3.3 MB, or about 1 MB compressed, out of a release of 477 MB.
- **On the Macs**, `thread_selfcounts` returns the instructions a thread has
  executed. Two runs of 34,500 rollouts, with the load average near 18, gave
  totals 0.02% apart, at 11.3 billion instructions a second. Apple doesn't
  document the call. If it disappears, run one single-threaded process per core
  and read `ri_instructions` from `proc_pid_rusage`, as Ignite does.
- **A container can't read the processor's count.** `perf_event_open` fails
  there, because its virtual machine doesn't offer the counter. Ubuntu also
  blocks it for ordinary users on cygnus.

| One core, billions of instructions a second | cygnus | Container |
| ------------------------------------------- | -----: | --------: |
| Our DynamoRIO client                        |      – |       3.0 |
| The counter that ships with DynamoRIO       |    2.9 |       1.9 |
| Callgrind                                   |   0.22 |      0.15 |

Repeated counts of one program on one machine agreed within 0.0002%, and the
shipped counter kept its speed with all four cores of the container busy. Two
containers that each built the same commit counted the same games within 0.001%,
although their program files weren't identical. Whether one program file gives
the same count on different processors hasn't been tested.

**Linux decides.** The shared Linux baseline is the one that files tickets. The
Macs check it: a Mac files a ticket only when its same-play change differs from
Linux's by more than 1%, which means that a change costs something on one kind
of processor only. Counts from different tools or processors are never compared
with each other, only with their own baselines. DynamoRIO and Callgrind differ
by about 6% on the same run.

**Cycles beside instructions.** On the Macs the same call returns processor
cycles, which see cache misses and mispredicted branches. Commander runs 2.9
instructions a cycle against Dandân's 3.7, so its real cost is higher than its
count suggests. Cycle totals moved by 2.9% between the two runs, which is too
noisy for the index, so they are printed and never judged.
[The simulation of branches and caches](#branches-and-caches) is the repeatable
way to see those costs.

## The sample

Every format gets about 4,096 rollouts: 1,024 positions with four rollouts each.
**The sample size is fixed.** A new deck takes a share of the format's positions
and adds no run time, so a format can grow to fifty decks.

| Format           | Weight | Players | Decks                                                      |
| ---------------- | -----: | ------: | ---------------------------------------------------------- |
| Legacy           |    25% |       2 | The twelve Lucca decks, all 78 matchups, 13 positions each |
| Dandân           |    20% |       2 | The shared deck, `forgetful-fish`                          |
| Casual Commander |  12.5% |  3 to 6 | Eight preconstructed decks, seats rotated                  |
| cEDH             |  12.5% |       4 | Eight decks of one tournament, seats rotated               |
| Cube             |    10% |       2 | Sixteen 40-card decks built from the MTGO Vintage Cube     |
| Modern           |    10% |       2 | Eight decks of one tournament, all 36 matchups             |
| Pauper           |     5% |       2 | Eight decks of one tournament, all 36 matchups             |
| Set draft        |     5% |       2 | Sixteen 40-card decks, two from each of eight sets         |

The lists are in `engine/crates/vellum_bench/rollout-decks/`, one file per deck
and one for the cube. The part after the blank line is the sideboard, or the
commanders of a Commander deck. A test deals a game with every deck. The engine
has all 1,571 different cards in these files.

| Format           | Source                                                                                                                                                                                                                                               |
| ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Modern           | [The Last Sun 2026](https://mtgtop8.com/event?e=95775&f=MO), Tokyo, December 19, 2026, 202 players                                                                                                                                                   |
| Pauper           | [The 15th God of Pauper Tournament](https://mtgtop8.com/event?e=95961&f=PAU), Tokyo, December 27, 2026, 163 players                                                                                                                                  |
| cEDH             | [Battle By The Bay 30](https://mtgtop8.com/event?e=95994&f=cEDH), Ashwaubenon, Wisconsin, December 27, 2026, 75 players                                                                                                                              |
| Casual Commander | The preconstructed decks Breed Lethality (2016), Faceless Menace (2019), Undead Unleashed (2021), Sliver Swarm (2023), Most Wanted (2024), Tricky Terrain (2024), Jeskai Striker (2025) and Blight Curse (2026), from [MTGJSON](https://mtgjson.com) |
| Cube             | The [MTGO Vintage Cube](https://cubecobra.com/cube/list/modovintage), 540 cards, as Cube Cobra listed it on October 13, 2026                                                                                                                         |
| Set draft        | Mirage, Invasion, Ravnica: City of Guilds, Rise of the Eldrazi, Khans of Tarkir, Dominaria, Kamigawa: Neon Dynasty and Star Trek (November 2026)                                                                                                     |

- **Tournament decks** are the best finisher of each archetype, or of each
  commander in cEDH, in order of finish until there are eight. Modern skips a
  second kind of Affinity deck and a second Esper Blink deck. MTGTop8 publishes
  only each event's top finishers, so the most-played decks of the whole field
  aren't known.
- **The preconstructed decks** were chosen to differ in what they ask of the
  engine: counters, face-down creatures, tokens, creatures that change each
  other, Treasures, unusual lands, copied spells and -1/-1 counters. They have
  two to five colors. They replace the four `commander-*` decks, whose comments
  call them test beds and not real lists.
- **Casual Commander covers other table sizes.** 70% of its positions come from
  four-player games, and 10% each from three, five and six players. Six-player
  games will probably supply much of its tail, which is intended, because they
  have the largest boards. cEDH stays at four players, as its tournaments do.
- **Cube and draft decks** are built by a seeded program from a pool of cards
  dealt at random: two colors, the 23 best cards by the AI's own card values,
  and 17 lands. A cube pool is 90 cards. A draft pool is six packs, each with
  ten commons, three uncommons and one rare or mythic rare. These decks are also
  the broadest sample of cards in the index.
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

A full run is about 920 billion instructions if the decks not yet measured
behave as assumed: all the Commander decks like the four test beds, and Cube,
Modern, Pauper and set draft like eight-deck Legacy. The count then takes 20 to
30 seconds on four cores of a Mac. In a container it should take about a minute
and a half on four cores. Callgrind would take about 26 minutes.

### The build costs more than the count

Counting today's gate takes about 7 CPU-seconds. Building it takes far longer.
Of 118 counts that cloud containers ran in the last two weeks of 2026 without a
stored result, 86 took about 3.5 minutes, and the 15 that recompiled most of the
engine took about 21 minutes each. A faster counter doesn't help with that.

A container has already compiled the engine once, in the test build that its
landing uses, so only the benchmark program itself is left to build.
`just rollout-cost` therefore counts on **the test build** by default, and
`just rollout-cost --release` counts on the optimized one. The daily run and
work on performance use `--release`.

Without any prebuilt files, the test build took 7 minutes in a container (1,446
CPU-seconds).

The test build is less optimized and has extra checks, so it can only be the
default if it gives the same answers. It also runs more instructions for the
same rollouts. How many more hasn't been measured, and it decides how much of
the time saved on building is lost again in counting.
[The comparison with past changes](#checking-the-index-against-past-changes)
decides that. If it fails, `--release` becomes the only build, and the time to
build it is the next thing to reduce.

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
- **It reaches inside a step.** A limit checked only between steps would not
  stop the 4.3 billion instruction step above. Once a rollout passes its limit,
  any payment search still running gives up at once, as it does at the payment
  limit. The step then finishes and the rollout stops, so search never evaluates
  a half-resolved position. Such a rollout counts as cut short, not as one whose
  payment search gave up. A step that is long for another reason is caught by
  the explosion test's ceiling for one step.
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

## Branches and caches

An instruction count is wrong about the kind of code this engine has most of. It
charges full price for a check that the processor predicts correctly, which
costs little. It charges too little for one that the processor gets wrong: the
branch counts as one instruction, but it wastes a dozen cycles or more, in which
these rollouts would run about 40 instructions. It doesn't see cache misses at
all.

A second measurement therefore simulates the processor's branch predictor and
its caches while a sample of the rollouts runs. The simulation is part of our
DynamoRIO client, so it runs in containers. The same program file gives the same
result every time, which a processor's own counters don't.

### What is simulated

| Part                | Model                                                                                                                  |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Conditional branch  | TAGE, 30 KB: a table of two-bit counters, and seven tables chosen by the last 5 to 250 branches                        |
| Level 1 instruction | 32 KB, as in the containers' Xeon. Misses of a 192 KB cache, the size in the fastest cores of jarvis, are also printed |
| Level 1 data        | 48 KB                                                                                                                  |
| Level 2, shared     | 2 MB                                                                                                                   |

**The predictor is our own code**, written from
[the paper that describes TAGE](https://jilp.org/vol8/v8paper1.pdf). The larger
TAGE-SC-L, which branch prediction research compares new predictors with, was
tried first. It isn't used, because its reference code states no license, which
rules it out of a public repository, and because the first version's predictors
took two thirds of its run time. Ours mispredicts about two thirds more often
(1.6 in 1,000 instructions against 0.9), but it followed real time at least as
well. Whoever writes the final version works from the paper alone. The trial's
version isn't used, because its author had already read the reference code.

**Indirect branches aren't simulated.** The trial's first version did simulate
them. Only 0.04 in 1,000 instructions were mispredicted, and fitting them to
real time gave them no weight.

It doesn't simulate how instructions overlap, prefetching, address translation
or several threads competing for memory.

Other tools were considered:

| Tool                                            | Why it isn't used                                                                                                       |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Callgrind with `--branch-sim` and `--cache-sim` | Its manual says that its predictor imitates processors of about 2004, and Callgrind is already the slowest way to count |
| DynamoRIO's own cache simulator                 | It has the caches, but its documentation describes no branch predictor                                                  |
| gem5 and ChampSim, which simulate a whole core  | They are expected to be far too slow for a daily run. This wasn't measured                                              |
| The processor's own counters                    | Containers don't offer them, and they change from run to run. They check the simulation instead                         |

### From misses to time

Each simulated rollout gets a **simulated time**, in instructions:

```text
simulated time = instructions
               + a × mispredicted branches
               + b × level 1 instruction misses
               + c × level 1 data misses
               + d × level 2 misses
```

The weights `a` to `d` say how many instructions could have run in the time that
one miss wastes. They are fitted once to the real CPU time of several thousand
rollouts, half of the matchups for fitting and the other half for testing, and
they then stay fixed as part of the baseline. They are never fitted to changes
in the engine, because about 20 changes are too few to fit four weights.

Each rollout's real time is the smallest of at least ten runs. The container's
processor switches between two speeds about 30% apart, and five runs didn't
always catch the faster one.

In the trial, `a` was 240, `b` was 4.5, `c` was 12 and `d` was 181. A
misprediction alone doesn't cost 240 instructions, so that weight also covers
something that happens near mispredictions and isn't simulated. The weights
predict the time of a whole rollout. They aren't the price of one miss.

The **stall factor** of a set of rollouts is their simulated time divided by
their instructions. Each format has two: `S` for its typical rollouts and `Sₚ`
for its tail. If the simulation passes
[its three tests](#when-it-may-change-the-index), each cost in the index is
multiplied by its factor, `T × S` and `P × Sₚ`, and compared with the same
product at the baseline. The count of every rollout stays exact, and the sample
only corrects it.

### The sample and its run time

- **256 rollouts per format:** the 41 that make up its costliest 1%, and 215
  spread evenly over the rest. At most the first 100 million instructions of a
  rollout are simulated. That makes about 65 billion instructions for the eight
  formats, a fourteenth of the full count.
- **Always the optimized build.** The test build has different branches and a
  different layout, so its misses say nothing about the real program.
- **Always in the same order.** The rollouts are divided into four fixed lists,
  each played by its own single-threaded process with address randomization off.
  The predictor and caches stay warm from one rollout to the next, as they do in
  search. The result is then the same on any number of cores.

`just rollout-cost --stalls` runs it on demand, and the daily run on cygnus
includes it. Workers don't need it to land a change. The Macs don't run it.

### Code layout is noise

A repeatable result can still mislead. Any change to the program moves other
code to new addresses, and two functions that didn't compete for a place in the
cache may then start to. The simulated misses move although nobody made anything
slower.

To measure this, the same program is linked several times with its functions in
a shuffled order. The spread of the results is the **layout noise**. A change in
a stall factor counts only when it is larger than twice the layout noise, and
the daily run files a ticket for one only when it is also above 2%. It files
none until the simulation is part of the index.

In the trial, shuffling moved simulated time by less than 0.3% in Dandân and
Legacy, and by up to 2.5% in Commander. Real time moved by 4% to 6%, so the
simulation misses most of what layout costs. It leaves out address translation
and the processor's table of branch targets, which may be why.

The level 2 count also depends on the client itself, which shares the address
space with the program. It moved by 2.7% between two versions of the client,
with the same program and rollouts. Two programs are therefore always compared
under the same client.

### What it prints

The totals say whether the program got slower. These lines say where to look,
for each format:

| Line                                                          | What it suggests when it is high                                                       |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| The 15 source lines with the most mispredicted branches       | Replace the branch with a mask or a table, or handle objects of one kind together      |
| The 15 functions with the most instruction misses             | Move rare code into a `#[cold]` function, or compile fewer copies of the same function |
| The 15 functions with the most data misses                    | Make the state smaller, or copy it less often                                          |
| The share of branches at places that always went the same way | Test one mask that covers many unused rules, in place of one check for each            |

The last line measures the engine's main assumption directly: how many checks a
rollout makes for rules it never uses.

### What the trial found

The first version failed the test that was set for it beforehand: it was too
slow and did worse than instructions in Dandân. The second version has our
simpler predictor and a faster cache simulation, and it passed. These are the
median errors in predicting a rollout's real CPU time, on matchups that weren't
used for fitting:

| Rollouts                                     | Instructions alone | First version | Second version |
| -------------------------------------------- | -----------------: | ------------: | -------------: |
| All                                          |              10.9% |          5.5% |           3.9% |
| Commander                                    |              19.7% |          2.3% |           2.5% |
| Dandân                                       |               9.2% |         10.8% |           7.3% |
| Legacy                                       |              10.0% |          5.4% |           3.8% |
| The costliest 1%, by instructions            |              37.5% |          8.5% |           4.2% |
| All, without errors shared by a whole format |               8.6% |          5.1% |           3.7% |
| Million instructions a second, on one core   |                  – |            18 |             58 |

- **The last error row is the one that matters most for the index.** The index
  compares each format with its own past, so an error that every rollout of a
  format shares cancels out. Without those errors, Commander gains nothing from
  the simulation (2.6% against 2.5%) and Dandân gains a little (4.3% against
  2.7%). Legacy still gains a lot, 10.0% against 4.0%, and so does the costliest
  1%, 42% against 5%.
- **Counts repeat exactly.** Three runs of the same program gave the same number
  in every counter.
- **The second version's pass is weaker evidence than a first pass.** It was
  tested on the matchups where the first version had failed, and time ran out
  after 73% of their rollouts. The trial also covered only three of the eight
  formats, with two test matchups each for Commander and Dandân.

### When it may change the index

The simulation has to pass three tests in order. Until it has passed them all,
it is printed beside the index and changes nothing.

1. **The index's own rollouts.** The trial's test is repeated with the index's
   formats, decks and positions, and the weights are fitted again. On matchups
   that weren't used for fitting, simulated time must predict a rollout's real
   CPU time with a median error at least a quarter smaller than instructions
   alone give, and must not do worse in any format. It must simulate at least 50
   million instructions a second on one core, so that the sample takes no more
   than about six minutes on four cores.
2. **A real chip.** On cygnus, the simulated mispredictions and level 1
   instruction misses of one program file are compared with the processor's own
   counters. They must put the formats in the same order and be between half and
   twice the real numbers. On a Mac, Apple's instrument must put the formats in
   the same order too.
3. **Past changes.** For the changes in
   [the comparison with past changes](#checking-the-index-against-past-changes)
   that made the engine faster or slower, simulated time must be nearer than
   instructions to the real change in CPU time for at least three quarters of
   them.

If it passes, it joins the index by [linking](#when-a-change-alters-play), so
the series doesn't jump. If it fails any of them, `--stalls` stays as a tool for
finding bad branches and misses, and the index stays a count of instructions.

## Where it runs

| When                                           | What                                                   | On failure                             |
| ---------------------------------------------- | ------------------------------------------------------ | -------------------------------------- |
| Every landing that touches the engine          | The explosion test                                     | The landing is refused                 |
| Daily, on cygnus and both Macs                 | The index, on the optimized build                      | A ticket                               |
| Daily, on cygnus                               | The simulation of branches and caches                  | A ticket, once it is part of the index |
| On demand, on any machine, `just rollout-cost` | The index for a checkout, and its change from its base | Nothing                                |
| Weekly                                         | Real champion decisions, in seconds                    | Nothing, it is a report                |
| On idle cores                                  | A search for new slow cards                            | A ticket for each new case             |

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

- **No cause may fill the test.** At most four of a format's 32 costliest
  positions may share a cause. A cause is the card whose step cost the most,
  together with the work counter that grew most in that step. Otherwise one
  payment problem could take every place.
- **Known failures stay for good.** Two are in the test from the start: the
  four-player Commander game where a rollout cast Craterhoof Behemoth with 66
  Treasures and made no decision for 45 minutes, and the costliest position of
  Lands against Goblin Welder.

The counters need one addition, the nodes visited by the payment searches. The
existing ones can't see these explosions: across the costliest 1% of Legacy
rollouts, the median cost was 3.4 times what a fit of the existing counters
predicts, and one rollout in the whole sample cost 859 times its prediction.

**The daily run** files a ticket when same-play cost has risen more than 0.5%
above its lowest value, as the count gate does now. It also files one when the
index rises more than 5% for any reason, naming the format and matchups
responsible.

**Each format is watched separately too.** A 10% slowdown in Pauper alone moves
the index by less than 0.5%, so the first rule would miss it. The daily run also
files a ticket when one format's own same-play cost rises more than 2% above its
lowest value.

The owner's rule for rises carries over: after three attempts, a same-play rise
under 1% lands without asking, and a larger one needs the owner's yes.

**A worker counts only its own checkout.** It compares the result with a stored
one for the commit it started from. The job on cygnus that prepares the
containers' prebuilt files (`vl cloud-pack`) already counts each `staging`
commit it packs and stores the result on the hub. It will count the index
instead, on both builds, so one count serves every container. When there is no
stored result, the container builds and counts the earlier commit too.

**The weekly report** times the champion's whole decisions at its real budget,
eight positions per format, and prints the median and slowest in seconds. It
shows whether the index still tracks what a player waits for. It also covers the
27% of the champion's steps spent outside rollouts, which the index doesn't see.

**The search for slow cards** deals random decks from every implemented card,
plays rollouts and keeps the ones with the most work per step. The index can't
contain 50,000 cards, so this is how a slow card outside the sample is found.
Each new cause gets one ticket and joins the explosion test. It never joins the
index, whose sample must stay representative.

## Checking the index against past changes

Before the index replaces the count gate, it is measured before and after about
20 past changes, on both builds. The real CPU time of the same rollouts is
measured too, on cygnus and on one Mac, with the old and new programs taking
turns. The first two groups are changes to code that rollouts run:

- eight that made the engine faster,
- up to eight that made it slower, taken from the tickets the daily count filed,
  and
- four that changed no engine code a rollout runs.

| Question                         | Passes when                                                                                                                           |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Does the index notice?           | On the optimized build, each change in the first two groups moves the same-play cost of an affected format in the right direction     |
| Does the index follow real time? | For each change of 1% or more in real CPU time, the same-play cost moves the same way, by between half and twice as much              |
| Is the simulation better?        | For at least three quarters of the changes in the first two groups, simulated time is nearer to the real change than instructions are |
| Does it ignore the rest?         | The last four move the index by less than 0.5%, the rise that files a ticket                                                          |
| Can workers use the test build?  | For every change of 0.5% or more, the test build moves the same way, by between half and twice as much as the optimized build         |

If the index doesn't notice a change, doesn't follow real time or doesn't ignore
the rest, it is corrected before the count gate is removed. If the simulation
isn't better, it stays out of the index.

## What the index doesn't tell you

- **How strong the AI is.** A cheaper rollout that plays worse is not an
  improvement. Only matches at equal thinking time settle that.
- **How formats compare.** Each format is measured against its own past. The
  costs per format are printed beside the index for that question.
- **Processors other than Intel's and AMD's.** Linux decides, and it counts and
  simulates x86-64 code. Macs and phones run ARM code. The Macs' own counts
  catch a change that costs something only there.
- **The order of functions in the program.** It can change real time by 4% to
  6%, and neither the count nor the simulation sees it. Only real CPU time does.
- **Time in the operating system, and threads competing for memory.** Every
  rollout is measured on one thread. The weekly report of real decisions
  includes both.
- **Memory, and speed on phones.** The allocation test and the app's own timing
  cover those.

## Replacing the count gate

The index starts with every format except cube and set draft, which need the
program that builds their decks. The six make up 85% of the weight, and their
weights are scaled up to fill the total. Cube and set draft are linked in later.

1. **The container trials.** The first is half done: DynamoRIO runs in a Claude
   Code container, at more than the 1 billion instructions a second it needed.
   What is left is to count one program file on cygnus, in two Claude Code
   containers and in a Codex Cloud container, which runs another Linux
   distribution. The counts must agree within 0.01%. If they don't, the likely
   reason is a library that picks faster code for newer processors, and each
   container counts its base commit as well as its checkout.
   - **Against the processor.** On cygnus, DynamoRIO's count must be within 0.5%
     of the processor's own. Someone with administrator rights has to allow that
     first, until the next restart, with
     `sudo sysctl kernel.perf_event_paranoid=2`.
   - **The simulation trial** is done, and
     [its second version passed](#what-the-trial-found).
2. **The index.** Add the DynamoRIO client, the sample, the positions of six
   formats and `just rollout-cost`, and record the Linux baseline and one for
   each Mac. Code goes in `engine/crates/vellum_bench/src/rollout_cost/`, and
   the formats, weights, baselines and links in
   `engine/crates/vellum_bench/rollout-cost.toml`.
3. **The explosion test.** Add the payment search counter to `Counts` and the
   test to `vellum_bench`, with its two permanent cases.
4. **The branch and cache simulation**: a predictor written from the paper, the
   caches, `just rollout-cost --stalls`, and the first two tests in
   [When it may change the index](#when-it-may-change-the-index), which fit the
   weights.
5. **The comparison with past changes** and with real CPU time, which also
   measures how much longer the test build takes to count and decides which
   build `just rollout-cost` uses by default.
6. **The two limits** inside rollouts, each with its guard, as separate changes:
   first the payment limit, then the work limit with its match. These are the
   first real use of the index.
7. **The daily check.** Move the trend and ticket code from `count_trend.py` to
   the new check in `ignite/checks/rest.toml`, and delete `count-gate.toml`,
   `lucca_counts`, the Lucca corpus and its two pinned tests. Update the count
   gate's rules in `AGENTS.md`, `engine/AGENTS.md`, `docs/benchmarking.md` and
   `docs/engine-architecture.md`, and the skills that mention it.
8. **Cube and set draft**, with the program that builds their decks.
9. **The weekly report and the search for slow cards.**

Steps 3, 4 and 8 can proceed at the same time once step 2 has landed. Step 5
needs step 4, step 6 needs the counter from step 3, and step 7 needs step 5.
Callgrind and `just bench-count` stay, for profiling and small before-and-after
comparisons.
