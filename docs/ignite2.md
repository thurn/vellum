# Ignite Checks 2.0

This document specifies Ignite Checks 2.0, an incremental, in-place upgrade to
Ignite's build, verification, and delivery workflow (`docs/ignite.md`). It keeps
the existing branches (`staging`, `master`, `refs/ignite/green`), commands,
daemon, hub, build trees, result cache, and fast-forward history while replacing
the scheduling, budgeting, promotion, and recovery rules that currently throttle
throughput.

All empirical figures come from read-only queries of the hub database and
`git log` as of December 12, 2026. All timestamps are in 12-hour Pacific time.
CPU is measured in core-hours (one core busy for one hour).

The shipped state is described in `docs/ignite.md`, "The four stages". Where
this plan differs, the shipped defaults are: the gate and candidate budgets, the
12-landing or 90-minute cut, the 2% audit reserve and the 60 CPU-hour nightly
allowance are as written here; the candidate cut does not tune up to 16 landings
or 120 minutes; `[rules] auto_freeze = true` keeps the automatic landings freeze
permanently enabled as a backstop alongside candidate incidents and
revert-first, and `freeze_after_hours = 12` sets when it fires: 12 hours from
receipt acceptance in train mode, which is the shipped mode, and 6 hours with
trains off; and `pool.adaptive_dispatch` is off until every reader supports it.

> Superseded where `[train] enabled = true`: the 12-landing or 90-minute
> candidate cut, the 6-hour freeze backstop and the forecast below that
> six-to-twelve-hour releases lose throughput give way to the six-hour release
> train in `docs/ignite.md`, "Release trains". Those sections describe the
> workflow that runs while the train is off.

______________________________________________________________________

## 1. Executive Summary

Vellum's workflow is **fundamentally CPU-constrained**, and **roughly 94% of all
fleet CPU is overhead rather than test execution**. Over December 5–12, 2026,
the fleet (three local machines plus up to five cloud containers) delivered
`2,765 core-hours` (`~395 core-hours/day`; `18.9–19.0 effective cores` when not
frozen):

- **61%–69% of all fleet CPU** compiled Rust (`verb = build`). Compiling the
  single `client` binary consumed **25.9%** of the entire fleet over December
  9–12, and `engine-only` landings spent more CPU compiling the 3D client
  (`126.3 core-hours` in 3 days) than compiling the engine (`115.0 core-hours`).
- **~25% of all fleet CPU** went to listing checks, hashing inputs, and starting
  test binaries or JVMs before a single assertion ran (`script` spent
  `156 core-hours` in 7 days for `0.4 core-hours` of actual check execution and
  zero catches).
- **Only ~6% of fleet CPU** (`~25 core-hours/day`, roughly one core out of 40+)
  actually executed test code.

At the same time, continuous per-tip verification, unbudgeted "held" catch-up
rounds, and automatic 6-hour landing freezes destabilized delivery:

- **Freezes halted product work without slowing failures.** Between December 9
  at 4:00 AM PT and December 12 at 2:25 PM PT (82.4 hours), seven automatic
  freezes stopped product landings for **22.1 hours (26.8% of wall time)** and
  cut active fleet utilization by **31.8%** (`19.02` -> `12.98` effective
  cores). During freezes, new regressions were still filed at `1.09/hour` versus
  `0.90/hour` outside freezes, because the failures were already sitting on
  `staging` waiting to be discovered one by one.
- **Agents wait more than they work.** Across 51,774 recorded agent-minutes,
  workers spent **56%** waiting on builds, checks, or cores and only **16%**
  thinking. Active worker concurrency is intentionally throttled by build-core
  contention while ~86 worker slots sit idle and LLM weekly quotas sit below
  40%.
- **Tests grow faster than CPU.** The count of `#[test]` functions in `engine/`
  and `client/` rose **60% in ten days** (`3,829` -> `6,133`), while **52%** of
  closed regression tickets did not fix product code.

### Core Design Decisions

1. **Four exclusive stages with fixed CPU budgets and per-family shares.** Every
   check lives in exactly one stage: `Author` (`ignite test`), `Gate`
   (`ignite land`, 12 CPU-min ceiling), `Candidate` (coalescing promotion round,
   180 CPU-min ceiling), or `Nightly` (60 CPU-hr budget + 2% guaranteed audit
   reserve). Adding a test displaces the lowest-value test in its family rather
   than adding CPU.
2. **Charge for the next build at landing.** The gate compiles only the
   type-check of touched workspaces and the test binaries of edited packages,
   allowing **zero additional compilations** for optional checks. Downstream
   products (such as `client` for an engine-only edit) are built once per
   candidate round for the whole batch. `[land] recheck_builds = true` (~3%
   fleet CPU) stays so `staging` and `refs/ignite/green` advance immediately on
   every push.
3. **Coalescing candidate rounds (`12–16 landings` or `90–120 minutes`).**
   Replaces continuous per-tip verification and unbudgeted held rounds. Cuts
   immediately for a repair, revert, broken `green`, or urgent release; never
   queues obsolete snapshots while busy; enforces **exact per-prefix evidence**
   before moving `master`.
4. **Revert-first with strict preflights, keeping the automatic freeze as a
   backstop.** A confirmed single-culprit regression in a candidate round either
   switches off an unproven/change-detector check or **reverts the culprit
   immediately** (after clean revert, compile, and corpus preflights), falling
   back to fix-forward only on conflict or ambiguity. Once candidate rounds and
   revert-first are live, remove timer-driven "master has not moved" babysitting
   tickets; keep the automatic landings freeze (`[rules] auto_freeze = true`,
   `freeze_after_hours = 12`: 12 hours from receipt acceptance in train mode, 6
   hours with trains off) permanently enabled as a backstop alongside the manual
   operator stop and narrow broken-`green` / conflicting-input guards.
5. **Split native coverage cleanly.** Fast macOS/Linux build and smoke contracts
   (`client-clippy`, `native-app` build/smoke) stay candidate-blocking on one
   canonical host per required OS; heavy mobile, Windows, and exhaustive matrix
   sweeps run on a 6-hour / nightly cadence anchored to `master` with explicit
   per-family age and 24-hour escalation.
6. **Stream failures, cancel heavy builds, and batch coherent work.**
   `ignite land` reports the first confirmed fault immediately, cancels
   unstarted heavy builds, and drains only the failing family. Workers batch
   `2–4` adjacent tasks sharing expensive products and a rollback boundary into
   one warm-tree landing (never whole-epic branches) and may pipeline one
   in-tree stacked successor while a gate runs.

### Reconciled Hourly Throughput Estimate

Because different analyses measure "product work" with different filters, we
report throughput on **three reconciled definitions** using non-overlapping CPU
accounting (a faster compiler, a skipped build, and a bundled ticket never
double-count the same compilation):

