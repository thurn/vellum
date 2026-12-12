# Ignite Checks 2.0 Design Proposal (Neon)

## 1. Executive Summary

Ignite 1.x was designed as if test execution were the bottleneck and continuous
per-tip verification were cheap. Live telemetry from the hub database over
December 5–12, 2026 (Pacific time) shows the opposite: the workflow is
**fundamentally CPU-constrained**, and **94% of all fleet CPU is spent on
overhead rather than executing tests**.

- **68.6% of all fleet CPU** (`897.7 core-hours` in the last 3 days) is Rust
  compilation (`verb = build`). Compiling the single `client` binary accounts
  for **25.9%** of the entire fleet's CPU.
- **~25% of all fleet CPU** is check listing, input hashing, and test-harness or
  JVM startup.
- **Only ~6% of fleet CPU** (`~25 core-hours/day`, roughly one core out of 40+
  across the fleet) actually executes test code.

Meanwhile, trying to keep `master` continuously moving with three-machine tip
verification, unbudgeted "held" catch-up rounds, and automatic 6-hour landing
freezes has backfired. Over the 82.4-hour window from December 9 at 4:00 AM PT
to December 12 at 2:25 PM PT, **7 landing freezes halted product landings for
22.1 hours (26.8% of wall-clock time)** and cut effective fleet CPU utilization
by **31.8%** during frozen hours.

### Headline Throughput Projection

| Configuration (Current 3-Machine + 5-Cloud Fleet)                                     | Product Commits / Hour to `master` | Equivalent Product Tickets (PWU) / Hour | Product kLOC / Hour |    Pre-`master` Test Floor    | Frozen Wall Time |             Dedicated Exploration |
| :------------------------------------------------------------------------------------ | ---------------------------------: | --------------------------------------: | ------------------: | :---------------------------: | ---------------: | --------------------------------: |
| **Ignite 1.x Baseline (Dec 9–12 live)**                                               |                           **12.8** |                                **6.79** |             **8.8** |            ~5 min             |            26.8% |                    0.0 core-h/day |
| **Ignite 2.0 — Realistic Steady State** *(accounting for 15–20% real-world friction)* |                **~29.0** *(27–31)* |                 **~15.5** *(14.5–16.5)* |           **~20.2** | **6–8 min** *(higher signal)* |         **0.0%** | **~23.5 core-h/day** *(5% slice)* |
| **Ignite 2.0 — CPU-Bound Ceiling**                                                    |                           **33.6** |                               **17.85** |            **23.2** |          **6–8 min**          |         **0.0%** |              **~23.5 core-h/day** |

Ignite Checks 2.0 is an incremental, in-place upgrade to Ignite that delivers
**2.1x–2.4x higher product throughput on the existing fleet** (**~29 product
commits/hour** promoted to `master`, up from **12.8/hour**), while **raising**
effective test quality, eliminating landing freezes, funding continuous
exploration, and keeping `master` within a predictable **2–4 hour** release
train cadence. With optional infrastructure upgrades (shared LAN `sccache`
and/or scaling to 10 cloud containers), the same architecture scales to **43–54
product commits/hour**.

______________________________________________________________________

## 2. Empirical Diagnosis: Where Fleet CPU Actually Goes

Because Ignite's workflow evolves weekly, all baseline numbers below are
measured directly from the live hub SQLite database over the **last 3 days**
(December 9 at 2:25 PM PT through December 12 at 2:25 PM PT) and the **last 7
days** (December 5 at 2:25 PM PT through December 12 at 2:25 PM PT).

### 2.1 Fleet Capacity and Current Throughput

The active fleet consists of three local machines plus a cap of five cloud
containers:

- `jarvis` (macOS, 18 cores, 64 GB RAM): `127.9 core-h/day` recorded (29.3% of
  fleet CPU; 71.9% average host CPU, 10.5 queued cores).
- `cygnus` (Ubuntu 24.04 Linux, 12 physical cores / 20 threads, 32 GB RAM, RTX
  4070 Ti): `115.2 core-h/day` recorded (26.4%; 60.5% average host CPU, 4.1
  queued cores).
- `multivac` (macOS, 10 cores, 32 GB RAM): `74.7 core-h/day` recorded (17.1%;
  69.2% average host CPU, 1.1 queued cores).
- `cloud` (up to 5 containers × 4 cores): `118.4 core-h/day` recorded (27.1%).

Total recorded Ignite CPU over the last 3 days is **`1,308.8 core-hours`**
(**`436.3 core-hours/day`** = **`18.18 effective cores`**). Over those 72 hours:

- **Product work promoted to `master`**: `489` product tickets
  (**`6.79/hour`**), `921` product commits (**`12.79/hour`**), averaging
  `1.88 commits/ticket` and `1,300 changed lines/ticket` (**`8.83 kLOC/hour`**).
- **Non-product repair and overhead tickets promoted to `master`**: `84` tickets
  (**`1.17/hour`**, or **14.7%** of all landed tickets), `124` commits
  (`1.72/hour`).
- **Effective CPU cost per product ticket promoted to `master`**:
  `18.18 / 6.79 = 2.68 core-hours` (`1.42 core-hours` per product commit).

Importantly, the fleet is **not** constrained by worker count or LLM quota.
Across the three local machines, `~86` worker slots sit idle while active
workers average only `~8.5` local plus `5` cloud because dispatch intentionally
throttles new workers behind shared build tickets (`4` held of limit `4` on
`jarvis`). Claude weekly quota stands at 37% and Codex at 25%. Every core-hour
reclaimed from wasted compilation or overhead converts directly into higher
product throughput.

### 2.2 The Two-Layer Hidden Tax (69% Compile + 25% Listing/Harness)

Breaking down the last 3 days of `records` (`1,308.8 core-hours`) by verb and
scheduler class reveals where the fleet's CPU disappears:

| Verb & Class                       |  3-Day Runs | 3-Day CPU (core-h) | Share of Fleet | 3-Day Wall (h) | 3-Day Queued (h) |
| :--------------------------------- | ----------: | -----------------: | -------------: | -------------: | ---------------: |
| `build` (`land`)                   |       4,932 |              367.3 |      **28.1%** |          174.9 |             25.7 |
| `build` (`agent`)                  |       5,291 |              341.4 |      **26.1%** |          164.5 |             24.1 |
| `build` (`tip`)                    |       3,678 |              180.6 |      **13.8%** |           81.5 |              6.5 |
| `build` (`idle`)                   |          62 |                8.4 |           0.6% |            2.0 |              0.3 |
| **All Rust Compilation (`build`)** |  **13,963** |          **897.7** |      **68.6%** |      **422.9** |         **56.6** |
| `land` (gate check commands)       |      34,132 |              165.5 |          12.6% |          104.4 |             96.2 |
| `tip` (tip check commands)         |      59,356 |              105.1 |           8.0% |           64.5 |             27.6 |
| `check` (`agent`)                  |      12,300 |               90.4 |           6.9% |           58.9 |             83.6 |
| `test` (`agent`)                   |      11,517 |               46.2 |           3.5% |           41.4 |             46.5 |
| `audit` / `why` / `attribution`    |       2,174 |                3.9 |           0.3% |            4.1 |             13.8 |
| **All Non-Build Commands**         | **119,479** |          **411.1** |      **31.4%** |      **273.3** |        **267.7** |

Comparing total non-build command CPU in `records` against actual per-check
execution CPU in `check_run_days` over the last 7 days uncovers a second,
equally severe tax:

