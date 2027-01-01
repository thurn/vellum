# The rollout cost index

The rollout cost index is one number for how long the engine takes to play an AI
rollout, across every format Vellum cares about. It starts at 100 and lower is
better. It is an **estimate of CPU time that repeats exactly**: a tool runs the
rollouts, counts their instructions and simulates the processor's branch
predictor and caches, and fixed weights turn those counts into time. It replaces
the count gate (`just count-gate`) as the number that performance work tries to
improve.

A rollout is one fast simulated game, played from a position by a cheap policy.
The champion AI spends about 73% of its engine steps in rollouts, and whatever
AI Vellum ships will probably use them too.

This page is a design, and none of it is built. One question is still open:
whether the estimate is right about a *change* to the engine, and not only about
one rollout against another. [The test that decides](#the-test-that-decides)
answers it, and says what the index falls back to if the answer is no.

## Goals

| The benchmark must         | How this design does it                                                                                                    |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Give the same answer twice | It counts and simulates, and never reads a clock. Three runs of one program gave the same number in every counter          |
| Follow real time           | It adds mispredicted branches and cache misses, which are over 40% of a rollout's estimated time, to the instruction count |
| Run quickly                | [Four tiers](#four-tiers). The cheapest needs no extra build, and the full index takes about 7 minutes after the build     |
| Cover the engine           | 32,768 rollouts from eight formats                                                                                         |
| Punish slow cases          | The costliest 1% of rollouts carry three quarters of the weight                                                            |
| Work in the cloud          | Every tier runs inside a cloud container, which builds and measures for itself                                             |

## Decisions by the owner

| Question                                                        | Decision                                                                                                            |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| How much does the slow tail count against a typical rollout?    | Three quarters tail, one quarter typical                                                                            |
| How is the number split between formats?                        | Legacy 25%, Commander 25% (casual and cEDH split evenly), Dandân 20%, Cube 10%, Modern 10%, Pauper 5%, set draft 5% |
| What does the number measure?                                   | Estimated CPU time, if it passes [the test that decides](#the-test-that-decides)                                    |
| Is there one benchmark for every purpose?                       | No, there are four tiers                                                                                            |
| What happens when a change makes the number worse?              | A landing is refused only for an explosion. Everything else is measured daily and gets a ticket                     |
| May rollouts give up exactness to keep the worst cases bounded? | Yes, inside rollouts, when the benchmark reports how often and fails past a small limit                             |
| May search stop a rollout that has done a fixed amount of work? | Yes, at about 100 million instructions, and it evaluates the position the rollout reached                           |
| Where must a change's cost be measurable?                       | In a cloud container. No worker's build or count is sent to a fleet machine                                         |

## What is wrong with the count gate

The count gate adds up the instructions of 72 champion decisions, two for each
pairing of eight Legacy decks.

- **The slowest case hides everything else.** With twelve decks the total was
  9.62 billion instructions, and one pairing was 5.63 billion of it. A 10% gain
  everywhere else would have moved the total by 4%.
- **The total depends on which positions were picked.** The same 36 pairings
  count 0.74 billion on today's positions and counted 1.92 billion on
  regenerated ones.
- **Cost grows with the square of the deck list.** Eight decks make 36 pairings
  and twenty would make 210.
- **It covers one format**, and too few rollouts to contain the slow cases.
- **It counts only instructions**, so it can't see a cache miss or a
  mispredicted branch.
- **Its pinned tests break often.** `corpus_never_changes` and
  `decisions_never_change` fail when any rules fix changes a game. They have
  caused at least seven urgent tickets.

## Four tiers

| Tier                                | When it runs                          | What it measures                                         | Time on four cores               | What it can do                                 |
| ----------------------------------- | ------------------------------------- | -------------------------------------------------------- | -------------------------------- | ---------------------------------------------- |
| [Land gate](#the-land-gate)         | Every landing that touches the engine | The engine's own work counters                           | Not measured yet. No extra build | Refuse an explosion                            |
| [Quick check](#the-quick-check)     | While someone works on speed          | Estimated time of 256 rollouts                           | About 40 seconds, and the build  | Say whether a change helped, and where         |
| [**The index**](#the-index)         | Daily, and to confirm a speedup       | Instructions of 32,768 rollouts, estimated time of 2,048 | About 7 minutes, and the build   | File a ticket                                  |
| [Reality check](#the-reality-check) | Weekly                                | Real CPU time, and real AI decisions in seconds          | Not measured yet                 | Show that the index has drifted from real time |

**The build costs more than the benchmark.** A build of the optimized engine
from nothing took 13 minutes in a container. Most builds start from prebuilt
files: of 118 counts that containers ran in the last two weeks of 2026 without a
stored result, 86 took about 3.5 minutes. That is why the land gate must work
without that build. About 295 commits a day touch the engine.

### The land gate

This is an ordinary Rust test in the test build, which the landing has already
made. It plays one rollout from each of 64 positions per format: the 32
costliest at the baseline and 32 spread evenly. It reads the engine's own work
counters (`vellum_rules::scratch::Counts`) and refuses a landing when one step
or one rollout passes its ceiling. A ceiling is twice the largest value seen at
the baseline, and a rollout stops as soon as it passes one.

- **It judges explosions and nothing smaller.** The counters follow time only
  roughly, and a small rise isn't worth stopping a landing.
- **The counters need one addition**, the nodes visited by the payment searches.
  The existing ones can't see these explosions: one rollout cost 859 times what
  they predict.
- **No cause may fill the test.** At most four of a format's 32 costliest
  positions may share a cause, which is the card whose step cost the most
  together with the counter that grew most in that step.
- **Known failures stay for good.** Two are in the test from the start: the
  four-player Commander game where a rollout cast Craterhoof Behemoth with 66
  Treasures and made no decision for 45 minutes, and the costliest position of
  Lands against Goblin Welder.
- **It starts small.** Until [the payment limit](#giving-up-inside-a-rollout)
  has landed, its positions come from rollouts under 100 million instructions,
  so that the test stays short.

### The quick check

`just rollout-cost --quick` is for the person or agent changing the code. It
takes 32 of the index's rollouts from each format, five of them from the
costliest 1%, and `--format legacy` limits it to one format. It compares the
checkout with the commit it started from and prints, for each format:

- the change in estimated time over rollouts that played identically;
- how much of that change came from instructions, mispredicted branches, and
  misses of each cache;
- the 15 source lines with the most mispredicted branches, the 15 functions with
  the most instruction misses, and the 15 with the most data misses.

It judges nothing. It has too few slow rollouts to stand in for the index, so a
speedup is claimed from the index.

### The index

`just rollout-cost` measures the whole index for a checkout and its change from
the base commit. It also runs daily on cygnus, and the daily run files tickets:

| A ticket is filed when                                                                                                                       | Why this limit                                                     |
| -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| The instructions of identical rollouts rise more than 0.5% above their lowest value                                                          | The count is exact, and this is the count gate's limit today       |
| The same rise in one format is more than 2%                                                                                                  | A 10% slowdown in Pauper alone moves the index by less than 0.5%   |
| Estimated time of identical rollouts in one format rises more than 2%, and more than twice its [layout noise](#what-the-estimate-leaves-out) | Moving code to new addresses changes the simulated misses a little |
| The index rises more than 5% for any reason                                                                                                  | Changed play can make rollouts costlier too                        |

The owner's rule for rises carries over: after three attempts, a rise under 1%
in identical rollouts lands without asking, and a larger one needs the owner's
yes.

### The reality check

Once a week, on cygnus, two things are timed with a clock:

- **The index's 2,048 simulated rollouts**, for the change since the baseline.
  The program is linked with eight different orders of its functions and the
  results are averaged, because one order alone can be 4% to 6% faster or slower
  than another. When real and estimated change differ by more than 5 percentage
  points in a format, a ticket asks why. Only then may the weights be fitted
  again, with [linking](#when-a-change-alters-play).
- **The champion's whole decisions** at its real budget, eight positions per
  format, with the median and slowest in seconds. This is what a player waits
  for. It includes what the index leaves out: several threads, and the 27% of
  the champion's steps spent outside rollouts.

## Estimated time

```text
estimated time = 0.059 ns × instructions
               + 14.2  ns × mispredicted conditional branches
               + 0.27  ns × level 1 instruction cache misses
               + 0.73  ns × level 1 data cache misses
               + 10.8  ns × level 2 cache misses
```

**Misses and not hit rates.** A hit rate can rise while the program gets slower,
for example when a change adds many easy reads. A number of misses can be turned
into time.

**The weights are fitted once**, to the real CPU time of thousands of rollouts,
and then stay fixed as part of the baseline. These come from the trial on
January 1, 2027, in which each rollout's real time was the smallest of ten runs.
They are fitted again for the index's own eight formats before the baseline is
recorded. They predict the time of a whole rollout and aren't the price of one
event: 14.2 ns is more than a misprediction alone costs, so that weight also
covers something that comes with mispredictions.

### How accurate it is

These are the median errors in predicting the real CPU time of 3,484 rollouts
from matchups that weren't used for fitting. An error shared by every rollout of
a format is left out, because the index compares each format only with its own
past:

| Rollouts         | Instructions alone | Estimated time |
| ---------------- | -----------------: | -------------: |
| All              |               8.6% |           3.7% |
| Commander        |               2.6% |           2.5% |
| Dandân           |               4.3% |           2.7% |
| Legacy           |              10.0% |           4.0% |
| The costliest 1% |              42.4% |           5.0% |

The costliest 1% matters most, because it carries three quarters of the weight.
The trial has [limits of its own](#the-simulator-trial).

### What is simulated

| Part                      | Model                                                                                           |
| ------------------------- | ----------------------------------------------------------------------------------------------- |
| Conditional branches      | TAGE, 30 KB: a table of two-bit counters, and seven tables chosen by the last 5 to 250 branches |
| Level 1 instruction cache | 32 KB, 8-way, as in the containers' Xeon                                                        |
| Level 1 data cache        | 48 KB, 12-way                                                                                   |
| Level 2 cache, for both   | 2 MB, 16-way                                                                                    |

- **The tool is DynamoRIO**, which adds counting code to a program as it runs,
  with a small client of our own. It needs no access to the processor's
  counters, which containers don't offer. Our client simulates 58 million
  instructions a second on one core, and counts 3.0 billion a second when it
  doesn't simulate. Callgrind counts 0.15 billion.
- **The predictor is our own code**, written from
  [the paper that describes TAGE](https://jilp.org/vol8/v8paper1.pdf). The
  reference code of its larger successor, TAGE-SC-L, states no license, and it
  made the simulation too slow. Whoever writes the final version works from the
  paper alone. The trial's version isn't used, because its author had read that
  code.
- **Indirect branches aren't simulated.** Only 0.04 in 1,000 instructions were
  mispredicted, and fitting gave them no weight.
- **Only the optimized build is measured.** The test build has other branches
  and another layout, so its misses say nothing about the real program.

### What the estimate leaves out

- **The order of functions.** Linking one program with its functions shuffled
  changed its real time by 4% to 6%, and its instruction count not at all. The
  estimate moved by less than 0.3% in Legacy and Dandân and by up to 2.5% in
  Commander. That last spread is the **layout noise**, which the daily run
  measures for each format from three shuffled links. A clock has the opposite
  problem: it can't confirm a speedup smaller than this without averaging many
  orders.
- **How instructions overlap, prefetching and address translation.**
- **Several threads competing for memory, and time in the operating system.**
- **Other processors.** The weights describe one Intel server chip. Phones and
  Macs run ARM code.
- **Addresses chosen by the system.** The level 2 count moved by 2.7% when only
  our client changed. Two programs are therefore always compared under the same
  client, with address randomization off.

## The number

Each format has two costs, both in estimated time per rollout:

- **Typical cost** `T` is the geometric mean over all of the format's rollouts.
  Making any rollout 10% cheaper counts the same, whether it is short or long.
- **Tail cost** `P` is the mean of the costliest 1%. If more than 1% of the
  rollouts were cut short by [the work limit](#giving-up-inside-a-rollout), `P`
  is multiplied by that percentage: with 3% cut short, it is three times the
  mean.

Each cost is divided by its value at the baseline commit, `T₀` or `P₀`. With `w`
as the format's weight, the index is:

```text
index = 100 × product over formats of [ (T / T₀)^(1/4) × (P / P₀)^(3/4) ]^w
```

| Change                                                 | Index |
| ------------------------------------------------------ | ----: |
| Every rollout in every format is 10% cheaper           |  90.0 |
| Typical cost falls 10% in every format, tail unchanged |  97.4 |
| Tail cost falls 10% in every format, typical unchanged |  92.4 |
| Legacy's tail cost halves                              |  87.8 |
| Legacy's tail cost doubles                             | 113.9 |
| Pauper's tail cost doubles                             | 102.6 |

Every format is compared with its own baseline, so Commander doesn't dominate
because its rollouts are bigger.

**The tail is a mean and not the 99th percentile**, because that says where the
costliest 1% begins and nothing about how bad it gets. In twelve-deck Legacy the
99th percentile is 236 million instructions, while the mean beyond it is 3,293
million. Search pays for all of that.

### Count everything, simulate a sample

Simulating all 32,768 rollouts would take more than an hour on four cores. The
index therefore counts the instructions of every rollout, and simulates 256 in
each format: the 41 costliest by instructions, and 215 spread evenly over the
rest. The sample says how many nanoseconds an instruction costs, once for each
half of the formula:

- `T` is the geometric mean of instructions over all rollouts, times the
  geometric mean of estimated time per instruction over the 215.
- `P` is the mean of instructions over the costliest 1%, times the total
  estimated time of the 41 divided by their total instructions.

At most the first 100 million instructions of a rollout are simulated. The
sample is then about 65 billion instructions, or about 5 minutes on four cores.
Counting everything is about 920 billion, or about a minute and a half. Both
figures assume that the formats not yet measured behave like the ones that were.

The sampled rollouts are divided into four fixed lists, each played by its own
single-threaded process. The predictor and caches stay warm from one rollout to
the next, as they do in search, and the result is the same on any number of
cores.

### When a change alters play

A rules fix or a new policy changes what happens in a rollout, and then its cost
changes by luck as well as by speed. If every Legacy rollout were replayed
differently, the index would typically move by about 7%. Each rollout therefore
also records a hash of its choices, and a comparison of two commits prints two
results:

- **Same play:** the change in cost over the rollouts whose choices are
  identical. This is what a change to the engine is judged on.
- **Changed play:** how many rollouts differ and what they cost before and
  after. This is a prompt to look at the most expensive ones.

**Linking.** Some changes alter the measurement itself: a new deck, format or
rollout policy, new positions, or new weights. For these, the index is measured
before and after at the same point in history, and the new series starts at the
old one's value. Nobody gains or loses credit. A slower policy can't hide this
way, because a policy is accepted only by a match at equal thinking time.

## The sample of rollouts

Every format gets 4,096 rollouts: 1,024 positions with four rollouts each. **The
sample size is fixed.** A new deck takes a share of the format's positions and
adds no run time, so a format can grow to fifty decks.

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
- **Positions come from games the rollout policy plays against itself**, one
  position per game, at a turn drawn evenly from all of that game's turns. They
  are an approximation of the champion's games, which would take hours.
- **Positions are saved as checkpoints**, which describe the board and not the
  moves that led to it, so a rules fix doesn't invalidate them. There is one
  compressed file per format, with no test that pins its results.
- **A rollout is played exactly as search plays it.** The benchmark calls the
  same function as the champion's search, with the shipped policy, card values
  and stopping rule. A rollout that runs out of room in the compact `Small`
  state is played again in the roomier `Large` one, and both are charged to it.
- **The costliest engine step is printed beside each rollout**, with its card.
  In Legacy's tail, one step was typically 41% of a rollout's cost.

## Where it runs

| Machine                     | What it can measure                                                                                          |
| --------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Cloud containers and cygnus | Everything, with one shared baseline                                                                         |
| jarvis and multivac         | The land gate, and instruction counts of every rollout in 20 to 30 seconds, with a baseline for each machine |

- **Linux decides.** DynamoRIO doesn't run on these Macs, so they can't estimate
  time. macOS returns the instructions of a thread through `thread_selfcounts`,
  which repeated within 0.02%. Apple doesn't document that call. On a Mac, the
  command prints the change in instructions and says that estimated time needs
  Linux.
- **A worker measures only its own checkout.** The job on cygnus that prepares
  the containers' prebuilt files (`vl cloud-pack`) stores the index and the
  quick check of each `staging` commit it packs, for containers to compare with.
  When there is no stored result, the container builds and measures the earlier
  commit too.
- **Containers get DynamoRIO from the hub.** `tools/cloud/setup.sh` downloads a
  pinned version. The files a run needs are about 1 MB compressed.
- **Still to test:** that one program file gives the same counts and misses on
  cygnus, in two Claude Code containers and in Codex Cloud. Two containers that
  each built the same commit counted within 0.001% of each other. If the results
  differ by more, each container measures its base commit as well.

## The test that decides

Predicting how long different rollouts take isn't enough. A benchmark has to be
right about what a change to the engine did. Ten past changes are measured
before anything is built, each against its parent commit, along with pairs of
commits that are days apart and two deliberate slowdowns. They were chosen by
what their commit messages report, before any result was known.

- **Real time** is the average over eight shuffled orders of each program's
  functions. Most single changes moved the instruction count by only 2% or 3%,
  less than one order differs from another.
- **Estimated time** uses the weights above, and nothing is fitted again.
- **Only rollouts that both programs played identically are compared.**

A comparison counts when the real change is more than twice its standard error.
Estimated time becomes the index's unit when, over those comparisons:

1. it has the same sign as the real change in at least nine of ten; and
2. its average error is at least a quarter smaller than the instruction count's.

If it fails, `T` and `P` are measured in instructions, the daily run stops
simulating, and the quick check keeps the simulation as a tool for finding bad
branches and misses. If instructions alone are already right to within one
percentage point, they are also good enough for the index, and simpler.

The result isn't known yet.

## Giving up inside a rollout

The worst cases come from searches with no limit inside a single engine step.
Two limits bound them. Both apply only inside rollouts: real games, and the
moves the AI considers at its own decision, always search fully.

**The payment limit.** A payment search stops after a fixed number of search
nodes, set at the 99.9th percentile of the sample. It then uses the best payment
found so far, or treats the cost as unpayable. At most 1% of a format's rollouts
may contain such a search.

**The work limit.** Search stops a rollout that has done about 100 million
instructions of work and evaluates the position it reached.

- It is counted in work units, a weighted sum of the engine's counters, so that
  a seed gives the same move on any machine.
- Once a rollout passes it, a payment search still running gives up at once, the
  step finishes and the rollout stops.
- It changes how the AI plays, so it lands when a match at equal thinking time
  shows that the AI is no weaker.
- At most 4% of a two-player format's rollouts may be cut short. Games of more
  than two players keep their limit of 1,000 engine steps.

Past any of these shares the run reports no index and fails, and so does a run
where more rollouts than at the baseline stop at the limit of 500 decisions in a
turn.

**The index charges for giving up.** Without the charge in `P`, a lower limit
would always look better. These figures for twelve-deck Legacy are worked out
from recorded costs, in instructions, with no limit in place:

| Limit, in millions | Cut short | Index without the charge | Index |
| -----------------: | --------: | -----------------------: | ----: |
|               None |        0% |                    100.0 | 100.0 |
|                200 |      1.2% |                     59.1 |  61.3 |
|                100 |      2.9% |                     51.8 |  63.1 |
|                 50 |      7.8% |                     45.4 |  66.7 |
|                 25 |     19.9% |                     39.7 |  69.5 |

## What the index doesn't tell you

- **How strong the AI is.** A cheaper rollout that plays worse is not an
  improvement. Only matches at equal thinking time settle that.
- **How formats compare.** Each format is measured against its own past. The
  costs per format are printed beside the index for that question.
- **Slow cards outside the sample.** On idle cores, a search deals random decks
  from every implemented card and keeps the rollouts with the most work per
  step. Each new cause gets one ticket and joins the land gate's test. It never
  joins the index, whose sample must stay representative.
- **Memory, and speed on phones.** The allocation test and the app's own timing
  cover those.

## Building it

1. **Finish the trials:** the test that decides, and one program file on several
   machines. On cygnus, compare the simulated mispredictions and level 1
   instruction misses with the processor's own counters. They must put the
   formats in the same order and be between half and twice the real numbers.
   Someone with administrator rights has to allow that first, until the next
   restart, with `sudo sysctl kernel.perf_event_paranoid=2`.
2. **The index and the quick check:** the DynamoRIO client with its predictor
   and caches, the positions of six formats, the weights fitted to them, and the
   baselines. Code goes in `engine/crates/vellum_bench/src/rollout_cost/`, and
   the formats, weights, baselines and links in
   `engine/crates/vellum_bench/rollout-cost.toml`. Cube and set draft wait for
   step 6. Until then, the weights of the other six are scaled up to fill the
   total.
3. **The land gate's test**, with the payment search counter in `Counts` and the
   two permanent cases.
4. **The two limits** inside rollouts, as separate changes: first the payment
   limit, then the work limit with its match.
5. **The daily run.** Move the trend and ticket code from `count_trend.py` to a
   new check in `ignite/checks/rest.toml`. Four past changes that altered no
   engine code a rollout runs must move the index by less than 0.5%. Then delete
   `count-gate.toml`, `lucca_counts`, the Lucca corpus and its two pinned tests,
   and update `AGENTS.md`, `engine/AGENTS.md`, `docs/benchmarking.md`,
   `docs/engine-architecture.md` and the skills that mention the count gate.
6. **Cube and set draft**, with the program that builds their decks, linked into
   the index.
7. **The weekly reality check and the search for slow cards.**

Steps 3 and 6 can proceed at the same time once step 2 has landed. Step 4 needs
the counter from step 3, and step 5 needs steps 2 and 3.

## Measurements behind this design

### What rollouts cost

Measured on jarvis, an Apple M5 Max, on December 31, 2026, in millions of
instructions. Games were played by the rollout policy. At the first real choice
of each even turn up to turn 16, four rollouts were played the way search plays
them.

| Format                       | Rollouts | Typical |   p99 | Tail (mean of top 1%) | Largest | Top 1%'s share of all work |
| ---------------------------- | -------: | ------: | ----: | --------------------: | ------: | -------------------------: |
| Dandân                       |    3,784 |     4.1 |  19.4 |                  20.7 |      24 |                         3% |
| Legacy, the eight decks      |   28,832 |     4.1 | 108.5 |                 394.9 |  18,507 |                        33% |
| Legacy, all twelve decks     |   61,296 |     7.2 | 236.1 |               3,292.5 |  32,001 |                        68% |
| Four-player casual Commander |    4,096 |    55.2 | 110.2 |                 155.7 |     333 |                         3% |

Legacy's problem is its tail. The Commander decks measured here play one color
each and hardly test paying for spells, so the real decks in the index may have
a much longer tail.

### The simulator trial

The trial ran in a Claude Code container on January 1, 2027, with 8,592 rollouts
of Legacy, Commander and Dandân. It simulated:

| In every 1,000 instructions       | Commander | Dandân | Legacy |
| --------------------------------- | --------: | -----: | -----: |
| Conditional branches              |       136 |    130 |    126 |
| Mispredicted conditional branches |       1.2 |    2.3 |    1.6 |
| Level 1 instruction cache misses  |        21 |     40 |     36 |
| Level 1 data cache misses         |        55 |     13 |     16 |
| Level 2 cache misses              |       1.8 |   0.03 |    0.3 |

- **The first version failed.** It used TAGE-SC-L, reached 18 million
  instructions a second against a target of 50 million, and did worse than
  instructions in Dandân.
- **The second version passed**, with our simpler predictor: 58 million a
  second, and better than instructions in every format. That is weaker evidence
  than a first pass. It was tested on the same matchups, time ran out after 73%
  of their rollouts, and Commander and Dandân had only two test matchups each.
- **Checks for unused rules are predicted well**, as the engine's design
  assumes. TAGE-SC-L predicted over 99% of the conditional branches correctly.
  Of the branches that ran, 41% were at places that always went the same way. A
  check like that costs its instructions and the cache they fill.

On jarvis, Apple's CPU Counters instrument agrees that instructions are only
part of the story. In 8,628 rollouts, 45% of the processor's capacity did useful
work, 27% was lost waiting for instructions to arrive, 19% to slow execution and
8% to mispredictions.