| Configuration (Current 3-Machine + 5-Cloud Fleet)                                                                                  | Strict Product Landings / h *(non-test `engine/`/`client/`/`data/`)* |   Strict Product Commits / h | Broad Non-Repair Product Commits / h *(incl. docs/tools/Ignite)* |   Pre-`master` Test Floor    | Frozen Wall Time |   Guaranteed Audits & Exploration |
| :--------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------: | ---------------------------: | ---------------------------------------------------------------: | :--------------------------: | ---------------: | --------------------------------: |
| **Ignite 1.x Live Baseline (Dec 9–12, 3d)**                                                                                        |                                         **4.1** *(3.22 Rust-src 6d)* | **7.7** *(6.79 Rust-src 6d)* |                                                         **12.8** |      ~5 min *(nominal)*      |        **26.8%** |                      0 core-h/day |
| **Phase 1–3 Core Upgrade** *(zero freezes + coalescing rounds + revert-first + zero-extra-build gate + listing cache + 2% audits)* |                                            **6.4** *(range 5.7–7.2)* |       **12.0** *(10.7–13.5)* |                                              **~20.0** *(18–22)* | **6–10 min** *(180 CPU-min)* |         **0.0%** | **2% persistent + nightly cloud** |
| **Phase 4 Full Software Stack** *(+ 2–4 task bundles/chains + crate compile fixes + headless client tests)*                        |                                            **8.0** *(range 7.2–8.8)* |       **15.0** *(13.5–16.5)* |                                              **~25.0** *(23–27)* |         **6–10 min**         |         **0.0%** | **2% persistent + nightly cloud** |
| **Full Stack + Shared LAN `sccache`** *(zero new hardware, ~30–35% remaining compile cut)*                                         |                                                            **~10.4** |                    **~19.5** |                                                        **~32.0** |         **6–10 min**         |         **0.0%** | **2% persistent + nightly cloud** |

On the **existing fleet with no new hardware**, Ignite Checks 2.0 raises
sustained product throughput by **1.55x in Phases 1–3** (`4.1` -> `6.4` strict
product landings/hour) and **~1.95x across the full software stack** (`~8.0`
strict product landings/hour, `~15.0` strict product commits/hour, `~25` broad
product commits/hour)—and **~2.5x** (`~10.4` strict product landings/hour) once
shared LAN `sccache` is enabled on `jarvis`.

______________________________________________________________________

## 2. Objective Function and Anti-Gaming Metrics

Counting raw tickets per hour can be gamed by splitting tickets into trivial
edits; counting raw lines of code can be gamed by boilerplate or generated
tests. Ignite 2.0 measures progress with a **pre-dispatch acceptance contract**
paired with three guardrails:

1. **Primary metric — Accepted product changes first reaching `master` per
   staffed fleet hour.** Before dispatch, every piece of product work receives a
   stable **acceptance ID**, a work class, and a **frozen estimate weight**.
   - One independently usable behavior, bug fix, or card group earns one
     acceptance even if it spans multiple tickets, commits, or a revert.
   - A bundled landing delivering three planned acceptances earns three.
   - Credit accrues only on the first verified `master` prefix containing the
     complete behavior; a revert removes credit until restored.
   - Repairs to regressions introduced by our own work, flaky-check fixes,
     justiciar tickets, test upkeep, and documentation earn zero product credit
     and are charged to cost.
   - A staffed hour is any clock hour with scheduled work in flight (including
     freezes and queue waits), excluding periods when the operator parked the
     pool.
2. **Historical proxy during rollout.** Until acceptance IDs are populated,
   track **strict product landings** (changing non-test files under `engine/`,
   `client/`, or `data/`, excluding `style`/`test`/`docs`/`chore` commits and
   repair/upkeep/justiciar tickets) alongside **product commits/hour** and
   **product lines changed/day** (which cannot be inflated by splitting).