- Total non-build check command CPU (7 days): `~990 core-hours`.
- Total per-check execution CPU in `check_run_days` (7 days):
  **`~173 core-hours`** (`~24.7 core-hours/day`, or **~6.3% of total fleet
  CPU**).
- The gap (**~817 core-hours/week**, or **~25% of total fleet CPU**) is spent
  **listing checks, hashing inputs, and starting test binaries or JVMs** before
  any test assertion runs.

### 2.3 Five Structural Leaks Identified in Recent Data

#### Leak 1: Engine-Only Landings Spend More CPU Compiling the 3D Client Than the Engine

Grouping all 556 tickets landed in the last 3 days by which files they changed
exposes an extraordinary cross-workspace compilation leak:

| Ticket Scope (Last 3 Days) | Tickets | Total CPU (core-h) | CPU / Ticket | Client Build CPU (`client` + `client-tests` + `client-clippy`) | Engine Build CPU (`rust-tests` + `engine-bins` + `clippy`) |
| :------------------------- | ------: | -----------------: | -----------: | -------------------------------------------------------------: | ---------------------------------------------------------: |
| `engine-only`              |     180 |              361.9 |       2.01 h |                                                    **126.3 h** |                                                    115.0 h |
| `client-only`              |     158 |              168.3 |       1.07 h |                                                         71.0 h |                                                     30.2 h |
| `both-eng+cli`             |      46 |              104.2 |       2.26 h |                                                         40.4 h |                                                     28.2 h |
| `ignite-only`              |     140 |               24.6 |       0.18 h |                                                         14.3 h |                                                      1.4 h |
| `other/docs/tools`         |      72 |               26.0 |       0.36 h |                                                         10.8 h |                                                      4.9 h |

Because the client crates depend on the engine workspace, every `engine-only`
landing rebuilds `client` (averaging `749 CPU-s` per `land` build),
`client-tests`, and `client-clippy`. **Engine-only tickets spent
`126.3 core-hours` in 3 days (`42.1 core-h/day`) compiling the 3D client**—more
than they spent compiling the entire rules engine and AI (`115.0 core-hours`).
Yet over the last 7 days, `client-clippy` caught only **3 distinct regression
tickets** (~1.3 per 3 days), meaning landing-time client builds on engine
changes cost **~97 core-hours per catch**.

#### Leak 2: Three-Machine Continuous Tip Duplication and Held-Round Death Spirals

Over the last 3 days, `170` tips entered verification: **`32` verified (18.8%),
`85` failed (50.0%), and `52` were superseded (30.6%)**. Across `169` distinct
commit SHAs, Ignite ran **`401` tip rounds**, building the exact same commit on
**all 3 machines for `89` commits (53%)** and on **2 machines for `54` commits
(32%)**. Continuous tip verification consumed **`285.7 core-hours` in 3 days**
(**21.8% of all fleet CPU**, and **30.0% of local fleet CPU**) just to promote
`32` tips—**`8.93 core-hours` per `master` promotion**.

Worse, `held_minutes = 30` triggers an unbudgeted "held round" whenever `master`
has not moved for 30 minutes, forcing the round to run checks past the 4,600B
instruction budget (up to ~116,000 `client-interface` checks in a single round).
Over the last 7 days, just **178 tip rounds taking >30 minutes** (8.6% of
rounds) consumed **136.3 wall-hours** and **2.35 million check runs** (58% of
all tip check runs), creating a positive feedback loop: a 30-minute delay
triggers a multi-hour round, which stalls `master` past 6 hours and triggers a
landing freeze.

#### Leak 3: Landing Freezes Destroy 27% of Wall Time and 32% of Active Capacity

Between December 9 at 4:00 AM PT and December 12 at 2:25 PM PT (82.4 hours),
Ignite imposed **7 landing freezes** totaling **22.05 hours (26.8% of the
clock)**:

- Dec 9, 4:11 AM – 4:12 AM PT (1 min)
- Dec 9, 12:36 PM – 3:21 PM PT (2h 45m)
- Dec 10, 12:13 AM – 2:45 AM PT (2h 31m)
- Dec 10, 2:04 PM – 6:07 PM PT (4h 03m)
- Dec 11, 8:11 AM – 12:11 PM PT (3h 59m)
- Dec 11, 8:19 PM – Dec 12, 2:18 AM PT (5h 58m)
- Dec 12, 9:52 AM – 12:36 PM PT (2h 44m)

Measuring fleet behavior inside versus outside those freeze intervals shows
their true cost:

| Fleet Metric (Dec 9–12, 82.4 h)        | Unfrozen (60.4 h, 73.2%) | Frozen (22.1 h, 26.8%) |      Change During Freeze |
| :------------------------------------- | -----------------------: | ---------------------: | ------------------------: |
| Effective Ignite Cores                 |          **19.02 cores** |        **12.98 cores** |                **-31.8%** |
| `jarvis` / `cygnus` / `multivac` CPU % |    73.7% / 67.1% / 69.9% |  62.9% / 50.0% / 59.8% | -10.8 / -17.1 / -10.1 pts |
| Product Landings / Hour                |          **9.49 / hour** |        **0.00 / hour** |               **-100.0%** |

Freezes do not merely defer landings—they waste `~6.0` effective cores while
active, cause finished trees to go stale and re-gate after the freeze lifts, and
spawn unproductive babysitting tickets.

#### Leak 4: One-Ticket-One-Landing Pays a 63x Gate Overhead Tax

Although `[gate] seconds = 60` budgets one minute of check execution per
landing, the `508` tickets that ran `class = 'land'` in the last 3 days actually
spent:

- **Median `class = 'land'` CPU**: `1,834 CPU-s` (**30.6 core-minutes**)
- **Mean `class = 'land'` CPU**: `3,776 CPU-s` (**62.9 core-minutes**, 63x the
  check budget)
- **Median / Mean / p90 wall time**: `19.7 min` / `39.6 min` / `91.0 min`

Three causes compound here: (1) `21.4%` of tickets rebuild the exact same Cargo
product during `ignite land` that they just built during `ignite check`/`test`
(often because `ignite land` runs formatters or checks out a fresh replay tree);
(2) `recheck_builds = true` burns another `35.1 core-hours` per 3 days in
`landing-*` trees; and (3) `79.8%` of landed tickets required more than one
landing attempt window (`avg = 4.34` attempt windows per ticket, including
freeze retries and gate failures).

#### Leak 5: Severe Signal-to-Noise Imbalance Across Check Families

Cross-referencing 7-day non-build command CPU (`records`), actual test execution
CPU (`check_run_days`), fix outcomes (`check_fix_outcomes`), and flakes
(`flaky`) exposes which families earn their CPU and which destroy throughput:

| Check Family           | 7d Total Non-Build CPU | 7d Pure Exec CPU | Checks (`off`) | `product` Fixes | `test-only` Fixes | `harness` / `none` | Precision (`prod / all`) | 7d Flakes | Non-Build CPU / Product Catch |
| :--------------------- | ---------------------: | ---------------: | -------------: | --------------: | ----------------: | -----------------: | -----------------------: | --------: | ----------------------------: |
| `client-interface`     |                279.2 h |           74.9 h |  225,305 (173) |         **196** |                 2 |             0 / 41 |                  **82%** |         0 |                    **1.42 h** |
| `client-test`          |                199.6 h |           17.4 h |    4,037 (618) |              76 |            **53** |             1 / 25 |                      49% |    **21** |                        2.63 h |
| `script`               |            **156.3 h** |        **0.4 h** |     12,944 (0) |           **0** |                 0 |              0 / 0 |                      n/a |         0 |                  **infinite** |
| `oracle`               |             **91.3 h** |            5.6 h |     21,259 (1) |           **2** |                10 |         **29** / 3 |                   **5%** |         3 |                   **45.64 h** |
| `rust`                 |                 72.1 h |           12.2 h |     5,836 (34) |              27 |            **15** |              7 / 4 |                      51% |         0 |                        2.67 h |
| `recording-references` |             **52.0 h** |           25.8 h |        614 (0) |           **0** |                 0 |              0 / 0 |                      n/a |         0 |                  **infinite** |
| `client-autoplay`      |                 36.1 h |            9.5 h |        596 (1) |          **18** |                 0 |              0 / 5 |                  **78%** |         0 |                    **2.01 h** |
| `client-clippy`        |                 24.9 h |            0.5 h |         34 (0) |               5 |                 1 |             0 / 30 |                      14% |         0 |                        4.97 h |
| `counts`               |                 17.1 h |            0.0 h |         91 (6) |               5 |                 0 |              0 / 2 |                      71% |         0 |                        3.42 h |
| `pytest`               |                 10.4 h |            2.3 h |     2,779 (22) |               9 |                 4 |             2 / 13 |                      32% |         1 |                        1.16 h |
| `client-completion`    |                 10.2 h |            0.8 h |        120 (0) |               0 |                 0 |              0 / 0 |                      n/a |         0 |                      infinite |

The contrast is stark:

- **Winners**: Generic invariant checkers (`client-interface`: 82% precision,
  196 product catches, 2 test-only, 0 flakes; `client-autoplay`: 78% precision,
  18 product catches, 0 test-only, 0 flakes).
- **Listing/Harness Sinks**: `script` spent **`155.9 core-hours` relisting**
  12,944 checks to execute `0.4 core-hours` of tests with zero catches.
  `recording-references` (marked `always = true` and `protected` as an old
  workaround for cloud containers that now run `client-validation` anyway)
  burned **`52.0 core-hours`** in 7 days with **zero failures**. `oracle` spent
  **`91.3 core-hours`** (`85.7h` JVM/listing overhead) for **2 product catches**
  against **29 harness failures and 10 test-only fixes** (`45.6 core-hours` per
  product catch).
- **Change-Detector Factories**: `client-test` produced **53 `test-only`
  regressions (34%)** and **21 flakes**; `rust` produced **15 `test-only`
  regressions (28%)**.

______________________________________________________________________

## 3. Objective Function, Quality Floor, and Modeling Methodology

### 3.1 Anti-Gaming Throughput Metric

Counting raw tickets per hour can be gamed by splitting tickets into tiny
pieces, and counting lines of code can be gamed by verbose boilerplate or
generated tests. We anchor throughput to **one standardized Product Work Unit
(PWU)** calibrated to the December 9–12 product baseline:

> **1 PWU** = 1 current-sized product ticket = **1.88 product commits** ≈
> **1,300 changed lines of product code** (excluding regression, flaky,
> justiciar, and upkeep tickets).

Every design alternative is evaluated on **three parallel throughput metrics**
(`Product Commits / Hour to master`, `PWU / Hour to master`, and
`Product kLOC / Hour to master`) so batching multiple tasks into one landing
never inflates the count.

### 3.2 Two-Tier Quality Floor

Ignite 2.0 replaces the current 1-minute landing budget / 5-minute tip budget
(which actually burns 63 core-minutes per landing and 9 core-hours per promotion
due to build and listing overhead) with an explicit, execution-only **two-tier
quality floor**:

1. **Tier 1 — Fast Landing Gate (per landing to `staging`)**: Touched-workspace
   compilation + lints + **\<= 120 seconds of pure check execution** focused on
   directly modified crates, cards, and high-signal invariants.
2. **Tier 2 — Release Train Verification (per promotion to `master`)**: Full
   cross-workspace build (`engine` + `client`) + **6–8 minutes (`360–480s`) of
   pure high-signal test execution** (strictly excluding build and listing
   time), plus scheduled platform-native sweeps (macOS/iOS/Android/Windows) and
   a **dedicated 5% fleet CPU slice (`~24 core-hours/day`) for continuous
   exploration**.

### 3.3 Why Analytical Queueing + Monte Carlo Beats Trace-Replay Simulation Here

The Ignite workflow simulator (`ignite_sim`) attempted to replay recorded traces
under simulated core contention, but hit structural accuracy issues: recorded
command CPU already embeds live contention, `--fast` check bucketing obscures
the separation between compilation, listing, and execution, and held-round
feedback loops caused `master` to stall permanently in baseline replays while
CPU accounting stayed far off from recorded totals.

Instead, we model Ignite 2.0 with a **calibrated CPU-conservation fixed-point
model coupled with a 30-day (720-hour) Monte Carlo discrete-event simulation**
of release trains, stochastic defect arrivals, binary-search bisection, and
empirical git-revert conflict probabilities:

$$C\_{\\text{eff}} = \\Lambda\_{\\text{prod}} \\left\[ c\_{\\text{agent}} +
\\frac{c\_{\\text{land_bld}}(k) + c\_{\\text{land_chk}}(k)}{k} +
p\_{\\text{def}} \\cdot c\_{\\text{rep}}(N) \\right\] +
\\frac{C\_{\\text{train_bld}} + C\_{\\text{train_chk}} + C\_{\\text{bisect}}(T,
\\Lambda\_{\\text{prod}})}{T} + C\_{\\text{explore}}$$

where:

- $C\_{\\text{eff}}$ is effective fleet core capacity (`18.18` cores today with
  freezes; `19.02` cores unfrozen; `19.60` cores with speculative pipelining
  eliminating gate-wait dips).
- $k$ is the sub-epic landing batch size (for the 57% of product work in epics;
  standalone tickets stay at $k = 1$), with fixed compile/link cost amortizing
  as $1/k$ and incremental crate compilation scaling sublinearly as $0.65 + 0.35
  k^{0.30}$.
- $T$ is the release-train period (hours), carrying $N =
  \\Lambda\_{\\text{prod}} \\cdot \\text{lands_per_pwu} \\cdot T$ landings and
  $D \\sim \\text{Poisson}(p\_{\\text{def}} \\Lambda\_{\\text{prod}} T)$
  defects.
- Clean `git revert` conflict probability is grounded in measured 3-day file
  overlap between consecutive landings (**9.1%** with 1 prior landing, **33.9%**
  across 5 prior landings, **61.2%** across 20 prior landings). Assuming ~25% of
  file-level overlaps cause true line-level revert conflicts ($q\_{\\text{line}}
  \\approx 0.018$ per subsequent landing), a culprit buried under $m \\approx
  N/2$ later landings conflicts with probability $1 - (1 -
  q\_{\\text{line}})^m$, forcing fallback from fast revert (`0.35 core-h`) to
  fix-forward (`1.05 core-h`).

**Baseline Calibration Check**: Plugging the exact 3-day empirical inputs into
this equation predicts **`6.85 PWU/hour` (`12.87 product commits/hour`)**
against the live measured **`6.79 PWU/hour` (`12.79 product commits/hour`)**—a
**`+0.82%` calibration error**.

______________________________________________________________________

## 4. Ignite Checks 2.0 Architecture

