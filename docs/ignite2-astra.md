# Ignite Checks 2.0

Design proposal, December 12, 2026. All times are Pacific.

## Decision

The median product change waited 171 minutes between landing on `staging` and
reaching `master`. The fleet spent almost twice as much CPU on build commands as
on everything else it recorded. Even a perfect promotion scheduler would leave
most of those builds in place. **First avoid compiling just to run a low-value
check. Then share verification across a few landings.**

My [hourly estimate](#estimated-hourly-throughput) is **3.30 promoted product
tickets or 6.97 product commits per staffed hour**, up from 3.22 or 6.79.
Rolling verification trades a small amount of potential throughput for earlier
feedback and fewer changes held up by each failure.

I would keep the current branches, commands, daemon, hub, build trees, caches
and fast-forward history. Change three decisions in place.

1. **Before staging, charge for the next build.** Run affected obligations and
   focused checks in the author's warm tree. Choose optional tests from products
   already needed or available without rebuilding. Give immediate feedback on
   the first confirmed fault.
2. **Before master, verify one exact prefix at a time.** Initially try six
   landings or 30 minutes from the first waiting landing, whichever comes first.
   Keep accepting work during verification. Spend about five minutes of
   discretionary checks once per candidate. Finish the independent required
   checks even after a failure. Expedite repairs.
3. **Make the cost of being wrong visible.** Keep one small reproducer for each
   distinct fault, retire duplicate assertions, reserve time for independent
   audits and native coverage, and stop dispatching an agent just to watch a
   clock. Restrict the changes making recovery harder before stopping all
   landings.

These are starting settings for a controlled comparison. The strongest
recommendation is to change how Ignite prices builds. The precise batch size is
the least certain. I would leave the six-hour safety stop enabled until the
replacement has demonstrated recovery under load.

The [fleet measurements](#what-the-fleet-did) and
[batch comparison](#how-much-to-batch) explain the choices. The
[rollout](#rollout-in-place) separates them so each can be reversed
independently.

## What counts as progress

Measure accepted product changes first reaching `master` per staffed fleet hour.
One hour with ten sessions counts once. Count time waiting on Ignite while
scheduled work is in flight, including a freeze. Exclude periods when the
operator has parked the pool and there is no scheduled work in flight.

Assign a stable acceptance identifier and work class **before** dispatch. One
independently usable behavior, bug fix or card group has one acceptance even if
it needs three tickets, twelve commits and a revert. A bundle can deliver
several previously defined acceptances. Credit only the first verified prefix
containing the complete behavior. Remove credit for a revert until restored.
Charge repairs, test upkeep, infrastructure, reviews and discarded work to cost.
Report them separately. An original player report can earn credit. Fixing a
regression introduced by the work earns none.

Show raw product commits/hour beside that rate, the same throughput weighted by
estimates frozen before dispatch, and results by area and size. Hold the
original acceptance list and total weight fixed when splitting. Show missing
estimates separately. Audit a sample against the original requests. A jump in
commits without more completed work is a reason to inspect the mix.

Optimize only among policies that meet the [quality floor](#how-to-decide).
Among those, discard one if another ships at least as much work with no more
CPU, delay or escaped defects and improves one of them. Prefer higher
throughput, then lower tail latency and repair cost. A smaller backlog caused by
refusing new work earns no credit.

## What the fleet did

I used the six complete days from **12:00 PM December 6 to 12:00 PM December
12**, excluding the end. The [measurement notes](#measurement-notes) define the
historical proxy and how to reproduce the counts. The observations include
changes to Ignite itself during the window. The results include older versions
of the policies still in use today.

| Measure                                              |      Observed |
| ---------------------------------------------------- | ------------: |
| Landing events, all work                             |         1,118 |
| First-parent commits newly on master                 |         1,774 |
| Moves of master                                      |            90 |
| Product landing events joining staging               |           512 |
| Product landing events reaching master               |           473 |
| Distinct product tickets reaching master             |           463 |
| Commits in those promoted product landings           |           978 |
| Promoted product tickets / hour                      |          3.22 |
| Commits in promoted product landings / hour          |          6.79 |
| Median / 90th percentile product promotion delay     | 171 / 545 min |
| Promoted product landings that waited over six hours |    142 of 473 |

The numerator includes 13 product landings already waiting at the start. Another
52 from this window had yet to reach `master` at noon. Their waits are censored.
Of the 473, 168 contained several commits. The proxy still counts some internal
work and reverted code. It misses native-only and data-only work. Use it to
compare with the existing workflow until Ignite records acceptances.

**A move is a poor unit of output.** In successive noon-to-noon periods,
`master` moved 37, 17, 7, 13, 10 and 6 times. Those moves brought 100, 81, 40,
94, 77 and 81 product landing events respectively. The last day shipped as many
as the second with a third as many moves. That says little about the quality of
either day. It does show why the age of a branch alone makes a poor dispatch
trigger.

### Where a core-hour goes

The three persistent machines recorded 1,945.8 core-hours in 228,839 commands.
The cloud recorded another 414.3, of which 265.1 were builds. Cloud capacity
cannot run every native obligation. Keep its costs and admission decisions
separate.

| Persistent machines                |  Builds | Other commands | Total core-hours |
| ---------------------------------- | ------: | -------------: | ---------------: |
| Agent work                         |   486.8 |          226.5 |            713.4 |
| Landing                            |   388.5 |          226.3 |            614.9 |
| Tip verification and attribution   |   379.8 |          201.8 |            581.6 |
| Idle and batch work                |    27.2 |            8.7 |             36.0 |
| All classes, rounded independently | 1,282.4 |          663.4 |          1,945.8 |

Build commands include linking, packaging and generating recordings. Compiler
records alone account for about 1,178 core-hours, including 895 recompiling
units the tree had built before. A warm tree can still be very expensive. The
three largest build products were `client` (541.2 hours), `rust-tests` (287.9)
and `client-tests` (199.0). The largest other families were `client-interface`
(160.8), `script` (107.1) and `client-test` (106.2). Family charges include
listing.

The machines recorded 479.9 command-hours queued. Several commands wait at once,
sometimes for the same resource. Those hours cannot be added to elapsed time or
claimed as savings. Recorded CPU averaged 13.51 busy cores. The installed
capacity may be higher. Neither number proves that every delay is CPU
contention. Split queue time by core grant, target lock, tree, memory, disk and
platform before increasing worker concurrency.

The CPU arithmetic sets priorities.

- Agent and landing builds together cost 875.3 hours. Saving one fifth would
  free 175.1 hours, more than deleting every `client-interface` command. At
  fixed mix with perfectly reusable CPU, throughput scales by
  `1 / (1 - saved / 1945.8)`, about **9.9%** here. Halving interface cost alone
  gives **4.3%**. Both calculations assume every freed core can serve the next
  product change. A saturated Mac can strand savings on another host.
- All tip builds together cost 379.8 hours. Even halving them frees just 14.8
  more hours than the first example. An infrequent release cannot recover the
  builds an author already paid for.
- Among 722 ticket IDs with persistent-machine landing records, the median spent
  24 core-minutes across attempts. The largest 73 consumed 299.7 of 614.9 hours.
  Five tickets alone accounted for 37.8 of the 52.7 landing hours of
  `client-interface`. Investigate the expensive changes first. A uniform
  reduction in the number of cheap tests misses this tail.

### What caught defects

For regression closures I counted distinct tickets per family and outcome. A
ticket can contain multiple checks and outcomes. A product outcome means the
repair touched product code under Ignite's classifier. It needs review before
being treated as an independent defect caught by a particular test.

| Family           | Regression tickets | Had a product fix | Had a test-only fix |
| ---------------- | -----------------: | ----------------: | ------------------: |
| client-interface |                 29 |                24 |                   2 |
| client-autoplay  |                 16 |                13 |                   0 |
| client-test      |                 29 |                13 |                  11 |
| rust             |                 31 |                15 |                  12 |
| oracle           |                 15 |                 2 |                   1 |

Across 124 regression tickets, 66 had a product outcome, 29 a test-only outcome,
15 a harness outcome and 28 no fixing commit recorded. Of the 24 interface
product tickets, 16 had no product outcome from another family on that ticket.
This is evidence for keeping the generic interface checks. It cannot tell us
whether another check would have caught the same bug. The independent rules
oracles protect rare, consequential behavior even when their observed count is
small.

## Estimated hourly throughput

I would plan for **3.30 distinct product tickets reaching master per staffed
hour**, or **6.97 commits in those landings**, at the observed mix. That is
about 12 additional tickets per 144 staffed hours (+2.6%). This estimates the
first rollout of the build rule, rolling candidates and independent audits. I
give no advance credit for smaller crates, fewer freezes, test retirement or
speculative work. Those savings can overlap.

### Compare policies on the same work

Every alternative pays for the same 2% audit reserve, keeps the same required
evidence and uses the same 1,118 arrivals. The observed row predates the
reserve. The rolling rows use 25 minutes of service and a 30-minute age trigger.
The fixed rows take every nonempty interval. The
[batch replay](#how-much-to-batch) gives the timing rules. A probe is a build at
an intermediate revision to narrow down a failure.

| Policy                           |      Starts |      Probes | Product tickets/hour | Product commits/hour | Mean wait to cut |
| -------------------------------- | ----------: | ----------: | -------------------: | -------------------: | ---------------: |
| Observed                         | 333 matched | 233 modeled |                 3.22 |                 6.79 |       Unmeasured |
| Current selection plus audits    |         333 |         233 |                 3.15 |                 6.66 |       Unmeasured |
| Rolling six, unchanged gate      |         238 |         285 |                 3.18 |                 6.72 |         15.4 min |
| Build rule only, current cadence |         333 |         233 |                 3.27 |                 6.90 |       Unmeasured |
| Build rule, rolling four         |         264 |         259 |                 3.30 |                 6.96 |         13.5 min |
| **Build rule, rolling six**      |     **238** |     **285** |             **3.30** |             **6.97** |     **15.4 min** |
| Build rule, rolling eight        |         225 |         280 |                 3.31 |                 6.99 |         16.6 min |
| Build rule, hourly               |         137 |         359 |                 3.33 |                 7.03 |         30.0 min |
| Build rule, every two hours      |          72 |         400 |                 3.35 |                 7.07 |         58.9 min |
| Build rule, every six hours      |          24 |         439 |                 3.36 |                 7.09 |        174.7 min |

**Why start with six?** It captures most of the modeled gain while keeping the
average wait near 15 minutes. The difference between four, six and eight is too
small to resolve reliably. Two-hour cuts buy about one more ticket per 21
staffed hours over rolling six. They add 43.5 minutes before the average landing
even starts verification. Just 26 additional core-hours of repairs, prefix
checks or extra builds over six days would erase their advantage. The hourly
alternative has about 15 hours of headroom.

To measure how many changes could be held up together, mark the 83 landing ends
matching the 86 distinct `first_bad` hashes with a product repair. In each batch
count product landings from its first marker onward, even if an earlier clean
prefix can be promoted. Of 512 product arrivals, that exposes **106** with
rolling six, **165** with hourly cuts and **244** with two-hour cuts. A first
bad revision can be where a problem was detected instead of where it began.
Restricting the exercise to the 29 markers with a recorded culprit still gives
43, 78 and 134 respectively. These counts measure how many landings could wait
on a repair.

The four-hour p90 target gives a second reason for caution. Suppose an exposed
landing needs one more scheduled two-hour cut. Assume every repair is ready by
then and no later fault interferes. Add 120 minutes to the wait for those 244
arrivals, zero to the others, then add verification time to all 512. The p90 is
**217.5 minutes** with 25-minute verification and **242.5 minutes** with
50-minute verification. The latter misses the target even with prompt repairs.
Hourly cuts under the same stress give 116.1 and 141.1 minutes. Expediting a
second cut can reduce that tail but costs extra starts. The throughput table
gives fixed releases full credit for sticking to their schedules.

The [two-hour alternative](ignite2-fable.md#candidate-rounds) also allows a
clean prefix to advance without checking every required input on that prefix.
Suppose a check breaks in landing A, a different check breaks in B, and C fixes
A. Testing C and confirming B's failure can miss that A alone is broken. Retain
exact evidence for A. Compare the **cadence** at that quality level. Try hourly
cuts next and switch if they sustain higher throughput within the
[quality floor](#quality-floor). Longer intervals win on modeled CPU alone. The
case for rolling cuts is the much smaller delay and exposure for a small amount
of throughput.

### Derivation and sensitivity

Use the persistent fleet's 1,945.8 core-hours as the constrained resource.
Assume enough ready work, spare cloud capacity for the marginal work, the same
mix of tickets and the same backlog change per unit of work. Reserve 38.9 hours
for audits even if some can run on otherwise idle cores.

- **Gate builds.** Pair each persistent `land`-class build in `tree-*` with its
  ticket's next landing in the window. On changes outside `client/`, the gate
  spent 96.26 core-hours building `client` and 21.56 on `client-tests`. Outside
  `engine/`, it spent 13.55 on `engine-bins` and 7.86 on `rust-tests`. These
  139.23 hours are candidates for reuse. Some cross-workspace checks are
  compulsory and moving a build may just move its cost. Until the planner
  records why each build ran, use the midpoint assumption that half the cost
  disappears after candidate work is charged. This saves **69.62 hours**.
- **Candidate builds.** Of 349 built tip hashes, 333 matched landing ends. Group
  arrivals through each matching boundary for the control. Leave unmatched costs
  unchanged. Use the lower quartile of build CPU across those 349 hashes, 19.0
  core-minutes, as a provisional fixed cost per start. Rolling six saves
  `(333 - 238) × 19 / 60 = 30.08` hours.
- **Search.** For all regression outcomes, 147 landing ends matched a
  `first_bad` hash. Bisect each marked batch at the middle landing, rounding the
  left size down. Charge one shared probe per split. Recurse into each marked
  half until one landing remains. This estimates 233 probes today and 285 with
  rolling six. Tip builds at 231 distinct hashes absent from `tips` averaged
  13.85 core-minutes per hash. Using these as a proxy for a probe adds
  `52 × 13.85 / 60 = 12.00` hours. Both the marker and cost approximations need
  checking against actual searches.

For a repeat of the trace the three changes save 87.70 core-hours before audits.
Divide available CPU by the revised CPU per delivered ticket.

```text
tickets/hour = (463 / 144) × (1945.8 - 38.9) / (1945.8 - 87.70) = 3.30
commits/hour = (978 / 144) × (1945.8 - 38.9) / (1945.8 - 87.70) = 6.97
```

At zero, half and full removal of the identified gate cost, rolling six delivers
**3.18, 3.30 and 3.43 tickets/hour**. Break-even against observed throughput
requires removing about 15%. If only half of all modeled savings can serve the
next job on the right host, the central case falls to 3.22. These are scenarios.
The comparison holds arrival patterns fixed, and neither assigns free capacity
to a shorter queue nor assumes that every hour under freeze was wasted.

The
[larger estimate of 1.5 to 1.8 times throughput](ignite2-fable.md#expected-effect)
covers additional optimizations and a broader product definition. Applied to
this baseline it would mean 4.82 to 5.79 tickets/hour and would require 675 to
886 distinct core-hours saved per trace with the same audit reserve. I would
budget for that only after measuring the combined savings on the same changes. A
faster compiler, a skipped build and a bundled ticket cannot each claim the same
compilation.

## How much to batch

Today Ignite already pins a candidate, shares a saved selection, skips
intermediate tips, and can try a passing ancestor of a failed candidate. The
proposed change is **when to nominate the next prefix and what can interrupt
recovery**. A prefix ends at the last commit of a whole landing. No second
integration branch or release merge is needed.

The hub first saw 362 distinct tips during the window. Of these, 90 verified,
174 failed and 98 were superseded. Seeing a tip does not imply building it. 349
of those hashes had tip-class build records inside the window, totaling 326.3
core-hours. The median was 47.4 core-minutes per such hash including retries and
multiple machines. We cannot label that whole cost removable. The median time
from first sight to verdict was 23.6 minutes for verified tips and 25.2 for
failed tips. Their 90th percentiles were 48.9 and 76.0.

### Replay of the same 1,118 arrivals

For a periodic release, put arrivals into consecutive windows starting at noon,
skip empty windows, and cut at the right edge. The wait below ends at the cut.
It excludes compiling, verification, repair and a busy verifier. Peers are the
average number of other landings sharing a randomly selected landing's batch.
They measure how much unrelated work shares its fate.

| Cut every | Nonempty cuts | Mean size | Mean wait |  p90 wait | Peers |
| --------- | ------------: | --------: | --------: | --------: | ----: |
| 15 min    |           453 |      2.47 |   7.6 min |  13.5 min |   2.2 |
| 30 min    |           260 |      4.30 |  15.3 min |  27.0 min |   4.6 |
| 1 hour    |           137 |      8.16 |  30.0 min |  53.6 min |   9.2 |
| 2 hours   |            72 |     15.53 |  58.9 min | 106.7 min |  18.6 |
| 4 hours   |            36 |     31.06 | 113.1 min | 215.2 min |  35.2 |
| 6 hours   |            24 |     46.58 | 174.7 min | 320.1 min |  51.2 |

For a single verifier that insists on processing every cut, utilization is
`cuts × mean service minutes / 8,640`. At 25 minutes of service the 15-minute
policy needs 131% of one verifier and the 30-minute policy needs 75%. At 50
minutes even the latter needs 150%. A queue cannot drain at sustained
utilization above one. Ignite should coalesce pending arrivals whenever a
verifier is busy. Never enqueue a list of obsolete snapshots.

The alternative below has one logical verifier across the fleet. Once free, it
takes all waiting work when either the count is met or the first arrival is 30
minutes old. For arrival times `t` in order, start at
`max(previous finish, min(first + 30 min, Nth))`. Treat a missing Nth as
infinity. Take every arrival through that instant and advance the clock by the
assumed service time. The batch can exceed the trigger count while the verifier
is busy.

| Trigger | Service | Cuts | Mean wait | p90 wait | Largest batch |
| ------- | ------: | ---: | --------: | -------: | ------------: |
| 4       |  25 min |  264 |  13.5 min | 25.1 min |            11 |
| 6       |  25 min |  238 |  15.4 min | 30.0 min |            11 |
| 8       |  25 min |  225 |  16.6 min | 30.0 min |            10 |
| 6       |  50 min |  161 |  25.1 min | 45.2 min |            16 |

Six is a compromise. Going from four to six saves 26 starts for 1.9 minutes of
additional mean wait. Going to eight saves only 13 more. The same ordering held
in each 72-hour half (129/115/110 and 136/123/115 starts). At 50 minutes the
three triggers cost 162/161/161 starts. When service slows, work on service and
recovery before tuning the count.

**Price the trade explicitly.** Suppose only 15 to 30 core-minutes per start are
fixed. Against 349 built tip hashes, 238 starts would save 28–56 core-hours if
the starts replaced them one for one. A two-hour cut would save another 42–83
hours over 238 starts, at the cost of 43.5 more minutes of mean collection delay
and about four times the peers. Even one extra 30-core-minute investigation per
avoided start erases the high estimate. Measure fixed cost by replaying adjacent
changes separately and together on matched warm trees. Include extra probes,
repairs and discarded work. Switch to larger cuts only if their net cost falls
and the quality and delay constraints hold.

This calculation holds the arrival trace fixed, including the freezes. Failures
can generate more arrivals, and relaxing a freeze can change both their rate and
their mix. I varied service time to test sensitivity. The replay holds it
constant within each run. The [fleet simulator](ignite.md#the-fleet-simulator)
can exercise ordering and restart invariants. I would not use its CPU
predictions to select a winner. No observation here establishes a universal
optimum.

## The path from an edit to master

### Author and landing

Keep `ignite test` for the named reproducer, affected source rules, format and
lint. Return useful failures as soon as each is confirmed. Keep `ignite check`
as the explicit request for all selected diagnostics. Keep it optional before
`ignite land`. An unchanged gate already remembers paid checks. Preserve that
property across retries and handoffs.

A small example occurred while checking this document. The bare selector
`ignite test markdown` matched the three Markdown checks, ran three Python
checks and requested builds of both Ignite test products. A bare word can match
substrings across families. When the selector exactly names a family, print the
scoped form (`ignite test markdown:`) in the agent guidance. Show additional
products before invoking broad matches. Keep an explicit way to request all
substring matches. This reduces accidental builds during development, where the
landing budget has no effect.

Use the existing [gate planner](../ignite/crates/ignite_core/src/gate.rs), input
hashes and known-regression ownership rules. It already accounts for family
startup, groups correlated checks, and defers optional cold products. Its blind
spot is the expensive *incremental* rebuild of a product the tree once held.
Plan in this order.

1. Scope from the diff, kept listings and declared or observed inputs. Resolve
   exact cached results first. Run cheap independent diagnostics before starting
   speculative builds. Missing or incomplete evidence cannot satisfy an
   obligation.
2. Keep the current forced rules, including affected always checks, edited
   tests, required input changes and deletions, the regression under repair and
   required build checks. Preserve strict, express and Ignite self-release
   rules. A failing check already owned on the base keeps its current
   attribution. An unrelated author cannot waive a new failure.
3. Form a union of required products, package sets and compatible Cargo
   features. Price listing as well as execution. Where discovery alone needs a
   build, consult a valid kept listing or a conservative manifest index. If a
   required check could be hidden, build and list. If the entire family is
   discretionary, leave it for the candidate.
4. For the rest, initially allow **zero additional compilations** at land. An
   artifact qualifies only if its exact inputs match or a mandatory build will
   supply it. A warm target directory alone proves nothing. Move the displaced
   recent catches into the candidate's required selection until the quality
   comparison permits relaxing them. Report each deferral and its product. If an
   optional check becomes the unique early detector of a costly failure, admit
   the cheapest witness by explicit exception.
5. Publish the first confirmed fault immediately. Stop launching optional work.
   Let in-flight independent checks finish and cache valid results. Finish cheap
   diagnostics in an already running batch. Cancel dependents of a failed build.
   Send one grouped update for further faults. A retry must key results to the
   source snapshot that produced them. Never accept a late pass after an edit
   without recomputing its key.

Keep landing by verdict on the author's base, its 12-hour age limit and
`recheck_builds` on the actual replay. A clean textual merge can combine a new
function signature with an old call site. Keep the overlap check for file length
too. Use the existing focused `ignite test` retry after a failure.

Use the current 60 seconds for scored execution and at most another 60 for
recent product witnesses. The separate recent-catch cap landed in `fc4e8a2b3a`
near the end of the sample. These are ceilings. Don't fill spare time. Report
estimated and actual forced work separately. Start with an alert when forced
execution exceeds the combined allowance. Require a family owner to narrow the
trigger, supply an equivalent smaller witness, or document the invariant that
needs the excess. A timeout detects a hang. It never turns an unfinished check
into a pass.

### Candidate and promotion

Use [candidate selection](../ignite/crates/ignite_daemon/src/tip/candidate.rs)
and the existing hub compare-and-set. Keep one current candidate and one pending
high-water mark for new landings. Persist the oldest pending landing time,
count, last SHA and reason for an early cut. Recover them from the landing
history after restart. Measure age from hub acceptance, so a branch committed
hours before landing cannot trip a freeze.

- Cut immediately for a confirmed repair, revert, broken `green` or urgent
  release. Never strand a final partial batch. Keep the existing build checks
  that advance `green`, the compilable base for new tickets. If delaying that
  base creates more conflicts, advance the build-only pass independently when a
  waiting ticket needs it. Charge the extra build.
- Pin the prefix and its complete selection by SHA, policy version, platform,
  listing and result keys. The first complete verifier fixes portable work and
  the native remainder as in
  [the current split](../ignite/crates/ignite_daemon/src/tip/split.rs). Claims
  can expire and move. The evidence required to promote cannot shrink on retry
  or on another host. Reuse exact passes. An incomplete listing cannot publish a
  smaller selection.
- Run required builds, open regressions, cached failures, forced, new and
  previously selected unfinished checks, affected native contracts and focused
  interaction witnesses across overlapping landings. Keep the existing
  stale-check allowance. Run the best remaining independent checks within
  **4,600 billion instructions**, about five reference minutes at the configured
  calibration. Start by retaining current requirements. Check execution,
  listing, builds, queues and total time to verdict each get their own
  measurement.
- On failure, stream each confirmed independent cause to its owner while the
  remaining selected families finish. Carry only real unfinished selections.
  Give a repair precedence over discretionary work beyond the split. Today,
  after 30 minutes held, Ignite also sweeps beyond the budget. Move that sweep
  to bounded background slices. A discovered failure still receives the usual
  regression treatment.
- Promote only a descendant of the current `master` on the staging history with
  all required evidence. Use the existing lease and recheck ancestry and policy
  before moving the ref. If a candidate fails, try an earlier whole landing
  through the existing ancestor path when its results are mostly reusable.
  Require its own complete selection. Otherwise verify the shortest available
  prefix containing the repair. Later commits can't be spliced out of a
  fast-forward history.

**Why start at five minutes?** The nominal budget is a poor predictor of actual
work. Of 270 machine rounds with positive `within_billions`, 92 priced forced
checks alone above 4,600 billion. Those figures estimate selected work. Actual
CPU depends on cache hits and execution. At the measured 10.68 billion
instructions per CPU-second on metered tip commands, another 4,600 billion fully
spent at each of 238 cuts costs about **28.5 core-hours**. Multiple native
selections or more builds raise that bill. A ten-minute arm is attractive if it
avoids more than that in expected incident cost or prevents serious escapes.
Record marginal detections in the second five minutes before paying for them
everywhere.

### Which work gets the next core

Keep the daemon's grants, memory limits, target locks, reserved tip capacity and
borrowing. Give an actionable repair and the shortest path to a verified prefix
first access to the resources they actually lack. Then admit interactive
reproducers, landings and new agent builds. A queue of unrelated work must not
prevent an owner from testing the fix.

For each constrained resource estimate demand from pending jobs and their
measured costs. Divide by recent service available to that class on eligible
hosts. Show minutes to drain for the Mac, other native platforms and portable
work separately. Use a rolling 30-minute window with a longer fallback for
sparse families. If committed work exceeds 30 minutes of available service,
pause new build-heavy starts on that resource. Resume below 15 minutes. Allow
editing, cached jobs and work on other resources. Measure idle capacity and
starvation. These thresholds are trial settings.

At equal priority, rank independent groups by

```text
probability of a distinct product catch × expected cost avoided by catching it now
-------------------------------------------------------------------------------
extra CPU for discovery + build + startup + execution + expected triage
```

Use the existing area prior for sparse data. Compute the difference between
running now and at the next stage. A failure five minutes earlier is worth less
than one that prevents rebuilding ten descendants. Charge shared products once,
then rescore. Prefer groups that fit the remaining budget. Keep protected
invariants outside this ranking. Save the inputs and tie-break by stable name so
two verifiers agree. Start with the simple build rule above while recording the
more complex ranking in shadow.

### Make the remaining builds cheaper

Three experiments have distinct failure modes. Measure end-to-end CPU through
the last affected test on paired changes.

1. **Keep compatible work together.** Route a follow-up to the tree that holds
   its most expensive unchanged artifacts when saved build time exceeds the
   extra queue. Consolidate compatible package requests before invoking Cargo.
   Key reuse by source and generated inputs, toolchain, target, profile, flags,
   features and dependencies. Never share a mutable target between writers.
   Verify a sample against clean builds.
2. **Separate the client build from the recording pack.** The
   [client adapter](../tools/src/vellum_tools/ignite/client.py) already reuses
   packs and runs the recorder after the shared build. Record those costs
   separately. Let callers that need only a binary request it without preparing
   a pack. Build the pack once when a consumer actually requires it. Keep the
   existing recording input hash and validation.
3. **Reduce recompilation at the crate boundary.** Start profiling
   `vellum_scenario` and `vellum_search_frozen` (67.2 and 56.1 warm compiler
   hours under those names alone). Trace which upstream edits invalidated them.
   Move stable interfaces out of frequently edited dependencies only when
   matched builds show fewer units rebuilt. Compare harness optimization and
   link settings against total test CPU. A faster compile that makes every
   replay slower can lose overall.

Several savings are already in flight. `39793620da` shares tip builds by
platform, `8fa28abd9f` retains the round's tree, `6d12116068` lowers harness
optimization and `ee6b131343` aligns engine library hashes. Across this window,
324 of 1,319 tip-class client builds followed another on the same machine and
SHA, costing 42.4 hours. In the last 36 hours alone the count was 74 of 344,
costing 11.8 hours. Different package sets, cleanups and culprit probes can
explain repeats. Log the invalidation reason before claiming any of this as
recoverable. The recent changes have too little matched follow-up to declare a
result.

## Keep tests that distinguish a real failure

Every new permanent test should answer two questions in its change description.
What wrong behavior can a player or caller observe? What plausible broken
version passes the existing suite and fails this test? Use the unfixed commit, a
small mutation or an independent implementation. A positive case plus a nearby
negative case often answers both. An agent asserting the constants it just wrote
supplies no independent evidence.

### Admission and removal

- Prefer extending a scenario or fixture consumed by existing invariants. For UI
  work, add the broken moment to overlap, reachability, motion or
  duplicate-object coverage. An exception for a native integration test should
  name the boundary the generic check cannot exercise.
- Run a new test on its change. Register its fault class, owner, expected
  failure, inputs and measured cost. Admit a proven new invariant, a confirmed
  defect reproducer or an independently specified contract. For an unproven
  variant, require substitution within the family's existing execution allowance
  or put it in exploration. Reject generated copies that would make every new
  variant mandatory merely by having no history. Until this admission step
  exists, preserve the current unknown-check rule.
- Group failures by first bad input, symptom and actual fix. Count one detection
  per defect. Reward the earliest independent witness. If several checks always
  fail together, replay the smallest on the old bad inputs and a held-out sample
  of mutations. Keep the cheapest set that distinguishes the same defects. Keep
  independent implementations and platform-specific boundaries even if they
  agree.
- On a test-only repair, require the author to delete the brittle assertion,
  replace it with behavior, or point to the external contract that changed. Do
  this in the repair itself. A second unexplained expectation update removes a
  discretionary check from recurring selection pending deletion or replacement
  in the family's existing remedy. Keep a retirement record so a rename cannot
  silently reintroduce it. Never delete a card or its only behavior coverage to
  reduce cost.
- Preserve flake reruns, machine-fault exclusions, protected checks and
  incomplete outcomes. A failing unproven test may still reveal a real bug.
  Preserve the input and attempt a clean replay before discarding it. A unique
  reproducible product failure stays blocking. A low catch count alone cannot
  justify removal. Distinguish tests that rarely run from tests that run often
  without adding coverage.

Examples from this week show the distinction. In `b77ffc070a`, two rules tests
repeated the exact byte size of `State`. An intentional eight-byte change broke
them. One layout contract now owns the number. The rules tests still check
behavior. In `107d87ee63`, a generic overlap check found the fan slider one
point inside the phase stops at 1024 by 640. Keep that invariant and the crowded
fixture. Asserting the new slider coordinate would bind the test to today's
layout.

### Replace slow coverage

Rank by total measured CPU including builds induced solely by the test, then by
repair burden. For a slow replay, save the smallest supported public input
sequence reaching the fault. Check the decision, protocol message or rendered
geometry there. Keep one complete journey per distinct integration boundary. Run
old and new on the original failure, adjacent cases and held-out broken
versions. Any unique loss keeps the old detector until covered. Move redundant
long journeys to sampled audits.

For `client-interface`, group by recording and layout branch. Reuse one decoded
recording across widths where deterministic. At land, prioritize the changed
story, its failing size, both sides of a responsive breakpoint, a phone, and
large text where affected. Keep allowance changes and generic invariants
enforced. At promotion, add interaction cases from all affected areas. Rotate
the remaining matrix by oldest successful coverage and sample unselected
combinations blindly. Compare every sampled miss to the reduced set. Profile
sampling already changed in `d6f5734a90` and hit testing in `04763daa30`. The
next experiment measures marginal coverage across variants. It must preserve the
unique failures those checks expose.

### Exploration and independent audits

Keep the existing idle exploration families and replayable seeds. Add a small
guaranteed audit allocation so overload cannot conceal every miss. Start with
**2% of delivered persistent CPU**, about 39 core-hours in this window. Spend
half on a random, stratified sample of omitted checks at the exact promoted SHA,
a quarter on differential rules scenarios or mutations, and a quarter on novel
UI traces, seeds and device combinations. Borrow idle capacity for more. Repairs
can preempt this allocation. Record debt and repay it within a day. If the
sample cannot run, suspend expansion of the cheaper policy. The 39 hours could
consume the entire lower estimate of the batching savings. Fund the trial from
idle capacity and measured savings first, and include all audit CPU in the
comparison.

Record sampling probability, platform, hash, seed, predicted selection, actual
result and the first smaller reproducer. Deduplicate by root cause. Promote a
deterministic unique witness into the appropriate gate. A confirmed defect on a
shipped SHA counts as an escape even if the discoverer was an exploratory job. A
failure of a novel experiment alone never blocks the queue. Allocate additional
idle CPU by distinct confirmed product fixes per core-hour with a minimum share
for new families.

## Recovery without a waiting worker

Seven automatic freezes intersected the sample. They occupied **21.45 of 144
hours** (14.9%), including only the observed part of the last one. There were 41
landings during those intervals and zero qualified as product work under the
proxy. Ignite recorded 159 landing retry releases across 155 tickets, 147
releases inside the intervals. Thirty had no next claim or other recorded
departure from open status by noon. This shows disruption. It cannot establish
how long recovery would have taken without a freeze, or how many of the delayed
changes were simply delivered later.

The recurrent master-lag alert entered `in_progress` 51 times and recorded two
landings, both test or fixture repairs. Thirty-seven entries were before 12:00
AM December 9. Repeat dispatch already changed in `90548e9de6` and `c29eab56eb`.
The seven freeze recovery tickets entered work 73 times and four landed changes.
Six of the seven associated postmortems landed fixes by noon. For example,
`bd68d8a89d` stopped a round without a valid selection from carrying roughly
116,000 unrun checks into later rounds as mandatory. A claim without a commit
can still diagnose or coordinate. Keep concrete interventions and the capacity
boost. Measure repeat claims **without a changed diagnosis, ownership transfer,
mitigation or patch**.

### Escalate a cause

Replace the timer-driven worker assignment in
[master-lag upkeep](../ignite/crates/ignite_hub/src/upkeep/master_lag.rs) with a
durable incident record. Key it by the oldest outstanding landing and failure
signature. Recheck ancestry against current `master` on every transition. Store
the candidate, remaining obligations, last new result, blocking resource, owner,
next automatic action and deadline. A heartbeat or another poll is no progress.
Give diagnosis, repair and verification one owner each where needed. Repeated
sightings update the same incident.

| Condition                                                                      | Automatic action                                                                                                       |
| ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| No outstanding landing                                                         | Clear the incident. An idle branch needs no alert.                                                                     |
| Work is progressing, even past two hours                                       | Keep the priority boost. Show the estimate and owner. Dispatch nobody to wait.                                         |
| No new evidence for 30 minutes                                                 | Inspect grants, leases, listings and heartbeats. Expire abandoned claims and retry once on an eligible host.           |
| Confirmed unowned failure, failed retry or blocked resource requiring a change | Dispatch one actionable repair with the evidence and a concrete exit condition.                                        |
| Four hours behind or two consecutive failed repair candidates                  | Give recovery first use of the constrained resource. Restrict overlapping landings and try the last verifiable prefix. |
| Six hours behind during rollout                                                | Keep the current automatic freeze and its existing exceptions. Record which conflict it actually prevented.            |

Decouple emergency scheduling from the existence of a claimed ticket before
removing repeat dispatch. A worker may release after recording a diagnosis. Wake
it only on new evidence or a missed repair deadline. Automatically close
resolved alerts. Generate one timeline per incident. File corrective work only
for a specific missing guard or repeated failure, with the timeline attached.

### Fix forward, revert or freeze

- Revert a confirmed broken build promptly. Keep immediate eligibility for a
  replay that crossed a protected or proven failing input. Require the fresh
  failure, verified preceding pass, one culprit, successful undo, affected build
  and corpus preflights and current lease checks in
  [the revert path](../ignite/crates/ignite_daemon/src/tip/revert.rs). Retain
  its exclusions for Ignite releases and automated reverts.
- For an ordinary product regression, let the owner fix forward while the patch
  can beat a safe undo. At 30 minutes compare time left to test the patch with
  time to validate the undo and rework dependents. Retain the current 120-minute
  eligibility for automatic non-build stall reverts initially. Prefer a
  confirmed small undo then if no fix is ready. Ambiguous attribution, a broad
  dependency cascade, incompatible data changes or a failed preflight require a
  forward fix. A clock alone establishes no culprit. A broken test gets repaired
  or retired.
- Restrict a conflicting input set under the staging lease. Recheck it before
  push. Admit repairs and disjoint changes, save refused branches once and
  resume on a state transition. If the obstruction is an offline machine, route
  or repair that machine. Stopping disjoint landings cannot supply its results.
- After the trial, allow a global freeze for a broken shared build with no safe
  isolation, an unsafe promotion or lease, or repeated invalidation of a
  verified repair by ongoing pushes despite scoped restrictions. Keep an
  immediate operator stop. At six hours require an explicit recovery decision by
  upkeep, including why stopping writes would help. Capture the pre-freeze SHA,
  allow recovery work, and release automatically once `master` contains that
  prefix or the identified hazard is demonstrably gone. Resume saved work at the
  admission rate. Restore the old rule if tail delay or recovery worsens.

## Make native coverage actionable

A platform can have a long-running gap while repeatedly checking new code. At
about 1:20 PM December 12, the hub's macOS coverage had advanced through
`07d580da` and still listed nine deferred families. The oldest individual debt
started at 1:09 PM December 11. The aggregate gap began on a much earlier
commit. The existing
[coverage logic](../ignite/crates/ignite_daemon/src/tip/coverage.rs) already
stores per-family ages and sweep progress. Use them.

Define two promises in each manifest. Required native evidence for affected
builds, packaging, startup and platform-only contracts must pass on an eligible
machine before promotion. Explicitly sampled compatibility work must finish a
defined rotation within 24 hours. Portable evidence can be shared only under the
existing portable result keys. A changed native input invalidates its own proof.

For each family show last exact verified SHA, oldest owed input, completed
fraction, last progress, eligible host and next action. Carry unchanged results
across tips. When inputs change, mark old obligations superseded and preserve
their age for scheduling. A sweep across hashes is coverage history. It cannot
certify an exact SHA.

At two hours, reserve a bounded slice on the next eligible native host. At six,
reserve one core when available until the family catches up, with the existing
repair priority. At 24, escalate to a specific capacity or test repair and
suspend further deferral for affected changes. An unavailable required platform
holds the affected prefix. Stop accepting more changes to that platform early
enough to avoid compounding the blockage. Keep disjoint staging work open. An
explicit operator waiver must name the platform, scope, expiry and missing
proof. Show waived promotions separately and exclude them from the
quality-qualified rate. This tightens today's automatic off-machine deferral.
Trial it in shadow first.

## Size the work to the verification boundary

The recent Amethyst work on Multivac produced 27 landings with 47 commits
between 4:21 PM December 11 and 8:51 AM December 12. Only nine had reached
`master` by noon. Its landing commands consumed 12.29 core-hours, 8.32 in
builds. The experiment demonstrates that a single coordinated effort can keep
authoring ahead of promotion while still paying many gates. Machine, work mix
and dispatch differed. There is no matched control for attributing a speedup to
speculation.

Keep independent owners and small reversible commits. Let one worker batch two
to four adjacent acceptances into one landing when they share expensive
products, a contract and a rollback boundary. Run focused tests as each piece
changes. Land the contract first if other workers need it. Keep separate
landings for migrations, risky shared changes and independent features. A whole
epic gets one gate only when no smaller prefix can be used or reverted safely.
Preserve the separate Ignite release path.

Allow one speculative successor on a local branch based on a saved, immutable
parent when its interface is stable. Record the exact parent SHA and dependency.
Keep the parent claim and its test tree isolated. Prefer independent ready work.
During a freeze allow editing and cheap checks only on spare capacity. Never
borrow recovery cores. Rebase after the parent lands, invalidate changed
evidence and stop the child on a parent revert. No child can land first.

Compare expected useful overlap with expected rework in the same units. For 20
minutes of otherwise blocked author time, a 25% chance of redoing 30 minutes
leaves 12.5 expected minutes before coordination cost. If the wait drops to five
minutes, the same bet loses 2.5 minutes. Neither saves CPU by itself. Track
discarded build CPU and reject speculation that slows the bottleneck. A
three-piece bundle with 12 shared core-minutes per gate can save at most 24
before added integration and rollback cost. Measure that fixed portion on
matched changes before expanding bundling.

## How to decide

### Quality floor

Freeze the control policy and its required contract list for each comparison. A
proposed policy must pass the following tests.

1. Every promoted candidate has the complete required evidence for its actual
   inputs and platforms. Zero missing required results, false cache passes or
   severe escapes attributable to the new policy. Immediately roll back the
   affected switch on any such event.
2. Replay confirmed defects on the failing revision, with only information
   available before the failure. Detect every protected or severe case before
   promotion. Retain at least 95% of the control's distinct early catches before
   staging and every confirmed control catch before promotion in the held-out
   set. Report unknowns and misses by area. A test added in the fix cannot
   receive retrospective credit.
3. Follow each promoted cohort for seven days. Count unique confirmed escaped
   defects per 100 acceptances and repair core-hours per acceptance. Include
   player reports, oracle disagreements and independent samples. Compare equally
   mature cohorts. Start with a non-inferiority margin of one extra ordinary
   escape per 100 acceptances, no increase in severe escapes and no increase in
   repair CPU per acceptance. Keep the control when evidence is inconclusive.
4. Target a product promotion p90 below four hours and fewer than 5% of staffed
   hours under global freeze. While moving toward those targets, reject any
   change that worsens either measure or the age of native obligations. Include
   still-waiting landings in the tail report.

Small samples cannot certify rare failures. With zero misses among 100
independent audited acceptances, the one-sided 95% upper bound on the miss rate
is `1 - 0.05^(1/100)`, about 3%. It takes 299 such acceptances with zero misses
to get below 1%. Correlation within a release reduces the effective sample. This
calculation illustrates scale. Use paired replay and resample whole time blocks
for the live comparison, including the difference from control. Report intervals
and keep collecting if the margin is unresolved.

### Rollout in place

1. **Instrument first.** Extend Ignite's existing records with an operation ID
   spanning test, check, landing and replay, candidate and predecessor SHAs,
   acceptance IDs, decision reason, exact product fingerprint, marginal build
   estimate, actual compile and pack cost, and whether a failure was actionable.
   Many agent commands lack a ticket ID today. Record the counterfactual plan
   and the reason for each difference. Shadow mode changes no verdict.
2. **Reduce builds at constant coverage.** Test tree affinity, compatible
   package union and binary-only consumers separately. Compare the same input
   pairs in both orders. Then trial the zero-extra-build gate against today,
   using the current tip process. Audit every displaced unique witness before
   promotion initially. Try a small positive build allowance only where the
   avoided repair cost warrants it.
3. **Change nomination separately.** Compare current nomination with four and
   six landings or 30 minutes. Keep the winner fixed when comparing five and ten
   reference minutes. Use randomized matched fleet-wide time blocks because
   simultaneous tickets interfere through CPU and share `master`. Balance work
   mix, weekday, eligible machines, cloud capacity and backlog at entry. Keep
   each candidate's original policy through completion. Charge trailing work to
   its cohort and report backlog changes so draining yesterday's queue cannot
   win a trial.
4. **Change recovery last.** Rehearse a failed build, interacting changes, a
   missing Mac, an expired claim, a stale cache pass, a worker restart and a
   broken test. Verify exact ref movement and automatic release. Shadow scoped
   freezes against the six-hour rule. Then trial them with the old stop
   available as fallback. Compare bundling and speculation on matched chains
   separately.

Keep independent configuration switches in `ignite.toml`, defaulting to today's
behavior. Implement planning in `ignite_core`'s `gate` and `tipround`, execution
in `ignite_daemon`'s `checks`, `land` and `tip`, and incident transitions in
`ignite_hub`'s `upkeep`. Older daemons must understand the active policy or
decline the work. Rollback stops new selections under the trial. Finish or
replan pending work with at least the control's obligations. Never reinterpret a
deferred result as a pass.

For each arm publish product throughput, CPU by resource and stage, time to
first actionable failure, p50 and p90 delivery delay, freeze exposure, repairs,
escapes and coverage gaps. Keep an arm only when the quality floor holds and the
gain survives uncertainty and a check against the fixed acceptance weights. If
comparable, prefer the simpler current rule.

## Measurement notes

The analysis used read-only aggregates from Ignite's hub and the local `master`
reflog. The
[efficiency ingestion code](../efficiency/src/vellum_efficiency/ignite.py) and
[current configuration](../ignite.toml) give the field meanings. The baseline
checkout was `da3cf47e9c`. For a reproduction use the Pacific interval above,
with the following definitions.

- Read `history` in time and sequence order for changes where
  `json_type(change, '$.landed[1]') = 'object'`. Use the event time, files and
  ordered commits. A ticket's latest landing loses earlier attempts. For
  promotions include the pre-window backlog. Walk the first-parent chain from
  `73423606eb` (exclusive) to `9d39bc9ec3` (inclusive). Assign each landing's
  last SHA to the first reflog move containing it. This is local observation
  time. The 1,054 matched landing events cover 1,757 commits. Leave the 17
  unmatched commits, including automatic reverts, out of product attribution.
- For the proxy require a Rust file under `engine/cards/` or
  `{engine,client}/crates/*/src/`. Exclude test, bench, example, fixture and
  testdata paths using the expression below. Exclude tickets with any of the
  labels `regression`, `justiciar`, `incident`, `flaky`, `maintenance`,
  `improvement`, `review`, `audit` or `docs` at extraction. Count distinct
  ticket IDs once for throughput. Count all commits of qualifying landings for
  the companion figure. Use landing events for latency and nearest-rank
  percentiles. Each of the 144 hours had agent or landing activity with a
  ticket, a proxy for staffing.
- Sum `records.cpu_s` by completion time, class and family. Separate machines
  matching `cloud%`. Use `verb = 'build'` for builds. Aggregate
  `compile_units.cpu_s` by record separately to avoid multiplying command
  totals. For tip execution divide summed instructions by CPU seconds on metered
  `verb = 'tip'`, `class = 'tip'` commands (194.0 of 200.1 hours). Count `tips`
  by `seen`, and machine rounds by `tip_rounds.at`. For repeat client builds
  order by completion time and record ID within machine and commit.
- Group `check_fix_outcomes` by closure time and `source = 'regression'`. Use
  the prefix before the first colon as family. Pair `impose` and `end` in
  `emergency_history`, clipping to the sample. Count `landing_freeze_retries` by
  release time. Count transitions into `in_progress` and landing objects in
  `history` for the relevant alerts. The native coverage example is a separate
  live snapshot of `meta.tip_coverage`. It is excluded from the six-day totals.

The exclusion expression applied to each candidate source path was

```text
(^|/)(tests?|benches|examples|fixtures|testdata)(/|\.)|_tests?\.rs$|_tests?[/_]|/test_
```