3. **Quality and tail guardrails (non-negotiable).** A workflow change counts as
   an improvement only if it meets the
   [Quality Floor](#8-quality-floor-and-rollout-plan):
   - Zero missing required evidence, false cache passes, or severe
     policy-attributable escapes.
   - Non-inferior 7-day escaped defect rate (measured via player bug reports,
     oracle disagreements, and independent 2% stratified audits on promoted
     SHAs).
   - Promotion latency **`p90 < 4 hours`** (including censored still-waiting
     landings) and **`0%` automatic global freeze time**.

______________________________________________________________________

## 3. Empirical Baseline and Root Causes (December 5–12, 2026)

### 3.1 Fleet Hardware and Utilization

| Host       | OS & Hardware                                | 3-Day Ignite CPU (core-h/day) | Share of Fleet | Mean Host CPU % | Mean Queued Cores |
| :--------- | :------------------------------------------- | ----------------------------: | -------------: | --------------: | ----------------: |
| `jarvis`   | macOS, 18 cores, 64 GB RAM (hub)             |                         127.9 |          29.3% |           71.9% |              10.5 |
| `cygnus`   | Ubuntu 24.04, 12p/20t, 32 GB, RTX 4070 Ti    |                         115.2 |          26.4% |           60.5% |               4.1 |
| `multivac` | macOS, 10 cores, 32 GB RAM                   |                          74.7 |          17.1% |           69.2% |               1.1 |
| `cloud`    | Up to 5 Linux containers × 4 cores           |                         118.4 |          27.1% |               — |                 — |
| **Total**  | **40 local physical cores + 20 cloud cores** |     **436.3** *(18.18 eff-c)* |       **100%** |               — |                 — |

Over the 6-day persistent-fleet sample (`1,945.8 core-hours`), builds took
`1,282.4 core-hours` (**65.9%**) versus `663.4 core-hours` (**34.1%**) for all
other commands. Across the full 7-day fleet including cloud
(`2,765 core-hours`): **40%** ran in the author tree (`1,115h`), **33%** in the
landing gate (`923h`), **25%** in tip verification and attribution (`690h`), and
**1%** idle (`37h`).

### 3.2 Six Verified Bottlenecks

1. **Cross-workspace and duplicate compilation (`68.6%` of 3-day CPU).**
   - In 3 days (`897.7 core-hours` of `build`), `client` took `338.8h` (`25.9%`
     of the entire fleet), `rust-tests` `225.3h` (`17.2%`), `client-tests`
     `148.6h` (`11.4%`), `engine-bins` `75.9h` (`5.8%`), and
     `clippy`/`client-clippy` `88.0h` (`6.7%`).
   - `180` `engine-only` tickets spent **`126.3 core-hours`** compiling
     `client`/`client-tests`/`client-clippy` versus `115.0h` compiling the
     engine, catching ~1.3 client compile regressions per 3 days
     (~`97 core-hours` per catch).
   - Warm target directories are still expensive: `895` of `1,178` persistent
     compiler core-hours recompiled units a tree had already built before, and
     `21.4%` of tickets rebuilt the exact same product in both `agent` and
     `land`. Two crates alone—`vellum_scenario` (`74.5–79h/wk`, `~77s` avg) and
     `vellum_search_frozen` (`73.6–77h/wk`, `~84s` avg for just 1,051 lines of
     source compiled at `opt-level = 1` in `test`)—account for ~18% of all
     compilation.
   - **Extreme tail concentration:** Among 722 tickets with persistent landing
     records, the median spent `24 core-minutes`, while the top 10% (`73`
     tickets) consumed `299.7` of `614.9` landing core-hours (`49%`). Five
     tickets alone consumed `37.8` of `52.7` landing hours of
     `client-interface`.
2. **Check listing and harness startup (`~25%` of fleet CPU).**
   - Over 7 days, non-build check commands consumed `~990 core-hours`, while
     actual check execution in `check_run_days` was only **`~173 core-hours`**
     (`~6.3%` of total fleet CPU).
   - `script` burned **`156.3 core-hours`** relisting 12,944 card moments on
     every engine edit to execute `0.4 core-hours` of tests with **0 catches**.
   - `recording-references` (an `always = true`, `protected` workaround
     predating containerized `client-validation`) burned **`52.0 core-hours`**
     with **0 failures**.
   - `oracle` burned **`91.3 core-hours`** (`85.7h` JVM/listing overhead) for
     **2 product catches** against 29 harness failures and 10 test-only fixes.
3. **Why `master` stalls: slow fix-forward (`S`), not fast landings (`a`).** If
   regressions reach `staging` at rate `a` (~`1.0/hour`) and take time `S` to
   discover, fix, land, and verify, the steady-state probability that the tip is
   clean is: $$P(\\text{tip is clean}) = e^{-a S}, \\qquad
   \\mathbb{E}[\\text{stall duration}] = \\frac{e^{a S} - 1}{a}$$ With mean
   regression open time alone at `5.6 hours`, $a S \\approx 6$ and $e^{-6} =
   0.2%$, matching the recorded `~1%` of time `master` was level with `staging`.
   Halving `a` only raises clean probability to `4%`. Cutting `S` to **45
   minutes via automatic revert** raises clean probability to **45%** and drops
   mean stall duration to **1.1 hours**.
4. **Three-machine tip churn and held-round death spirals.** Over 3 days, `170`
   tips yielded only `32` verified promotions (`18.8%`) across `401` tip rounds
   (`53%` of commits built on all three machines), burning `285.7 core-hours`
   (`8.93 core-hours` per promotion). Worse, `held_minutes = 30` expanded
   stalled rounds past the 4,600B budget (up to ~116,000 `client-interface`
   checks in one round): 178 rounds over 30 minutes consumed 136.3 wall-hours
   and 2.35 million check runs in 7 days.
5. **Unbounded test bloat and change-detector churn.** `#[test]` functions grew
   from `3,829` to `6,133` in ten days (doubling every 15 days; 34% of all added
   code). Meanwhile, `client-interface` (29 regression tickets -> 24 product, 2
   test-only; 16 unique catches) and `client-autoplay` (16 -> 13 product, 0
   test-only) vastly outperformed hand-written unit tests in `client-test`
   (13–15 product vs. 11–14 test-only, 21 flakes) and `rust` (15 product vs.
   12–13 test-only). *Blind spot:* Ignite records regression outcomes after
   landing, but does not yet record whether a **gate failure** led the author to
   fix product code or update a test.
6. **Why the Ignite simulator could not choose CPU policies.** Running
   `ignite-sim --fast` produced simulated workers that were idle 64% of the time
   and waited only 3% for commands (versus 56% real), making freeze, revert, and
   streaming variants indistinguishable inside seed noise. Until the simulator's
   baseline matches real core queueing, policy decisions rely on calibrated CPU
   accounting, empirical trace replay, and queueing/Monte Carlo models.

______________________________________________________________________

## 4. Architecture: The Path from an Edit to `master`

```mermaid
flowchart LR
    A["Author Warm Tree\n(2-4 Coherent Tasks or Single Ticket)\nignite test <family>:"] --> B["Stage 2: Gate (<=12 CPU-min)\nTouched Workspace Type-Check + Edited Package Tests\nZero Extra Builds for Optional Checks\nStream 1st Fault -> Cancel Heavy Builds -> Drain Family"]
    B -->|"Pass + recheck_builds (~3%)"| C["staging & refs/ignite/green\n(12h Train Freeze Backstop)"]
    B -->|"Fail (streamed immediately)"| A
    C -->|"Coalescing Cut:\n12-16 Landings OR 90-120 min\n(Immediate on Repair/Revert)"| D["Stage 3: Candidate Round (<=180 CPU-min)\n1 Canonical Build per Required OS\nExact Prefix Evidence + Batched Bisect"]
    D -->|"Clean"| E["Promote to master"]
    D -->|"Single Culprit"| F{"Check Proven\nor Protected?"}
    F -->|"No (Change Detector / Flaky)"| G["Switch Check Off -> Weekly Delete Batch\nContinue & Promote"]
    F -->|"Yes"| H{"Clean Revert +\nPreflights Pass?"}
    H -->|"Yes (~80%+)"| I["Auto-Revert on staging\nReopen Culprit P0 & Resume Session\nVerify Clean Prefix -> Promote"]
    H -->|"Conflict / Multi-Culprit"| J["Expedited P0 Fix-Forward\n(Scoped Input Restriction if >4h Lag)"]
    E -->|"6h Platform / 24h Nightly\nAnchored to master"| K["Stage 4: Nightly & Audits\n2% Stratified Audit + 60h Cloud Exploration\nFull 216k Matrix & Heavy Mobile/Windows"]
```

### 4.1 Four Exclusive Stages and Fixed Budgets

Every check belongs to **exactly one** stage, each with a hard CPU budget and a
completion guarantee:

| Stage                   | Trigger                                                                                       | Check Execution Budget                                           | Builds Allowed                                                                                           | Who Waits | Failure Action                                                     |
| :---------------------- | :-------------------------------------------------------------------------------------------- | :--------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------- | :-------- | :----------------------------------------------------------------- |
| **1. Author**           | `ignite test <selector>`                                                                      | None                                                             | Author's choice                                                                                          | Author    | Author fixes                                                       |
| **2. Gate**             | `ignite land` (before `staging`)                                                              | **12 CPU-minutes** *(2 min on 6 cores)*, **everything included** | Touched workspace type-check + edited packages' test binaries; **zero extra builds for optional checks** | Author    | Refuses landing                                                    |
| **3. Candidate**        | Coalescing cut (**12–16 landings** or **90–120 min**), before `master`                        | **180 CPU-minutes** *(~6–10 min on verifiers)*                   | One canonical build per required platform for the whole batch                                            | Nobody    | Revert culprit, switch off unproven check, or expedite fix-forward |
| **4. Nightly & Audits** | Scheduled off `master` (6h native smoke + nightly cloud/idle + **2% guaranteed audit slice**) | **60 CPU-hours/night** + **2% persistent CPU**                   | Built once on `master` SHA                                                                               | Nobody    | Files 1 confirmed product ticket; never reverts or blocks `master` |

A stage's budget is a deliberate repository setting in `ignite.toml`, never an
emergent consequence of agents adding new tests.

### 4.2 Stage 1 & Stage 2: Author Loop and Zero-Extra-Build Gate

1. **Selector hygiene during authoring.** Today a bare selector such as
   `ignite test markdown` matches substrings across families and triggers
   unrelated Python and Ignite test builds. When a bare word exactly matches a
   family name, `ignite test` prints the scoped form (`ignite test markdown:`)
   and lists any additional build products before invoking broad substring
   matches.
2. **Format-before-check and artifact handoff.** `ignite check` formats touched
   files *before* compiling and running checks. When `ignite land` sees that the
   tree's content hash matches a fresh passing `ignite check` verdict (\<2 hours
   old), it skips rebuilding and replays immediately.