```mermaid
flowchart LR
    A["Sub-Epic Slice (3-5 Tasks)\n1 Persistent Warm Tree"] --> B["Tier 1: Workspace-Scoped Gate\n(<=120s exec, stream + cancel heavy builds)"]
    B -->|"Pass (reuses check build)"| C["staging Branch\n(Never Freezes)"]
    B -->|"Fail (streamed immediately)"| A
    C -->|"Every 2h OR 25 Landings"| D["Snapshot Release Train Branch\n(1 Canonical Build + 6-8m High-Signal Tests)"]
    D -->|"Green"| E["Promote to master"]
    D -->|"Red"| F["Parallel Bisect on Failing Checks Only"]
    F -->|"Clean Revert (~83%)"| G["Surgical Revert on staging & Train\nReopen Culprit P0 -> Reverify & Promote"]
    F -->|"Merge Conflict (~17%)"| H["P0 Fix-Forward on Train Branch\n(or Revert Conflicting Epic Chain)"]
    C -->|"Dedicated 5% CPU Slice\n(Never Blocks Land/Train)"| I["Continuous Exploration\n(fuzz, autoplay-explore, oracle-gen)"]
    C -->|"6h Platform / 24h Corpus SLO"| J["Platform & Exhaustive Sweeps\n(macOS, iOS, Android, Windows, Full Matrix)"]
```

### Pillar 1: Adaptive Release Trains (`max(2h, 25 landings)`) and Zero Landing Freezes

Continuous tip verification tries to verify every shifting tip across all three
machines simultaneously. The release train sweep below proves mathematically
that **periodic release trains dominate both continuous verification and long
12-hour release cuts**:

|              Train Interval $T$ | Product Commits / Hour | PWU / Hour | Total Train + Bisect CPU | Landings / Train | Revert Conflict Prob | Mean `master` Lag |
| ------------------------------: | ---------------------: | ---------: | -----------------------: | ---------------: | -------------------: | ----------------: |
|       0.5 h *(near-continuous)* |                  28.80 |      15.32 |               2.96 cores |              4.5 |                 4.0% |            0.66 h |
|                           1.0 h |                  30.51 |      16.23 |               2.03 cores |              9.6 |                 8.4% |            1.07 h |
| **2.0 h *(Recommended floor)*** |              **31.30** |  **16.65** |           **1.54 cores** |         **19.7** |            **16.4%** |        **1.78 h** |
|                       **2.5 h** |              **31.40** |  **16.70** |           **1.45 cores** |         **24.8** |            **20.1%** |        **2.09 h** |
|   **3.0 h *(Throughput peak)*** |              **31.45** |  **16.73** |           **1.39 cores** |         **29.8** |            **23.7%** |        **2.39 h** |
|                           4.0 h |                  31.44 |      16.72 |               1.33 cores |             39.7 |                30.2% |            2.96 h |
|                           6.0 h |                  31.30 |      16.65 |               1.29 cores |             59.2 |                41.6% |            4.08 h |
|      12.0 h *(twice-daily cut)* |                  30.84 |      16.40 |               1.30 cores |            116.7 |                65.3% |            7.28 h |

*(Table holds the rest of the Ignite 2.0 stack constant at $k\_{\\text{epic}} =
3.5$ to isolate $T$.)*

**Why the optimum is sharp at 2–3 hours (and why 6–12h is strictly worse):**

- Below 2 hours, fixed per-train build and test cost ($\\propto 1/T$) consumes
  `2.0–3.0` cores continuously.
- Above 3–4 hours, diminishing fixed-cost savings are **overwhelmed** by deeper
  bisection ($\\log_2 N$) and exponentially rising revert conflict rates
  (**16.4%** at 2h vs **41.6%** at 6h vs **65.3%** at 12h), which force
  expensive fix-forward repairs instead of instant reverts.
- **30-Day Monte Carlo Validation** (at full Ignite 2.0 throughput,
  `17.8 PWU/h`, `k = 4`):
  - **`T = 2.0 h`**: `p50` lag `2.03 h`, `p90` lag **`4.00 h`**, clean revert
    rate **`82.5%`**, only **3 six-hour excursions in 30 days** (vs ~60/30d at
    the current 7-in-3.5-day freeze rate!).
  - **`T = 3.0 h`**: `p50` lag `3.15 h`, `p90` lag `5.93 h`, clean revert rate
    `74.2%`, 23 six-hour excursions in 30 days.

**Recommended Trigger Rule — Size-or-Time Adaptive Train**: Cut a release train
whenever **2 hours have elapsed OR 25 landings have accumulated on `staging`**,
whichever comes first (with a 30-minute floor). Because batch size is capped at
`<= 25` landings, **clean revert probability stays above 80% automatically**
even as fleet throughput doubles or triples in the future.

**Four Rules That Make Release Trains Bulletproof:**

1. **Single Canonical Build Host per Train**: One designated host owns the
   train's canonical build and portable/Linux/macOS test execution (`cygnus` for
   Linux/engine/client-headless/counts; `jarvis` for macOS-only checks on a
   6-hour cadence, never duplicating portable builds on `multivac`). This
   immediately eliminates 3-machine tip duplication
   (`180.6 core-h/3d -> ~15–20 core-h/3d` for canonical trains).
2. **Delete Unbudgeted Held Rounds Forever**: A train NEVER expands its test set
   past its bounded 6–8 minute execution budget when delayed. Expanding a
   stalled round to 116k checks is the primary cause of multi-hour stalls.
3. **Eliminate Automatic Landing Freezes**: Because a train cuts a snapshot
   branch (`refs/ignite/train/<ts>`) and promotes that snapshot once clean,
   ordinary landings continue uninterrupted on `staging`. The **only** automatic
   pause left in Ignite 2.0 is a **Broken-Green Circuit Breaker**: if
   `refs/ignite/green` itself fails to compile for >45 minutes and auto-revert
   cannot clear it (a broken-build cascade), pause new landings until `green`
   compiles again.
4. **Delete "Master Has Not Moved" and "Regression Stall" Babysitting Tickets**:
   Over the last 7 days, **7 of 8** `regression-stall` tickets and **42%** of
   `master-lag`/`master-freeze` tickets closed with nothing landed—most simply
   waited for `master` to catch up. Conversely, **11 of 12** `stall-postmortem`
   tickets landed real Ignite bug fixes. Ignite 2.0 eliminates `master-lag`,
   `master-freeze`, and `regression-stall` tickets entirely, keeping only a
   single **P0 Train-Failure Postmortem** filed if **3 consecutive trains fail
   to promote** (>6 hours with zero `master` progress), scoped exclusively to
   fixing the structural blocker in Ignite or the train harness.

______________________________________________________________________

### Pillar 2: Revert-First Policy vs. Fix-Forward

Empirical data over the last 7 days settles the revert-versus-fix-forward debate
decisively:

- **Fix-forward regressions** (`n = 546`): median time to close **`137 minutes`
  (2.3 hours)**, p75 **`39.5 hours`**, p90 **`111.7 hours`**.
- **Auto-reverted landings** (`n = 15`): `master` unblocks in **~15 minutes**
  (one re-verification pass), and **13 of 15** reverted tickets cleanly
  re-landed in a median of **`50 minutes`**.

Ignite 1.x reverted only **15 times** out of **550 regressions** (2.7%) because
it waited `stall_minutes = 120` before reverting non-build failures. Ignite 2.0
inverts the default to **Revert-First on Release Trains**:

| Train Failure Class                                                                                                      | Action on Release Train                                                                                                                                             | Follow-Up                                                                     |
| :----------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------ | :---------------------------------------------------------------------------- |
| **Broken build** (`clippy`, `client-clippy`, compile error)                                                              | **Immediate surgical revert** of culprit landing on `staging` & train                                                                                               | Reopen culprit ticket at P0 with compiler error                               |
| **High-precision / protected regression** (`client-interface`, `client-autoplay`, `counts`, proven `rust`/`client-test`) | **Immediate surgical revert** once bisected (`<= 5` steps for `N <= 25`)                                                                                            | Reopen culprit ticket at P0 with failing test output; next train picks up fix |
| **Revert causes git merge conflict** (~16% of culprits at `N <= 25`)                                                     | If conflicting landings belong to the same epic, revert the small chain (2–3 landings) together; otherwise **dispatch P0 fix-forward directly on the train branch** | Cherry-pick fix onto `staging` once train promotes                            |
| **Unproven / high-churn check fails** (never caught a product bug, or `test-only` rate >30%)                             | **Never revert, never block `master`**: immediately quarantine check `off`                                                                                          | File async P3 check-triage/deletion ticket; train promotes immediately        |
| **Bisection finds no single culprit** (infra/flake/nondeterminism)                                                       | Rerun once; if flaky, **quarantine check `off`** and promote train                                                                                                  | File P3 flake ticket (or P1 machine ticket if `>= 3` unrelated checks fail)   |

Because `bisect` runs **only the specific failing check(s)** (not the full 6–8
minute suite), bisecting a 25-landing train takes at most $\\lceil \\log_2 25
\\rceil = 5$ incremental steps (~6–10 wall minutes) and `~0.12 core-hours` per
step.

______________________________________________________________________

### Pillar 3: Eliminating Compilation and Listing Overhead (Attacking the 94% Tax)

Making compilation and listing run **less frequently** and **more cheaply** is
the single largest throughput multiplier in Ignite 2.0:

1. **Workspace-Scoped Landing Gates (Decouple Client Builds from Engine
   Landings)**:
   - An `engine-only` landing compiles and gates **only** engine products
     (`clippy`, `rust-tests`, and targeted card checks if card files changed).
     It does **not** compile `client`, `client-tests`, or `client-clippy`.
   - *Safety guard*: If an `engine-only` change edits public signatures in the
     thin boundary crates (`vellum_protocol`, `vellum_table_session`,
     `vellum_messages`), run
     `cargo check -p vellum_client --no-default-features` (type-check only, no
     codegen/linking) or defer to the 2-hour release train, which compiles
     `client` once for all ~20 landings and auto-reverts the ~0.7% that break
     compilation.
   - **Measured savings**: Reclaims **`~42 core-hours/day`** immediately (almost
     10% of the entire fleet).
2. **Eliminate `agent -> land` Redundant Rebuilds and `recheck_builds`**:
   - **Format-before-check**: `ignite check` (and `ignite test --gate`) formats
     touched files *before* compiling and running checks, so `ignite land` never
     dirties `.rs` timestamps after a clean check.
   - **Content-addressed build handoff**: When `ignite land` sees that the git
     tree hash matches a fresh passing `ignite check` verdict (\<2 hours old),
     it skips rebuilding entirely and replays onto `staging`.
   - **Drop `recheck_builds = true` on verdict replays**: Today `recheck_builds`
     burns `~12 core-hours/day` rebuilding in `landing-*` trees to prevent rare
     semantic replay collisions. Under Ignite 2.0, the 2-hour release train
     catches semantic collisions in one canonical build and auto-reverts the
     culprit cleanly.
3. **Kill the 25% Check-Listing and Harness-Startup Tax**:
   - **Manifest Input Hashing**: Cache every family's check list keyed by the
     SHA-256 hash of its declared listing inputs (`list_inputs`), eliminating
     `script`'s `156 core-hours/week` relisting bug and slashing
     `client-interface`'s `204 core-hours/week` listing overhead.
   - **Persistent Runner Processes**: Keep a warm worker process (especially for
     JVM-based `oracle` checks and `client-interface` batches) instead of
     spawning fresh processes per claim.
4. **Targeted Rust Build-Graph Slimming (Making Compiles Faster)**:
   - **Headless Client Test Binary**: Split `client` test/interface harnesses
     behind a `--no-default-features` / headless feature flag that excludes
     wgpu/metal/shader/windowing crates during logic and layout tests.
   - **Split Top Two Compile Bottlenecks**: `compile_units` telemetry shows
     `vellum_scenario` (`74.5 core-h/7d`, `76.8s` avg) and
     `vellum_search_frozen` (`73.6 core-h/7d`, `84.3s` avg) alone consume
     **`148 core-hours/week`**. Splitting `vellum_scenario` by test domain and
     keeping `vellum_search_frozen` out of the default engine dev-test target
     cuts incremental rebuilds across every engine ticket.
   - **Shared LAN `sccache` (Infrastructure Add-On)**: Currently **no `sccache`
     exists** anywhere in the repo, so 12 worktrees on `jarvis`, 5 on
     `multivac`, and 10 on `cygnus` compile identical dependency and crate
     hashes repeatedly. Running a lightweight LAN `sccache` server on `jarvis`
     (with NVMe backing) cuts cross-tree compilation by an estimated **35%**
     (quantified in Section 6.3).

______________________________________________________________________

### Pillar 4: `ignite land` Failure Reporting — Stream + Family-Local Drain

Empirical data from `395` failed `land`/`check` windows over the last 3 days
answers whether `ignite land` should fail fast, run everything, or stream:

- **`55.7%` of failed gates had exactly 1 failing check** (`p50 = 1`).
- **`44.3%` had multiple failing checks** (`p75 = 3`, `p90 = 5`, `max = 51`).
- **`85.8%` failed in only 1 check family**; only **`14.2%`** failed in `>= 2`
  families.

Therefore:

- **Pure "run everything"** wastes CPU building and running 3–5 unrelated
  families on the 85.8% of failures confined to a single family.
- **Pure "stop on failure #1"** forces an extra full build-and-gate round trip
  on the 44.3% of failures that have 2–5 correlated failures in the same test
  binary.

**Ignite 2.0 Policy — Stream + Family-Local Drain + Cancel Heavy Builds**:

1. **Order by Cost-to-Signal**: Run fast static checks first (`format`,
   `source`, `commit`, `clippy` on touched workspace), followed by targeted
   unit/interface tests.
2. **Stream Immediately**: Emit every failing check name and condensed error
   output to stdout/IPC the instant it fails so an agent can begin diagnosing
   immediately rather than waiting for the whole gate.
3. **Cancel Unstarted Heavy Builds on First Failure**: The moment *any* check
   fails, immediately cancel all queued or unstarted Cargo build products (e.g.,
   never begin compiling `engine-bins` or `client-tests` once `clippy` or `rust`
   fails).
4. **Drain Only the Active Test Batch**: Let the already-built test binary
   currently executing finish its batch (typically 5–15 seconds) so the agent
   gets all `p75 = 3` correlated failures in that family in a single pass, then
   abort the gate.

______________________________________________________________________

### Pillar 5: Test Quality Governance, Aggressive Pruning, Platform SLOs, and Exploration

#### 5.1 Automated Eviction of Change-Detector and Zero-Catch Tests

AI agents naturally generate unbounded change-detector tests that assert exact
UI constants or internal implementation details. Ignite 2.0 treats the test
suite as a **finite-budget portfolio** where every test must earn its CPU:

1. **Precision-Based Quarantine (One-Strike for Change Detectors)**:
   - Every regression fix is already classified (`product`, `test-only`,
     `harness`, `none`).
   - **Rule**: On a non-protected check's **first** `test-only` close, Ignite
     immediately demotes it out of the Landing Gate and Release Train
     (`state = quarantined`). Agents can still run it manually via
     `ignite test`, so nothing is lost immediately, but it can never again stall
     a landing or train.
   - On a **second** `test-only` close (or after 14 days quarantined with zero
     `product` catches), Ignite automatically files a `tier:light` **Delete
     Test** ticket (default action: delete the test, never "update constants").
2. **Zero-Catch Cost Eviction & Hard Family Budgets**:
   - Every check family gets a **hard weekly CPU cap** (counting both listing
     and execution, not just execution!).
   - Any individual non-smoke check with **0 `product` catches across >= 1,000
     runs (or >= 2.0 cumulative CPU-hours)** is automatically demoted from Tier
     1/Tier 2 to an optional 24-hour background sweep, keeping the 6–8 minute
     release train saturated exclusively with proven bug-finders.
3. **Test-Addition Budget at Landing**:
   - `ignite land` measures the execution time of any newly added tests in
     `client-test` or `rust`. A ticket adding >500 ms of new unit/UI test time
     without deleting obsolete tests or qualifying as a generic invariant check
     receives a gate warning (and hard cap at 2 seconds per ticket unless
     labeled `test-budget-override`), curbing AI test bloat at the source.
4. **Re-Scoping Slow Protected Families**:
   - **`recording-references`** (`52.0 core-h/7d`, 0 failures): Retire as an
     `always = true` engine-wide family. Fold static corpus reference validation
     into `client-validation` on the 2-hour release train (\<2s CPU).
   - **`oracle`** (`91.3 core-h/7d`, 5% product precision, 66% harness
     failures): Remove from general engine landing gates. Run **only** the
     edited card's oracle scenarios when a card file changes (Tier 1), run a
     bounded 60-second high-score sample on the 2-hour train (Tier 2), and run a
     full nightly sweep (Tier 3). Strip `protected` auto-blocking status from
     oracle checks that fail due to XMage/Forge harness mismatches until harness
     reliability exceeds 80%.
   - **`script`** (`156.3 core-h/7d` listing, `0.4h` exec, 0 catches): Fix
     manifest-input caching immediately and restrict Tier 1 runs exclusively to
     changed card files; run full `script` verification only on the 2-hour train
     when `vellum_rules`/`vellum_kernel` changed.
5. **Replace Brittle Tests with Fast Generic Invariants**:
   - `client-interface` (82% precision, 0 flakes) and `client-autoplay` (78%
     precision, 0 flakes) prove that **generic property checks** (no overlap, no
     off-screen clipping, reachability, no duplicate objects, clean autoplay
     completion) catch **2.5x more real bugs per core-hour** with **1/20th the
     change-detector noise** of hand-written `client-test` assertions.
   - As `client-test` change detectors are evicted, shift their CPU budget to
     expanding invariant coverage and faster headless scenario fixtures.

#### 5.2 Fixing "macOS Checks Have Been Unverified for 3 Days"

Inspection of the live `tip_coverage` metadata explains why the status page
shows alarming multi-day warnings even while macOS is actively running millions
of checks (over 4.04 million macOS check results in the last 3 days!):

`tip_coverage` marks `macos` as `deferred` ("owed") the moment *any* single
check in any macOS family (`client-interface`'s 225,305 checks, `counts`,
`native-app`, `native-ios`, `native-android`) falls past the tip budget—and
**never clears the banner until every single owed check across all nine families
completes at the exact same tip commit**. Because `staging` advances every ~4
minutes, a single tip never finishes all 225,305 checks before the next tip
arrives, so the warning ticks up forever ("unverified for 3 days") and becomes
meaningless noise.

**Ignite 2.0 Fix — Explicit Tiered Platform SLOs**:

Split platform verification into two distinct, honest concepts:

| Verification Tier             | Families Covered                                                                                                                              | Target Cadence / SLO                                                                                             | Dashboard Status Metric                                                                  |
| :---------------------------- | :-------------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------- |
| **Train-Blocking Core**       | Cross-workspace build (`engine` + `client`), `client-interface` top budget, `client-autoplay`, `rust`, `client-test` proven, `counts` (Linux) | **Every 2h Release Train**                                                                                       | "Last `master` train: X min ago (100% green)"                                            |
| **Scheduled Platform Smoke**  | `native-app`, `native-ios`, `native-android`, `native-package`, `client-windows-build`/`test`/`smoke`                                         | **Every 6 hours** (anchored to the latest `master` commit—never chasing moving `staging`!)                       | Per-platform badge: "macOS/iOS verified 2.1h ago on `master`; Windows verified 4.3h ago" |
| **Rolling Exhaustive Corpus** | Full 225,305-check `client-interface` matrix, full 21k `oracle` suite, full `script` matrix                                                   | **Rolling 24-hour sweep** across `master` commits (progress persists across commits for unchanged input hashes!) | "24h Corpus Coverage: 98.4% verified"                                                    |

Running platform smoke and exhaustive sweeps against **`master`** (which moves
every 2 hours) instead of chasing **`staging`** (which moves every 4 minutes)
eliminates superseded-tip waste completely and turns the dashboard indicator
into an actionable signal.

#### 5.3 Dedicated Exploration Budget (5% Fleet CPU)

In Ignite 1.x, exploration checks (`fuzz`, `exhaust`, `oracle-generated`,
`client-autoplay-explore`, `client-interface-frame-limits`, `client-corpus`)
only run in the `idle` scheduler class (\<70% CPU). Because the fleet is
continuously CPU-saturated, the live `explore` table has **zero recorded rows**.

Ignite 2.0 carves out a **hard-reserved 5% fleet CPU slice**
(~`1.0 effective core` = **`~24 core-hours/day`**, e.g., 1 dedicated core on
`cygnus` plus off-peak overflow) for continuous, non-blocking exploration:

- Runs against `master` (never contending with `land` or `train` trees).
- Allocates cycles across exploration families via multi-armed bandit weighting
  proportional to **unique product bugs filed per core-hour** (with a minimum
  15% floor per active family so new explorers get data).
- Auto-minimizes failing seeds and files deduplicated P2 bug tickets with a
  reproducer—never blocking `staging` or `master`.

______________________________________________________________________

### Pillar 6: Hybrid Sub-Epic Batching (`k = 3–5`) and Speculative Pipelining

#### 6.1 Empirical Evidence from Standalone Persistent-Tree Execution

Comparing the recent standalone UI rebuild epic on `multivac` against normal
pool epics over the last 7 days yields a clean empirical signal (carefully
accounting for non-Ignite `cargo` builds on `multivac`, which ran at 77.2% CPU
during that 16.5-hour span):

- **Standalone UI epic on `multivac`**: `27` tasks (`47` commits,
  `+13.8k/-1.9k LOC`), executed across only `3` persistent sessions. Landing
  build CPU was only **`0.31 core-hours/task`** (`8.32h / 27`)—**2.3x lower**
  than the fleet average (`0.72 core-hours/task`)—with **zero regressions
  caused**, because its warm worktrees stayed localized to one crate area
  without thrashing across unrelated commits.