3. **Price the next build (zero extra compilations at land).** `ignite_core`'s
   gate planner evaluates work in strict order:
   - Resolve exact cached passes first and run cheap independent diagnostics
     (`format`, `commit`, `source`, `markdown`) before starting any build.
   - Form the union of mandatory products: type-checks of touched workspaces
     (`clippy` / `pyre`, plus fast
     `cargo check -p vellum_client --no-default-features` *only* when an engine
     edit changes public boundary crates `vellum_protocol` or `vellum_messages`)
     and test binaries of edited packages.
   - **Discretionary checks may incur zero additional compilations at land.** An
     artifact qualifies only if its exact input fingerprint matches an already
     built or mandatory product (a warm target directory alone proves nothing).
     Downstream products such as `client`, `client-tests`, and `client-clippy`
     are **not** built on `engine-only` landings; displaced recent catches are
     promoted into the next candidate round's required selection instead.
   - List only what the diff can affect: in the gate, `script` plays only the
     moments of edited cards, and `recording-references` is retired from
     `always = true` into `client-validation` on the candidate round.
4. **Hard 12 CPU-minute gate ceiling (everything included).** Priority order
   inside the 12 CPU-minutes: (1) affected `always` checks, (2) edited tests,
   (3) checks of the change's own inputs, (4) recent product witnesses (capped
   at 60s). Anything past 12 CPU-minutes is printed as deferred to the candidate
   round. If forced obligations alone exceed the ceiling, Ignite emits a
   budget-violation alert requiring the family owner to narrow the trigger or
   supply a smaller witness.
5. **Keep `[land] recheck_builds = true` (~3% fleet CPU).** Verdict replay onto
   a newer `staging` tip keeps its fast incremental build check and overlap
   file-length check. Because every pushed commit is guaranteed to compile,
   **`refs/ignite/green` advances immediately upon push**, retiring the separate
   `green`-advancement tip round.
6. **Failure reporting: Stream first fault, cancel heavy builds, drain active
   family.** Over December 9–12, `55.7%` of failed gates broke 1 check, `44.3%`
   broke multiple checks (`p75 = 3`, `p90 = 5`), and `85.8%` broke only **1
   family**. Therefore:
   - Return/stream the **first confirmed failure immediately** so the author
     starts fixing at once.
   - Immediately **cancel all unstarted heavy build products** and stop other
     families.
   - Let only the **failing family's active batch** finish within budget in the
     background, caching valid results and printing all remaining failures from
     that family as one grouped update (or at the start of the next
     `ignite check`/`land`). Key all retries to the exact source snapshot so a
     late stale pass can never be accepted after an edit.

### 4.3 Stage 3: Coalescing Candidate Rounds (`12–16 Landings` or `90–120 min`)

Candidate rounds replace continuous per-tip verification, the before/after
`master` split, carried checks, owed families, and unbudgeted held rounds
(`held_minutes = 30`).

**Why coalescing `12–16 landings` or `90–120 minutes` beats both ends of the
spectrum:**

- **Continuous tip (`~90 rounds/day`)** wastes `~286 core-hours/3d` (`22%` of
  fleet CPU) rebuilding the same shifting tips across three machines.
- **Very small rolling batches (`6 landings / 30 min`)** leave substantial build
  amortization on the table (~`40 cuts/day` vs. `~12–16/day`), though they have
  small blast radius (`15 min` mean wait).
- **Long release cuts (`6–12 hours`)** (superseded by the release train, which
  accepts that cost for deterministic six-hour releases) actually **lose
  throughput** because bisection depth grows as $\\log_2 N$ and clean
  `git revert` conflict probability climbs sharply with batch size (empirical
  file overlap is `9.1%` at 1 landing, `33.9%` at 5, and `61.2%` at 20; at 12h,
  ~65%–78% of reverts conflict and force slow fix-forward).
- **Fixed periodic clocks without coalescing** go unstable under queueing load
  whenever round duration exceeds the cut interval.

**Coalescing Candidate Protocol:**

1. **Trigger rule:** One logical candidate verifier runs across the fleet. When
   free, it nominates the newest `staging` commit as soon as **12–16 landings
   have arrived OR 90–120 minutes have elapsed since the oldest waiting landing
   was accepted by the hub** (never commit author timestamp), whichever comes
   first.
   - **Immediate early cut:** Cut immediately (bypassing the wait) when a
     confirmed repair lands, a revert pushes, `green` was broken and restored,
     or an operator requests an urgent release.
   - **Always coalesce:** While a round is running, incoming landings accumulate
     at the high-water mark; obsolete intermediate tips are never queued.
   - Start rollout at **`12 landings or 90 minutes`**, then tune upward toward
     `16 landings / 120 minutes` only if measured `p90` promotion lag stays
     safely below `3.5 hours` and clean revert success stays above `80%`.
2. **Single canonical build per required platform:** Each required platform
   builds each product **once** on the pinned candidate SHA (e.g., `cygnus`
   builds portable + Linux + `counts`; `jarvis` builds macOS-native contracts;
   `multivac` never duplicates portable builds). All checks in the candidate
   stage whose inputs changed since the last promoted commit run within the 180
   CPU-minute budget. A newer tip never interrupts the round, and a failure
   never stops independent families from finishing (so every failure in the
   batch is found in one pass).
3. **Single batched culprit search:** If any check fails, the round runs **one**
   bisection across the batch's landings that touched any failing check's
   inputs, probing all unresolved failing checks together at each midpoint (~4–5
   incremental probes total regardless of how many checks failed). A failure is
   confirmed only when it fails at the culprit, passes at `culprit - 1`, and
   fails a fresh rerun.
4. **Exact per-prefix soundness (no unchecked promotions):**
   - If the candidate is clean, `master` fast-forwards to the candidate.
   - If culprits are reverted cleanly, Ignite verifies the post-revert candidate
     (reusing cached passes for all unchanged inputs, typically one fast
     incremental pass) and promotes it.
   - Earlier clean-prefix promotion (advancing `master` to `first_culprit - 1`
     before reverting) is allowed **only when exact required evidence exists for
     that prefix** (all required checks cached or verified at that ancestor),
     preventing the subtle soundness bug where landing `A` breaks check 1, `B`
     breaks check 2, and `C` fixes check 1 so testing `C` misses that `A` alone
     was broken.

### 4.4 Revert-First Policy with Strict Preflights

When a candidate round confirms a single culprit landing for a failing check:

| Failure Condition                                                                                                     | Automatic Action                                                                                                                                                                                                                                                  | Follow-Up                                                                                                                                                           |
| :-------------------------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Non-protected check with `>= 1` `test-only`/harness/no-change repair and `0` product catches in 30 days, OR flaky** | **Switch the check off** immediately; do not revert and do not hold `master`                                                                                                                                                                                      | Joins that week's family deletion batch                                                                                                                             |
| **Broken build or confirmed failure of protected/proven check (single culprit)**                                      | **Revert immediately** once strict preflights pass: (1) fresh failure rerun, (2) verified preceding pass, (3) clean `git revert`, (4) affected build + corpus preflight passes, (5) valid staging lease, (6) excludes Ignite releases and prior automated reverts | Push revert to `staging`; reopen culprit ticket at P0 with exact error; resume original authoring session where possible; require the failed check in its next gate |
| **Revert conflicts, fails compile/corpus preflight, or no single culprit**                                            | **Expedited P0 fix-forward**; do not push a broken revert                                                                                                                                                                                                         | Dispatch single repair owner with full bisection evidence; cut candidate immediately when fix lands                                                                 |