- **Normal pool epic (rules/mechanics)**: `93` tasks across `93` separate
  sessions (`273` commits, `+88.5k/-12.0k LOC`), consuming
  **`2.77 core-hours/task`** (`21.9` builds/task) and causing `7` regressions.

Had those `27` UI tasks also been landed in **~6–7 coherent milestone batches**
instead of `27` individual `ignite land` calls, landing CPU would have dropped
by another **~70%**.

#### 6.2 Optimal Batch Size Analysis (`k = 1` vs. `k = 4` vs. `k = 10`)

Sweeping sub-epic batch size $k$ (for the 57% of product work belonging to
epics, while standalone fixes remain at $k = 1$) at `T = 3.0 h` shows why
**hybrid batching (`k = 3–5`, target `k = 4`)** is Pareto-optimal:

| Sub-Epic Batch Size $k\_{\\text{epic}}$ | Product Commits / Hour | PWU / Hour | Land Build CPU / PWU | Total CPU / PWU | Gain vs. `k = 1` | Risk Profile                                                |
| --------------------------------------: | ---------------------: | ---------: | -------------------: | --------------: | ---------------: | :---------------------------------------------------------- |
|               `1` *(1-ticket = 1-land)* |                  27.21 |      14.47 |              0.310 h |         1.249 h |            +0.0% | Lowest blast radius; pays 4x fixed gate cost                |
|                                     `2` |                  30.52 |      16.24 |              0.236 h |         1.113 h |           +12.2% | Low risk                                                    |
|                                     `3` |                  31.88 |      16.96 |              0.214 h |         1.066 h |           +17.2% | Low risk, clean slices                                      |
|                 **`4` *(Recommended)*** |              **32.57** |  **17.33** |          **0.206 h** |     **1.043 h** |       **+19.7%** | **Sweet spot: 1–2h session, clean reverts**                 |
|                                     `6` |                  33.15 |      17.64 |              0.204 h |         1.025 h |           +21.9% | Diminishing returns; larger conflicts                       |
|           `8–10` *(all-in epic branch)* |                  33.26 |      17.69 |              0.210 h |         1.021 h |           +22.3% | **Only +2.6% over `k = 4`**, high merge/defect blast radius |

Going from `k = 1` to `k = 4` captures **~88% of the total batching upside
(`+19.7%` throughput)** while keeping each landing small enough (~4 tasks, ~1–2
hours of agent work) to bisect, revert, and rebase cleanly. Going all-in to
`k = 10+` whole-epic branches yields almost zero extra CPU gain (`+2.6%`) while
dramatically increasing merge-conflict and integration-defect risk.

#### 6.3 How Hybrid Batching and Speculative Pipelining Work

1. **Plan Fine, Execute in Coherent Slices**: Epics still decompose into small,
   auditable tasks, but the planner groups consecutive coupled tasks into
   **execution slices of 3–5 tasks** (`slice:<name>`). One worker session claims
   the slice in one persistent warm tree, commits each task cleanly as it goes,
   verifies each task with fast targeted `ignite test`, and runs **one
   `ignite land`** when the slice is complete.
2. **Scoped Speculative Pipelining (Same-Tree Branch Stacking)**:
   - Because Ignite 2.0 eliminates landing freezes and slashes mean landing wall
     time from `39.6 min` to `~6–8 min`, complex cross-ticket speculation across
     blocked queues is unnecessary.
   - Instead, Ignite 2.0 adds lightweight **asynchronous branch-stacked
     pipelining**: when a session runs `ignite land --async` on slice $N$, it
     immediately checks out a stacked branch for slice $N+1$ and begins LLM
     reasoning and code edits while slice $N$'s gate runs in the background. If
     slice $N$ lands (~80%+ of the time), slice $N+1$ already has a head start
     and a warm build tree; if slice $N$ fails, the agent fixes $N$ and rebases
     $N+1$ locally in seconds.

______________________________________________________________________

## 5. Quantitative Analysis: Waterfall, Model Comparison, and Fleet Sensitivity

### 5.1 Cumulative Waterfall: Ignite 1.x -> Ignite 2.0 (Current Fleet)

Each stage adds one architectural pillar on top of the previous stage, holding
the fleet fixed at the existing 3 local machines + 5 cloud containers:

| Rollout Stage                                              |  Product Commits / Hour |              PWU / Hour | Product kLOC / Hour | Total CPU / PWU | Train/Tip CPU | Throughput Multiple |
| :--------------------------------------------------------- | ----------------------: | ----------------------: | ------------------: | --------------: | ------------: | ------------------: |
| **0. Ignite 1.x Baseline (Dec 9–12 live)**                 | **12.89** *(12.79 obs)* |   **6.86** *(6.79 obs)* |             **8.9** |      **2.65 h** |        3.97 c |           **1.00x** |
| **1. + 2–3h Release Train & Auto-Revert (0 freezes)**      |                   16.67 |                    8.87 |                11.5 |          2.14 h |        1.35 c |           **1.29x** |
| **2. + Compilation Decoupling & Build Reuse**              |                   23.03 |                   12.25 |                15.9 |          1.55 h |        1.63 c |           **1.79x** |
| **3. + Check Pruning, Streaming & 5% Explore**             |                   27.21 |                   14.47 |                18.8 |          1.25 h |        1.35 c |           **2.11x** |
| **4. + Hybrid Sub-Epic Batching (`k = 4`) & Speculation**  |               **33.56** |               **17.85** |            **23.2** |      **1.04 h** |        1.51 c |           **2.60x** |
| **Realistic Steady-State Target *(15% friction haircut)*** |     **~29.0** *(27–31)* | **~15.5** *(14.5–16.5)* |           **~20.2** |     **~1.20 h** |    **~1.5 c** |          **~2.25x** |

Notice where the gains come from:

- **Release trains + eliminating freezes/held rounds**: `+29%` throughput on day
  one without touching a single test or crate!
- **Compilation decoupling + build reuse**: `+38%` incremental jump (largest
  single lever, attacking the 68.6% compile bottleneck).
- **Check pruning + listing cache + streaming**: `+18%` incremental jump *even
  after* carving out a brand-new 5% exploration budget.
- **Hybrid batching (`k = 4`) + pipelining**: `+23%` incremental jump.

### 5.2 Head-to-Head Comparison of Alternative Workflow Models

Holding the same compilation and check-pruning improvements constant where
applicable, Ignite 2.0 outperforms every competing operational model on the
Pareto frontier of throughput, freshness, and revertability:

| Workflow Model (Current Fleet)                            |      Product Commits / Hour |                    PWU / Hour |                      Mean `master` Lag |                   Revert Conflict Rate | Quality & Operational Trade-Off                                                       |
| :-------------------------------------------------------- | --------------------------: | ----------------------------: | -------------------------------------: | -------------------------------------: | :------------------------------------------------------------------------------------ |
| **Ignite 1.x Baseline (today)**                           |                       12.89 |                          6.86 |        2.60 h *(p90 4.4h, 27% frozen)* |                        n/a *(fix-fwd)* | Unstable: held-round death spirals & frequent freezes                                 |
| **Model A: Fixed Continuous Tip (`k = 1`)**               |                       25.66 |                         13.65 |                             **0.69 h** |                               **6.0%** | Pays ~3.0c continuous tip tax; ~24% lower throughput than Ignite 2.0                  |
| **Model B: 12h Release Cut (`k = 1`)**                    |                       26.47 |                         14.08 |                                 7.39 h |                              **78.4%** | **Dominated**: worse lag AND worse throughput than 2–3h train due to revert conflicts |
| **Model C: All-In Epic Branching (`k = 10`, `T = 3h`)**   |                       33.60 |                         17.87 |                                 2.36 h |                                  21.1% | Essentially zero gain over `k = 4` (+0.1%) at much higher merge & defect blast radius |
| **Ignite 2.0 Recommended (`k = 4`, `max(2h, 25 lands)`)** | **33.56** *(~29 realistic)* | **17.85** *(~15.5 realistic)* | **1.78–2.40 h** *(p90 \<= 4.0h at 2h)* | **16–24%** *(83% clean reverts at 2h)* | **Pareto-optimal**: peak throughput, 0% freezes, 6–8m test floor, 5% exploration      |

### 5.3 Fleet & Infrastructure Sensitivity (Beyond Current Hardware)

Once Ignite 2.0 removes software waste, adding compilation caching or hardware
scales almost linearly because the fleet is no longer choked by freezes or
relisting:

| Infrastructure Scenario (Running Ignite 2.0)                       | Effective Cores | Compile Mult | Product Commits / Hour *(Theoretical / Realistic)* | PWU / Hour *(Realistic)* | Multiple vs. Today |
| :----------------------------------------------------------------- | --------------: | -----------: | -------------------------------------------------: | -----------------------: | -----------------: |
| **Current Fleet (3 local + 5 cloud)**                              |          19.6 c |        1.00x |                                     33.6 / **~29** |                    ~15.5 |          **2.25x** |
| **+ Shared LAN `sccache` Server on `jarvis`** *(~35% compile cut)* |          19.6 c |        0.65x |                                     43.4 / **~37** |                    ~19.7 |           **2.9x** |
| **+ Scale Cloud Cap to 10 Containers** *(+5 cloud)*                |          24.5 c |        1.00x |                                     42.0 / **~36** |                    ~19.1 |           **2.8x** |
| **+ Shared LAN `sccache` + 10 Cloud Containers**                   |          24.5 c |        0.65x |                                     54.2 / **~46** |                    ~24.5 |           **3.6x** |
| **+ Dedicated 32-Core Linux Build/Train Box + `sccache`**          |          35.6 c |        0.65x |                                     78.2 / **~65** |                    ~34.6 |           **5.1x** |

Notice that a **zero-hardware-cost LAN `sccache` server** delivers essentially
the same throughput boost (**+29%**) as doubling the cloud container fleet from
5 to 10 containers.

______________________________________________________________________

## 6. Incremental In-Place Rollout Plan

Ignite 2.0 requires no rewrite; every change lands incrementally inside the
existing `ignite/` workspace and `ignite.toml` over four low-risk phases, each
independently verifiable in live telemetry within 48 hours:

### Phase 1: Stop the Bleeding (Days 1–3, ~+30% Throughput)

- **Delete unbudgeted held rounds**: Remove the `held_minutes = 30` budget
  bypass in `ignite/crates/ignite_daemon/src/tip/verify.rs` so no tip round can
  ever balloon past its instruction cap.
- **Fix `script` relisting & retire `recording-references` from `always`**:
  Cache check listings by declared `list_inputs` hash in `ignite_daemon`; move
  `recording-references` out of `always = true` and `protected` into
  `client-validation`.
- **Disable `recheck_builds` on verdict replay** in `ignite.toml`
  (`recheck_builds = false`) and assign **one canonical tip host per OS** so
  `jarvis`, `multivac`, and `cygnus` stop triple-building identical commits.
- **Remove automatic `master-lag` and `regression-stall` babysitting tickets**
  in `ignite/crates/ignite_hub/src/upkeep/{master_lag.rs,regression_stalls.rs}`.

### Phase 2: Adaptive Release Trains & Revert-First (Days 4–7, Cumulative ~+55%)

- Replace continuous `TipLoop` with the **Adaptive Release Train**
  (`max(2 hours, 25 landings)` with 30-min floor) cutting a snapshot train
  branch (`refs/ignite/train/<ts>`) with a **6–8 minute** (`~6,000–7,500B`
  instructions) high-signal pre-`master` test suite.
- Enable **Immediate Surgical Auto-Revert** (`stall_minutes = 0`) on train
  failures for broken builds and high-precision/protected checks;
  auto-quarantine unproven failing checks instead of holding `master`.
- Replace the 6-hour automatic landing freeze (`upkeep/freeze.rs`) with the
  **Broken-Green Circuit Breaker** (>45 min uncompilable `green`) + single
  3-train-failure P0 postmortem.
- Refactor `tip_coverage.rs` and the dashboard home page to display **2h Train
  Status**, **6h Platform Smoke Badges** (run against `master`), and **24h
  Rolling Corpus Coverage %**, eliminating the misleading "macOS unverified for
  3 days" banner.

### Phase 3: Compilation Decoupling, Streaming Gates & Pruning (Days 8–14, Cumulative ~+110%)

- **Workspace-scoped landing gates**: Exempt `engine-only` landings from
  `client`, `client-tests`, and `client-clippy` builds in
  `ignite/checks/client.toml` (gating only boundary-crate changes with fast
  `cargo check`).
- **Format-before-check & build handoff**: Have `ignite check` format touched
  files before building, and allow `ignite land` to skip rebuilding when the
  working tree matches a fresh passing `ignite check`.
- **Stream + Family-Local Drain + Cancel Heavy Builds** in
  `ignite/crates/ignite_daemon/src/checks/execute.rs` and `land.rs`.
- **Automated Test Governance**: Enable one-strike `test-only` quarantine in
  `upkeep/invalid_checks.rs`, zero-catch CPU caps per family, re-scope `oracle`
  to card-edits + train sampling, and carve out the **dedicated 5% exploration
  core slice** in `sched/mod.rs`.
- **Build-graph wins**: Add a headless feature flag for `client` tests, split
  `vellum_scenario` / `vellum_search_frozen`, and deploy a shared LAN `sccache`
  daemon on `jarvis`.

### Phase 4: Hybrid Sub-Epic Batching & Stacked Pipelining (Days 15–21, Cumulative ~2.25x–2.9x)

- Add `slice:<name>` execution grouping to `ignite_core::dispatch` so one
  persistent worker claims a 3–5 task sub-epic slice in a single warm build tree
  and gates once via `ignite land`.
- Add `ignite land --async` with same-tree stacked branch checkout so workers
  start slice $N+1$ during the 6–8 minute landing gate of slice $N$.

### Verification Metrics (Tracked Automatically on Hub Ledger)

Success is verified directly from `hub.db` over rolling 72-hour windows:

1. **Primary**: Product commits promoted to `master` / hour (target: `>= 27/h`
   on current fleet; `>= 35/h` with LAN `sccache`).
2. **Anti-gaming guard**: Product kLOC / hour promoted to `master` (target:
   `>= 18 kLOC/h`).
3. **Efficiency**: Total fleet core-hours per PWU promoted to `master` (target:
   `<= 1.25 core-h/PWU`, down from `2.68`).
4. **Stability**: Frozen wall-clock time (`0.0%`), `p90` `master` promotion lag
   (`<= 4.0 h`), clean auto-revert rate (`>= 75%`).
5. **Quality**: Pre-`master` pure test execution per train (`6–8 min`),
   `test-only` share of regression fixes (`<= 15%`, down from `34%` in
   `client-test`), and active exploration core-hours/day (`>= 20 core-h/day`, up
   from `0`).