Reverting is the default because its errors are cheap: if the check caught a
real bug, the bug leaves `staging` within one round; if the check was brittle,
the original author (who already has full context) fixes or deletes it instead
of handing a change-detector ticket to a stranger.

### 4.5 Cause-Driven Recovery with the Automatic Freeze Backstop

<<<<<<< HEAD
With release trains enabled, two independent safeguards apply. Upkeep allows 30
minutes for a cut to start after its scheduled Pacific boundary or the previous
train’s reconciliation, whichever comes later. A missed cut and a train still
active six hours after it starts share one recovery ticket. The hub uses its
saved schedule and eligible receipts across restarts. It leaves recovery to an
existing repair owner and waits for reconciliation before clearing the train
alert.

The automatic freeze stays enabled at twelve hours from receipt acceptance in
train mode. It preserves manual stops. See
[Release train recovery](ignite.md#release-train-recovery). The candidate policy
below applies with trains off.

1. **Keep the automatic 6-hour landing freeze permanently enabled as a
   backstop** (`[rules] auto_freeze = true`, `freeze_after_hours = 6`, and its
   `master-freeze` ticket) alongside candidate incidents, revert-first, and the
   manual operator emergency stop (`ignite emergency`). Replace timer-driven
   `master-lag` and `regression-stall` babysitting tickets once candidate rounds
   and revert-first are active.
||||||| parent of 745cbb5438 (docs: the train-mode landings freeze is 12 hours)
1. **Keep the automatic 6-hour landing freeze permanently enabled as a
   backstop** (`[rules] auto_freeze = true`, `freeze_after_hours = 6`, and its
   `master-freeze` ticket) alongside candidate incidents, revert-first, and the
   manual operator emergency stop (`ignite emergency`). Replace timer-driven
   `master-lag` and `regression-stall` babysitting tickets once candidate rounds
   and revert-first are active.
=======
1. **Keep the automatic landing freeze permanently enabled as a backstop**
   (`[rules] auto_freeze = true`, `freeze_after_hours = 12` in train mode and 6
   with trains off, and its `master-freeze` ticket) alongside candidate
   incidents, revert-first, and the manual operator emergency stop
   (`ignite emergency`). Replace timer-driven `master-lag` and
   `regression-stall` babysitting tickets once candidate rounds and revert-first
   are active.
>>>>>>> 745cbb5438 (docs: the train-mode landings freeze is 12 hours)
2. **Scoped safety guards instead of global stops:**
   - **Broken-`green` circuit breaker:** If `refs/ignite/green` itself fails to
     compile for >45 minutes and auto-revert cannot clear it, pause landings
     affecting that workspace until `green` compiles again.
   - **Scoped input restriction (>4 hours behind):** If an unrevertible
     regression or repeated repair invalidation holds `master` past 4 hours,
     restrict only landings touching the **conflicting input set** under the
     staging lease while letting disjoint work continue landing normally.
3. **Durable incident state machine (never dispatch an agent to wait):** Replace
   timer-driven `master-lag` polling with a durable incident record keyed by
   `(oldest_outstanding_landing, failure_signature)` that rechecks `master`
   ancestry on every transition and stores candidate, remaining obligations,
   last new result, blocking resource, owner, next automatic action, and
   deadline. A heartbeat or poll never counts as progress.
   - **Progressing (even >2 hours):** Keep priority boost, show ETA and owner,
     **dispatch nobody**.
   - **No new evidence for 30 minutes:** Automatically inspect grants, leases,
     listings, and heartbeats; expire abandoned claims and retry once on an
     eligible host.
   - **Three consecutive rounds promote nothing (or unowned infra failure):**
     File **one** P0 incident ticket naming the exact root cause (machine build
     failure, incomplete round, or unattributed failure) and give the next round
     strict priority ahead of agent commands until `master` moves. Auto-close
     resolved incidents and attach the structured round timeline instead of
     filing a separate postmortem for every stall.
   - **A failure nobody owns:** A failure the latest completed round still
     lists, whose regression ticket closed with no landed fix (such as "not
     reproducible"), makes the incident unowned and files that P0 ticket at
     once. A check failing at consecutive tips queues a pooled culprit search of
     the first failing range, which newer landings cannot replace, and the hub
     keeps the last 40 lines of each stored failure's output.

### 4.6 Per-Resource Scheduling and Admission Control

Keep Ignite's local priority order
(`actionable repair / shortest path to verified prefix > interactive reproducers > landings > new agent builds`).
Add explicit **per-resource admission control** tracked separately for macOS,
Linux/Windows native, and portable work:

- Compute `minutes_to_drain = pending_estimated_cost / rolling_30min_service`.
- When committed work on a resource exceeds **30 minutes to drain**, pause new
  build-heavy ticket starts on that resource (resuming below **15 minutes**),
  while continuing to allow editing, cached jobs, and work on unconstrained
  resources.
- Record Astra's economic ranking formula for discretionary checks in shadow
  mode first (charging shared build products once, then rescoring):
  $$\\text{Score}(g) = \\frac{P(\\text{distinct product catch}) \\times
  \\text{expected cost avoided by catching now}}{\\text{extra CPU (discovery +
  build + startup + execution + expected triage)}}$$

______________________________________________________________________

## 5. Test Quality Governance, Native Coverage, and Exploration

### 5.1 Fixed Per-Family CPU Shares and Value Displacement

Every check family declares its stage and CPU share in `ignite/checks/*.toml`
(for example, `[family.client-autoplay] stage = "candidate" cpu_minutes = 25`).
Manifest validation fails if a stage's shares exceed its budget. Within each
family, checks are ordered by value:

$$\\text{value}(\\text{check}) = \\frac{\\text{product catches in 30 days} + 20
\\times \\text{family catch rate}}{\\text{total CPU per run (including listing
share)}}$$

Never-run checks start at their **family median** (not the top), preventing
newly generated tests from becoming permanently mandatory merely by having no
history. Adding a new test runs it in the adding change's gate, then **displaces
the lowest-value check** in its family into `Nightly` (and from `Nightly`
rotation toward deletion). The gate prints the displacement explicitly so the
cost of bloat is immediately visible.

### 5.2 Admission Contract, Gate-Outcome Tracking, and Weekly Deletion

1. **Test admission contract:** Every new permanent test must name (1) the
   player- or caller-observable wrong behavior it detects and (2) a plausible
   broken version that passes the existing suite and fails this test. Prefer
   adding a fixture or moment to generic invariants (`client-interface`,
   `client-autoplay`) over writing constant-asserting `client-test` / `rust`
   unit tests.
2. **Close the gate-outcome blind spot:** Whenever a gate check fails and the
   ticket later lands, classify the outcome automatically: `test-updated` if the
   landing edited the check's own file or expected output, else `product-fixed`.
   Every check then maintains four counts:
   `{gate, candidate} × {product catch, test repair}`.
3. **Aggressive automated retirement:**
   - On a `test-only` repair, the repair itself must delete the brittle
     assertion, replace it with behavioral coverage, or cite a changed external
     contract.
   - Once per week per family, upkeep files **one `tier:light` deletion batch**
     listing: (a) every check switched off by a candidate round that week, (b)
     every non-protected check with `>= 2` test repairs and `0` product catches
     in 30 days, and (c) every check rotated in `Nightly` for 60 days with `0`
     failures.
   - Acceptance criterion: listed checks are deleted and nothing is added
     (keeping a check requires naming a concrete product bug and showing it fail
     on that bug). Record every deletion in a **retirement ledger** so renaming
     a test cannot silently reintroduce it. Never delete a card or its only
     behavioral coverage.
4. **Re-scoping slow and high-overhead families:**
   - **`client-interface` (216k–225k checks, 82% precision):** Stratify by
     window size and reuse one decoded recording across deterministic widths:
     - *Gate:* Changed feature crates' stories at **2 sizes** (smallest phone +
       default desktop, plus both sides of an edited responsive breakpoint).
     - *Candidate:* All affected stories at **3 sizes** (smallest phone, tablet,
       largest desktop) + any size where that story failed in the last 30 days.
     - *Nightly:* Full matrix rotation; any size catching a failure missed by
       the 3 sizes auto-promotes into that story's candidate set.
   - **`script` (`156h/wk` listing):** Cache check lists by SHA-256 hash of
     declared `list_inputs`; in `Gate` play only edited cards; run full
     engine-wide `script` verification in `Candidate` only when rules/kernel
     changed.
   - **`recording-references` (`52h/wk`, 0 catches):** Retire from
     `always = true` and `protected`; fold static corpus validation into
     `client-validation` on the candidate round (\<2s CPU).
   - **`oracle` (`91h/wk`, 5% product precision, 66% harness failures):** Run
     targeted scenarios for edited cards in `Gate`, a bounded high-score
     candidate sample in `Candidate`, and full suites in `Nightly` on cloud
     containers. Do not let XMage/Forge harness mismatches block `master`.
   - **Replacing slow checks with fast ones:** Rank checks on the dashboard by
     **total CPU (including test-induced builds) per unique product catch**. Any
     replacement must replay against the old check's recorded failures and a
     held-out mutation sample without losing unique catches.

### 5.3 Actionable Native Coverage (Ending "macOS Unverified for 3 Days")

The multi-day macOS warning happened because `tip_coverage` marked `macos` owed
whenever any tail check out of 225,305 `client-interface` checks missed a tip's
budget and never cleared the banner until all nine owed families completed on
the *same* moving `staging` tip.

Ignite 2.0 replaces that with **two explicit manifest promises** and honest
dashboard reporting:

| Native Tier                                | Families                                                                                                          | Schedule / Anchor                                                                                                  | Escalation & Dashboard Display                                                                                                                                                                                                                                                                     |
| :----------------------------------------- | :---------------------------------------------------------------------------------------------------------------- | :----------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Candidate-Blocking Native Contracts**    | `client-clippy`, `native-app` build & smoke, `ignite-platform`                                                    | **Every candidate round** (one canonical host per required OS)                                                     | Must pass before `master` moves; shows "Last `master` promotion: X min ago (macOS + Linux green)"                                                                                                                                                                                                  |
| **Scheduled Heavy Native & Matrix Sweeps** | `native-ios`, `native-android`, `native-package`, `client-windows-*`, full 216k `client-interface`, full `oracle` | **Every 6 hours** (native smoke) / **Nightly 24h** (matrices), anchored to **`master`** (never chasing `staging`!) | Per-family badge showing last verified `master` SHA, age, completed fraction, and eligible host. At 6h overdue, reserve 1 core on the eligible native host; at **24h overdue**, escalate to a capacity/host repair ticket (and require explicit operator waiver if a required platform is offline) |

Carry unchanged input-hash results across `master` commits cleanly, while
clearly distinguishing rolling corpus coverage history
(`"24h Matrix Coverage: 98.4%"`) from exact-SHA certification.

### 5.4 Guaranteed 2% Audits and Nightly Cloud Exploration

Today the `explore` table has zero rows because `idle` only runs under 70% host
CPU. Ignite 2.0 combines **two complementary mechanisms**:

1. **Guaranteed 2% Persistent Audit Reserve (~39 core-hours/6 days):** Carve out
   a hard-reserved 2% slice of persistent fleet CPU (repairs may preempt it,
   logging debt repaid within 24 hours; if audits cannot run, freeze further
   gate relaxation):
   - **50%** runs a **random stratified sample of omitted checks on the exact
     promoted `master` SHA** to measure the true escaped-defect rate directly.
   - **25%** runs differential rules scenarios and mutations.
   - **25%** runs novel UI traces, seeds, and device combinations.
2. **Nightly Portable Exploration on Cloud Containers (60 CPU-hours/night):**
   Run `fuzz`, `exhaust`, `oracle-generated`, and `client-autoplay-explore` on
   cloud containers off `master` so exploration never competes with daytime
   local cores. Allocate budget across families by **distinct confirmed product
   bugs per core-hour** (with a 15% floor per active family). Every confirmed
   bug found by exploration auto-graduates its minimized reproducer into a
   **candidate-stage check with a pre-credited product catch**, steadily
   displacing weaker tests.

______________________________________________________________________

## 6. Compilation Speedups, Work Sizing, and Cloud Offloading

### 6.1 Making the Remaining Compiles Cheaper

1. **Fix the top two compile bottlenecks (`~150 core-hours/week`):** Assign one
   dedicated ticket each to `vellum_scenario` and `vellum_search_frozen`,
   measured by `ignite rebuild kernel-body` with a target of halving each
   crate's compile cost. First benchmark switching both from `opt-level = 1` to
   `opt-level = 0` in the `test` profile (verifying compile savings outweigh any
   test runtime slowdown), then extract stable interfaces out of hot upstream
   dependencies.
2. **Decouple the `client` binary from the recording pack & add a headless test
   feature:** In `tools/src/vellum_tools/ignite/client.py`, record compile cost
   and recording-pack cost separately and let binary-only consumers skip pack
   preparation. Split logic/layout test harnesses behind a headless feature flag
   that omits wgpu/metal/shader crates.
3. **Tree affinity and compatible package union:** Route follow-up work to the
   tree holding the most expensive unchanged artifacts when saved build time
   exceeds queue wait, and consolidate compatible Cargo package requests before
   invoking `cargo` (never sharing a mutable target directory across concurrent
   writers).
4. **Shared LAN `sccache` server (highest-ROI infrastructure add-on):** No
   `sccache` is configured today, so 27 worktrees across `jarvis`, `multivac`,
   and `cygnus` recompile identical crate hashes repeatedly. Running a local LAN
   `sccache` daemon on `jarvis` (NVMe-backed) requires zero new hardware and
   cuts remaining cross-tree Rust compilation by an estimated **30%–35%**.

### 6.2 Hybrid Work Sizing: Coherent Bundles (`k = 2–4`) and In-Tree Speculation

All three independent analyses converged against merging whole epics (`k = 20+`)
on a long-lived branch: the recent 27-task UI rebuild on `multivac` actually
landed ticket by ticket through `ignite land` (using roughly the same per-file
CPU as comparable client-only pool tickets), and merging 27 tickets at once has
only a ~4% chance of zero regressions while defeating bisection and maximizing
merge conflicts.

Instead, Ignite 2.0 uses three bounded mechanisms:

1. **Coherent Bundles / Execution Slices (`2–4` adjacent tasks):** Dispatch may
   hand one worker `2–4` ready adjacent tasks (such as `tier:light` tasks in the
   same file area or coupled sub-epic tasks sharing expensive build products and
   a rollback boundary) as one claim in one persistent warm tree. The worker
   makes one clean commit per task, runs focused `ignite test` as each task
   completes, and pays **one `ignite land` gate** at the end. Sweeping batch
   size shows `k = 3–4` captures **~88% of total batching upside** while keeping
   reverts small and surgical (a revert still removes just one culprit commit or
   small slice). Migrations, shared interface changes, and independent features
   stay `k = 1`.
2. **Worker Chains + In-Tree Stacked Speculation:** When a worker finishes an
   epic task/slice and invokes `ignite land --async`, it keeps the same warm
   tree and conversation and may start **one speculative successor** on a local
   stacked branch off its own immutable unlanded commit while the gate runs.
   - If the parent lands (~80%+), the successor has a warm cache and a head
     start; if the parent fails or reverts, the worker pauses the child, fixes
     the parent, and rebases locally.
   - **Cross-worker speculation is forbidden** (a refusal would discard another
     worker's work). Track discarded speculative build CPU and disable
     speculation if expected rework ever exceeds expected wait saved.
3. **Blind Trial of One-Session-Per-Epic Chains:** Run a controlled
   `model-trial` comparing normal pool dispatch against one persistent chained
   session per epic lane (landing every `2–4` tasks) on matched epics sharing
   crates, measuring accepted product lines per worker-hour, per core-hour, and
   regressions per 100 landings.

### 6.3 Strategic Cloud Container Routing

Cloud containers (4-core Linux, starting from a build pack no older than the
last promoted `master` commit) fit three workloads best:

1. **Nightly portable families and exploration** (`oracle`, `script`, `rust`,
   `pytest`, `fuzz`, `oracle-generated`)—zero daytime contention with local
   machines.
2. **Card-only tickets (`engine/cards/`)**—single-file engine edits with
   portable checks, prioritized to cloud first.
3. **Portable candidate-round families**, once (1) and (2) are measured.

**Kill-switch:** Continuously measure cloud core-hours per landing against local
fleet core-hours for the same ticket class; if a container exceeds `2x` the
fleet cost (for example, due to stale build packs causing cold rebuilds),
automatically route that class back to the local fleet.

______________________________________________________________________

## 7. Quantitative Model, Policy Comparison, and Sensitivity

### 7.1 Non-Double-Counted CPU Budget (Per Week, 2,765 Core-Hours Baseline)

To avoid over-counting overlapping compilation savings (for example, crediting
both a faster crate and a skipped build for the same CPU-hour), savings are
applied sequentially on the remaining CPU pool:

| Sequential Change                                                                                        | Weekly CPU Saved (core-h) | Remaining Weekly CPU (same work) | Multiplier vs. Unfrozen (`4.9/h`) | Strict Product Landings / h |
| :------------------------------------------------------------------------------------------------------- | ------------------------: | -------------------------------: | --------------------------------: | --------------------------: |
| **Live Baseline (Dec 9–12, with 26.8% freezes)**                                                         |                         — |               2,765 *(at 4.1/h)* |                                 — |                     **4.1** |
| **Remove Automatic 6h Freezes** *(honestly crediting 157h of useful frozen-window work)*                 |                         — |               2,765 *(at 4.9/h)* |                             1.00x |         **4.9** *(4.5–5.6)* |
| **1. Coalescing Candidate Rounds (`12–16` / `90–120m`)** *(net of batched bisect + exact prefix checks)* |                      -210 |                            2,555 |                             1.08x |                         5.3 |
| **2. Zero-Extra-Build Gate** *(skip client builds on engine-only; keep `recheck_builds`)*                |                      -155 |                            2,400 |                             1.15x |                         5.6 |
| **3. Listing Cache + `recording-references` Retirement + 12m Gate Cap**                                  |                      -170 |                            2,230 |                             1.24x |                         6.1 |
| **4. Revert-First + Unproven Check Switch-Off**                                                          |                       -65 |                            2,165 |                             1.28x |                         6.3 |
| **5. Subtract 2% Guaranteed Persistent Audit Reserve**                                                   |                       +55 |                            2,220 |                             1.25x |                           — |
| **Phase 1–3 Conservative Subtotal** *(with queueing/wait headroom -> 1.29x–1.31x)*                       |              **-545 net** |                        **2,220** |                   **1.25x–1.31x** |         **6.4** *(5.7–7.2)* |
| **6. Coherent Bundles (`k = 2–4`) & In-Tree Pipelining** *(discounted for overlap)*                      |                      -165 |                            2,055 |                             1.35x |                         6.9 |
| **7. `vellum_scenario`/`vellum_search_frozen` + Headless Client Tests** *(discounted)*                   |                      -180 |                            1,875 |                             1.47x |                 **7.6–8.0** |
| **8. Optional: Shared LAN `sccache` on `jarvis`** *(~30% of remaining builds)*                           |                      -340 |                            1,535 |                             1.80x |               **~9.8–10.4** |

### 7.2 Head-to-Head Comparison of Workflow Policies (Same Current Fleet)

| Policy                                                | Strict Product Landings / h | Strict Product Commits / h | Mean `master` Lag |     `p90` Lag | Revert Conflict Rate | Time Frozen | Verdict                                                                   |
| :---------------------------------------------------- | --------------------------: | -------------------------: | ----------------: | ------------: | -------------------: | ----------: | :------------------------------------------------------------------------ |
| **Ignite 1.x Live Baseline**                          |                         4.1 |                        7.7 |             3.7 h |         9.1 h |      n/a *(fix-fwd)* |   **26.8%** | Unstable; held-round spirals & freezes                                    |
| **Ignite 1.x Without Freeze**                         |                         4.9 |                        9.2 |            14.3 h |        36.4 h |                  n/a |          0% | Unbounded lag (stalled 16h on Dec 4)                                      |
| **Strict Tip Landing** *(re-gate on exact tip)*       |                         3.1 |                        5.8 |            ~3.5 h |          ~9 h |                  n/a |        ~25% | ~5.5 gate passes/landing; still misses 74% of regressions                 |
| **Exhaustive Gate** *(180m candidate checks at land)* |                         3.1 |                        5.8 |           \<1.0 h |       \<1.5 h |                   0% |          0% | Halves throughput                                                         |
| **Daily Release Cut** *(fix-forward while stopped)*   |                         5.3 |                       10.0 |            16.0 h |         ~24 h |                 ~78% |         17% | Dominated on both lag and revertability                                   |
| **Whole-Epic Branch Merged at End** (`k = 27`)        |                         4.9 |                        9.2 |       Epic length |             — |                 High |          0% | ~4% chance of clean merge; defeats bisection                              |
| **Rolling 6 / 30 min** *(Astra cadence + full stack)* |                        ~7.2 |                      ~13.5 |         **0.8 h** |     **1.7 h** |              **~8%** |          0% | Lowest lag; ~10% lower throughput from frequent candidate builds          |
| **Ignite 2.0 (`12–16` / `90–120m`, Full Stack)**      |     **~8.0** *(6.4 Ph 1–3)* |  **~15.0** *(12.0 Ph 1–3)* |     **1.8–2.4 h** | **\<= 3.8 h** |         **~15%–20%** |      **0%** | **Pareto-optimal: peak throughput under 4h p90 with >=80% clean reverts** |

### 7.3 Infrastructure Scaling Sensitivity (Running Full Ignite 2.0)

| Infrastructure Scenario                                      | Effective Cores | Strict Product Landings / h | Strict Product Commits / h | Multiple vs. Today (`4.1/h`) |
| :----------------------------------------------------------- | --------------: | --------------------------: | -------------------------: | ---------------------------: |
| **Current Fleet (3 local + 5 cloud)**                        |     19.0–19.6 c |    **~8.0** *(Ph 1–3: 6.4)* | **~15.0** *(Ph 1–3: 12.0)* |  **1.95x** *(Ph 1–3: 1.55x)* |
| **+ Shared LAN `sccache` on `jarvis`** *(zero new hardware)* |          19.6 c |                   **~10.4** |                  **~19.5** |                     **2.5x** |
| **+ Scale Cloud Cap to 10 Containers** *(no `sccache`)*      |          24.5 c |                   **~10.0** |                  **~18.8** |                     **2.4x** |
| **+ Shared LAN `sccache` + 10 Cloud Containers**             |          24.5 c |                   **~13.0** |                  **~24.5** |                     **3.2x** |
| **+ Dedicated 32-Core Linux Build/Train Box + `sccache`**    |          35.6 c |                   **~18.5** |                  **~34.8** |                     **4.5x** |

______________________________________________________________________

## 8. Quality Floor and Rollout Plan

### 8.1 Non-Negotiable Quality Floor

Every rollout switch in `ignite.toml` defaults to today's behavior, can be
reversed independently, and is kept **only** if it passes four tests on paired
or matched fleet-wide time blocks:

1. **Zero soundness violations:** Zero missing required results, false cache
   passes, or severe policy-attributable escapes. Any violation triggers
   immediate rollback of that switch.
2. **Pre-failure defect replay:** Replaying confirmed defects using only
   information available before failure catches 100% of protected/severe defects
   pre-promotion, `>= 95%` of control's distinct pre-staging catches, and 100%
   of confirmed control catches pre-promotion (no retrospective credit for tests
   added in the fix).
3. **7-day cohort non-inferiority:** Tracking equally mature promoted cohorts
   for 7 days (including player bug reports, oracle disagreements, and 2%
   stratified audits), ordinary escapes stay within `+1` per 100 acceptances of
   control, severe escapes stay `<= 0` above control, and repair CPU per
   acceptance does not rise. *(Statistical sizing note: `0` misses in `100`
   independent audited acceptances gives a 95% upper bound of ~3%; reaching \<1%
   requires ~299 clean acceptances, so collect block-resampled intervals before
   declaring equivalence.)*
4. **Tail and freshness targets:** Product promotion `p90 < 4 hours` (including
   still-waiting landings), `0%` automatic global freeze time, and no worsening
   of native obligation age.

### 8.2 Phased In-Place Rollout

Each phase lands in the existing crates
(`ignite_core::{gate, tipround, dispatch}`,
`ignite_daemon::{checks, land, tip, sched}`, `ignite_hub::upkeep`) and is
verified by explicit metrics before advancing:

1. **Phase 0 — Instrument the Missing Half (Days 1–2):**
   - Record gate failure outcomes (`test-updated` vs. `product-fixed`),
     cross-stage `operation_id`, pre-dispatch acceptance IDs, exact product
     fingerprints, whether each gate build served an edited package or a
     downstream check, compile vs. recording-pack cost, and shadow
     counterfactual gate plans.
   - Add `ignite test <family>` selector hygiene guidance.
   - *Gate:* Both gate outcomes and build attribution appear in `ignite why` and
     the checks dashboard.
2. **Phase 1 — Coalescing Candidate Rounds and Revert-First (Days 3–6):**
   - Delete unbudgeted held rounds (`held_minutes = 30` bypass) and
     `master-lag`/`regression-stall` babysitting tickets; deploy durable
     incident records.
   - Shadow-run coalescing candidate rounds (`12 landings / 90 min`, single
     canonical build per OS, batched culprit search, exact prefix soundness)
     beside tip verification for 48 hours; then switch over.
   - Turn on revert-first with strict preflights + unproven check switch-off,
     while **keeping the automatic landing freeze (12 hours in train mode, 6
     with trains off) permanently enabled as a backstop** (alongside manual
     operator stop + broken-`green` / 4h scoped input guards).
   - Advance `refs/ignite/green` directly on push via `recheck_builds = true`.
   - *Gate:* Tip build CPU `< 150 core-h/wk`, mean `master` lag `< 2.5h`,
     `p90 < 4h`, `< 5` regression tickets/day, `0` claims released by freezes.
3. **Phase 2 — Zero-Extra-Build Gate, Listing Cache, Streaming, and Native Split
   (Days 7–12):**
   - Enforce zero additional compilations for optional checks at land and the 12
     CPU-minute total gate ceiling; retire `recording-references` into
     `client-validation`; cache `script` and family listings by declared
     `list_inputs` hash.
   - Ship format-before-check + check-to-land build handoff and Stream +
     Cancel-Heavy-Builds + Family-Local Drain in `ignite land`.
   - Split native coverage into candidate-blocking fast contracts vs. 6h/Nightly
     sweeps anchored to `master`, retiring the multi-day "macOS unverified"
     banner.
   - Activate the 2% persistent audit reserve and 60 CPU-hr/night cloud
     exploration.
   - *Gate:* Gate CPU/landing `< 30 core-min`, `script` + `recording-references`
     CPU drops `> 85%`, reverts per 100 landings stay flat, 2% audit runs on
     schedule.
4. **Phase 3 — Family CPU Shares, Stratified Matrix, and Weekly Deletion (Days
   13–17):**
   - Enforce manifest per-family CPU shares with value-based displacement,
     admission contracts, retirement records, and weekly `tier:light` deletion
     batches.
   - Deploy stratified `client-interface` (2 sizes gate / 3 sizes + 30d failures
     candidate / full nightly with auto-promotion) and re-scoped `oracle`.
   - *Gate:* Check CPU per landing stays flat while test count evolves; nightly
     matrix finds `<= 1` missed failure/week.
5. **Phase 4 — Coherent Bundles, In-Tree Speculation, Crate Fixes, and LAN
   `sccache` (Days 18–25):**
   - Roll out `2–4` task coherent bundles, `ignite land --async` in-tree stacked
     speculation, per-resource drain admission control (`30m`/`15m`), and the
     blind one-session-per-epic `model-trial`.
   - Optimize `vellum_scenario` and `vellum_search_frozen` (`opt-level = 0`
     benchmark + interface splits), separate client binary from recording pack,
     add headless client test feature, and deploy shared LAN `sccache` on
     `jarvis`.
   - *Gate:* Sustained strict product throughput reaches
     **`>= 7.5–8.0 landings/h`** (`>= 10/h` with `sccache`) at `<= 1.3 core-h`
     per strict product landing with zero quality-floor regressions.
