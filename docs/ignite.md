# Ignite: builds, checks and delivery for Vellum's agents

Ignite is a build, check and delivery system written in Rust for Vellum. It
replaces Enact, the tool that manages worktrees, the task queue and CI, and the
Python programs in `tools/` that choose, run and judge checks. Only coding
agents use it.

Ignite exists to shorten one number: the wall-clock time from a ticket being
claimed to its work **landing**, which means its commits reaching the shared
`staging` ref. It does that by owning every build, test and check an agent runs,
on every machine, so that one program per machine can see all of the work and
avoid doing any of it twice.

The design rests on five decisions:

- **Ignite owns the agent's edit-build-test loop**, not only the checks before a
  push. That loop is where most CPU and about a third of a session's time go.
- **Cargo stays the build tool.** Ignite adds, above Cargo, what hermetic build
  systems do well: declared inputs, a hash of them, and never rerunning a check
  whose inputs already passed.
- **A check blocks a landing when its past failures on similar changes justify
  its cost**, however busy the machine is. Under load Ignite stops background
  work, and the set of checks stays the same.
- **Workers run as headless coding-agent CLI sessions.** The daemon starts them
  as the machine has room, and the hub chooses the ticket and provider. A person
  can watch and steer a worker from the dashboard.
- **The system repairs itself as ordinary work.** No scheduled agent fixes CI. A
  regression goes back to the ticket that caused it. The operator can give
  workflow improvements a share of the workers through Allocation.

## Related information

- `docs/checks.md`, deleted at the switch (read it with
  `git show <commit before the switch>:docs/checks.md`), described the fast
  check, slow CI, the sweeps and the CPU token pool that Ignite replaces. Its
  measurements of flaky checks, budgets and incremental builds are the evidence
  for several decisions here.
- [`docs/efficiency-dashboard.md`](efficiency-dashboard.md) designs
  `just efficiency`, the tool that produced most numbers in this document. It
  stays, and reads Ignite's records in place of the logs it reads today.
- `.enact.toml` in the repository root holds Enact's configuration. Its comments
  record the measurements behind keeping worktrees at fixed paths.
- `~/enact/docs/design.md` records Enact's design decisions, including the
  ticket service's contract (storage, readiness, leases and the change feed),
  which Ignite's hub carries over.
- `~/enact/skills/` holds the role prompts and the `/enact` and `/enact-plan`
  skills that the `/ignite` skill replaces.
- [`docs/benchmarking.md`](benchmarking.md) describes the instruction-count
  gates for the game's performance. [Rebuild counts](#rebuild-counts) borrow
  their method of measurement.
- [Claude Code's model configuration](https://code.claude.com/docs/en/model-config.md)
  documents the agent's model and context settings.

## What the measurements show

This section shows where time, CPU and money go today, because those numbers
decide what Ignite is. It starts with the names the numbers use.

### How work flowed on 2026-11-17

- A **ticket** is one task in the project's tracker, reached with the `tk`
  command. An **epic** is a ticket that groups child tickets.
- Agent sessions run in the Claude and Codex desktop apps on three machines:
  jarvis (a Mac with 18 cores and 64 GB, the main development machine), multivac
  (a MacBook Pro) and cygnus (a Windows PC).
- Enact gives each ticket a git worktree. `enact push` rebases the work, runs
  the **fast check** (about a minute of checks chosen for the change) and pushes
  to the `staging` branch.
- **Slow CI** then runs on `staging`, and `master` moves forward only when it
  passes. A failure starts a search for the commit that caused it and files a P0
  repair ticket, called a Steward ticket.
- A **browser sweep** every three hours and a **nightly** run hold the checks
  that are too slow for either.
- An **orchestrator** is an agent session that hands an epic's tickets to worker
  sessions and waits for them.
- A heavy command takes a **CPU lease**, permission to use some cores, from a
  pool of one token per core. A **CPU sampler** records each minute's CPU by
  kind of work.
- `just efficiency` reads session transcripts and those logs into a local
  database, the efficiency store, and reports from it.

Every figure below was measured on jarvis on 2026-11-17, with `just efficiency`
and `just cpu report`. The workflow changes quickly, so read each as the state
on that day.

### The CPU goes to agents' own compiles

The CPU sampler's last 72 hours:

- The machine used 10.6 of 18 cores on average and was saturated (90% or more
  busy) in 19% of minutes. It is short of cores in bursts, not on average.
- Commands that agent sessions ran themselves used 60% of the CPU. The fast
  check and slow CI together used 7%.
- Compiling Rust used 42% of the CPU. Running Rust tests used 6%.
- Python, Node, git and shell processes used 19%.

A better choice of tests before a push therefore acts on about 7% of the CPU.
The large pool is the building that sessions do while they work, which no tool
coordinates today.

### Half of a session's time is building, checking and delivering

Sessions that implement tickets spent their minutes like this over 7 days:

- 21% in the model.
- About 17% reading, searching and editing files.
- About 30% in their own builds, tests and Vellum 3D tools, including 5% waiting
  for cores.
- About 13% in `enact push`, the fast check and git.
- About 6% in Enact and ticket commands, including waits for Enact's lock.
- The remaining 13% in waits on background work and many small tools.

Across tickets of every kind, the median took 31.5 minutes of agent time, 45.6
core minutes and $4.37 at API prices. Agent time counts the minutes a session
was active on the ticket. The 36-minute figure further down is wall time, for
implementation tickets only.

### Cold builds are the expensive ones

The log of CPU leases for 3 days shows where compile time goes:

- Of 6,871 `cargo build` runs by agents, 4,982 took under 5 seconds because
  nothing needed compiling.
- 1,090 runs took over 30 seconds, and those carried 87% of the build time.
- More than half of agents' build time (176 of 324 lease core-hours) was in
  worktrees outside the ten reused directories. A worktree at a new path cannot
  reuse an incremental build.

`.enact.toml` records how much that matters. After a one-function change to
`vellum_kernel`, the test build cost 18 CPU-seconds in a tree that had built the
previous state, and 421 to 544 CPU-seconds in a tree at a new path.

### Most of a ticket's lead time is waiting

For 452 implementation tickets closed in 7 days:

| Phase                       | Ticket-hours | Share | Median |
| --------------------------- | ------------ | ----- | ------ |
| Blocked on a dependency     | 1,529        | 56%   | 0 min  |
| Ready, waiting for a worker | 656          | 24%   | 8 min  |
| Being worked                | 551          | 20%   | 36 min |

Most tickets start within minutes. A minority sit in long dependency chains, and
tickets grouped into one session's queue waited five times longer than the rest.

### Two tickets in five are repairs

The checks filed 321 tickets by themselves in 7 days, beside 518 implementation
tickets. That is 38% of the total:

- 97 to repair a failed slow-CI run.
- 96 to repair a failure that a later sweep or nightly run found.
- 57 to delete a check that failed and then passed.
- 49 to cut or speed up checks that ran over a time budget.
- 22 for emergencies, Enact's name for a run that nothing can advance.

Many slow-CI failures were not regressions. They were randomly generated oracle
scenarios (card scenarios replayed in XMage and Forge, two other Magic rules
engines) finding bugs older than the commits under test. Those scenarios are the
best-value checks in the project: 111 real bugs for 26 core-hours in the week.
Each find was treated as a broken build all the same. Slow-CI failures of every
kind held `master` back for 1,728 minutes in the week and spent 2,198
core-minutes on bisection.

The check before a push is valuable: it stopped 128 real defects in 675 pushes
over 3 days, about one push in five. The median push took 146 seconds.

### Orchestration is expensive only because of its context

Enact's orchestrator sessions cost $591 in the week, 7% of all spend:

- They made 6,097 requests, nearly all on Opus 5.5.
- The average request carried 407,802 tokens of context, because the session
  that planned an epic also ran its loop for up to two days.
- $496 of the cost was rereading that context. Output cost $35.

### Two of three machines are unmeasured

Jarvis runs Claude Code sessions, and multivac and cygnus run Codex sessions.
About 285 tickets ran on multivac and cygnus, and the efficiency store holds no
data for them, because moving data between machines is a manual export and
import.

### One rules fix, step by step

Three recent fixes to the rules engine show the same picture at the scale of one
ticket. Each changed a few lines of `vellum_rules`, added a regression test and
landed as one commit. Together they took 108 agent minutes:

| Share | Where it went                                                |
| ----- | ------------------------------------------------------------ |
| 24%   | `enact push`: rebasing, the fast check, pushing              |
| 19%   | The model                                                    |
| 19%   | Reading, searching and editing files                         |
| 21%   | The card tools, the count gate and other `just` commands     |
| 9%    | Enact and ticket commands, 4 points of it waiting for a lock |
| 4%    | Running Rust tests                                           |
| 4%    | Everything else                                              |

What the steps cost:

- Claiming the ticket and creating its worktree took 45 to 110 seconds, as two
  or three commands.
- `cargo test -p vellum_rules`, which runs the new regression test, took 14
  seconds. The agent's own test is cheap.
- One push failed after 99 seconds, the agent reformatted its files, and the
  push that followed took 239. The other two took 445 seconds and 17 minutes.
  The fast check's Rust steps build for the whole workspace, and every crate
  downstream of `vellum_rules` has changed.
- Recording the hand-off and closing took one to three more commands and up to a
  minute each.

Writing the fix is a fifth of the time. Delivering it is a quarter.

## What Ignite must achieve

These are the measures Ignite is built to move, with the starting values above.
The expected values are estimates from those measurements, not promises.

- **Cycle time**, from a ticket's claim to its landing: a median of 36 minutes
  today for implementation tickets, the "being worked" row above. Expected:
  about 26 minutes, the result of the worked example under
  [Two tickets, today and under Ignite](#two-tickets-today-and-under-ignite).
- **Waiting for a worker**: 24% of lead time today. Expected: under 10%, because
  hand-offs follow machine load and every machine draws on one queue.
- **Repair share**, the repair tickets as a share of all tickets: 38% today.
  Expected: under 10%.
- **`master` lag**, the minutes from a landing until `master` reaches it. Today
  `master` is behind `staging` for 1,728 minutes a week. Expected: `master`
  trails a landing by the tip budget plus the gate, about six minutes on an idle
  machine. A tip round runs its best-scored checks for `[tip] billions` (4,600
  billion instructions, about 300 s) before `master` moves, and the rest
  afterwards, so a landing that changes inputs nearly every check reads, such as
  the kernel crate, no longer holds `master` for the whole suite. See
  [Tip verification](#tip-verification).
- **Dispatch cost**: $591 a week today. Expected: under $60.
- **Fleet coverage**: one machine of two measured today. Required: both.

Throughput is the first goal. Test fidelity is a constraint: every check that
runs today still runs somewhere unless its record shows it catches nothing.

## Overview

This section names the parts. Each has its own section below.

- The **daemon** is one long-running Ignite process per machine. It hands out
  cores and build trees, runs every heavy command, and records what each cost.
- The **hub** is the daemon on jarvis. It also holds the shared database
  (tickets, check results, records from every machine) and serves it to the
  other daemons over the Tailscale network.
- A **build tree** is a git worktree at a fixed path that keeps its build
  directories between tickets, so Cargo's incremental builds keep working.
- A **check** is one named verification with declared inputs, such as one Rust
  test, one screenshot or one oracle scenario. A **check family** is a group of
  checks that one command runs, such as all Rust tests.
- The **result cache** remembers each check's outcome under a hash of its
  inputs. A check whose inputs already passed is not run again, in any tree or
  on any machine.
- **Landing** is delivering a ticket's commits to the `staging` ref. The
  **landing gate** is the set of checks that must pass first, on the commit the
  change was written on. A pass is stored as the change's **verdict**, and the
  landing rebases the commits onto the newest commit and pushes them without
  checking again.
- The **tip** is the newest commit on `staging`. **Tip verification** runs the
  checks the gate left out. It runs the build checks first, because code that
  does not compile tells the other checks nothing. Then it moves `master`
  forward once the budgeted checks pass. A landing that broke the build or
  caused a required check to stall `master` can be
  [**reverted**](#a-broken-build-is-reverted). Other failures get regression
  tickets and are fixed forward.
- **Ignite's branches and internal refs**: `staging` and `master` are explicit
  remote branches (`refs/heads/staging` and `refs/heads/master`, tracked as
  `origin/staging` and `origin/master`), and the main checkout keeps local
  `staging` and `master` branches tracking them. Ignite's internal refs — the
  **release ref** that daemons build Ignite from, and the saved work of released
  tickets — live under `refs/ignite/` on the remote (`refs/ignite/release` and
  `refs/ignite/tickets/<ticket>`, set in `ignite.toml`'s `[repository]`).
  Because those live outside `refs/heads/`, GitHub lists only `master` and
  `staging` as branches, while git fetches and pushes the internal refs as it
  does branches (copied to `origin/ignite/release` and so on). A push by hand to
  an internal ref names the full ref:
  `git push origin <commit>:refs/ignite/release`.
- A **worker** is a headless CLI session that implements a ticket. The **pool**
  is a machine's set of workers. A **hand-off** is a reservation used to start a
  worker.

An agent meets all of this through one command, `ignite`.

## The agent's commands

An agent's whole workflow is a handful of verbs. Each prints one compact result
and tells the agent what to do next.

A ticket from claim to landing looks like this:

```text
$ ignite start TQ44S.9.48
ticket   TQ44S.9.48  Vellum 3D: counter names, untap lock
tree     /Users/dthurn/vellum/.worktrees/tree-07  at staging 8c1f2ab
title    ⚒️ [TQ44S.9.48] Counter names, untap lock
files    rust/vellum3d/crates/vellum_scene/src/table/badges.rs  (+4, below)
needs    TQ44S.9.31 landed 2f0c1d9: "badges draw from one record pool"
next     set the title first, then cd to the tree, read the files and edit
```

```text
$ ignite test badges_manual
built    b3d-tests in 41 s (3 crates recompiled)
ran      12 checks: 11 passed, 1 failed
FAIL     b3d-test:vellum_scene::badges_manual::lock_sits_top_left
         tests/all/badges_manual.rs:88  left: 14  right: 12
rerun    ignite test lock_sits_top_left
```

```text
$ ignite check
gate     38 checks: 31 from cache, 7 run, all passed in 52 s
verdict  stored for this tree
```

```text
$ ignite land -m "Named counters draw as rows above the plaque."
verdict  passed for this tree 6 min ago on 8c1f2ab
rebased  onto staging 91d07be without a checkout: 4 commits landed since 8c1f2ab
landed   3a9e4c1 on staging; ticket closed; tree-07 released
title    ✅ [TQ44S.9.48] Counter names, untap lock
next     nothing; wait for your next ticket
```

The verbs an agent uses while working:

- `ignite start <ticket>` claims the ticket, leases a build tree at the
  `staging` tip, starts building it, and prints the ticket with what its
  dependencies left behind. `ignite start "<summary>"` files a ticket first, for
  a session that was given a task and no ticket.

- `ignite test <names>` runs the checks the agent names, in its tree. A name of
  the form `<family>:` selects the whole family. If the family is unknown,
  Ignite shows the available selectors before building or listing anything. Use
  `--all-matches` to search for that text as a substring. Any other name without
  a known `<family>:` prefix is looked up in each family's kept listing for the
  tree's inputs or, when it has none, in the newest listing the machine keeps of
  it, and only the families that match, or that were never listed on the
  machine, are listed. A name that is a file in the tree, alone or before
  `::<test>`, and that matches a family's `names_files` globs counts as naming
  that family, like a prefix: only that family is listed for it, even on a
  machine with no listings. A family whose check names all hold one text
  declares it as `names_hold`. Where no listing of such a family is kept for the
  tree's inputs, a bare word without that text does not list it, so a card's
  name does not build the client to list `client-completion`. A change to one
  card file changes the inputs of most Rust families, and listing them all again
  built every product: `ignite test oust` after a one-line comment change in
  Oust took 39 minutes on 2026-11-19. A name that no listing holds may name a
  check added since, so then every family without a kept listing for the tree's
  inputs is listed too, in two rounds: first the families that are cheap to
  list, then, only when some name still matches no check, those whose listing
  needs a product build. The families left out are named on the `skipped` line
  described below. On 2026-11-24
  `ignite test a_turn_past_small_does_not_narrow`, a test the branch had just
  added to an engine crate, listed all 23 families in 1241 s, most of it waiting
  for the 3D client and the scenario dump to build, to run two tests that the
  Rust family's listing found. A name that no family could hold is refused at
  once with a hint on how checks are named, so a Rust test function name never
  builds every family. An unknown family prefix (`rust-test:vellum_card`) is
  refused before reading any listings, even if other names in the request are
  valid. Use `--all-matches` to search for that text as a substring. When every
  family has a listing on the machine, a name that no listing holds is also
  refused at once if it is a test name or a `::` path to one whose last part no
  tracked or untracked file holds. On 2026-11-25
  `ignite test rust-test:vellum_card` listed every family for 449 s, and
  `the_plain_card_back_is_brown`, which no file held, for 1040 s, before each
  said that no check matches. A name with a declared family's prefix lists just
  that family. If the machine or the current policy excludes it, Ignite reports
  that the family is unavailable before building anything. Use `--all-matches`
  to search for the unavailable name as a substring.

  When no listing says which family holds a name shaped like a Rust test name or
  a `::` path to one, the files of the tree that hold its last part, by their
  text or their path, say which packages could define the test. A `nextest`
  family none of whose packages holds such a file is not listed; one whose
  packages do is listed in the first round, for those packages only when its
  `list` says `{packages}`. The packages a `nextest` family lists are those of
  the workspaces it reaches, narrowed to the ones its `list` selects with `-p`
  or `--package`. On 2026-12-11 `ignite test` of five of Ignite's own tests, in
  a cloud container that had never listed any family, took 1,223 s, 1,218 s of
  it building the client's tests, the game's Rust tests, the client and Ignite's
  platform tests to list their families; the tests ran in 2 s. A test whose name
  no file holds, such as one a macro makes from data, needs its family's prefix
  in that case.

  A name with a `nextest` family's prefix (`rust:*<name>*`) is listed for the
  packages that could hold it, when the family's `list` says `{packages}`. A
  check's name is `<package>::<binary>::<path>::<test>`. A name that spells out
  the package selects it. Any other name is cut at its wildcards and colons, and
  a package can hold it only when each piece is in a name its manifest gives, in
  the path of one of its files with tests, or in the name of a function or
  module such a file defines. A file that another package compiles through a
  `path` counts for both. For a macro that makes test names (`fn $name`), the
  piece must be in the file that defines the macro, in one that calls it, or
  anywhere in a package whose macro passes it the names
  (`other::list!(make_tests)`). The packages are those of the directory the
  family's product is built in, less the product's `exclude`, so products that
  share one Cargo workspace are told apart. The packages of the newest listing's
  own matches are always included. When no package can hold the name by these
  rules, the packages with tests that mention each piece anywhere are listed. Of
  those packages, only the ones changed since the newest listing are built to be
  listed, and the result is not kept. `<family>:` and `<family>:*` list the
  whole family. A prefixed name that no package could hold, such as a test of
  another workspace, a card's name or a package that does not exist, is refused
  before anything is listed or built, unless a check of the newest listing
  matches it. Listing the family whole to refuse it built every test program.
  Before this, a prefixed name listed every package changed since the newest
  listing, which was most of the workspace once a tree moved to a newer base: in
  the 24 hours to 10:30 AM Pacific on 2026-12-23, 176 builds that compiled the
  test programs of eight or more packages took 36 of the 56 core-hours of the
  agents' Rust test builds.

  A name with a family's prefix is looked for in that family alone. When such a
  name matches nothing there, it is refused without listing the families whose
  listing needs a build, unless a name without a prefix still needs them.

  A name that matches no listed check is refused only when every family it
  needed was listed. When a family could not be listed, because its `list`
  failed or a product its `list` needs failed to build, the reply names the
  failure and the names that matched nothing, and exits as a failure. On
  2026-12-01 a compile error in the Rust test build made `ignite test` answer
  `no check matches <name>` within seconds for every Rust test, existing or new,
  and the failed build went unseen. Such a failure in the first round also stops
  the second: the families whose listing needs a product build are not listed,
  and a `deferred` line names them with the prefixed name that lists one at
  once. The agent has to fix the build in any case, and its next `ignite test`
  looks the names up again. On jarvis and multivac between 2026-12-09 and
  2026-12-11, a compile error in the game's Rust tests sent 42 runs on to build
  the client, its test binaries and the scenario dump for names that were Rust
  tests: 61 builds took 16,484 CPU-s, 9.8% of the build CPU of `ignite test`
  there, and no check ran after any of them.

  When every name matched, a `nextest` family found only through its newest
  listing, whose `list` says `{packages}`, is built and listed for the packages
  of the matching tests and the packages the branch changes, and that listing is
  not kept. A name without wildcards that reads as a test's is listed as a
  prefixed name is, above. A glob keeps the changed packages that could hold a
  match or mention its pieces, and leaves out the others. Listing a Rust test
  family builds every test binary it lists: on 2026-11-19 `ignite test fork`
  after a one-line change to a card file recompiled 35 crates (33 s alone, 77 s
  beside other builds) to run one test of one package. A test added in a package
  the branch does not change, whose name matches as well, is left out until the
  family is listed whole.

  A family whose listing needs a product build (its listing is not kept for the
  tree, its `list` needs a product, and it cannot be listed for some packages
  only) is left out when every name it matches also matches a family that is
  cheap to list. A `skipped` line names it, with the prefixed name that runs its
  checks. On 2026-11-19 `ignite test fork`, after a one-line change to the card
  Fork, matched one Rust test and also the recordings of Fork in two families of
  Vellum 3D's interface checks, whose listing needs the client built; it spent
  24 to 55 minutes listing those families before it ran the Rust test. A family
  never listed on the machine whose listing needs a build is likewise listed
  only when some name matched no cheap family.

  Before the checks run, a `matched` line names the families whose checks the
  names matched and the products they build. When bare names matched checks in
  more than one family, a `narrow` line gives, for each family, the
  `ignite test <family>:*<name>*` that selects its matches alone, with the
  products it builds. A bare name builds the products of every family that holds
  a match: in the week to 2026-12-17, local agent runs whose bare names matched
  two or more families spent 17.3 of their 30.1 core-hours outside the family
  that ran the most checks, mostly building Rust and client test binaries.

  The families are listed, and then run, each on a thread of its own, so a
  family whose `list` needs no product is listed while another family's product
  builds, and the products of different families build at once where the
  scheduler grants the cores. Two families that ask for one product share its
  build, which is reported once. A command that took 5 s or more ends with a
  `took` line that splits its time into its stages (opening the tree, finding
  families, listing, running, and `other` for what none of them covers), and a
  `slow` line that names every other step of 5 s or more, such as keying a large
  family's checks or waiting for a build another command started. Its entry
  `listing with no list or build running` is the part of the listing stage that
  no `list` command and no build of this command covers: waiting for cores, for
  a shared resource or for another command in the tree, or keying. Compare it
  with the steps named beside it to find time that nothing measures. On
  2026-11-19 `ignite test fork` after a one-line comment change took 300 s, its
  lines accounted for 130 s, and its three products had built one after another.

- `ignite check` runs what the landing gate would run on the tree as it is. It
  is optional: `ignite land` runs the same gate itself when the tree has no
  verdict. When the gate passes with nothing incomplete, it stores a verdict for
  the tree (see [Processes](#processes)) and says so on a
  `verdict  stored for this tree` line, or `verdict  not stored: <reason>`. Its
  express path stores none. In verdict mode it first refuses a change that mixes
  Ignite's own source with files outside the `[express] paths`, as `ignite land`
  does (see [Landing by verdict](#landing-by-verdict)).

  In a clean ticket tree, if confirmed check failures are the gate's only
  faults, the reply directs the worker to `ignite land` for comparison with the
  staging baseline. The check still reports failure. The landing verdict
  identifies which failures the change must fix.

  A worker can lose its ticket if `ignite check` or `ignite test` stays on one
  reported step for 30 minutes, followed by 15 more minutes without progress. If
  the verb has no reported step, the first limit is 45 minutes from its start.

- `ignite sync` rebases the tree's branch onto the `staging` tip. With
  `[land] keep_base_on_sync`, it keeps the branch's base when no file the branch
  changes has changed on `staging` since that base, so the tree's builds stay
  warm; `ignite sync --rebase` moves the base anyway. `ignite land` always
  rebases onto the tip itself.

- `ignite land` lands the checked commits: it finds the tree's verdict (or runs
  the gate when there is none), rebases the commits onto the tip without a
  checkout, pushes them, records the note for dependent tickets, closes the
  ticket and releases the tree. See [Landing](#landing). The note is the landed
  commits' subjects, one per line; `-m "<note>"` gives an explicit one.
  `ignite land --preflight` lands nothing and says whether a change of the
  pinned compiler is safe to land (see
  [Upgrading the compiler](#upgrading-the-compiler)).

- `ignite run -- <command>` runs any other heavy command with cores from the
  daemon, and records it. A `cargo` on the tree's `PATH` does the same for plain
  `cargo` calls.

  A worker's run normally counts as stuck after 45 minutes. If the worker stays
  idle and the same stall lasts another 15 minutes, Ignite releases the ticket.
  Once the command reports progress, 30 minutes without a change also counts as
  a stall. Ignite reads the last nonblank line of `IGNITE_PROGRESS_FILE` and
  shows its first 120 characters as the current step in `ignite status` and the
  stall message.

  For `--class batch`, a new progress line observed at or after minute 45 clears
  the age warning, even during those 15 minutes. From then on, each changed line
  starts a fresh 30 minutes. Repeating the same line, waiting for admission or
  making progress on another handle leaves the warning in place. The default
  command deadline remains three hours.

  A run with `--hang-limit <time>` (seconds, or with `s`, `m` or `h`) uses that
  deadline instead of the default. The 30-minute progress clock starts
  immediately, even before the first line. Progress never extends a deadline.
  Command prefixes listed in `batch_run` in `ignite.toml` default to a two-hour
  limit, which schedules agent work as batch from the start. For example,
  `ignite run -- just count-gate` gets this limit. An explicit limit takes
  precedence.

- `ignite ticket <verb>` creates, shows, lists, links and comments on tickets.
  `ignite ticket children <epic> --open` lists an epic's unfinished tickets with
  their assignees, blockers and last comments, and `ignite ticket dep list <id>`
  shows what a ticket waits on and what waits on it. `ignite ticket export`
  prints every ticket with its comments and history as JSON lines, and
  `--ancestor <epic>` only those under one epic. If it stops early, it exits
  with an error and says on standard error after which ticket.

- `ignite why <check>` prints a check's record: its cost, its failures, where it
  runs and why. A family name searches only that family. For a substring or
  glob, Ignite searches saved listings and the hub's records before building
  anything. If the check is new, use `ignite why <family>:<check>` to list that
  family. Add `--inputs` to see what the check hashes. Outside a build tree,
  such as in the main checkout, Ignite prints only the hub's record, since the
  inputs, cache and gate's choice depend on the tree.

- `ignite status` and `ignite doctor` print the machine's state and health. If
  `[hub] url` reaches the hub's read-only listener, every write is answered 405;
  the daemon does not retry it, logs one line naming the URL and the fix, and
  logs nothing more about it until a heartbeat succeeds. `doctor` also probes
  the hub's write path with one tokenless `POST` to the heartbeat route: the
  writable hub refuses it with 401, while the read-only public listener
  (`IGNITE_HUB_PUBLIC_LISTEN`) answers 405, and `doctor` then reports a
  `listener` problem naming the URL to point at the writable listener.

- `ignite tell <ticket | session | --all> "<text>"` sends a correction to work
  that is under way. See [Steering work in flight](#steering-work-in-flight).

- `ignite shutdown [--in <duration> | --at <time> | --cancel] [--machine <name>]`
  plans a reboot of a machine so that its work is handed over. See
  [Planned shutdowns](#planned-shutdowns).

- `ignite close -m "<reason>"` closes the ticket without landing anything, for a
  ticket that is obsolete, already done or needs no change to the repository,
  and releases the tree. It refuses while the tree holds commits that the
  integration branch lacks, such as a fix resumed from an earlier worker's saved
  branch, because the close deletes them; `--discard` closes anyway. A commit
  can be missing by ID while its work is there, as when it landed rebased or
  combined with a repair. So the refusal merges the commits into the tip of
  `staging` without touching the tree. When that changes no file, it says to
  finish with `--landed`, which compares again and closes; otherwise it names
  the files that differ or conflict. `--landed` refuses uncommitted files. On
  2026-12-10 a worker closed a regression ticket as "already fixed by" such a
  commit, and the close deleted the only copy of the fix.

- `ignite release -m "<note>"` gives the ticket back unfinished and keeps its
  work. See [Releasing work](#releasing-work).

- `ignite guide <topic>` prints the guidance for one situation. See
  [Guidance for agents](#guidance-for-agents).

`ignite prime` prints the whole workflow in under 60 lines. A worker's first
prompt is one sentence that names `ignite start`, so the role files that every
session reads today are deleted.

### Output rules

Every command follows the same contract, because every tool result is read again
on each later request:

- The first line is the verdict. Failures follow, each with the check's name, a
  file and line, the first lines of its message and the command that reruns it
  alone.
- Default output is at most 40 lines. The full output is in a file whose path is
  printed.
- `--json` prints the same data as one JSON object.
- No command needs polling. A command that would outlive the agent's tool
  timeout returns before it with a handle, a short name for the operation still
  running. `ignite wait <handle>` blocks until it finishes.
  `ignite stop <handle>` ends a running command of the session's own. See
  [Steering work in flight](#steering-work-in-flight).

```text
$ ignite land -m "..."
waiting  gate is queued behind 2 landings (9 minutes so far)
next     ignite wait L-5521
```

- `ignite check`, `ignite test`, `ignite land` and `ignite wait` print each step
  on a `step` line as it starts, and each check on a `failing` line as soon as
  its family confirms the failure (a failure that its rerun confirms, so a check
  that then passes is never shown). The run goes on to the end, because a
  landing compares the whole set of failures with the staging baseline, and the
  final reply and verdict are the same as without these lines. A `waiting` reply
  lists the failures so far and the command that reruns them, so a worker can
  fix a cheap failure while the slowest family still runs.

```text
$ ignite check
step     running 412 checks of rust
failing  clippy:vellum_session
waiting  `ignite check` is still running
step     running 412 checks of rust (14 min) (started 16 min ago)
failing  1 so far: clippy:vellum_session
rerun    ignite test clippy:vellum_session
next     ignite wait C-88
```

- A comment or edit that someone else made to the session's ticket since its
  last command is printed first, as `changed` lines, at most five. This is how a
  correction reaches work that has already started.

```text
$ ignite test badges_manual
changed  comment by derek: Do not wait for verification on another machine.
         Land when the gate passes.
built    b3d-tests in 12 s (1 crate recompiled)
ran      12 checks: all passed
```

Exit codes are the same for every verb:

| Code | Meaning                                               |
| ---- | ----------------------------------------------------- |
| 0    | Success                                               |
| 1    | Usage or configuration error                          |
| 2    | A check failed; the agent can fix it                  |
| 3    | A conflict: a rebase conflict or a lost claim         |
| 4    | The hub or the git remote cannot be reached           |
| 5    | Still running; the output names the handle to wait on |
| 6    | Paused for an emergency; `ignite wait emergency`      |

## Two tickets, today and under Ignite

This section follows two real kinds of ticket through the design, to show where
the time is expected to go. The "today" figures are measured. The figures for
Ignite are estimates.

### A rules-engine fix

The three fixes under [One rules fix, step by step](#one-rules-fix-step-by-step)
averaged 36 minutes each. Step by step:

- **Claiming.** Today: `enact start`, `enact worktree create` and `enact brief`,
  45 to 110 seconds. Under Ignite: one `ignite start`, which returns in seconds
  with the tree already at the tip and its build running.
- **Running the new test.** Today: 14 seconds, and it stays that. Ignite builds
  `vellum_rules`' test binary only.
- **Formatting and lints.** Today one fix lost a 99-second push to a mistake
  that reformatting repaired. Under Ignite the formatters are the first of the
  always set and answer in seconds, in `ignite check` or at the start of
  `ignite land`.
- **Landing.** Today: 4 to 17 minutes per push that succeeded, with the fast
  check building for every crate downstream of `vellum_rules`. Under Ignite the
  landing tree is at the tip, clippy type-checks the workspace incrementally,
  the gate reuses the agent's own results for `vellum_rules` and runs the card
  scripts that have failed on such changes before. The tests of `vellum_session`
  and `vellum_cli` are built once, at the tip. Expected: about a minute.
- **Closing.** Today: a hand-off comment, a sync and a close, one to three
  commands and up to a minute each, plus waits for Enact's lock. Under Ignite:
  nothing, because `ignite land` did it.

The model, the reading and the card tools are untouched, about 60% of the
ticket. The expected ticket is about 26 minutes.

### A Vellum 3D change

One change to Vellum 3D, the native client, took 72 minutes: counter names, a
lock mark and a refusal animation, with new tests and a recording.

| Minutes | Where it went                                                 |
| ------- | ------------------------------------------------------------- |
| 19      | The model                                                     |
| 16      | Editing files                                                 |
| 13      | Rust tests                                                    |
| 13      | Vellum 3D's tools: recording, interface tests, the frame gate |
| 5       | Git and the push                                              |
| 6       | Everything else                                               |

What changes for this ticket:

- **One build serves every tool.** Today each `just b3d` command starts with a
  Cargo run of its own. Those commands asked for CPU leases 3,215 times in 3
  days and waited 14 hours for cores. Under Ignite they name one build product,
  built once per state of the tree.
- **Recordings and interface tests are cached by input.** A recording whose
  inputs the edit did not touch is not replayed, in this tree or at the gate.
- **The tree starts built.** The first test run does not wait for everything
  `staging` changed since the tree was last used.
- **Looking is not shortened.** Reading a drawn tree, a diff or a picture to
  judge the change takes the model's time, which Ignite does not touch.

The expected saving is in the 26 minutes of tests and tools, by perhaps a third,
which makes this ticket about 63 minutes. Tickets like this one gain less than
small fixes do, because more of their time is thought.

## Processes

Ignite is one executable. This section says which processes exist and how they
survive each other's restarts.

- **The client** is the `ignite` command an agent types. It sends the request to
  the machine's daemon over a local socket (a named pipe on Windows), prints the
  reply and exits.
- **The daemon** starts at login on every machine. It keeps its state in a local
  SQLite database, so a restart loses nothing.
- **A supervisor** is a small process, started from the same executable, that
  runs one command. It is the command's parent: it waits for it, collects its
  resource use from the operating system and writes the result to a file. The
  daemon watches supervisors, so it can restart while commands keep running.
- **A verb process** runs one long verb from start to finish:
  `ignite internal verb <handle>`, a hidden subcommand. `land`, `test`, `check`,
  `run`, `rebuild`, `audit` and the internal verbs `idle-job` (one idle job) and
  `tip-round` (one round of tip verification) run in verb processes; every other
  verb runs on a thread of the daemon. The daemon gives the verb its handle and
  records the request in the handle's row in `daemon.db`, then starts the verb
  process from its own executable, `bin/<commit>/ignite`, in the repository's
  main checkout, in a process group of its own (detached and outside the
  daemon's job object on Windows, as supervisors are). The verb process holds
  `verbs/<handle>/lock` in the Ignite home for its whole life, records its
  process ID, its executable's commit and its protocol version in the handle's
  row, runs the verb, writes the reply into the row and exits. Its log is
  `verbs/<handle>/verb.log`. It starts no process itself: it asks the daemon for
  what needs one authority on the machine over the daemon's socket, one
  connection per call (the host protocol, calls named `host-…`): starting a
  supervised command, which includes waiting for cores, making a build product
  current, leasing and freeing a landing tree, and reporting its step and
  whether it may be stopped. Each call carries a request ID, the handle and a
  counter, so a call cut off by a daemon restart is sent again, for up to five
  minutes, and answered as the first attempt would have been. A verb run again
  in a new process counts from 1 again, so a repeated ID is answered with the
  earlier run only when that run ran the same command in the same directory at
  the checkout's current commit, and with the earlier build only when the call
  orders the same build. Otherwise the command or build starts. A verb process
  waits for its own commands through their run directories, as a restarted
  daemon does.
- **The hub** runs on jarvis as a login service of its own, `ignite hub`,
  started from `bin/current`. It serves the shared database over HTTPS on the
  Tailscale network (`IGNITE_HUB_LISTEN`), and a read-only copy for the public
  address (`IGNITE_HUB_PUBLIC_LISTEN`, `[hub] public_url`), and does nothing
  else. The public copy serves the dashboard's pages and, of the API, only the
  change feed their script follows and downloads of build artifacts; every other
  API route answers 404 there. So a daemon restart or crash loop on jarvis never
  takes the hub away from the other machines, and the hub's own restart takes
  well under a second.

How the executable is installed and kept current:

- `ignite install`, run once per machine from a checkout, builds the executable
  with plain Cargo, registers the machine with the hub and sets the daemon to
  start at login. Registering stores a write token in the user's configuration.
  Running `ignite install` again on a registered machine keeps that token, so
  the daemon and the verb processes that hold it go on writing; a client the hub
  refuses with 401 reads the token from the file again and retries once before
  it reports the refusal. The hub accepts only requests that come over the
  Tailscale network with a registered token, apart from the dashboard's ticket
  edits described under [Tickets and the hub](#tickets-and-the-hub).
- Install runs the steps after the build (registering and writing the login
  services) in the executable it just built, so an older `ignite` never writes
  the services its own way. It records the repository's main checkout for the
  daemon, even when run in a linked worktree, and links `~/.local/bin/ignite` to
  the current build when that directory is on `PATH`, or says where to link it.
- On the hub's machine, install also writes the hub's login service,
  `ignite.hub`, which runs `bin/current hub` with the hub's listen addresses.
  Install takes them from its environment, or from the services already
  installed (the hub's, else the daemon's), so running it again keeps them. The
  daemon's service never carries them. A daemon that still has
  `IGNITE_HUB_LISTEN` on a machine without the hub service serves the hub itself
  until install moves it. When the hub cannot be reached, install serves it
  itself for the length of the registration, then stops before the hub's service
  starts.
- After that the daemon runs the executable built from the release ref,
  `repository.release` in `ignite.toml` (`refs/ignite/release` here), or
  `master` when that is unset. When the ref moves and Ignite's own source
  changed, each daemon builds the new executable in a tree of its own and points
  `bin/current` at it, so clients and the hub run it. The daemon restarts into
  it only when the release changes the code the daemon runs — anything under
  `ignite/` except the `ignite_cli` crate, test files (`tests.rs`, `*_tests.rs`,
  files under a `tests` directory), Markdown and the check manifests — or when
  the release's `ignite.toml` parses to different settings from the ones the
  daemon is running with. Comparing parsed settings means a change to comments
  or formatting alone restarts nothing. A release whose `ignite.toml` does not
  parse restarts nothing, keeps the running settings and is reported the same
  way as a failed self-update. A release that changes none of the daemon's code
  and no parsed settings, such as a fix to the client alone, is taken on without
  a restart: the daemon reports it as its version from then on and compares
  later releases with it. A restart that is due waits for a quiet window: until
  no newer release has appeared for `self_update.quiet_seconds` (5) and no newer
  release is still building, but at most `self_update.cap_seconds` (30) from the
  first release it waits with, counted from when its build started. No landing
  holds a restart, whatever the release changes, because each landing finishes
  under the build that started it (see "How a restart is survived"). A running
  dashboard action (see "Dashboard actions") holds any restart up to
  `self_update.action_cap_seconds` (3600) instead, because the restart cuts off
  the action's command. Releases that land one after another therefore cause one
  restart into the newest: a release that lands while another builds is built as
  soon as that build ends, and replaces it as the one to restart into. The
  restart also waits, up to the same cap, until the main checkout holds the
  release: the daemon fast-forwards the checkout's integration branches itself,
  without waiting for the 30-second fast-forward loop, and asks whether the
  commit checked out there contains the release. The new daemon then reads the
  `ignite.toml` that came with the release. On 2026-11-20 a release that changed
  both `[repository]` and the daemon's code restarted every daemon two seconds
  before its checkout was fast-forwarded, so each kept the old names until a
  later release. A checkout with local edits cannot be fast-forwarded, so the
  daemon restarts at the cap on the `ignite.toml` it has. A push in progress
  holds the restart even past the cap. It never waits for running commands or
  verb processes, which survive it. Before it restarts, the daemon answers every
  new request, except the calls of verb processes, with a reply that says it is
  restarting, which the client sends again, and waits up to 30 seconds for the
  verbs running on its own threads, such as a `release`. It does not wait for a
  `start` that only waits for a free tree: the new daemon runs that `start`
  again under its handle, and the rerun claims the tree if one was leased to the
  session meanwhile. Daemons fetch the ref every five minutes, so a fix pushed
  to it by hand (`git push origin <commit>:refs/ignite/release`) deploys too. A
  landing on the machine moves the release ref from a worktree of the main
  checkout, which updates the checkout's copy of the ref. The sender loop runs a
  round every 10 seconds, but it reads that copy every second between rounds and
  starts a round as soon as the ref moves, a release build finishes, or a
  landing names a release candidate (below). Before 2026-11-19 each of those
  waited for the next round, up to 10 s.
- An express landing builds its release before it lands. After its rebase and
  formatting, it points the local ref `refs/ignite/release-candidate` at the
  commit it is about to check. The daemon reads the ref, and when the commit
  follows its own version, changes Ignite's source and no other build runs, it
  builds and stores that commit's executable while the landing runs its express
  commands, without a selftest or a restart. An express landing pushes the
  commit it checked, so when the release ref reaches it the build is already
  stored and only the selftest is left. On 2026-11-19 the release build took 36
  s after each Ignite landing, as long as the landing's express commands. A
  landing that fails or rebases again leaves a stored build nobody restarts
  into; a build already running is never interrupted for a candidate.
- The release build is not run by a loop. When the release ref moves, or the hub
  reports a version this daemon doesn't have, the daemon starts one build on a
  thread of its own in `update/update-tree` with a one-hour hang limit; only one
  runs at a time. The build runs as the daemon's own child process on the
  machine's express reserve, borrowing whatever cores are free when it starts up
  to 12 in all, and logs to `update/build.log`. Before 2026-11-19 it was a
  supervised `agent` command, which waited up to 7.5 minutes for the scheduler's
  cores under load and then compiled on one core. The sender loop never waits
  for it: each round it looks whether the build has finished and shows "building
  release <commit>" as its step meanwhile, and the next heartbeat after it
  finishes restarts the daemon into it, or takes it on without a restart as
  above. A failed build is logged once and not retried until another commit is
  wanted. A daemon that restarts mid-build waits for Cargo's lock before it
  resets the update tree.
- Before the daemon restarts into a new release, the release thread runs the new
  executable's selftest, `bin/<commit>/ignite internal selftest`, the same way
  as the build, on one express core (`update/selftest.log`). It parses
  `ignite.toml` and every check manifest as the daemon does at start and applies
  the build's migrations to a copy of `daemon.db`. `bin/current` points at the
  build only after it passes. A build that fails is added to `bin/rejected`, so
  no daemon updates to it, and is reported once to the justiciar; the daemon
  stays on its own build until the release ref moves.
- A restart on Windows starts the new executable with `IGNITE_RESTART_FROM` set
  to the old daemon's process ID, and the old daemon exits once the new one has
  logged its start in `starts.jsonl`. The new daemon waits up to 30 seconds for
  the old one to free `daemon.lock` and its pipe, instead of exiting because the
  lock is held. Every other start waits 2 seconds for the lock.
- Each database records `min_reader_version`: the lowest schema version a build
  must know to use it. A migration that only creates tables or indexes, or adds
  nullable or defaulted columns, is additive and leaves it alone; any other
  carries a `-- breaking:` line, which raises it, and a test enforces the rule.
  A build opens a database newer than its last migration, applying nothing, when
  its last migration is at least that value, so a rollback to `bin/last-good`
  still starts after a release that added a table or column.
- Landing by verdict has three settings: `[land] mode` (`"strict"`, the default,
  or `"verdict"`, which this repository sets) with `max_base_age_hours` (default
  12; see [Landing](#landing)), and `[revert]` settings `broken_build` (default
  false), `replayed` (default false) and `stall_minutes` (unset by default, see
  [A broken build is reverted](#a-broken-build-is-reverted)). Their defaults
  keep every landing checked on the exact tip. A config that names
  `repository.green` is an error that says the key was removed.
- A setting in `ignite.toml` takes effect when the process that uses it next
  starts and reads the file from the main checkout. `ignite.toml` is not
  Ignite's source, so a change to it builds no release and restarts nothing.
  Every verb process reads it again when it starts (`Base::read`, called from
  `verbproc.rs`), so `[land]` and `[revert]` reach the next `ignite land`,
  `ignite check` and tip round once the daemon has fast-forwarded the main
  checkout to the change, which it does every 30 seconds while the checkout has
  no local edits. The daemon reads it only when it starts, and it alone uses
  resource definitions for its scheduler's limits and the refs the main checkout
  fast-forwards. Those take effect at the daemon's next restart, which the next
  release that changes the daemon's code brings about. That restart waits until
  the main checkout holds the release (see [Processes](#processes)), so a
  release that changes `ignite.toml` and the daemon's code together restarts the
  daemon onto the new file. Nothing reloads the daemon's copy. A verb process
  and its daemon can therefore disagree for a while about those settings.
- A verdict is keyed by the tree ID of every file in the ticket tree, committed
  or not, the merge base of the tree's `HEAD` with the tip as the checkout last
  fetched it, and `verdict_settings`, a digest of the `[gate]` section that
  holds nothing about Ignite's own release, which changes hundreds of times a
  day. The hub stores and looks up verdicts (`POST /verdicts/store`, which needs
  a registered machine's token, and `POST /verdicts/lookup`, which replies with
  the verdict or `null`) in its `verdicts` table. `ignite check` stores a
  verdict whenever its gate passes with nothing incomplete, at the hub and in
  the daemon's local `verdicts` table, and `verdicts::find` looks one up at the
  hub first and then in that table, so a landing works while the hub cannot be
  reached. Committing a tree's edits unchanged keeps its verdict, because the
  tree ID stays the same. The hub and the daemon each delete verdicts that
  passed more than 30 days ago. The gate's scope is the change's own files: the
  paths that differ between the merge base and the tree, so files landed on the
  tip since the tree started are not counted.
- Git rebases and reverts in its object database, with no working tree, for
  landing by verdict and for a tip round's revert. `Git::replay` rebases a
  branch's commits onto the tip one by one with `git merge-tree --write-tree`
  against each commit's own parent and `git commit-tree`, keeping each commit's
  author, author date and message, dropping a commit whose change the tip
  already has and leaving out merge commits, as `git rebase` does. Every `git`
  command of Ignite runs with `merge.directoryRenames=true`, and Ignite sets
  that in the configuration of the build trees too, so a file that one side
  added to a folder moves with the folder when the other side renamed it. With
  Git's default each such file is a conflict. `Git::revert` makes one commit on
  the tip, written as `ignite <ignite@localhost>`, that undoes a list of
  commits, newest first. A conflict in either returns the conflicting files.
  Neither changes any working tree, index or ref, so a ticket tree keeps the
  build `ignite check` made. Both need git 2.40 (`merge-tree --merge-base`) and
  fail naming the version found on an older one. `git merge-tree` runs the merge
  drivers that `.gitattributes` names, so a file that a driver can merge is no
  conflict in a landing. That matters because a worker resolves a conflict by
  rebasing its tree, which then builds everything below the moved base again.
  This repository's drivers are listed in
  `tools/src/vellum_tools/merge_drivers.py`. The one for the Rust files under
  `engine/crates/` keeps both of two additions at one place. In four landings
  read on December 24, 2026, 23 of the 31 moves of the base followed a conflict,
  and more than half of those conflicts were such additions. The replay's
  recheck judges a file merged this way as it judges any file that both sides
  changed. `Git::merge_base`, `committed_at` (the committer date) and `tree_id`
  (the tree ID of every file on disk, committed or not) go with them.
- A landing that changed Ignite's own source moves the release ref to the landed
  commit once `repository.release_family` (the `ignite` family) has passed on
  it, or the express commands have (see [Express landings](#express-landings)).
  A fix to Ignite therefore reaches every machine minutes after it lands,
  without waiting for tip verification of everything else, which an Ignite bug
  can itself be blocking.
- The check manifests (`repository.checks`, `ignite/checks/`) are not Ignite's
  source, although they lie under `ignite/`: no executable compiles them. A
  landing that changes only them judges no release, so the release ref stays
  where it is and no daemon builds or restarts. Every command reads the families
  and products it lists, builds and runs from the tree it runs in: the ticket
  tree's working directory for `ignite test` and `ignite check`, the rebased
  commit in the landing tree for a landing's gate, and the tip's tree for a tip
  round. The build manager reads each product from the tree it builds in. A
  change to a family or product therefore takes effect in the tree that makes
  it, before it lands, and never runs against sources it does not match. The
  daemon keeps its own copy for what has no tree (which directories a tree reset
  keeps, what is prebuilt and the exploration families its idle loop chooses
  from), and reads it again each time it fast-forwards the main checkout. Before
  2026-11-19 every manifest edit moved the release and restarted every daemon,
  which ended the verbs running on them.
- Whether the release moves is decided before the push. The gate's outcomes
  count when it ran every check of the release family; checks of other families
  that it left to tip verification do not matter. Otherwise the landing runs the
  whole family in the gate's tree before it takes the lease, building any
  product the family needs that the tree has never built, and a passing run
  counts with the gate's checks. A failing run does not refuse the landing; the
  release stays where it is and the `release` line says why. After the push the
  ticket closes and its tree is released first, and the only work left before
  the reply is the push to the release ref. On 2026-11-18 two landings each
  spent 80 to 135 seconds after their push building and running the `ignite`
  family, with their ticket trees still leased: one because its gate had left
  unrelated checks to tip verification, the other because its gate had not
  listed the family for lack of a built product.
- A release survives a rebase. A commit pushed to the release ref by hand is
  rebased when its ticket lands, so the release ref then holds a commit that the
  landed one does not contain. The landing moves the release ref over it anyway,
  with `--force-with-lease` against the commit it read there, when the landed
  commit holds that commit's changes to Ignite's source: some commit of the
  landed history has the same `ignite/` tree, or every commit that changed
  `ignite/` has an equivalent patch there (as `git cherry` compares them). A
  daemon that runs a commit the release ref does not contain uses the same test
  before it calls itself ahead of the release: it builds the release if the
  release holds its changes, and counts as running the release when the two
  `ignite/` trees match. On 2026-11-18 each of three hand pushes followed by a
  rebased landing left every daemon refusing new releases until someone moved
  the ref by hand and ran `ignite install`.
- A cloud container's Git identity may push `staging` but not the release ref,
  so a cloud landing's own push to it is refused. A landing whose release
  verdict passed names the landed commit in its `Landed` message, and the hub
  keeps a cloud landing's commit in the ticket's `release_pending` metadata, in
  the same transaction that records the landing. Each fleet daemon's main loop
  asks for that queue (`POST /releases/pending`) every 30 seconds and publishes
  each commit, oldest landing first, by the rules above: no push when the
  release ref already holds it, a refusal when it is no longer on `staging` or
  the release ref holds a newer commit whose changes it lacks, and another try
  next turn when the push fails. It reports each settled commit
  (`POST /releases/settled`), and the hub drops the key and comments on the
  ticket. A failed verdict sends no commit, and a fleet landing moves the
  release itself, so neither is queued. On 2026-12-04 and 2026-12-05 two cloud
  landings were refused with HTTP 403, and daemons ran the old release until a
  fleet landing of Ignite's source moved the ref past them.
- Upkeep compares the release ref with every landing of the last day that
  changed Ignite's released source and is on `staging`. When the ref still lacks
  one 30 minutes after it landed, upkeep files one `needs:fleet` ticket
  (category `release-lag`) that lists each such landing, says whether it was a
  cloud landing and whether its commit is still queued, and adds a newer one as
  a sighting. On 2026-12-13 a cloud landing of a fix to the hub's verification
  filing queued no release, and the hub ran without the fix for two hours, in
  which the problem it fixed came back. No cloud landing of Ignite's source had
  queued its release since 2026-12-11, and nothing reported it.
- Each build is stored under its commit, so a new executable never replaces a
  file that is running. Supervisors and verb processes finish under the version
  that started them, except a landing recalled by
  `self_update.recall_landings_before` (see "How a restart is survived");
  `ignite status` names the commit each running verb runs under, such as
  `L-6 land under 87631b5 …`.
- The hub updates first. Before the daemon on jarvis restarts into a release, or
  takes it on without a restart, it moves the hub onto it, and the hub reports
  that version in every heartbeat reply. A release that changes the hub's code
  kickstarts the hub's service, which comes back on the new `bin/current`. Any
  other release leaves the hub running: the daemon writes the release's commit
  to `adopted-version` in the hub's directory, and the hub's next upkeep pass,
  within about a minute, reports it. The hub's code is everything under
  `ignite/` that the daemon also counts, except the daemon's and the client's
  source, but including `main.rs` and `main/loops.rs`, which start the hub. A
  daemon whose version differs from the hub's builds or finds the hub's version
  and restarts into it at once. On jarvis a hub that reports another build than
  the daemon (a failed restart, a rollback, a release it did not take on) is
  moved again, at most every five minutes, and kickstarted the second time,
  rather than followed. Daemons retry refused connections and 502, 503 and 504
  answers from the hub for 15 seconds, so a hub restart is invisible to them.
- Each record names the Ignite commit that produced it.
- `ignite status` has a `release` section: the release ref's tip, the build this
  daemon runs and what it is doing about the difference (waiting for its next
  check of the ref, with when that is due; building; self-testing; restarting,
  with when the quiet window ends and the latest the restart can wait; failed to
  build; or rolled back, with the reason from `bin/rollbacks.log`), then the
  hub's version and each machine's, which the hub reports at
  `GET /machines/versions`.
- When `ignite land` moves the release ref, its `next` line names
  `ignite wait deploy-<commit>`. That wait asks the daemon to fetch the release
  ref at its next round instead of at its five-minute check, for a release that
  moved on another machine. It then waits until this daemon, the hub and every
  machine the hub heard from in the last ten minutes run the commit or a later
  one (exit 0), or the commit was rolled back, failed its selftest or failed to
  build on this machine (exit 2, with the reason). A wait that ends first exits
  5, or 4 when the hub cannot be reached. The wait keeps no state, so a client
  cut off by the daemon restarting into the release sends it again. A rollback
  on another machine shows only as that machine staying behind.

How a restart is survived:

- Every command runs under its own supervisor, and every long verb in its own
  verb process, and both outlive the daemon.
- Every verb that does work gets its handle, with the request that started it,
  before it begins. The client is told the handle first.
- The restarted daemon looks at each handle that was running. When
  `verbs/<handle>/lock` is held, the verb process is alive: the daemon lists it
  at once for `ignite status`, `ignite wait` and `ignite stop`, and the process
  goes on with the new daemon at its next call. Nothing is run again. When the
  lock is free and the row holds a reply, the process finished while no daemon
  ran, and whoever waits gets the reply. When the lock is free and the row has
  no reply, the process died (a crash, a kill, a reboot), and only then does the
  daemon run the verb itself, as below. A verb process that dies while the
  daemon runs is noticed within a second and treated the same way, after the
  daemon ends the commands it left.
- A landing whose verb process is alive finishes under the build that started
  it, as a `check` or `test` does, even when the release changed the landing
  code (the daemon's `land` module). It keeps its cores, its place in the queue
  for the lease and what its gate has done. Until 2026-12-23 a daemon that
  restarted into other landing code stopped every landing that had not begun its
  push and ran it again from the start. On that day nine landings lost 8.1 hours
  to it, and seven restarts first waited 3,390 to 3,580 seconds for landings to
  end.
- When a release fixes a landing bug that does harm, such as a push of the wrong
  commit or a wait that never ends, `self_update.recall_landings_before` in
  `ignite.toml` stops the landings that still run without the fix. Its value is
  the commit on the integration branch that fixed the bug, so it is set in a
  second landing, after the fix has landed, and removed once no landing runs
  under an older build. Each restarted daemon compares it with the build of each
  live landing. It stops a landing whose build does not contain that commit, as
  `ignite stop` would, and runs it again under its own build. It leaves alone a
  landing whose build contains the commit, a landing whose push has begun, since
  a push cut short may or may not have reached the remote, and every landing
  when the setting is absent, when Git does not know one of the two commits, or
  when the daemon's own build lacks the fix, since a run again would lack it
  too. A landing whose gate runs is asked to stop once the gate has ended. On
  2026-11-18 six landings went on waiting for the express lane under a broken
  daemon after the fix had reached every machine, until each session stopped its
  landing and landed again by hand; this setting is for such a day.
- A recalled landing gives back its cores, lease and tree, and once its process
  has ended the daemon runs it again under the same handle, with the same
  request, so the same note and session. The run again starts in a new verb
  process, as does the run of any verb whose process died while no daemon ran,
  so it outlives the next restart too. A verb process that dies while the daemon
  runs is run again on a thread of the daemon instead, so a process that dies at
  once cannot start another forever. A landing that agreed to stop and is still
  running 60 seconds later has its verb process ended, as `ignite stop` ends
  one. The stopped reply never reaches the session: its `ignite wait` keeps
  waiting and gets the new run's reply, and a wait that ends first starts with a
  line such as
  `restart  L-128 was restarted under ignite eda21bd: ignite 87631b5, which it ran under, lacks the fix 1c02b7e`.
- A landing that runs again, whether it was recalled or its verb process died,
  goes on from the last gate it finished. Each gate that passes is saved in
  `progress/<ticket>.json` beside the landing records, with the landing's
  handle, the commit and base it judged, the gate's settings and the ticket's
  switched-off checks and open regressions. The run again uses the saved gate
  only when all of these are unchanged; otherwise it gates as any landing does.
  Its reply then has the line
  `resumed  from the gate that an earlier run of this landing passed, without running it again`.
  This matters most for a ticket that a tip round reverted or that holds
  switched-off checks: a stored verdict does not say which checks passed, so it
  cannot serve such a landing, and the whole gate ran again.
- The machine's database and the files of the landing records are read by
  daemons and verb processes of different builds at the same time, so they
  follow the host protocol's rule: a change adds a field with a default, or a
  column or table, and an older build ignores what it does not know.
- A tip round also finishes under the build that started it, whatever the
  release changed, and a restart does not wait for one. A hung tip round is
  ended when it makes no progress for 20 minutes, under any build. The daemon
  asks for a justiciar over its tip loop only after three hours with neither a
  finished round nor progress in one, because a sweep at a new `master` can run
  for longer. Until 2026-12-10 a release that changed the tip code stopped the
  round, and the tip loop started another, at times at the same commit, where it
  built the same products again: 1.77 core-hours on one machine in one night.
- For a verb that ran on the previous daemon's threads, or whose verb process
  died, the daemon runs `test`, `check`, `land` and a waiting `start` again
  under the same handle. Finished checks come from the result cache. Each
  command still running is taken over from its supervisor, found by the handle
  in its `spec.json`, instead of being started again, and the files it writes
  through its environment, such as a check's results file, are handed to the
  rerun. So results are stored once, and trees, cores and leases are given back
  as the old daemon would have. A landing finds where it got to from its record
  on disk.
- Any other verb cut off by a restart ends its handle `incomplete`, with the
  reason.
- A landing tree records the handle of the landing that leased it. A restarted
  daemon keeps a landing tree whose landing still runs in its verb process, or
  that it runs again, with the commands running in it. The rerun gets the same
  tree back, untouched if it is still at the commit the landing asks for and
  reset otherwise. Every other landing tree, and every tree left being prebuilt
  or reset, is reset at start and its commands are ended. Each command of a verb
  with a handle records its checkout's commit as `IGNITE_TREE_COMMIT`; a
  previous command is taken over only while the checkout is still at that
  commit.
- The daemon serves its socket right after it takes the machine's lock, before
  it reads its configuration, takes over runs or builds its parts. A request
  that arrives meanwhile waits until the daemon is ready and is then answered;
  `status` and `doctor` answer at once that it is starting. Trees left being
  prebuilt, reset or landed without a live lease holder are marked `resetting`
  before the socket is served and are reset by a background thread afterwards; a
  lease that needs one waits for it.
- The daemon's loops start their round over, except fleet metrics, whose first
  round waits until ten minutes have passed since the last ingest.
- A client whose connection drops after it was told the handle waits on it as
  `ignite wait` does, for up to five minutes, prints the verb's steps as they
  start, as the first request did, and prints the reply as if nothing had
  happened. A read cut off earlier is sent again. Other work answers that its
  outcome is unknown and to check `ignite status`. A refused connection, or a
  missing socket or pipe while a process holds `daemon.lock` or a start was
  logged in the last minute, means a daemon that is starting, and is retried for
  five minutes.

How a broken build or a crash is survived:

- A panic in any of the daemon's loops writes a crash record to the Ignite
  home's `crash` folder and ends the process, so that the login service starts
  it again. A loop that died while the process lived on would stop that part of
  Ignite without anyone noticing. A panic in a verb fails only that verb, and
  leaves a crash record too.
- A daemon that has run for ten minutes marks its build last-good
  (`bin/last-good`). A build that starts three times in five minutes is rolled
  back to the last-good build and is never installed again. A new release is on
  trial (`bin/trial`) until it has run for a minute: if it starts again within
  five minutes of a start that never reached that minute, it goes back to the
  release before it and is never installed again either.
- Both guards count only runs that crashed or hung. A daemon that is asked to
  stop, by `SIGTERM` (`launchctl kickstart -k`, `bootout`, an install) or by
  restarting itself into another build, records a clean stop on its line in
  `starts.jsonl` and in `bin/trial` before it ends, and that run is not counted,
  so restarting the daemon by hand or in a drill never rolls it back. A run that
  ends with no record still counts, as does one the monitor kickstarts because
  it stopped answering: the monitor marks that run hung first. On Windows,
  stopping the scheduled task ends the process with no chance to record
  anything, so such a stop still counts as a crash. `ignite install` starts a
  fresh trial for the build it installs.
- A clean stop also records its `reason` on the run's line in `starts.jsonl`:
  the release the daemon restarted into and the daemon files that release
  changed, with how long the restart waited after the first of them; a drill; or
  `SIGTERM`. A run's line lists in `adopted` the releases it took on without
  restarting. Together they let a postmortem count the restarts releases caused
  and the ones they avoided.
- `ignite install` also installs a monitor, a second login service that runs
  `ignite monitor` from the last-good build every two minutes. It restarts a
  daemon that does not answer, rolls back a build that crash-loops, and when
  neither helps for 15 minutes, writes `justiciar-needed.json` in the Ignite
  home and posts a notification. It asks the daemon with an `alive` request,
  which the daemon answers at once without asking the hub or git, so a slow hub
  never makes a working daemon look hung; `ignite status` asks the hub and can
  take far longer than the probe's 5 seconds. On the hub's machine it also
  kickstarts a hub that has not answered an HTTP request in two runs in a row.
  The monitor has no agent logic of its own, and its only hub call is the report
  of a stuck trees drive, below. A run gives up after 100 seconds, because the
  login service starts no new run while one is still running, and the
  notification's helper process runs without the monitor waiting for it. A
  restart ends every daemon in `starts.jsonl` that did not stop on purpose, not
  only the newest, so a hung daemon cannot keep `daemon.lock` through later
  restarts.
- Each monitor run also probes every trees root the daemon uses, which the
  daemon records in `trees-roots.json` in the Ignite home after each heartbeat.
  The probe is a child process, `ignite internal probe-storage`, that reads the
  root's metadata and lists the root and its first entry. A read that fails
  counts as an answer; a probe still running after 20 seconds means the drive is
  stuck. The monitor never reads the drive itself, because a process blocked on
  a stuck drive cannot exit, and the login service starts no new monitor while
  one runs. A stuck probe keeps holding its lock file under `monitor/` in the
  Ignite home, so later runs count the root as stuck without starting another.
- While a trees root is stuck, the monitor neither kickstarts the daemon nor
  rolls back its build, since a new daemon would block on the drive too. It
  writes `justiciar-needed.json` at once with a reason that names the root and
  says the machine needs a restart, notifies, and repeats both hourly. It also
  posts `POST /machines/storage-stuck` to the hub, which files the machine's P0
  "has stopped reporting" ticket at once, naming the drive as the cause, rather
  than after half an hour of silence. The headless justiciar's prompt carries
  the same reason. Once the drive answers again, the daemon's own failures count
  from that run.
- A machine's entry in `ignite.toml` can let the monitor restart it:
  `[machine.<name>] stuck_storage_reboot_after_s` is how long a root may stay
  stuck before the monitor restarts the machine (`shutdown /r /f /t 0` on
  Windows, `shutdown -r now` on macOS, which needs the right to run `shutdown`
  as the superuser). Unset, the monitor never restarts it. It restarts a machine
  at most once in 6 hours for this reason, and records each attempt in
  `monitor.json`. A graceful restart can hang on the stuck drive itself, so
  `stuck_storage_force_command` names a program and its arguments that the
  monitor runs if the machine has not started again 10 minutes after the
  restart.
- The force command is the operator's to install, since forcing a restart needs
  administrator rights. On Windows, create a scheduled task that runs as SYSTEM
  with the highest privileges, for example `ignite.force-restart` running
  `shutdown /r /f /t 0`, and let the user run it on demand
  (`schtasks /Create /TN ignite.force-restart /RU SYSTEM /RL HIGHEST /SC ONCE /ST 00:00 /TR "shutdown /r /f /t 0"`,
  then grant the user read and execute rights on the task). Then set
  `stuck_storage_force_command = ["schtasks", "/Run", "/TN", "ignite.force-restart"]`.
  On macOS, allow the user to run `/sbin/reboot` without a password in `sudoers`
  and name `["sudo", "-n", "/sbin/reboot", "-q"]`, which restarts without
  waiting for processes to exit.
- The daemon reports each crash record, and a loop that keeps failing, to the
  hub as a justiciar report. See [The justiciar](#the-justiciar).

How a command knows who is asking:

- The client reads the session's ID from `IGNITE_SESSION` when that is set, else
  from the environment the desktop apps give their sessions, else from
  `CLAUDE_CODE_SESSION_ID`, which names a Claude Code session started in a
  terminal, as on Linux, where the desktop app does not run.
- The tree is the build tree that holds the working directory.

A removed tree, a finished ticket or an expired lease ends every process that
was started in that tree. `ignite release` and `ignite close` first stop every
verb running from the tree, verb processes included, and wait for each process
to exit.

## Build trees

A build tree stays at a fixed path across leases because rustc ignores
incremental caches built at another path. On a one-function kernel edit, a new
directory took 421 to 544 CPU-seconds to build the tests. A tree that had built
the previous state took 18. Each tree keeps its own build directories, and a
lease can start from a copy of another tree's build.

Ignite manages two kinds of trees:

- A **ticket tree** is leased to one ticket from `ignite start` until its
  landing or release.
- A **landing tree** stays at the tip. Tip verification builds in it, and so
  does a landing when commits landed since the branch's base, so each builds
  only what one change added. A ticket tree last built whatever the tip was when
  its ticket started, often 20 to 30 commits earlier. When nothing landed since
  the base and the ticket tree's recorded build is the base or the branch's
  head, the landing gates in the ticket tree instead: the rebase changed
  nothing, so that tree already holds the branch's own build at the tip, and a
  landing tree would only build it again. A ticket tree's recorded build is the
  commit of its newest build, and is not moved by a rebase that builds nothing:
  an earlier `ignite land` that failed in a landing tree, `ignite sync`, or a
  conflict resolved by hand. Such a tree is measured against the free landing
  trees as below. A landing tree is freed with the commit its last gate ran at
  recorded as its build, even when the landing failed, so the retry finds the
  landing tree that built the rebased commit. It also gates in the ticket tree
  when that leaves less to build than every free landing tree: first fewer of
  the build directories the change's files want are missing, then fewer files
  that lie beside them differ between the tree's build and the rebased commit. A
  one-card change rebased over commits to another Cargo workspace has nothing to
  rebuild in its ticket tree, and its card crate's dependents to rebuild in a
  landing tree. That holds because a rebase writes the branch's own files again
  even where their content ends up as it was, and Ignite gives each such file
  back the modification time it had, so Cargo rebuilds only what reads the files
  that the landed commits changed. Git's index is refreshed with those times,
  because a later forced checkout writes again every file whose time differs
  from the index.
- Idle work (exploration, cache audits and rebuild counts) also borrows a
  landing tree, but only while another landing tree stays free. Nothing stops
  idle work for a tree, and a rebuild count can hold one for a long build, so a
  landing or tip verification that arrives meanwhile still finds a tree. A
  machine with one landing tree runs no idle work that needs a tree.
- A landing tree that no lease holds can still have a process working in it,
  which keeps it from being leased. When nothing owns such a process, the next
  lease ends it and takes the tree. A process is owned, and never ended, while a
  step runs in the tree, while a command holds the tree's lock, or while the
  process descends from the daemon, from a verb whose handle is running or from
  an `ignite` process outside the tree. On December 23, 2026 two processes left
  by a killed test kept one of a machine's two landing trees unused for three
  hours, and nobody could see why.
- The idle loop in the daemon decides whether idle work may run and which job is
  next; the job itself runs as the internal verb `idle-job` in a verb process
  with a handle, so a restart of the daemon does not cut it. The job's landing
  tree is leased through the daemon (`host-lease-landing` with `keep_free = 1`),
  owned by the job's handle. The daemon records the handle in `idle-job.handle`
  beside `idle.json`, and a restarted daemon's idle loop that finds a running
  handle there waits for it and starts no second job. When a higher class needs
  the cores, the scheduler still ends the job's commands from the daemon's side;
  the job fails, its process exits, and the job runs again later from
  `idle.json`. The processes that share `idle.json` (the daemon, the job,
  `ignite rebuild`, `ignite audit`) read it again under a file lock before every
  change, and a job holds a second file lock for its whole run, so no two of
  them edit one tree at once. Keeping a free tree built at the tip stays in the
  daemon.

The daemon derives the landing-tree count from the machine's physical cores (see
[Derived capacity](#derived-capacity)).

### Tree roots and volumes

Each machine uses its Fleet `trees_root`, or the main checkout's
`repository.trees` directory when the setting is unset. A root change takes
effect when the daemon receives the new settings. New ticket and landing trees
are created under that root. A tree under a previous root keeps its path until
its lease ends, then the tree maintenance loop retires it. The first build at
the new path is cold or seeded from a tree already there.

On a Mac, run `ignite trees volume --size-gb <n>` on the machine that will use
the volume. It creates `VellumTrees` in the APFS container that holds the
checkout, with equal reserve and quota in decimal GB, then sets `trees_root` to
the mounted volume's `trees` directory. It enables ownership, writes
`.fseventsd/no_log` and `.metadata_never_index`, and excludes the volume from
Time Machine. If a step needs administrator privileges, the command prints the
corresponding `sudo` command. It reuses an existing volume of the same name and
size when run again.

APFS sets a volume's reserve and quota at creation. The macOS `diskutil`
interface exposes those options on `apfs addVolume`, and `apfs resizeContainer`
sizes the container.
[Apple's Disk Utility guide](https://support.apple.com/guide/disk-utility/dskua9e6a110/mac)
also exposes reserve and quota when adding a volume. To resize a tree volume,
create a volume with the new size and let Ignite move to its new root as leases
end.

`ignite trees volume --state --size-gb <n>` prepares `VellumState` with the same
volume settings. It prints the shell commands to stop the Ignite services, move
the state directory and leave a symbolic link at its original path. Run them
when the machine can stop running Ignite. On Windows, set `trees_root` and
`tree_space_gb` by hand in Fleet or with `ignite fleet machine`.

`ignite doctor` warns when the tree volume on a Mac holds other files. It also
lists Cargo `target` directories in registered worktrees outside the current
tree root and the main checkout. It reports as a problem each registered
worktree whose `.git` file no longer leads into the main checkout's `.git`
directory. Moving the main checkout, as a project rename does, leaves every
worktree outside it pointing at the old path, and `git worktree repair <tree>`
run in the moved checkout fixes each one.

A disposable APFS image was remounted with `.fseventsd/no_log` in place. A live
FSEvents stream reported a source edit in a git worktree on the image, and its
Cargo build passed. The `fseventsd` footprint was 6,684,672 bytes before that
build and 6,668,288 bytes after it.

Rules for trees:

- Ignite builds in its managed worktrees. When no ticket tree is free, the lease
  creates the next available `tree-NN`. The machine can keep up to twice its
  logical core count plus four ticket trees. At that ceiling, `ignite start`
  waits for a tree to become free. The daemon advertises existing free trees
  plus room for new ones to the hub. `ignite doctor` counts the trees present.
- `ignite start` leases a free tree and checks out a branch at the `staging`
  tip, which holds every landing, including those of the ticket's dependencies.
  The brief's `tree` line says `at staging <commit>`. The tip may not compile
  until a tip round finds the break and the
  [`[revert] broken_build`](#a-broken-build-is-reverted) revert removes the
  landing that caused it. For a ticket expected to compile Rust, it starts the
  usual builds at once, and the agent reads the ticket while the tree builds.
- The choice of tree follows the ticket. A ticket expected to compile Rust gets
  the free tree that holds the build directories beside the files the ticket
  names (`rust/vellum3d/target` for a file under `rust/vellum3d/`), and among
  those the one whose last build is nearest the tip. Any other ticket gets the
  free tree with the oldest build, so that it does not take a prebuilt tree from
  a ticket that needs one. See
  [Light and heavy tickets](#light-and-heavy-tickets).
- A ticket expected to compile starts from a copy of the Cargo target
  directories of the tree whose copy would leave the least to compile at the
  tip, when that is less than the leased tree's own build would leave. Donors
  are compared first by how many products they never built that another tree
  holds (each would be a cold build in the copy), then by how many files differ
  between their build and the tip, then by commit distance. A leased tree's
  build is taken to match its checked-out commit and its uncommitted files,
  since its ticket builds its own edits. Ranking by commit distance alone chose
  donors whose copies rebuilt most of the workspace: 85 crates for Vellum 3D and
  98 for clippy after a one-card change, because the donor had never built
  clippy or had edits of its own that its recorded commit did not show. The
  seeded tree then counts as holding the donor's products, so it can be a donor
  in turn, but its next build of each still runs Cargo, which finds the copied
  units current. The donor is a free tree or a leased ticket tree, and Cargo's
  own lock files are held while it is copied, so no build writes it meanwhile.
  On macOS each file is an APFS clone, so the copy takes a few seconds and
  almost no disk. On Windows a copy is a clone only on a volume that counts
  block references (ReFS, as on a Dev Drive), where `CopyFile` clones from
  Windows 11 24H2: a 984 MB copy on cygnus took 23 MB of free space. Anywhere
  else nothing is copied. Cargo judges a unit by the modification times of the
  files it read and by a few absolute paths. So every file of the leased tree
  whose content is the donor's takes the donor file's time, every other file is
  touched, and the donor's paths in Cargo's dependency files and build-script
  output are rewritten. So are those of a target directory nested in another,
  which Cargo marks with `CACHEDIR.TAG`: a check that builds in its own
  directory inside a product's output keeps its cross-compiled units three
  levels down, and before 2026-12-17 a seed left the donor's paths there. The
  build scripts then read the donor's files, which changed as the donor checked
  out other commits, so Vellum's phone-target clippy took about 110 CPU seconds
  per run in a seeded tree instead of about 10. The leased tree's own target
  directories are replaced, not merged, so that none of its older units looks
  current. A target directory belongs to the workspace whose root manifest is
  the nearest one above it with a `[workspace]` table, which can be above the
  directory's parent: Vellum's one workspace has its root manifest at the
  repository root, while `engine/.cargo/config.toml` and
  `client/.cargo/config.toml` keep each side's binaries in `engine/target` and
  `client/target` and their compiled units in the shared build directory
  `target/` (Cargo's `build.build-dir`). Nextest products list `target` first in
  `outputs` so Ignite can observe the dependency files and build script outputs
  that Cargo writes there. A Cargo workspace that declares path dependencies
  outside its own root is an exception: Cargo hashes external path dependencies
  by their full filesystem path rather than relative to the workspace root, so
  every external dependency and every workspace crate that depends on it gets a
  different metadata hash in each worktree. Seeding such a target directory into
  a fresh tree still saves compiling registry crates, whose paths live under
  `CARGO_HOME`, but overwriting a tree that already holds its own build of that
  workspace destroys its path-hashed units and leaves the donor's unusable
  artifacts behind. Once a tree holds a target directory for such a workspace,
  seeding skips replacing its existing target directories and only copies target
  directories the tree is missing (updating modification times only inside the
  copied directories' workspaces). Measured with two trees 14 commits apart, the
  `cli`, test-binary and release fuzz-test builds took 5.4, 6.3 and 0.2 CPU-s
  after the copy, against medians of 947, 1,070 and 1,390 CPU-s for a cold
  build.
- The copy runs after `ignite start` has replied, on the thread that then
  prebuilds the tree. Under load a copy took up to 141 s, and the session could
  do nothing while `ignite start` waited for it. Every build in the tree waits
  for the copy, because the copy deletes and replaces the target directories,
  and `ignite status` shows the wait as "waiting for tree-06's build directories
  to be copied from tree-03". A release of the tree also waits for it. A file
  the session edits during the copy keeps its own modification time, so the
  units that read it are rebuilt. The daemon's log line for each copy names the
  donor, the commit its build is taken to match, how many commits and files that
  is behind the tip, the products the donor never built, and how long the copy
  took.
- A lease for a ticket that repairs a check (a `check:<family>` label, or the
  check metadata dispatch reads) prebuilds the products that family needs. A
  lease for any other ticket prebuilds the products that write a directory
  beside the ticket's files, and a ticket that names no files prebuilds nothing:
  its session builds what its first command asks for. Such tickets used to
  prebuild every product, and in the week to 2026-12-17 their sessions never
  used about three quarters of an estimated 270 core-hours. Each product a
  prebuild compiles is recorded as a `build` record with the build reason
  `prebuild`, under the lease's ticket and session (`agent`) or, for a free
  tree, under `idle`.
- When the daemon is idle it keeps a free tree reset to the tip and prebuilds
  the products that a lease would prebuild for any ticket that is ready now (the
  rules above, applied to each ready ticket). With no ready ticket that needs a
  product, it neither resets nor builds anything. The idle prebuild used to
  build every product: in the week to 2026-12-18 it cost 84.8 core-hours, and no
  later command in the tree used 73% of that CPU before the tree was reset
  again.
- When several products are prebuilt, those that write a directory beside the
  ticket's files come first, then the rest, each group in name order. In name
  order alone, a ticket that changed only Ignite had its tree build three of
  Vellum's products, two of them optimized, before Ignite's test build, and its
  express landing a few minutes later took 165 s; with Ignite's test build
  current, the express commands take 32 to 37 s after a one-file edit under the
  same load.
- A lease's build, and the idle build of a free tree, are guesses at what the
  holder will need. When a command in the tree asks for a product that has to
  wait behind such a build, the guess is asked to stop: the build already
  running is stopped and no further product is started, and the command's own
  build goes next. On 2026-11-28 a one-test change waited behind its lease's
  builds of two products it never used, first in `ignite test` and again in its
  landing.
- While cores are idle, the daemon keeps one free ticket tree built at the tip,
  so the next lease starts with nothing to compile.
- A machine's build slots are its configured tree space divided by its per-tree
  build ceiling, rounded down to at least one. Both settings use decimal
  gigabytes. A lease alone uses no slot. A ticket or landing tree takes a slot
  when it builds compiled output or copies one from a donor, and holds that slot
  while its build directories exist. Documentation and Python work can use a
  tree without taking a build slot. A build product with only path inputs can
  declare `compiles = true` to take a slot for its output directories.
- A tree space given in GB is for a volume that also holds other files. About
  every 15 minutes the daemon measures the trees' build outputs and takes the
  rest of the volume's used space as other files. When those leave less room
  than the configured tree space, the machine has only the slots that fit in the
  room left, at least one. If more trees than that hold outputs, the daemon
  clears free trees, the least recently used first, and `ignite doctor` warns
  with the space that would fit. The first measurement ends some minutes after
  the daemon starts, and until then the configured slots apply.
- On a machine with at least six build slots, one slot is reserved for each
  landing tree, at least two and at most half of the slots. With two to five
  slots, one is reserved. Ticket trees and idle work can occupy the rest. Tip
  verification, foreground landing gates and scheduled native sweeps use the
  reserved slots, so leases held between commands by ordinary tickets cannot
  consume the whole budget. A landing gate can need a second tree while its
  ticket tree still holds its outputs. On a one-slot machine all work shares the
  slot. If it holds a leased tree's outputs, a cold tree waits for the lease to
  end.
- During an emergency, a build in the tree of a ticket the emergency lets land
  (its own ticket and those `ignite emergency allow` names) may take any slot,
  including the last one. When none is free and no free tree can be cleared, it
  deletes at once the build output of the least recently used leased tree whose
  ticket the emergency refused to land, keeping the lease and commenting on that
  ticket. A tree with a command running in it is passed over. With no such tree,
  it asks each idle prebuild to stop and takes the prebuild's tree once it ends.
- Compiled products with independent output directories can build concurrently
  in one tree. Products whose directories overlap still take turns. Each
  compiled build checks disk room and the tree ceiling before it runs and keeps
  the shared command lock until its result is recorded. Cleanup takes the
  exclusive lock and checks the size again before invalidating any outputs.
- A product whose build makes no test target can say
  `skips_test_modules = true`. Its `crate-lib:` inputs then also leave out each
  package's unit test modules: below `src/`, a file named `tests.rs` or
  `*_tests.rs` and everything in a directory named `tests`. An edit to one of
  them, such as the repair of a test that refused a landing, keeps the product
  and its programs instead of building them again. Ignite goes by the names
  alone, so the repository must declare each such module under `#[cfg(test)]`. A
  product that builds unit tests must not set the key. In a family's inputs,
  `crate-build:<package>` has the same meaning.
- A command that uses a product holds the output directories it reads, and a
  build waits only for commands that hold a directory it writes. A product whose
  build also fills a directory of crates shared with other products names the
  directories its users read in `used_outputs`; without the key they hold every
  directory of `outputs`. The commands of a `nextest` family run Cargo again, so
  they hold their products' directories as a build does, with one exception. A
  product with several `outputs` lists its directory of compiled crates first.
  While the family's products are current, Cargo compiles nothing, so the
  command shares that directory with other checks and holds only the product's
  other directories alone (`checks/holds.rs`). So the tests of the engine and of
  the client run at once in one tree, while a build that writes the crates waits
  for both to start their tests. When the first test process of a landing's
  `nextest` command has ended, its Cargo has too, and the command stops keeping
  builds of other products out of the crates. Such a build only adds files
  there, because Cargo names each file after its package, profile and features.
  The command holds its product's other directories to the end, so a build of
  its own product waits. A second lock keeps its crates from being deleted, and
  a build that repairs damaged crates, or clears what a stopped build left,
  waits for it. Before the command runs Cargo again, for a failed test or a
  second batch, it waits for the builds that have started meanwhile. So the
  client's build does not wait for engine tests that are only running. The
  command also lets those builds in while it is queued for cores, because its
  Cargo has not started. When its cores come, it takes the crates back before it
  starts. If a build is adding to them, it returns the cores, waits for the
  build and asks again from its first place in the queue. A verb process holds
  these locks while the daemon holds the queue, so `host-run` has two answers
  for this: `lend` and `granted` (`host/handoff.rs`). A listing keeps its
  crates. A command that finds a product out of date once it has the locks takes
  every directory alone, and so does one that has to clear a damaged build
  there. A shell's Cargo command could write anywhere, so it holds the whole
  tree. One lock for the whole tree made the client's build wait three minutes
  on release train 32 (December 23) for a listing that read only the engine's
  programs.
- A product that lists its `programs` is copied when its build ends, and a
  command that needs it runs the copy and holds no output directory
  (`build/programs.rs`). So `rust-tests` builds while a check runs the programs
  of `engine-scenario`, which are in the same directory, and `client-tests`
  builds while a check runs those of `client-headless` or `client`. The copies
  are beside the tree in `.<tree>.programs/<product>/<input hash>-<n>/`, and the
  command finds them through `IGNITE_PROGRAMS`, a list of directories separated
  as in `PATH`. They are clones where the file system has them, hard links on
  other Linux file systems and plain copies elsewhere. A tree keeps each
  product's newest copy and the copies of up to three earlier inputs, and
  deletes any other that no command holds. A request with an earlier copy's
  inputs uses that copy instead of a build, so a landing that compares its
  change with its base and then checks the unchanged change again builds each
  side once, and builds of other inputs in between do not cost it that copy. A
  copy whose inputs changed during its build is never used this way. Deleting
  output directories for disk room makes Ignite forget the tree's builds but can
  leave the copies, and then a landing, tip or idle check with the newest copy's
  inputs uses it too. A tree's size and its cleanups include the copies, and
  blocks shared with the outputs count once. A product with
  `program_scope = "machine"` also shares its copies between trees, so its
  programs must need no path of the checkout that built them: a tip or idle
  check, or a landing in a landing tree, takes any copy with its exact inputs
  that another tree on the same file system keeps, newest or earlier, and builds
  only when there is none. It looks again when its wait for cores, directories
  or disk room ends, and when another tree finishes those programs while it
  waits for a directory, so two trees that ask for the same programs at once
  build them once if the second has not started. So a landing that compares a
  failure in one tree uses the programs that a comparison in another tree built,
  and still runs the check itself. An agent's own request always builds, because
  the agent's next edit compiles from what that build leaves in the tree. A
  landing in its ticket tree builds too, because a tool there may run the
  program in the output directory, which a copy does not replace. A product with
  no copy yet is read from its directory as above. A command that uses copies
  still shares the tree's lock, so a shell's Cargo command waits for it. A
  machine-scoped product can name a larger one with `programs_from` when both
  commands build identical versions of the requested programs. Ignite checks
  that both products declare the same inputs and uses only a verified copy in
  the same tree at the larger command's exact input hash. If the copy is
  missing, the smaller command can still build on its own.
- In a tip round, a listing whose own products are ready first waits for the
  builds that the round's other families have asked for of the directories it
  reads (`checks/builds_first.rs`). A landing's listings do not wait.
- A build that waits for commands to stop reading its outputs reserves nothing
  meanwhile, neither its directories nor disk room. A build of another product
  that shares only directories nobody reads goes first, and the waiting build
  takes its turn once its readers and that build have ended. A request for the
  waiting build's own product still queues behind it, so that the two can become
  one command, and a prebuild never goes first. A build that is queued for cores
  leaves its directories to others in the same way, but keeps its disk room
  (`build/queued.rs`). When its cores come, it takes the directories back before
  it starts. If another command has them, it returns the cores, waits for the
  directories and asks again from its first place in the queue. A combined build
  keeps its directories, because its members would start builds of their own. A
  request for a sibling program that comes while a program's build is queued for
  cores waits for it: the build looks for such requests when it starts, and one
  Cargo command makes both programs. The sibling must have the same command
  apart from its `--bin`, unchanged inputs, and the same ticket, class and
  session.
- When a landing queues both a standalone program and integration tests for
  cores, the tests go first if they can link the requested program at the same
  input hash. The test product's `test_programs` maps each program to the
  package whose tests link it. Ignite uses the program only if the tests built
  successfully, replaced the executable and left its inputs unchanged. Otherwise
  the standalone build still runs.
- Two builds that share a directory of compiled crates still take turns while
  they compile, because Cargo locks it. Most `build-outputs` time is this: the
  second build reuses what the first one compiled. A request that waits looks at
  what was made each time a build in the tree succeeds. If its own product is
  complete, it is answered at once, even when a build of another product already
  has the directories.
- A wrapper around Cargo can declare `reuse_packages = true` if it uses
  `{packages}`, reads `crate-closure`, uses Cargo's default features and keeps
  each package's outputs when it builds another package. The Clippy build checks
  all targets this way. When another landing changes one package, Ignite can
  build just that package and its dependents in the selection. The original and
  reduced selections must resolve to the workspace's features. The runner still
  reads diagnostics for every requested package.
- A product whose Cargo test command names its packages, such as
  `ignite-platform-tests`, is current when a finished `{packages}` test build of
  the same directories already made its binaries (`build/fixed.rs`). It does not
  take the directories or start Cargo. Both commands must use the same runner
  and set no profile, target or feature, the packages must resolve to the same
  features, and the larger build must be current and read everything the smaller
  one does. Otherwise the two still take turns.
- A build first uses its tree's slot or takes an empty one within its limit.
  When it needs to reclaim a slot, it clears the build directories of the oldest
  free tree whose removal makes room under the limit, and records a `clean` tree
  event with the family `build directories for a build slot`. A seed with no
  empty slot it can use clears one the same way, passing over the donor it is
  about to copy, because the tree's first build would otherwise clear a tree
  anyway and then compile everything from nothing. When no slot can be
  reclaimed, the build waits and `ignite status` shows the wait. Free ticket and
  idle trees are cleared before landing trees. With only one reserved slot, a
  busy machine's ticket trees were all leased, so two landings, or a landing and
  a tip round, cleared each other's landing trees before every build: from Dec
  15 to Dec 18, 2026, 85 such clears were followed by 207 builds that compiled
  from nothing, 41.6 core-hours. That is why a machine with six or more slots
  reserves two.
- When leased trees hold every slot, an incident commander, a justiciar or the
  operator frees one with `ignite trees evict <tree> [--force]`. It deletes the
  tree's build directories under the tree's command lock, so it refuses while a
  command runs there; `--force` stops those commands first. The lease stays with
  its holder, whose ticket gets a comment.
- After a build command ends, the daemon measures that tree's build directories
  in bytes it can recover on APFS, so a cloned build counts only the blocks
  private to its files. If APFS size information is unavailable or the volume
  has less than one ceiling of free space, the daemon uses logical bytes. The
  same walk counts both. Every build in the tree uses that measurement until
  another build ends or a cleanup runs, so a build waits only for a measurement
  that is still running. After a daemon restart the first build measures. Before
  its next build, a tree over its ceiling is cleaned until its outputs are below
  80% of the ceiling. Cleanup first removes the outputs of crates that no
  `Cargo.lock` in the checkout lists (left behind when a crate is renamed or
  deleted), and removes none when a lock file cannot be read. It then removes
  replaced objects and Cargo units, then incremental sessions that a newer
  session of the same crate replaced, which rustc never reads again, then older
  incremental caches, which only speed up compiling, then stale variants of
  targets in the last Cargo trace. A build of one package leaves other packages'
  fingerprints and outputs in place in that trace-based pass, including variants
  they still depend on. Cleanup next removes older profiles, and finally the
  remaining profiles and build directories if more space is needed. It keeps the
  profiles from the last trace, or the newest profile in each output directory
  without a trace, through the older-profile pass. A landing tree that holds a
  build of the commit it has checked out stops before the stale variants while
  it is within 150% of its ceiling and the volume has at least one ceiling of
  free space, because the gate or tip round there may still need that build. Its
  first build at another commit cleans it in full. On December 24, 2026 a
  cleanup in the first round of train 35 deleted a test build that the round
  then spent 330 seconds making again. The daemon logs what it deleted and shows
  the latest cleanup in `ignite status`. It forgets recorded builds before
  deleting a stale variant, a profile or a build directory. It holds off cleanup
  while a command is using the tree. When the tree is busy, cleanup is deferred
  rather than blocking the build as long as the tree is within 150% of its
  ceiling and the volume has at least one ceiling of free space; the next build
  on an idle tree cleans it immediately. Above 150% of the ceiling or under low
  disk headroom, the build waits for the tree to clear before cleaning. A cloud
  container waits only when less than 5 GB would be free (see
  [Cloud workers](#cloud-workers)). If the tree is still busy there after 30
  seconds, the build gives up its slot, room and outputs, waits for the commands
  to end, and asks for room again. A landing that holds the `staging` lease
  meanwhile frees it. The wait lasts as long as one of Ignite's checks or builds
  uses the tree, because those end by themselves or at their hang limit. Beside
  any other command, such as `ignite run`, it lasts up to four minutes, and the
  build is refused if the command outlasts it. The build is also refused if the
  disk is still too full once the commands have ended. A process that only waits
  on Ignite does not count as using it: an `ignite` client inside the tree, its
  ancestors, the other processes of its command line (its process group), and
  the same for the caller of the command that needs the cleanup. A process
  running an executable from inside the tree always counts. On 2026-11-28 a
  landing waited ten minutes to clean a tree because the agent waited on it with
  `cd <tree> && ignite wait <handle> | tail`, and the cleanup went ahead only
  when the agent's shell timed out.
- The hub receives a `tree-create` record when Ignite creates or adopts a tree,
  a `seed` record when it installs a clone or a build pack (family `clone` or
  `pack`), and a `clean` record when it enforces a tree's build ceiling. The
  cleanup's family lists the passes that deleted outputs in order, separated by
  commas. Its `bytes_freed` holds the measured reduction in the same units as
  the ceiling. Each record names the machine and tree and has the event's
  timestamp so a report can match it to the builds that followed it.
- Before starting a build, the daemon checks free space on the volume holding
  the configured tree root against the bytes the build is expected to add. The
  estimate is the largest growth among the product's five most recent measured
  builds on that machine, plus a quarter, and at least 2 GB. Growth is the free
  space when the build started less the lowest free space read while it ran, so
  scratch space counts. Only builds that ran with no other build beside them are
  measured, and a build that starts without the compiled crates it reuses (the
  first directory of the product's `outputs`) is estimated only from other such
  cold builds. A product with fewer than two measurements uses half a tree
  ceiling. When the crates are there, as after a cloud checkout unpacks a build
  pack, it uses twice what its output directories hold, at least an eighth and
  at most a quarter of the ceiling. A product can state in `cold_gb` the most
  that a cold build of it adds, and it then never reserves more than that
  without measurements. In the same way, `warm_gb` states the most that a build
  adds when the crates are there. The products share a directory of compiled
  crates, so its size says little about one of them: on 2026-12-28 cloud
  landings waited for a scenario runner build that reserved 10 GB and a Clippy
  build that reserved 7 GB to take turns, with 11 GB free, though such builds
  had added at most 3.5 GB and 4.4 GB. On 2026-12-25 cloud landings waited 7.4
  hours for disk space. A build pack without `client/target` still held the
  crates that the client's builds reuse, but those builds counted as cold
  because their own programs were missing. Ignite's own test builds, which no
  pack holds, are cold in every new container. Each of these reserved 20 GB of
  about 34 GB free. Until 2026-12-23 it always used the quarter, so a landing's
  two Clippy builds needed 20 GB free to run together, though they added 5.4 GB
  in all in a container where they compiled 214 crates. A cloud container starts
  with no measurements, and its gates build several products at once, so none of
  its builds is ever measured. On 2026-12-10 and 2026-12-11 its gates waited for
  disk space with 30 to 40 GB free, because two warm builds each reserved half
  the 40 GB ceiling, while the lowest free space any cloud gate reached was 8
  GB. The local database's `build_growth` table keeps eight measurements per
  product, with the commit measured.
- An admitted build reserves its estimate until it ends, succeeds or fails or is
  stopped, and a build needs its own estimate free beyond what the other
  admitted builds may still write. A build that lacks room waits, checking again
  every ten seconds until there is room or the work is stopped. It waits only
  while another build that is not itself waiting for room is running, since
  space comes back only when a build ends or cleans its tree, so two waiting
  builds never wait for each other.
- When no other build can free space, the daemon first cleans the requesting
  tree. If the estimate still exceeds free space on a fleet machine, even with a
  build slot available, it clears the build directories of up to three free
  ticket trees on the same volume, oldest first. When no free tree is left, it
  instead cleans leased ticket trees that no command uses and whose files exceed
  the build ceiling, down to 80% of it. It counts file sizes there, because
  trees seeded from each other share blocks that neither counts as its own. The
  lease stays with its holder. Three trees is the limit for both kinds together.
  It skips busy trees and landing trees. It reads free space again after each
  tree and stops as soon as the build fits. A cloud build cleans only its own
  checkout and configured caches. After cleanup the build starts even below the
  estimate, unless its measured growth alone exceeds free space. In that case it
  fails before starting and says how many gigabytes to free. On 2026-12-03 a
  cloud container's `ignite check` waited for hours with 27 GB free against the
  30 GB that half the default 60 GB ceiling asks for: its one tree's outputs
  were under the ceiling, so nothing was cleaned, and nothing else was building.
- The tree maintenance loop retires ticket trees after they have been free for
  24 hours, keeping the two most recently used free trees as warm donors. It
  removes the worktree, its build directories and its local database row. A
  restart resumes unfinished creations and retirements. Surplus landing trees
  are retired as soon as they are free.
- Releasing a tree first saves what it holds, then resets it to a clean checkout
  and keeps its build directories. See [Releasing work](#releasing-work).
- Releasing also ends every process whose working directory or executable is
  inside the tree, whether or not Ignite started it, except the caller, its
  ancestors and the rest of its process group (the other side of a pipe such as
  `ignite close -m ... | tail`). A server that an agent started by hand and
  forgot is the usual case.
- Only the session that holds a tree's lease may use it. Every `ignite` verb
  refuses any other session with exit code 3, so a session that was replaced
  cannot go on working in a tree that now belongs to someone else.
- The daemon keeps the main checkout's local `staging` and `master`
  fast-forwarded to the remote every 30 seconds, on a loop of its own
  (`ignite-main`), and only while that checkout has no local changes. Sessions
  start there and read its instruction files, and nobody works in it.

### Releasing work

A ticket can leave a session unfinished: the worker releases it, or the daemon
releases it for a worker that has gone. Either way the work is kept, because
work lost at release has to be done again from nothing.

- Release commits whatever the tree holds that is not committed, as one commit
  marked as saved at release, and pushes the ticket's branch to the remote as
  `refs/ignite/tickets/<ticket>` (`repository.saved` followed by the ticket's
  ID). If that push fails, the release fails and the session keeps the ticket.
- The next `ignite start` of the ticket, on any machine, checks that ref out and
  says so in the brief: how many commits it holds, who made them, and whether
  the last one is unfinished work saved at release.
- The saved ref is deleted when the ticket lands or closes.
- A cloud session's container keeps nothing once it stops, so a cloud session
  also sends its committed work to the saved ref as it goes: after each
  `ignite check`, whatever its result, and after each `ignite land` that did not
  land. Edits that are not committed are saved only by a release.
- `ignite release --needs <what>` also records why the ticket was given back.
  `--needs <machine>` sets the ticket's machine pin, and `--needs macos` records
  the operating system the work needs (see
  [Machine and provider pins](#machine-and-provider-pins)). `--needs person`
  sets it aside for the person: no worker is handed it, the dashboard lists it,
  and the note must state the exact need and what was tried.
- `ignite release --hold-until <time | freeze | train | ticket | sweep:commit>`
  keeps the ticket from the pool: until an RFC 3339 time, until no emergency
  refuses the ticket's landing, for a release train's repair ticket until the
  generation it repairs accepts the repair, until the named ticket closes, or,
  for a `native-repair` ticket, until a native sweep checks a `master` that
  contains the named landed fix (see `native_tier = "scheduled"` in
  [Declaring a family](#declaring-a-family)). A worker told to stop or pause
  releases this way, and so does one whose landing was refused only by checks
  failing on `staging` that an open ticket verifies or repairs: `ignite land`
  prints that release command with the ticket named. A plain release returns the
  ticket to `open` at once: in December 2026 the operator stopped a worker whose
  ticket could not land during a landings freeze, and another worker claimed it
  51 seconds after the release and ran about five more machine-hours of checks.
  Every hold sets the ticket's `defer_until`, so neither dispatch nor
  `ignite ticket ready` offers it. A freeze hold follows the emergency as upkeep
  renews it, and ends at the next upkeep pass or emergency change after the
  emergency ends; it also ends by itself if the emergency lapses. A hold until a
  ticket closes ends at the first upkeep pass after that ticket closes, and
  after a day if it is still open, so a blocker nobody works on does not hide
  the held ticket for ever. A regression ticket can hold several failing checks.
  When the held landing's last request to verify `staging` names the ones that
  stopped it, the hold also ends once each of those has passed at a `staging`
  commit after the one where the landing saw it fail, whoever fixed it, and a
  comment names the checks and the commits. Only runs by landings, tip
  verification and verification requests count, and passes of tickets that have
  since landed. A train hold ends at the first upkeep pass after the generation
  has every verdict, the train passes its deadline, moves to another generation
  or finishes, and by itself at the deadline (a day with no deadline). It
  replaces holding a saved repair until the deadline: on release train 15 such a
  repair waited 107 minutes after its generation settled. A later hold with its
  own time keeps that time. With no emergency in force, `--hold-until freeze`
  holds nothing, nor does `--hold-until <ticket>` naming a closed ticket, and
  the release's comment says so. A held release is not counted toward holding
  the ticket back for a justiciar. Neither is a release from a machine or
  provider that the ticket's `machine:` or `provider:` pin excludes, since
  dispatch sent the ticket to the wrong worker.
- A ticket that waits on another ticket's work is released with a dependency on
  that ticket, never held while its session watches `staging`. It is handed out
  again when the other ticket closes.
- A ticket that cannot be completed as written goes to a justiciar. Its
  acceptance may contradict its body, gate on something the worker cannot
  control (such as a timing on a loaded machine), or need a constraint relaxed.
  The worker runs
  `ignite justiciar "<ticket>: <what is impossible, and the evidence>"` and then
  releases the ticket with its exact state. This is distinct from ordinary
  difficulty, which stays the worker's job. See [The justiciar](#the-justiciar).

```text
$ ignite release --needs person -m "Needs the App Store Connect key. Tried the
  keychain and the CI secrets; neither holds it."
saved    2 commits and 3 uncommitted files as refs/ignite/tickets/TQ44S.7.12
released TQ44S.7.12; tree-04 is free; do not use this path again
title    ⛔ [TQ44S.7.12] Sign the iOS build
```

### Builds

A **build product** is a named build that checks need, such as the Rust test
binaries, the clippy pass or the `vellum_cli` executable. It is declared beside
the check families, with its command, its inputs and the directories it writes:

```toml
[product.rust-tests]
build = "cargo nextest run --no-run {packages}"
dir = "rust"
inputs = ["crate-closure"]
outputs = ["rust/target"]
```

Ignite's code names no path, crate, tool or branch of Vellum's. Everything
specific to this repository is in `ignite.toml` and these declarations, so
merging a workspace or dropping a directory is an edit to a declaration.

A build in a tree runs the product as that tree's own declarations say, so a
change to a product is built in the tree that makes it, and the families that
read the product list and run with the same command line that built it.

The daemon runs builds so that sessions do not compete inside one tree:

- One build runs per target directory at a time, since Cargo locks the
  directory. Requests for the same product in the same tree state join the
  running build.
- A request for a product the tree already holds is answered at once, without
  starting Cargo. This covers the 4,982 runs in 3 days that compiled nothing.
- What each tree holds and which builds failed are kept in the daemon's
  database, so a restarted daemon answers a request for a product the tree
  already holds without starting Cargo; a recorded product whose output
  directories were deleted or emptied is forgotten, at start and whenever the
  disk sweep clears a tree. A build command still running across a restart is
  rejoined: requests for the same build wait for it instead of starting Cargo.
  When a verb process that outlived the restart still reads the tree's products,
  the rejoined build cannot publish its outputs. It is then interrupted, not
  failed: its outputs are marked as ended partway, and its waiters hear that the
  build did not start and the change is not at fault. A tip or train round that
  gets such a result builds the product once more before it leaves a family
  unlisted.
- A build that exited with a failing code is not run again for the same inputs:
  later requests get the same failure and its output until an input changes or
  the tree is leased again. A build that a signal ended, or that hung, is tried
  again on the next request. So is one whose wrapper exited with 128 plus a
  signal's number (143 for `SIGTERM`), since a tree reset ends the processes in
  the tree with a signal that leaves no mark in the run, and one that a previous
  daemon started and a restart may have cut off. `ignite check --rerun` and
  `ignite test --rerun` build again over a remembered failure, and the `BUILD`
  line of a failed run says so.
- Before a failure is reported, a build whose output says that a tree's own
  build products are damaged (a link error, a compiler crash, unreadable
  metadata), or whose inputs another tree has built, is cleared and run once
  more. Ignite deletes the failing crates' `incremental/<crate>-*` folders and
  their `deps` files in that tree. The same applies to the Cargo build inside a
  cargo-nextest run. A build or `cargo` command that ends partway, by a signal,
  a hang or a restart, marks its target directory, so the next build there first
  clears each crate whose compile it left unfinished. On 2026-11-18 a compile
  that a restart ended left one landing tree failing to link `session` on every
  run, and `master` waited an hour for it.
- Checks waiting for a build hold no cores.
- Each product built for a command is sent to the hub as a record of verb
  `build`, with the product as its family and one compile unit per crate the
  compiler wrapper saw (crate, mode, CPU seconds, whether it was rebuilt). The
  command's `built` line names the three crates that took the most CPU seconds,
  as in
  `built ignite-tests in 319 s, 191 CPU-s, 0.6 cores busy (22 crates recompiled; most CPU: ignite_daemon 80 s, ignite_core 31 s, rusqlite 12 s)`.
  So a build that recompiled more than its change reaches says which crates it
  was, then and afterwards.
- The gate builds test binaries only for the packages whose tests it will run. A
  `vellum_rules` change does not build `vellum_session`'s tests before landing
  unless the gate chose one of them.

Building a subset of packages must not change the features of the dependencies
they share, or Cargo would rebuild those. Ignite checks this whenever a manifest
or the lock file changes, by comparing `cargo tree -e features` for each subset
it uses with the whole workspace's. When they differ, Ignite builds the whole
workspace instead of the subset, because almost every subset of Vellum's
workspace enables different features.

A product's `exclude` names packages its whole-workspace build leaves out:
`exclude = ["some_package"]` makes `{packages}` stand for
`--workspace --exclude some_package` when no packages are named, and the
comparison uses the same set. Every Cargo command that selects the same packages
then builds with the same features. On 2026-11-19 the `rust-tests` build took
the whole workspace while the `rust` family's `list` and `run` left one optional
package out, which gave 18 dependencies other features. Each listing then
compiled the whole workspace a second time, unreported: about 1,000 s of one
landing's 1,160 s. A command without `{packages}` builds the same thing for any
caller, so Ignite compares no features for it.

The comparison is made again, and the packages built from it expire, only when a
Cargo file changes that the build can read: one in the workspace of the
product's directory, in a workspace that it reaches by path dependencies, or a
Cargo setting or toolchain file in a directory above it. A dependency added to
any other workspace expires nothing.

Every compiler process runs through Ignite as Cargo's `RUSTC_WRAPPER`, which
records each unit's cost and whether it was rebuilt.

## Cores, memory and shared resources

The daemon decides which heavy command can start with the cores, memory and
shared resources available. Its reserves and class floors follow
[Derived capacity](#derived-capacity).

A command asks for cores in one of five classes. A lower class starts nothing
while a higher one waits:

| Class   | Used by                                                                      |
| ------- | ---------------------------------------------------------------------------- |
| `land`  | Landing gates                                                                |
| `agent` | Commands a worker runs itself, and the prebuild of a tree leased to a ticket |
| `tip`   | Tip verification and finding a regression's culprit                          |
| `batch` | Long experiments, such as AI tournaments                                     |
| `idle`  | Exploration checks, cache audits, rebuild counts, keeping a free tree built  |

Rules for cores:

- A command starts with as many threads as it was granted
  (`NEXTEST_TEST_THREADS`, `RUST_TEST_THREADS`, `IGNITE_CORES`). Where there is
  no jobserver (on Windows), `CARGO_BUILD_JOBS` is the grant too. The two test
  variables of a landing's or a worker's command whose grant can grow are
  instead the cores it asked for, up to the limit of one command, because a test
  runner keeps the number of threads it starts with. A landing's run of 16 tests
  that was granted 1 of 3 cores on December 29, 2026 ran them one after another
  for 199 seconds, although its grant grew to 3. A tip round's command before
  `master` moves does the same, up to the size of the tip reserve, because it
  grows into that reserve's idle cores. In the day to 2:45 PM Pacific on
  December 29, 2026, most of the rounds' `rust` runs over 90 seconds ran on one
  thread, one of them for 511 seconds.

- One command takes at most two thirds of the machine's cores. A nightly
  exploration in a cloud container is an exception, because the container runs
  nothing else. Its builds, and a command that plays a whole batch, may take
  every core (`Reserve::Container`).

- An `ignite run` without `--grows` cannot give cores back once it has started,
  because its command keeps the threads it began with. So it holds at most the
  machine's `batch` floor or the limit of one command, whichever is less, even
  for an emergency's ticket. `ignite run` prints what it was given and why.

- An `ignite run` that has gone on for 15 minutes counts as `batch` from then
  on, whatever its class or its ticket's priority, and one with `--hang-limit`
  counts as `batch` from its start. While a landing or a test waits, the next
  such run starts only if all `batch` work together stays within the floor. A
  run that became `batch` by its age has no cores of the floor kept free for it.
  A restarted daemon keeps counting from when the run was granted its cores. On
  December 24, 2026 a justiciar ticket's sweep, scheduled as an emergency, held
  6 of cygnus's 8 shared cores for 111 minutes, and landings there waited 147
  minutes for cores in 6 hours.

- An `ignite test` or `ignite check` of a `justiciar` ticket also counts as
  `batch`, without urgency, once 15 minutes have passed since it began. The time
  counts for the whole test, so the commands it starts later ask as `batch`, and
  a restarted daemon keeps it. While a landing or another test waits, a command
  of a family with `grows = true` gives one core back each second until all
  `batch` work together is down to the floor. It takes cores again when nobody
  waits, up to the limit of one command. The scheduler counts a core as free
  when the grant shrinks, but some programs only start more threads during a run
  and use fewer from their next program on, such as the client's replays. A
  command of any other family keeps the cores it started with until it ends. The
  builds and landings of a justiciar stay urgent, as does a test whose ticket is
  urgent for another reason: an `incident` or open `train-adaptation` ticket,
  one the emergency in force lets land, or a repair that the active train waits
  for. A rush does not keep such a test urgent. On December 24, 2026 a justiciar
  ticket's test of 39 slow checks held 5 of cygnus's 8 shared cores from about
  4:15 PM to 6:49 PM Pacific, and landings there waited 310 minutes for cores
  between 6:00 and 7:00 PM.

- While a landing's gate runs lint checks beside its listing, the commands and
  builds of both together hold at most what one command may hold of the shared
  cores. Idle reserve cores that they borrow come on top, and a tip build takes
  those back at once. They used to count too, so on multivac, where one command
  may hold three cores, a landing's Clippy kept its own listing waiting beside
  three idle reserve cores. In the six hours to 12:39 PM Pacific on December 29,
  2026, landings on multivac and jarvis waited 34 minutes for their own other
  part, by this limit or the order below. A listing command starts or grows only
  when no lint check of that landing waits or is short of cores, and until then
  each listing build gives one core back each second, down to its last. Once the
  lint checks are done, the listing is scheduled as any other work. Commands
  that a restarted daemon takes over are not counted in this rule.

- A build that runs alone in a cloud container takes all of the container's
  cores, because no other session needs them. This holds for a build that can
  return cores while it runs: a Cargo command that only compiles, or a product
  or family with `grows = true`. While another command waits for cores, or holds
  fewer than its two thirds, the build gives one core back each second until it
  is down to two thirds. Two builds therefore end with 2 of the 4 cores each.
  The build also leaves free the cores that a waiting lint check of its own
  landing needs. Until December 27, 2026 it took back each core it had just
  given up, so a Clippy run of under a second waited until the listing build
  ended, up to 678 seconds. Before this rule, none of the 515 cloud builds
  longer than two minutes in the 24 hours to 3:30 AM Pacific on 2026-12-23
  averaged more than 2.1 cores.

- In a cloud container, a landing's or a worker's test run starts one test per
  core and one more for every four cores (`NEXTEST_TEST_THREADS`,
  `RUST_TEST_THREADS`), whatever its grant. A test runner keeps the number of
  threads it starts with, so a run that was granted 1 or 2 of the 4 cores used
  no more until it ended, although the other commands beside it ended first. Its
  grant stays at most two thirds, so a command that starts beside it gets cores
  at once, and the two share the CPU. A cargo-nextest listing, which first
  compiles what is out of date, asks for all of a container's cores and gives
  them back as a build does. On a fleet machine it asks for one, unless its
  family sets `list_cores`.

- Agent commands for a regression or a master-lag justiciar ticket go ahead of
  other waiting agent commands, even ones that have waited two minutes. Tip
  builds and landing gates still come first. Queue priority does not interrupt
  running commands. While a command granted this priority runs, `ignite status`
  names its ticket in the cores section.

- Three kinds of command are urgent and go ahead of every class, behind only tip
  builds: first the `agent` and `land` commands of an `incident` or `justiciar`
  ticket, of a ticket the emergency in force lets land, of a `train-repair`
  ticket that the active release train waits for, or of an open
  `train-adaptation` ticket (an emergency), then those of a session the operator
  rushed (see [Rush](#rush)), then those of the landing that has its turn (see
  [A landing's turn](#a-landings-turn)). While the hub has a master-lag
  justiciar ticket open, a tip round's commands before `master` moves (those on
  the tip reserve) are an emergency too, since only the tip round can end the
  lag. The daemon asks the hub about master lag at most once a minute. An urgent
  request is scheduled in `land` and served before every landing gate. It may
  take every shared core instead of two thirds of them, the shrinking grants of
  every class give cores back to it, a non-shrinking urgent request waits for
  them as a landing does, and its own grant gives none back. The `tip` and
  `batch` floors still hold, so `master` and experiments keep moving. A
  `justiciar` ticket's `ignite test` or `ignite check`, and any `ignite run`,
  stops being urgent after 15 minutes, as described above. A run's `spec.json`
  records the urgency of its grant, and is left without the field when the grant
  had none.

- A `train-repair` ticket's commands are urgent only while its train is
  verifying or repairing and still needs the repair. The daemon asks the hub at
  most once a minute, so they are ordinary again within a minute of the train
  ending or no longer needing it. On December 23 the commands of release train
  32's repair waited 554 seconds for cores behind other tickets' commands, while
  the train was over an hour past its deadline. Shared builds and build outputs
  have no order between tickets, because only commands in the same tree wait for
  each other there. The build that a repair's command waits for in its own tree
  is therefore a command of the same ticket, and gets its cores first too.

- Within a class, a request that has waited two minutes goes first, in arrival
  order. The others go smallest first, then in arrival order. Each request gets
  all the cores it asked for before the next one gets any. On 2026-11-20, 16 to
  18 agent requests waited for jarvis's 15 cores. The scheduler then shared the
  free cores evenly, so each command ran on about one core. A one-card change's
  `ignite check` ran 80 minutes without finishing: its one-core listing steps
  waited behind ten-core builds.

- A build that only compiles gives a core back on each step to a waiting request
  of its own class, but only to a small one (at most two cores) or one that has
  waited two minutes. The scheduler divides the cores left after outside load
  and other grants among the builds that can shrink and these waiting requests.
  Before this rule, every waiting request counted, and with eighteen waiting
  every build shrank to one core.

- The daemon reads the machine's total CPU use from the operating system about
  once a second, and with it the CPU each command has used: its process group,
  every process those started (even one that left the group), and the children
  they reaped. What its own commands do not use belongs to processes outside
  Ignite, such as the desktop app or a virtual machine, and it grants only what
  is left. The reading compares the operating system's counters with the
  previous reading, and reports no reading, not zero, when none of them moved. A
  command whose use has not been read yet counts all its cores.

- Ignite's own use is the larger of what its commands used and what its
  processes used: the daemon and every process it started, every verb process,
  and on the hub's machine the hub, each with every process it started, and each
  process counted once. The hub and a verb process that a previous daemon
  started run outside the daemon's process tree: launchd starts the hub, and
  adopts a verb process when the daemon that started it exits. So `ignite hub`
  writes its PID to `hub/pid` in the Ignite home and holds `hub/lock` while it
  runs, and the daemon reads the PIDs of verb processes from their handles' rows
  while each holds its handle's lock. On 2026-11-19 jarvis counted the hub and a
  verb process from an older release, about two cores, as load outside Ignite
  while 9 agent commands waited for cores.

- Some of the load outside Ignite is caused by Ignite's builds. On jarvis on
  2026-11-20, `fseventsd` used about one core recording file events, four fifths
  of them for the codegen-unit object files that `rustc` writes and deletes in
  the trees' `target/debug/deps`. macOS records them for every folder, so only a
  change in what builds write would lower that. `syspolicyd` and
  `XprotectService` used about one core more scanning each newly built program
  before it first ran, about 180 ms per program. A program started by a process
  listed under Developer Tools in System Settings is not scanned.
  `ignite doctor`'s `scanning` line times a fresh program's first run from the
  daemon, warns when it is scanned and says what to add to that list. Each
  release is signed ad hoc, so macOS knows it only by its code hash and path,
  and a grant to a release would lapse at the next one. So the daemon's launch
  agent starts `bin/launcher launch bin/current daemon`: the launcher is a copy
  of `ignite`, written once by `ignite install` (or by the monitor when it
  rewrites an older agent) and never replaced, which starts the daemon and stays
  its parent. launchd makes the launcher the responsible process of everything
  the daemon starts, so the launcher is the program to list, and one grant
  lasts. Spotlight does not index the trees, because they are under a hidden
  folder.

- A shared resource goes first to a waiting check of a tip round. A scheduled
  platform sweep has no such precedence, although it runs on the tip reserve: it
  and the commands of landings and agents take the resource in the order they
  asked for it. A round's check or a sweep that could not start even with the
  resource free, because it waits for memory or for another resource, does not
  keep it from the others. Nor does a sweep that has no core. It is first in
  line again once it could start. A round's check that lacks only a core does
  keep the resource, because it gets the next free core.

- A command that uses well below its grant lends the idle cores to waiting
  requests. After 30 seconds of measurement a grant counts as using its measured
  use plus one core, rounded up: the larger of its average over the last 30
  seconds and over the last 5. A command with a cores file that uses less than
  half a core by both measures counts as one core. Otherwise a check using 0.11
  cores could still occupy two of the four cores in a cloud container. A grant
  lends slowly and takes its cores back within seconds when its use rises, and
  `idle` work is stopped first if the machine is then over. A grant that grows
  counts all its cores again until its use at the new size is known. A command
  that uses less than half of its cores by the same measure, such as a build
  that waits for another command's lock, does not grow and keeps no lower class
  waiting, until its use rises. Over an hour on 2026-11-18, before this rule,
  every core was granted while the machine stayed half idle and requests queued:
  Ignite's commands used about one core on average. `ignite status` shows the
  cores granted, used and counted.

- While free memory is under a gigabyte, or swap grows by a quarter of a
  gigabyte within a minute while free memory is under four gigabytes (or
  unreadable), nothing new starts and no grant grows, unless Ignite runs
  nothing.

- `land`, and a class with a floor, always get one core while they hold none,
  even when processes outside Ignite fill the machine, so a landing and `master`
  always make progress.

- A `land` request for one core, such as a lint check, that has waited 2 seconds
  for a shared core starts without one, unless the machine is short of memory. A
  larger landing build or check can start on one core after the same wait if it
  can grow and the last CPU reading showed a whole idle core for it. Commands
  started since that reading, including the tip round's checks, use that
  capacity first. Together the two kinds of landing starts hold at most one
  extra grant for every four shared cores, with a minimum limit of one.

- `tip` and `batch` each have a floor of cores per machine that higher classes
  cannot take while a request of that class waits, so `master` keeps moving and
  an experiment is slowed but never stopped. A floor class whose commands are
  running and that waits for nothing more keeps no cores back.

- `idle` work starts only while the machine is under 70% busy, and is the first
  thing stopped when a higher class waits for cores, or for a resource the idle
  work holds. Stopping sends `SIGTERM`, then `SIGKILL` ten seconds later. While
  an update waits for commands to finish, idle work is stopped and none starts.

- An idle job that fails waits before it runs again: half an hour after its
  first failure, then twice as long after each later one, up to a day. The wait
  is kept in the idle state file, so a restart does not retry at once. After
  three failures in a row the daemon sends one justiciar report for the job
  (subject `idle:<job>`, such as `idle:rebuild:kernel-body`), and nothing more
  until the job succeeds. A failure because the hub cannot be reached is not
  counted.

- Time spent waiting for cores is recorded apart from a command's own time.

- When a verb such as `ignite land` or `ignite test` finishes, the daemon sends
  the hub one record per cause of the time it spent waiting: verb `wait`, family
  `<verb>:<cause>` (such as `land:tree-cleanup`), and the seconds as its wall
  time, under the verb's ticket, session and tree. The daemon saves the running
  totals every 15 seconds, so one that restarts adds to them. At each moment the
  time goes to the innermost wait, so the causes add up to the time spent
  waiting. The causes are `resource:<name>` (a shared resource of the machine,
  such as `resource:bench-vm`), `cores`, `tree-copy`, `tree-cleanup`,
  `lease-build`, `build-slot`, `disk-space`, `disk-reclaim`, `shared-build`,
  `build-outputs`, `landing-tree`, `landing-turn`, `protected-landing`,
  `verification`, `comparison`, `build-pack`, `listing`, `outputs-in-use`,
  `lock` and `other` (`steps::waited::cause`). A record of `other` keeps the
  texts of its longest waits in `waiting_for`. `disk-space` is a wait for
  another build or check to end on a short disk, and `disk-reclaim` is the time
  spent deleting outputs there. A wait for the commands that keep those outputs
  from being deleted is `tree-cleanup`. `build-pack` is a cloud build's wait for
  its own verb's commands to leave the tree, so that it can unpack a nearer
  build pack, and its text names each of those commands and the seconds. The
  daemon reads the pack's manifest before it waits. It does not wait when the
  pack holds nothing for the build, when it does not fit the disk, or for a
  build that went on without a pack at the same commit. Each look that found the
  directories in use also sends a `pack-refresh` record, family `waited` or
  `skipped`, whose `waiting_for` names the command and says whether a pack was
  applied. `listing` is a gate's time listing its families, recorded from one
  minute up. It leaves out the time in which a build that a listing needs is
  running, which that build's own record holds. Until December 26, 2026 it was
  counted twice. `outputs-in-use` is a command's wait for others that hold the
  outputs it uses: a build's or a Cargo command's for those that read them, or a
  check's for a build that writes them. Its text names the product, each holder
  and the seconds, such as `30 s: client waited for land L-1 (rust)`, and that
  of `tree-cleanup` names the checks that keep the tree in use. Commands that
  run copied `programs` hold up only a raw Cargo command. When a command of the
  same session holds them, the wait's text names it with its handle, family and
  age, says when its results are for files since edited and prints the
  `ignite stop` command; nothing is stopped. Each holder writes a record beside
  the tree for this (`build/holders.rs`). The host records actual waits while
  managing a build. The verb process's mirrored “building” status is excluded
  from wait totals so that time spent compiling does not appear under `other`.
  `landing-tree` is a wait for a free landing tree or for the `staging` lease
  while another landing pushes, and `landing-turn` is a wait for it during
  another landing's turn. `protected-landing` is a wait for a landing that is
  [protected from conflicts](#a-landing-protected-from-conflicts).
  `verification` is a cloud landing's wait for the fleet to run a check that
  fails on `staging` too. `comparison` is a wait for another landing to run a
  check on `staging` (see [Landing by verdict](#landing-by-verdict)).
  `shared-build` is time spent waiting for the result of the same build.
  `build-outputs` is time spent waiting for another build to free overlapping
  output directories before a different build can run. `lease-build` is the
  latter wait when speculative prebuilding holds the outputs. Older records use
  `build-queue` for both sharing and output contention and may include shared
  speculative builds under `lease-build`. Compare the causes separately when
  estimating how much time a change to output placement could save.

- A landing's time that is neither a wait nor a recorded span of checks has the
  family `land:step`: taking and resetting a tree, replaying commits in Git or
  formatting. Each record is one interval of at least a second, with the step's
  text in `waiting_for`. At each moment the time goes to the innermost wait or
  to the step, so these records never overlap the waits, and passes that end
  without landing are included. The causes `hub`, `cores`, `shared-build`,
  `build-outputs`, `tree-copy`, `tree-cleanup`, `listing`, `landing-tree`,
  `landing-turn`, `protected-landing`, `verification` and `comparison` also have
  one record per interval. During the last five a landing asks every few seconds
  whether the wait is over, and those questions count as part of the wait, not
  as `hub`. Each such record ends at its `at` and began `wall_s` earlier. The
  landing's reply and the comment on a lost pass name the longest steps
  (`steps::uncovered`). The release family's checks that a landing runs outside
  its gate have a span of their own, the gate phase `release`, so they are not
  part of a step. A verb process tells the daemon at once when a wait starts and
  when it ends, so a short wait is recorded as short.

- A daemon saves a landing's waits, and the time it saved them, every 15
  seconds. A daemon that takes the landing over records the time since that
  checkpoint as `land:interrupted`, because nothing saw what the landing did
  then.

- A CLI worker waiting to resume records provider holds and time in the worker
  loop as separate intervals under `<verb>:worker-resume`, such as
  `land:worker-resume`. An interval of at least one second produces a record.
  The wait starts once the previous turn and all its blocking commands have
  finished, and ends when Ignite records the next turn. Command completion and
  the end of a hold both wake the worker loop so it can check readiness
  immediately.

- A finished landing can leave a repair for the worker. The next landing on the
  same machine reports the previous refusal and when the next command started.
  That interval can contain worker resumption, edits and overlapping commands.
  Each landing measures its own waits. The reply's `first_gate_at` and
  `since_first_gate_s` keep the full elapsed time, including repairs. Fleet
  reports can use the durable `ending` in `verb-timing` rows to distinguish a
  finished refusal from a running or interrupted landing across machines. The
  completion state, exit code and timestamp are available when the handle
  recorded an answer. On fleet and cloud workers, a retry in the same session
  and tree measures from the refused handle's durable completion to the next
  handle's start. Its reply lists repair commands and counts overlapping time
  once. It also says how the earlier landing ended and groups the commands by
  verb and by outcome as of the retry's start, with a count and seconds for
  each. Shared time belongs to the command that started first, so the groups add
  up to the repair time. No command's arguments are reported. Records with the
  family `land:retry-wait` cover the portions of that interval with no recorded
  repair command and carry zero CPU time. They can include edits and other shell
  work that Ignite cannot observe. The same applies after a landing that was
  stopped or cut off, which left no refusal. The `land-refusal` record of the
  earlier attempt says why it did not land (see
  [Records and metrics](#records-and-metrics)), so the wait can be split into
  repairs of the change, failures already on `staging`, and landings that were
  cut off.

- A quick command starts at once on one core, without waiting for a grant: one
  whose last five or more runs each used under 2 CPU-seconds, that needs no
  shared resource, is not `idle` work and does not name Cargo. `cargo tree` only
  reads the dependency graph, so it is quick from its first run. `uv sync`,
  which builds the Python environment most families list their checks with, used
  at most 1.2 CPU-seconds in 82 runs but had waited up to 726 s for a core.

- A machine's derived express reserve is kept for the express lane's commands,
  which run outside the scheduler (see [Express landings](#express-landings)).

- A machine's derived tip build reserve is kept for the build checks of a tip
  round, whose commands carry `Reserve::TipBuild` in their `CommandSpec`. These
  checks find a tip that does not compile, and every landing after it builds on
  that tip until the revert. On 2026-11-19, 8,053 of 9,692 commands started on
  one core, and every command of the slowest landing ran on one, because a
  higher class does not take cores from the running grants of a lower one. So
  the scheduler leaves the reserve out of the cores it shares, as it does the
  express reserve:

  - A request with `Reserve::TipBuild` takes up to all of the reserve that no
    other such grant holds and starts at once, whatever the shared cores and the
    load outside Ignite. It takes the rest of what it wants from the shared
    cores, at once or, with a cores file, by growing. Several such requests
    share the reserve in the order they were first asked for.
  - A command on the reserve that started with fewer cores than it asked for
    takes reserve cores that come free, once every waiting request on the
    reserve has its part. The next request on the reserve takes those cores back
    at once, and the command keeps the ones it started with. Before, it could
    grow only into shared cores, which agents usually hold. On December 23, 2026
    the listing of release train 33's `oracle` checks got one of the four cores
    it asked for and ran on it for 943 seconds. For the last ten minutes, two to
    four of jarvis's six reserve cores were idle. It had taken 167 seconds in
    the round before.
  - A round's other builds and checks (`Reserve::TipRound`) take what the build
    checks leave of the reserve. One that finds nothing left takes the next free
    shared core, ahead of landings, agents and idle work, and agents' shrinking
    builds give a core back for it. It gets one core that way and grows in its
    own class. While no landing holds a core, the first free one is left for a
    waiting landing.
  - One that finds no shared core free either starts on one core without it, if
    the machine's CPU has an idle core at the last reading. A check that wants
    one core, can use more as it grows or is a cargo-nextest run, which starts
    with the threads of its largest grant, first waits 2 seconds. Any other
    waits 10 seconds, because it keeps the thread count it starts with. One such
    grant for every four shared cores, and at least one, may be held at a time,
    and as many again while two cores are idle, so that one stays free for a
    landing. Those of landings are counted apart. In the 24 hours to 10:30 AM
    Pacific on December 27, 2026, cygnus's rounds waited 652 minutes while
    grants held its shared cores, and its commands used 9.2 of its 16 cores
    during those waits.
  - A scheduled sweep on the reserve (`Reserve::Sweep`) starts on one core of
    what the round leaves and grows into idle ones, which the round's next
    request takes back. Sweeps used to ask as the round's own commands did, for
    up to four cores. On December 23, 2026 cygnus's round for release train 33
    waited 7,158 seconds in all for cores, beside sweeps that held part of its
    six, and one 82-second check waited 1,022 of them. In a replay of that
    afternoon these two rules cut the round's waits by 37 to 59 percent and left
    the landings' waits as they were.
  - A request on the reserve that needs more memory than is free keeps none of
    its cores from the requests behind it.
  - For the shared cores, a request with `Reserve::TipBuild` is scheduled ahead
    of every class, `land` included, though `ignite status` still counts it in
    `tip`. It takes free cores before any landing or agent request, the
    shrinking grants of every class give cores back to it, and its own grant
    gives none back. On 2026-11-20 tip rounds took 35 to 90 minutes, most of it
    building in `tip` behind up to 15 agent sessions, so each round tested a tip
    that predated the fixes for what the round before had found.
  - Express runs and release builds can borrow idle tip cores. Landings and
    agents can borrow from either reserve while its owner has no running or
    waiting work for it. A tip build gets its cores in the same scheduling step,
    and express work starts on its reserve without waiting. The scheduler
    shrinks elastic grants where possible. Fixed-size and minimum-size grants
    can overlap the reserve owner and count against the shared pool until they
    finish.
  - The reserve's cores come back when the grant is released, also for a grant a
    restarted daemon took over, whose `spec.json` grant names the reserve.
  - The `cores` line of `ignite status` shows how many cores are kept for tip
    builds, how many of those the builds hold, and how many cores agents and
    landings have borrowed from the reserves.

  The `reserve` field is left out of `spec.json` and of the host protocol when
  it is unset, so daemons of older and newer releases still read each other's
  files.

  The daemon derives the reserves at startup. Jarvis keeps 6 of its 18 cores for
  tip work and 3 for express work. Multivac keeps 3 of its 10 cores for tip work
  and 2 for express work. Cygnus declares 6 tip cores and has 2 express cores.

- Classes are enforced by what the daemon grants, never by the operating
  system's priority. Work run at low priority on this machine once got almost no
  CPU for hours.

- A grant can change while its command runs. Every command runs under a
  jobserver its supervisor keeps at the grant's size, whatever its first word,
  so a Cargo build started inside `uv`, `just` or a script follows the grant
  too. `CARGO_BUILD_JOBS` is then set to the most one command may hold, so the
  jobserver, not the starting grant, limits the build. The grant grows to what
  the command asked for as cores free up. Only a Cargo command that only
  compiles gives cores back, one per second, while a higher class waits, or
  while a request of its own class waits and it holds more than its share of the
  machine, and takes them again afterwards. Test threads stay at the number the
  command started with. A command that can use more threads is told when its
  grant grows, through the file `IGNITE_CORES_FILE` names. A restarted daemon
  keeps resizing the grants of the commands it takes over. Windows has no
  jobserver, so there a grant keeps its first size.

The daemon also records each command's peak memory, and delays a command whose
usual peak (the median of its last nine runs) is more than the free memory,
while something else runs. For a command that starts process groups of its own,
as cargo-nextest does for each test, the recorded peak leaves those out.

### Memory limits on Linux

On a Linux machine with a systemd user manager, each command that a supervisor
starts runs in a systemd scope (a control group for processes that systemd did
not start) with memory limits. The scopes are in `ignite.slice`, which has
limits of its own. The daemon sets those each time it starts, and gives the
scheduler the smaller of the machine's free memory and the slice's.

| Limit                    | Memory               | Swap               | On cygnus (31.2 GiB) |
| ------------------------ | -------------------- | ------------------ | -------------------- |
| One command              | 2/3 of the machine's | 1/8 of its limit   | 20.8 GiB             |
| All of Ignite's commands | 5/6 of the machine's | 1/16 of the memory | 26.0 GiB             |

The reasons for these sizes:

- One command may use the same share of the memory as of the cores. The largest
  peak recorded on cygnus by December 23, 2026 was 6.9 GB, so ordinary work is
  far below the limit. On December 19 a test program grew to between 16 and 27
  GB on each run. All commands then shared one limit of 26 GB, and the kernel
  also ended compilers and Ignite's own processes.
- The sixth that no command can use is for the daemon, the hub connection, ssh
  and the desktop. Cygnus ran with a limit of 26 GB on all of Ignite's work from
  December 6.
- The swap is small because a machine that swaps heavily stops answering long
  before its memory runs out.

When a command reaches its limit, or holds the most when the slice reaches its
own, the kernel ends everything in its scope, including processes that left its
process group. The supervisor is outside the scope, so it writes the result,
which has no exit code. The run directory's `out-of-memory` file and the last
line of the output say what happened. `ignite run` prints it, and so does a
check that did not finish because of it. A worker's turn has the same limits,
but there the kernel ends only the largest process, so the worker sees that its
command was killed and goes on.

The scope also ends what a signal to the command's process group misses. When a
command is ended, by its hang limit or a signal, its supervisor kills everything
left in the scope. A command that exits by itself keeps what it started, such as
a server that later commands use.

A command runs without these limits where no scope can be made, such as in a
cloud container, on macOS and on Windows. The supervisor's log says so on Linux.

These limits do not protect a machine from a fault in the kernel. On December
23, 2026 cygnus stopped answering after `kswapd0`, the kernel thread that frees
memory, crashed at 7:46 AM. The machine still had 10 GB available at 8:00 AM.
`journalctl -k -b -1` shows such a crash as `BUG:` or `Oops:`. Look for it
before you search for a command that used too much memory.

### Restarts and shared resources

A daemon that restarts while commands run registers their cores and resources
again, so an exclusive resource is not handed out twice.

Check families name shared **resources** such as the oracle engines and
benchmark virtual machines. The daemon holds each resource to its capacity:

```toml
[machine.jarvis.resources]
oracle = 1
bench-vm = 1
```

Use `per_core` for a resource that scales with logical cores. The scheduler
rounds down and keeps a capacity of at least one on machines that can run checks
using the resource. A resource with a fixed count goes in the machine's table.

A long experiment registers the same way, so the scheduler counts its cores:

```sh
ignite run --class batch --ticket TIX1T.12 -- just tournament --games 2000
```

## Cost in instructions

Ignite measures what work costs in CPU instructions retired, not in seconds,
wherever the operating system reports them. Seconds on this machine measure its
load.

macOS counts the instructions each process executes and reports the total when
the process exits. Six compiles of one synthetic crate on jarvis:

| Run                  | Wall seconds | CPU seconds | Instructions (billions) |
| -------------------- | ------------ | ----------- | ----------------------- |
| Quiet, 3 runs        | 6.3 to 6.6   | 6.5 to 6.7  | 108.41 to 109.00        |
| Beside 24 busy loops | 11.1 to 11.5 | 8.3 to 8.6  | 108.47 to 108.58        |

Wall time rose 75% under load and CPU time 30%. The instruction count moved by
0.2%, or 0.6% counting the first run.

How Ignite uses this:

- Each supervisor reads its command's instructions, CPU seconds and peak memory
  from the operating system when the command exits. The operating system gives
  an exact total for a direct child only, so for a command that starts processes
  of its own the supervisor also reads those descendants while they run: four
  times a second on macOS, and every 2 seconds on Linux. A reading on Linux
  opens a file for every process on the machine, and the leader's record there
  already holds the CPU time of every descendant that was reaped, so frequent
  readings cost 6% of a core per supervisor and added nothing to a normal
  command's total. Peak memory on Linux can miss a peak shorter than 2 seconds
  that several processes reached together.
- The CPU seconds come from the leader's record, whose child fields total the
  CPU time of every descendant reaped back up to it, however briefly it ran. The
  supervisor adds the descendants that the leader's record cannot hold: those
  still running at the last reading, and those whose parent had exited (launchd
  reaps them). This matches `/usr/bin/time -l` for the same command.
- The undercount that remains is in instructions: `rusage_info` (every version
  through V6) has child fields for CPU time, wakeups and page-ins of reaped
  children, but none for their instructions, so no total for a command's
  finished descendants exists to read. A descendant's instructions are counted
  up to its last reading, and one that starts and exits between two readings (a
  100 ms `cc` run, or a cargo-nextest test process) adds none. Commands made of
  long compiler runs lose little; one that starts thousands of tiny processes
  can read low. A count that is low against the command's CPU seconds shows this
  error.
- When the command's leader exits, the supervisor reads the group one last time
  and ends every process still in it, as Windows does through the job object.
- Each compiler process is counted by the `RUSTC_WRAPPER`, and each Rust test
  process by a Cargo target runner, so costs are known per crate and per test.
  The daemon's builds and each `nextest` family's `run` command get both, with a
  units file of their own, and the units are stored on the command's record.
  (cargo-nextest's `--list` calls also pass through the runner and appear as
  units of mode `run`.)
- Where one process runs many checks, as pytest does, the process's instructions
  are divided among its checks by the seconds each reports.
- A `nextest` family's checks are each charged the cost of their own test
  process, which the runner names by the `--exact <test>` argument it was given.
  A check whose process was not recorded (no runner, or a binary id the units do
  not match) is charged an equal share of the command's usage, as a `jsonl`
  family's checks are.
- Windows reports no instruction count. Cygnus records CPU seconds, and a
  check's cost for scoring comes from the Macs' records. A machine that cannot
  count instructions never measures or records a rebuild count, because a total
  over uncounted compiler units would read as a rebuild that costs nothing.

## Checks

A check is the unit Ignite schedules, caches and scores. This section covers how
checks are declared, how their inputs are hashed and how results are reused.

Checks are of two kinds, and the difference decides everything about where they
run:

- A **regression check** gives the same answer for the same tree. A failure
  blames a commit. It may block a landing.
- An **exploration check** searches at random: generated oracle scenarios,
  sampled cards, fuzzing, enumerating decision sequences. A failure is a newly
  found bug, usually older than the commits under test. It never blocks
  anything. See [Exploration checks](#exploration-checks).

### Declaring a family

Each check family is declared in `ignite/checks/*.toml`. The declaration names
the inputs, build products, platforms and commands for the family.

`ignite/checks/script.toml` declares the shared script checks and the app
families. `native-app` starts the desktop client headlessly. `native-ios` builds
an unsigned Simulator app on macOS, and `native-android` builds an Android APK
once, on macOS or Linux. `ignite/checks/client.toml` declares the native
workspace's build, source, replay, corpus, interface and frame checks.

```toml
[family.rust]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["rust-tests"]
inputs = ["crate-closure", ".config/nextest.toml"]
```

```toml
[family.native-app]
kind = "regression"
adapter = "jsonl"
platforms = ["macos", "windows"]
needs = ["python-env"]
list = "uv run --quiet --project tools python -m vellum_tools.ignite.native_app list native-app"
run = "uv run --quiet --project tools python -m vellum_tools.ignite.native_app run native-app {checks}"
# See ignite/checks/script.toml for the full inputs list.
```

The fields:

- `kind` is `regression` or `exploration`.
- `adapter` says how results are read. There are two: `nextest` for Rust tests,
  and `jsonl` for every other command. See
  [Reporting results](#reporting-results).
- `platforms` is `any` when one pass on any operating system is enough, as for
  pure engine logic, or a list when the check must pass on each one named. A
  table such as `platforms = { any_of = ["linux", "macos"] }` means one pass on
  any one of the systems named, which must be at least two with no repeats. The
  first is the family's home platform. Dispatch offers a ticket that needs the
  family to a machine of any listed system. Tip verification runs it only on the
  home platform, exactly as it runs `platforms = ["linux"]`, and
  `defer_platforms` (whose entries must be in the list) keeps the same meaning.
  A landing gate on any listed system runs it only when the change touches its
  `dispatch_paths`, never for its `inputs` alone, so a Mac does not run a Linux
  cross-build for every change to the client. Results are keyed by the system
  that ran them, so a gate's pass on a Mac does not stand in for the home
  platform's pass at the tip.
- `needs` names build products. `resources` names shared resources.
- `cores`, when set, is what a `run` command asks for instead of the machine's
  usual share, for a family whose work runs elsewhere, such as in a virtual
  machine, while its own process only waits.
- `inputs` lists what the checks read: path patterns, `crate:<package>` for a
  package with every dependency in the configured Cargo workspaces,
  `crate-lib:<package>` for the same without dev-dependencies or each package's
  `tests/`, `benches/` and `examples/` directories, and `crate-closure` for
  `crate:<package>` computed per test from the package that holds it. The lock
  file, the toolchain version and the family's own commands are always included.
- `dispatch_paths` can specify the paths that make this family a requirement for
  ordinary tickets. It defaults to the path patterns in `inputs`,
  `package_inputs`, and `digest_inputs`, except for a family deferred on every
  platform it lists, which defaults to none: its results hold nothing back and
  tip verification runs it after the landing. The family's checks still hash
  their declared inputs.
- A `nextest` family's checks also hash what their builds were observed to read,
  so `inputs` names only what its tests read at run time. See
  [Observed inputs](#observed-inputs).
- `package_inputs` maps a package to what only its checks read beyond `inputs`,
  in the same syntax except `crate-closure`, as in
  `vellum_card_build = ["rust/cards/**"]` under `[family.rust.package_inputs]`.
  Only the checks that package holds hash those entries, so the family's other
  checks keep their cached results when the files change.
- `list` prints the family's checks, each with any inputs of its own. A check
  that reads something no file holds, such as the commit subjects since the
  branch left staging, also prints a `digest` of it, which enters its input
  hash. `run` runs the checks named. A `jsonl` family's `run` gets
  `IGNITE_NARROWED` when its `list` got `IGNITE_GATE_PATHS`. Without it, a check
  must read everything that the whole listing names: a run that reads only what
  differs from `staging` would otherwise store its pass for the whole tree. In a
  `nextest` family's `list` and `run`, `{packages}` stands for Cargo's arguments
  that select packages, as in a product's build: `-p` for each package of the
  checks a run runs, or the whole workspace less the `exclude` of the first
  product in `needs`. cargo-nextest compiles every test binary of the packages
  it selects before it lists or runs, so a run of one package's tests that
  selected the whole workspace compiled every package's. A run selects the whole
  workspace when building its packages alone would enable other features on
  shared dependencies.
- A landing's comparison of named checks, and an `ignite test` whose every word
  is `<family>:<package>::<target or module>::<start of a name>` for one package
  of its family, build, list and run only the test binaries that can hold those
  names: the integration test the word names (`--test`) and, when the package's
  library has unit tests, those (`--lib`), since the two spell their checks
  alike. A substring, a glob, a target behind `required-features` or a package
  with tested binaries or examples builds every test binary. A listing of some
  binaries is never saved as the package's listing.
- A listing is kept under the family's name and the hash of everything `list`
  can read, in the daemon's memory, its local database and the hub, so a listing
  one machine made serves every machine whose tree has that hash. A listing is
  also checked against its checks' own inputs and the folders holding them. A
  listing with no checks, with refused checks, or with a digest in a family that
  declares no `digest_inputs` is never kept, so `list` must read nothing beyond
  the family's inputs, the products it needs and what its checks print as their
  own inputs.
- A tree that asks for a `jsonl` family's listing while another tree of the same
  daemon is making it, for the same hash, class and stage, waits and takes its
  checks, or the failure of its `list` command, instead of running it again.
- A family with `machine_relative = true` measures this machine, and each
  check's digest names the machine's calibration. Tip verification keeps its
  listing under a hash that also names the commit and the operating system, so
  other verifiers can key its checks. The machine that runs the checks lists the
  family itself, to observe its own calibration, but only once per commit: a
  later tip round at the same commit uses the listing this daemon made there.
  Each round lists every family again while a commit waits, and listing the
  frame counts needs the whole client build. In a landing tree that idle work
  had moved to another commit in between, each round rebuilt the client. A
  listing that prints no digest says it cannot measure this machine, such as
  when the machine has no recorded calibration, and each check it lists is
  refused. The landing gate leaves such a family to tip verification on the
  machines that can measure it, and names it on an `unmeasured` line, when the
  change edits none of the family's `dispatch_paths` and fixes none of its
  checks' regressions. Otherwise the refused checks are incomplete and refuse
  the landing, since the change may be what broke the measurement. Before this,
  every landing on a machine without a calibration was refused until someone
  recorded one.
- A family with `native_tier = "scheduled"` is left out of the gate and the
  candidate, and its canonical host verifies a pinned `master` every
  `schedule_hours` hours instead. Such a sweep normally runs as idle work, which
  never starts while the machine is over 70% busy. Six hours after its start
  time it borrows one core from the tip reserve and prefers a landing tree that
  nothing stops. With `schedule_reserved = true` it does so as soon as it is
  due. The Windows and Android sweeps use this because, as idle work on a fully
  loaded fleet, most of them had never verified a `master`. When one host gains
  several daily sweeps at once, the hub spreads their first deadlines evenly
  over the next 24 hours, and each keeps its time of day after it passes, so
  they do not all queue at the same moment. A sweep stores its results after
  each command, so a restart or a host going offline loses only the command in
  flight. A command runs at most 256 checks, or one check of an exploration,
  whose checks take minutes each: all 44 `client-corpus` checks once ran as one
  four-hour command that stored nothing when its host went offline.
- When something outside a sweep ends its check command, as a signal does, the
  attempt counts as stopped, as when a landing takes its tree. The sweep keeps
  its `master` commit and is not counted as stuck. A command ended at its hang
  limit, a failed build and a failed listing still count as stuck, so the next
  turn may take a newer `master`. Until 2026-12-24 an ended command counted as
  stuck, and a `client-corpus` sweep on cygnus began again on a newer commit
  after a command exited with code 143.
- A failed check is a result like a pass, so it ends no sweep and holds none
  back. A fault that an exploration check finds is filed in the family's
  findings ticket and is not played again on the same inputs.
- A check that a scheduled sweep fails goes to the open regression or release
  train repair that already owns it. Failures that no ticket owns share one
  `native-repair` ticket for each family, platform and `master`, whose gate
  includes every one of them, and a retry keeps that ticket. It is `tier:light`:
  of the first 44 that closed, about 35 found that a fix had already landed. One
  nightly oracle sweep once failed 37 checks: a ticket for each used up the
  hourly filing allowance, and several workers chased the same fault. The ticket
  closes only when the sweep has passed every check it owns, or a landing proves
  each one repaired. Otherwise upkeep reopens it for the rest. The exception is
  a close by a worker whose own claim landed nothing: it stays closed while the
  sweep fails the same checks at the same `master`, even if an earlier claim of
  the ticket landed something. The ticket requires an operating system only when
  the family's published declaration names exactly one, as for an ordinary
  regression: a failure of a `platforms = "any"` family that a Linux sweep found
  can go to a Mac. Fifteen repairs of one Linux oracle sweep once queued behind
  one machine while the Macs had no eligible ticket. A family without a
  published declaration keeps the sweep's system, and upkeep brings older
  automatic requirements up to date but keeps one set by hand. A failure whose
  result names a platform is still proven repaired only by a pass on that
  platform.
- A `native-repair` ticket whose fix has already landed but has not reached
  `master` waits for the sweep instead of being closed. Two workers once spent
  about 27 minutes between them proving that a commit already waiting in the
  release train fixed a sweep's failures; each closed its ticket, and upkeep
  reopened both within minutes because the held-back `master` still failed. The
  worker runs `ignite release --hold-until sweep:<commit> -m "<note>"` with the
  fix's commit, which the ticket's text also says. The hub refuses it unless a
  landing that was not reverted holds the commit and the failing `master` does
  not contain it yet. The ticket stays open with its failures and its gate, but
  is deferred for up to 48 hours, so dispatch offers it to nobody and upkeep
  files no second ticket. Once the fix is promoted, upkeep makes the sweeps of
  the ticket's failures due at once rather than at their next scheduled run.
  Only a sweep that passes every check closes the ticket. The hold ends, with a
  comment, and the ticket is offered again when a sweep still fails one of its
  checks at a `master` that contains the fix, when a check the ticket did not
  list fails, when the fix is reverted, or after 48 hours. Promotion never waits
  for this sweep. A ticket closed without a landing still reopens for a failure
  at another `master`, as above, and a reopened ticket drops any earlier wait.
- `list_needs` names the products `list` reads, when that is fewer than `needs`.
  A family whose `list` reads no build output says `list_needs = []` or names
  only its Python environment, so listing it never waits for a build: Vellum's
  clippy family lists one check per package from `cargo metadata`, and waiting
  for the `clippy` product made a one-line card change build clippy only to list
  it.
- A JSONL family with checks named `family:group/path` can set `list_groups` to
  an array containing a command and its arguments (the key was
  `test_list_groups` until it served replays too, and that name still works).
  The command prints a JSON object such as
  `{"groups":["red","red-fox","blue"],"reserved":["fixtures"]}`. Together the
  arrays must cover every group in the current tree, because a comparison with
  `staging` takes a check whose group is in neither as one the tree does not
  have (see "A check the change adds" below). Each check name has only one
  colon. The ordinary list command must accept one or more names from `groups`
  as trailing arguments and return those groups' checks in full, including their
  digests and failures. The index and checks must depend only on the normal
  listing inputs. Keep groups in listing order. `ignite test family:red/` can
  then list just `red`. A request for `family:red` still lists the whole family
  because it also matches `red-fox`. Reserved groups and globs in the group name
  also use full discovery, and so does a name without a prefix in a family that
  declares no `list_cpu_seconds`. Only the local machine remembers partial
  listings. A landing's recheck does the same for a check it runs by name,
  unless it rechecks the whole family. A listing with a `{stage}` can have
  groups, because the key of a partial listing covers the stage's command and
  history.
- `list_cpu_seconds` says how many CPU seconds listing the whole family takes,
  for a family whose `list` does its checks' work. When a cloud container's
  cores (`[pool.cloud] cores`) would need more than half the command's hang
  limit for that, the container never starts it. `ignite land`, `check` and
  `test` then say on their `left` line that the family is left to tip
  verification, which lists it whole. The container still lists the files a
  change edits (`gate_list_paths`) and the groups that named checks belong to
  (`list_groups`). A command whose names only that family could hold exits 1, as
  nothing ran for them. Vellum's `script` family sets it: in the 48 hours to
  2:37 PM Pacific on 2026-12-23, containers started its whole listing 11 times
  and each was stopped at 30 minutes without a verdict. `ignite test` of a
  family that declares it lists, for a name without a prefix, only the groups of
  the checks that the name matches in the family's newest listing. A name that
  matches none lists nothing of the family and gets the `left` line, and a group
  that the tree lacks is skipped. Before it lists such a family whole, for a
  glob or a name that several groups begin with, it prints the CPU cost and the
  groups named after the files that the branch edits. On every machine,
  `ignite land` and `ignite check` leave the family in the same way when the
  declared cost is more than `[gate] total_cpu_minutes`, the CPU that a whole
  gate may spend. They then list the files the change edits together with the
  groups of the checks they must name: those of a regression the ticket repairs
  and of recent product catches. The `list` command gets the paths in
  `IGNITE_GATE_PATHS` and the groups as arguments, and prints the checks of
  both. This holds even when the gate runs with full coverage or the change
  deletes such a file. A listing of part of the family is never kept as the
  family's own, so a check it leaves out keeps its last result and is not taken
  for a deleted one. `ignite test` and a landing with `--retire-check` for one
  of the family's checks still list the whole family on a fleet machine. A
  release train lists the files it edits, and sweeps of `master` list the family
  whole once in 12 hours (see
  [Deferred checks after promotion](#deferred-checks-after-promotion)). On
  December 24, 2026 the gates of one landing spent 10, 20, 12 and 32 minutes
  listing every card of `script`, and it lost five landings to conflicts that
  arrived meanwhile.
- `list_without_resources = true` lets `list` run without the family's shared
  resources when it does not use them. The benchmark families use it to list
  checks while the virtual machine is busy, and the `oracle` families to list
  scenarios while another command plays some in XMage and Forge. Their run
  commands still reserve the resource.
- `list_inputs_complete = true` says that what `list` prints, each check's own
  inputs included, depends on `list_inputs` alone, as with one check per project
  or per Cargo package. Such a listing has no sources hash of the files its
  checks read, so a change to them reruns the checks without listing the family
  again. It takes effect with `gate.zero_extra_builds`, and needs a `jsonl`
  family without `digest_inputs`. Do not set it when `list` finds checks or
  their inputs by reading files outside `list_inputs`.
- `listing_ignores_comments = true` says that what `list` prints cannot depend
  on the comments in a Rust file, as with test names or what a built program
  does. The family's listing hash and its listing's sources hash then cover each
  `.rs` file by its code with comments and layout removed, so a change that
  edits only comments keeps the kept listing and builds nothing to list. The
  checks' own input hashes still cover every file whole, since a comment can
  change what a check finds. A `list` that reads Rust source text itself must
  leave comments out of what it prints, as the `recording-references` family's
  adapter does with the card names it finds.
- A `nextest` listing also keeps, for each package whose tests it can hold, a
  hash of what can change that package's test names: the package's own files
  (its manifest among them), its observed reads, the manifest of every member of
  its workspace that depends on it directly or through other members (which can
  enable its features), the workspace's root manifest, the toolchain, Cargo and
  nextest configuration, the family's path inputs and the package's
  `package_inputs`. The lock file and the manifests of other members are left
  out: with no procedural macros, the locked versions of external crates cannot
  change a package's test names, so adding a dependency to one member lists that
  member and its dependents alone. The checks' own input hashes still hold the
  lock file, so a lock change still reruns them. A tree that misses the kept
  listing compares the family's newest listing package by package. When no
  package changed it serves as it is, and nothing is built or listed. When some
  did and `list` says `{packages}`, only those packages are built and listed,
  and their tests replace theirs in the newest listing, which is then kept for
  the tree's inputs. When those packages have other features alone than in their
  workspace, the `scope_dependents` that depend on them are added if that avoids
  building the whole workspace. A package gets no tests from another package's
  code here, since the repository has no procedural macros and no exported macro
  writes a test; a workspace where one did could not use this.
- The listing that an agent's `ignite test` makes for a name lacks the other
  packages' tests, so it is not kept as the family's. The daemon remembers what
  it found of each package, per tree, under that package's hash. The tree's next
  name lists only the packages that this does not answer. An edit to a
  dependency changes no test name, so the listing is reused, and the run's build
  still recompiles what depends on the edit. A machine with no newest listing
  has nothing to hash against and lists each name's packages afresh.
- The gate of a landing lists a `nextest` family for the packages the change
  edits. A focused `ignite test` saves the last package listing for that family
  and tree in the local database so the gate can read it in a separate process.
  The gate also remembers its own listing in memory for the next pass if the tip
  moves. It reuses either listing only when the packages, the family's listing
  hash and the files the builds were observed to read are unchanged and the tree
  still holds the packages' build. The gate keys each check again at the new tip
  and requires a verdict for those inputs.
- In the landing gate and in `ignite check`, a family that misses its kept
  listing and needs a product that is not current in order to be listed is first
  answered from its newest listing on the machine, without building. The gate
  keys that listing's checks at the tree and uses them only when the listing's
  sources hash still matches and every check has a passing cached result;
  otherwise it builds and lists the family as usual. `ignite test` does the same
  for the checks it names: each must be in the newest listing and have a passing
  cached result, since a name the listing lacks may be a new check. A family
  listed per stage, a gate listing of the changed paths alone, a
  `machine_relative` family and any tip round are always listed afresh, because
  their newest listing may hold fewer checks. The listing used this way is not
  kept for the tree's inputs, so the candidate still lists the family afresh.
  Each build left out this way is sent to the hub as a record of verb
  `build-skipped`, with no usage and the `build_reason` the build would have
  had. The build report (`/checks/builds`) counts them under `skipped`, priced
  at the mean CPU of the product's builds for the same reason in the window. A
  build has the reason `repeated-inputs` when another tree on the machine
  already holds the product built from the same inputs. The builds of a tip
  round and of an audit keep their own reasons. Any other reason stands for a
  build that no other tree holds from the same inputs.
- `listing_uses_compile_inputs = true` lets a nextest family compare package
  listings using package sources, Cargo and nextest configuration, and observed
  compile reads. Use it when the family's declared inputs and package inputs
  supply runtime data and all other listing inputs are observed during
  compilation. The declared inputs still scope and key the tests themselves.
- `digest_inputs` names the files a check's `digest` is computed from, beyond
  `inputs` and the inputs of the products in `needs`. With them declared, the
  family's listing is kept under a hash that covers them, and a landing that
  touches none of them leaves the family out of scope. A check that carries a
  `digest` also leaves these files out of its own input hash where it would only
  inherit them from a product it needs, since its digest already says what of
  them it reads. A product input that is a directory holding them is then hashed
  by its other files, so a sibling file's edit still changes every check's key.
  The product's build, the listing, checks without a digest, and the family's
  `inputs`, `package_inputs` and each check's own inputs still hash them whole.
  A `crate:` or `crate-lib:` entry stands for the paths it resolves to, so a
  family can name the same crates as the product its digests come from, and an
  edit to a package that product never builds leaves the family out of scope.
  The default trigger of `digest_changes_run_in_gate` reads only path entries.
  Vellum's `script` family uses this: its listing already plays every card
  moment to learn the moments' names, so each moment's check carries a digest of
  what its play produced, and an engine edit reruns only the moments it changed.
  Its `digest_inputs` name the crates of `engine-cli`, so an edit to a benchmark
  crate or to an engine crate's tests does not replay every moment to relist it.
  Vellum's `card-scenarios` family names only the card files and the list of
  unproven cards as `digest_inputs`: each card's check lists its own card file
  and the files of the cards its hand-written scenarios name as its own inputs,
  and hashes what decides its generated scenarios (their starting positions,
  what is done from each and the definitions of the cards there) into its
  `digest`, so an edit to one card file reruns only the checks that read it.
- `list_names` is a second listing command for a family whose `list` does a lot
  of work for the digests. It prints the same checks from the checkout alone,
  each with its own file and no `digest`. Ignite runs it instead of `list` in a
  landing, `ignite check` or `ignite test` when the change edits something that
  every check hashes beside the `digest_inputs`, because every check's key is
  new then, whatever its digest. Such a check hashes the `digest_inputs` whole,
  so a later edit to any of them runs it again. The listing is never stored as
  the family's list of checks. The machine that made it keeps it to say which
  files the family can read, so that a landing on a machine with no other
  listing can carry the family over after a conflict in a file it cannot read. A
  change that deletes a file of `digest_inputs`, a release train's repair and
  tip verification run `list`: the first needs to know which checks read the
  file, and the others store results for later changes to `digest_inputs` alone.
  The family must not set `digest_changes_run_in_gate`,
  `own_inputs_run_in_gate`, `gate_list_paths` or `rule_inputs`, which choose
  checks by what `list` prints. Vellum's `card-scenarios` family uses it: until
  2026-12-24 each pass of a landing that edited the engine generated the
  scenarios of all 11,000 cards to list them, which took about two minutes in a
  cloud container.
- `check_inputs` names every input a `jsonl` family's checks may print of their
  own, each exactly as a list line writes it. A landing whose tree has no kept
  listing of the family then judges it by these and its declared inputs, as it
  judges a family with a kept listing by what its checks printed, and leaves it
  out of scope when the change touches none of them. Without it, such a family
  is listed to find out, which happens whenever no machine has kept a listing of
  the tip the change is based on. A listed check that prints an input not named
  here is refused, so the declaration cannot fall behind `list`. A family judged
  this way is not kept in scope by a check named after a file the change edits,
  so a family whose checks are named after files leaves this empty. Vellum's
  `script` family uses it: in the 24 hours to 9:13 PM Pacific on 2026-12-09, 55
  of its 119 gate runs listed it, playing every card moment, in landings that
  edited nothing it reads.
- `gate_skip_under = ["extensions"]` lets a JSONL family skip discovery when
  every changed path lies under one immediate child, such as
  `extensions/editor/`. Each entry is a literal parent directory. Include a
  parent only if the adapter cannot add inputs or file-named checks for those
  edits beyond the declared inputs. The gate checks the whole diff, including
  deleted paths. An empty diff, a file directly under the parent or edits in two
  children use ordinary selection. A listing that shows a reader, a required
  check or an unresolved listing key prevents this shortcut. Tip discovery is
  unchanged.
- `own_inputs_run_in_gate = true` runs a check in the landing gate, outside the
  budget, when the change touches one of the inputs its list line names for
  itself. See [Where regression checks run](#where-regression-checks-run).
- `gate_inputs` maps a check-name prefix to path patterns. A check whose name
  starts with the prefix runs in the landing gate, outside the budget, when the
  change touches one of the patterns. It does what `own_inputs_run_in_gate`
  does, for a few named checks of a family whose other checks keep their scores.
  Such a check is held neither to its family's share nor to the CPU limit.
- `gate_inputs_run_on_replay = true` also runs those checks on the replayed
  commit of a landing by verdict, when the commits landed since its gated base
  touch their inputs too. A family that is not declared `builds = true` is
  otherwise not run on a replay. Vellum's `pytest` family sets it for the tests
  of the translator of card data: on 2026-12-24 a landing's tests passed on its
  gated base and failed on `staging`, where another change to the translator had
  landed 19 minutes earlier, and the next landing was refused for them. Before
  the replay lists such a family, it asks the family's newest listing which of
  those checks it would run. When the answer is none, it neither lists the
  family nor builds what a listing needs, and records each build left out as
  `build-skipped`. It uses that listing only when the checks' own files were the
  same at the gated commit, no edit since can add a check, and neither side
  touches what the listing or its programs are made from, apart from
  `digest_inputs`. Otherwise it builds and lists as before. Because a replay
  picks checks by what the change itself edits, a narrower prefix can spare some
  of an `always = true` family's checks. Vellum's `module` family gives
  `module:boundary` every file and its module roles only `modules/**`,
  `ignite/checks/modules.toml` and the family's `inputs`: a replay of a landing
  that edits none of those runs no module's Clippy or tests.
- `gate_inputs_direct_nextest = true` lets a gate batch containing only tests
  named by `gate_inputs` run with `list_needs` alone. Use it only when those
  tests need none of the data the wrapper prepares. Ignite starts the command at
  `cargo nextest run`, keeping all its arguments. The first product of
  `list_needs` and `needs` must be the same. Mixed batches and verification
  after landing still use the wrapper.
- `scope_dependents` lists package-name globs, such as `["*_tests"]`. With
  `[gate] zero_extra_builds = true`, the landing gate builds and lists a
  package-scoped family's edited packages, and with them each package of the
  same directory that matches a glob and depends on an edited package, directly
  or through others. A workspace that keeps a library's tests in a separate test
  package uses it: without it, a change to the library builds only the library,
  and every test of it is left to the tip.
- `gate_edited_packages = true` scopes an `always = true` family whose compiled
  product accepts `{packages}` to the packages the change directly edits (plus
  `scope_dependents`) under `[gate] zero_extra_builds = true`, leaving unedited
  downstream packages to tip and train verification. A package also counts as
  edited when one of its Cargo targets has its root file (`src_path` in
  `cargo metadata`) in another package's directory, and the edited file is in
  the directory of that root file or below it. For example,
  `vellum_kernel_tests` compiles `vellum_kernel/src/lib.rs` with its unit tests,
  so an edit under `vellum_kernel/src/` lints both packages. Changes that edit
  no member package, touch a non-crate input of the family or its product, or
  repair a regression of the family still build the whole product. A replay
  under `[land] recheck_builds` follows the same rule for the change: of the
  family's checks whose inputs both sides touch, it runs those of the packages
  that the change edits, counted in the same way, plus `scope_dependents`,
  leaving downstream packages edited only by landed commits to tip and train
  verification. If the change itself touches a non-crate input, the replay runs
  every check whose inputs both sides touch. Until December 25, 2026, replays
  first ignored the setting and then included packages edited by landed commits,
  which pulled high-fan-in downstream packages and all 44 card packages back
  into small card and engine replays.
- `build_cfg = "<name>"` says that the family's build passes `--cfg=<name>` to
  the compiler. A package can keep a dependency under
  `[target.'cfg(not(<name>))'.dependencies]`, and then that build does not
  compile it, so the family's checks do not hash it either. A dependency that
  the package also has without the condition is still hashed. Declare it only
  when no build script of the family's packages reads the files of a dependency
  left out this way. Vellum's `clippy` family uses it: `vellum_cards` lists
  every card package in its registry, and 77 of the 244 changes that landed from
  3:10 PM Pacific on December 25, 2026 to 1:15 AM the next day edited it. Each
  pass of such a landing compiled all 44 card packages again whenever a landed
  commit had edited the card vocabulary. Clippy's builds now leave them out, and
  each card package keeps a Clippy check of its own. `client-boundary` uses it
  for the same reason: no card package names a protocol type, and a landing that
  edits the protocol waited for all of them.
- `listing_excludes` names the packages whose tests a nextest family's filterset
  never selects. When the landing gate's scope for the family holds only these,
  it neither builds nor lists for the family, since the listing would compile
  them and list no test. Name only packages that have tests: the gate reads from
  `cargo metadata` which packages have no test target, such as a library with
  `test = false` whose tests are in another package, and builds none of those
  for a listing. It leaves both kinds out when the change edits other packages
  too. Of the 2,227 commits to Vellum's engine in the four days to December 26,
  2026, 444 compiled such a library that no test of the change needed.
- `digest_changes_run_in_gate = true` runs a check in the landing gate, outside
  the budget, when its `digest` differs from the base commit's listing
  (requiring `adapter = "jsonl"` and non-empty `digest_inputs`). The landing
  machine's own run of such a check decides the gate, even when the family
  defers that machine's system: tip verification runs the family's other
  required platforms (named `platforms` minus `defer_platforms`) before `master`
  moves and files a regression for a failure there. A landing gate never asks
  for a result from another system, and dispatch infers no system from the
  family's digest trigger paths, so a change to a client profile or fault
  allowance lands on Linux, macOS or in the cloud. Until 2026-12-11 the gate
  required a cached pass on each other required platform, and such tickets
  waited hours for a Mac while Linux workers sat idle. A change keeps what it
  passed. After a gate runs a digest-forced check and it passes, the daemon
  remembers the check and the digest it passed at, for the ticket the gate lands
  (or, with no ticket, for the change's own files, beside the choice described
  in "The gate's budget belongs to the change"). A later gate of the same change
  does not force that check again while its digest is still the one it passed
  at: the plan scores it like any other check. This matters after a rebase over
  a client change or the worker's own fix, which give every check a new input
  hash, so none of the earlier results answer, and the whole forced set would
  otherwise run again. A check whose digest changed since its pass, or that
  failed, stays forced.
- `digest_gate_inputs` narrows that comparison to check-name globs mapped to the
  path patterns that trigger them. A scoped gate runs its matching checks when
  the base listing is unavailable, so a retry cannot compare the candidate with
  its own listing. A triggered key of `**` (every check) compares with the
  family's latest listing instead, as the default trigger does, because running
  every check of a large family would cost far more than the gate's budget.
  Vellum's interface family keys each fault allowance file to the checks at the
  window or variant it is named after, and an edit to a profile to a fixed
  sample of that profile's checks. Its single `**` key for the allowances made a
  change that edited a profile and any allowance file force every check of that
  profile's windows, tens of thousands of checks per gate.
- `rule_inputs` lists the files that hold the rules a `jsonl` family judges by,
  for a family that applies the same rules to thousands of recorded cases. When
  a change edits the code of one, its landing gate runs every listed check whose
  list line says `"rule_sample": true`, outside the budget and the gate's CPU
  limit, and builds what those checks need. Comments and `#[cfg(test)]` items do
  not count as code. The daemon remembers the rules the sample passed under, as
  it does the digests of forced checks, so a later gate of the same change runs
  the sample again only when the rules differ. The gate of a release train's
  repair leaves the sample to the train. The adapter lists the sample's checks
  even when its stage would leave them out. Vellum's interface family sets it: a
  check that has always passed scores too low for the gate to choose it, and on
  2026-12-23 two new rules landed while recordings that already existed failed
  them, which held a release train for 99 minutes.
- `always = true` marks a family that blocks every landing its inputs touch. See
  [Where regression checks run](#where-regression-checks-run).
- `always_when` narrows `always` to changes that touch one of its path patterns.
  For any other change the family's checks are scored. See
  [The always set](#the-always-set).
- `always_unless` lists path patterns that take a change out of the always set
  even when `always_when` matches it. Use it when another family is in the
  always set for those paths and finds the same faults. Vellum's
  `client-boundary` type-checks the client after a change to the protocol
  crates, except when the change also edits the client, because `client-clippy`
  then compiles the client anyway.
- `builds = true` marks a family whose checks fail when the code does not
  compile or type-check, such as Clippy and Pyre. A tip round runs these build
  checks first and ends when one fails (see
  [Tip verification](#tip-verification)). Formatting and the source rules are
  not build checks, and neither is Ignite's own lint: a change to Ignite's
  source lands checked on the exact tip, and a tip round does not wait on it.
- `covered_by` names a family whose checks find every fault this family's checks
  find. Tip verification then runs the covering family only. See
  [How long a round takes](#how-long-a-round-takes).
- `repeats` names a family whose checks of the same name run the same tests.
  `ignite test` leaves out a check that the named family also selected, and says
  how many it left out in a `repeated` line. A name with the repeating family's
  prefix (`<family>:<name>`) still runs it. Gates, tip rounds and scheduled
  sweeps are not affected. Vellum's `client-interface-nightly` repeats
  `client-interface`.
- `grows = true` marks a family whose `run` rereads the file `IGNITE_CORES_FILE`
  names and starts more threads when it rises, so its grant grows as cores free
  up. A build product takes the same field, and `ignite run --grows` does the
  same for one command.
- `single_batch = true` keeps all of the family's checks in a single tip batch
  (`0`) instead of cutting them by `tip.claim_seconds`, for a family whose `run`
  command checks the whole workspace regardless of `{checks}` (such as Clippy).
- `early = true` starts the family's checks in a landing's gate beside the
  listing of the other families, when the change puts the family in the always
  set. Use it for a lint whose build is small beside the builds that listing
  needs, because the two share one command's cores. See [The gate](#the-gate).
- `tip_claim_seconds = <n>` cuts the family's tip batches by a claim of `n` CPU
  seconds of recorded cost instead of `tip.claim_seconds`, for a family whose
  every command pays a large start-up. The hub still takes the family's measured
  start-up out of it. See [How long a round takes](#how-long-a-round-takes).
- `test_limit = <n>` caps how many of the family's checks one `ignite test`
  runs. Names that select more are refused before anything runs, with an example
  of a narrower name; `ignite test --all <names>` runs them all. The 3D client's
  interface family sets it: `ignite test client-interface:` selected every one
  of its 112,000 checks and cost up to 34,000 CPU-seconds a run.
- `test_limit_cpu_minutes = <n>` caps the recorded CPU time of the family's
  checks that one `ignite test` runs, for a family where most checks take
  milliseconds and a few take minutes, so a count would not fit. It adds each
  selected check's median recorded cost, leaving out checks with a cached result
  (none with `--rerun`). A check with no record counts as nothing, and nothing
  is refused when the history cannot be read. The refusal names the three
  costliest groups of checks (names up to their last `::`) and their minutes;
  `ignite test --all <names>` runs them all. The `rust` family sets 30: names
  such as `rust:*vellum_card*` also match every test of `vellum_cards`, and cost
  2.7 to 3.5 CPU hours a run.
- `stage` is the earliest place the family's checks may be chosen by score:
  `"gate"` (the default) in the landing gate when the score and the budget
  allow, `"tip"` only in tip verification within the tip's budget, and
  `"after-master"` only in tip verification after `master` moves. Whatever
  forces a check still runs it there: an edit to its own file, a deleted input,
  the landing that fixes its regression, the always set, and the family's
  `own_inputs_run_in_gate` and `digest_changes_run_in_gate`. A recent product
  catch does not force a held check. The gate's `tip` line counts such checks as
  kept out of the gate by their family's stage. Vellum's three families that
  wait on the single benchmark virtual machine set `"after-master"`: in the week
  to 2026-12-08 they spent 15,300 s of landing wall time and 80,900 s of tip
  wall time on jarvis, and a landing and a tip round queued behind each other
  for it.
- `budget` says what the family should cost, as an inline table such as
  `budget = { landing_seconds = 120, landing_billions = 500, tip_seconds = 600 }`.
  `landing_seconds` and `landing_billions` are the wall time and the billions of
  instructions the family's check commands should spend in one landing gate, and
  `tip_seconds` is the wall time they should spend in one tip round. A limit
  left out is not checked, and listings and builds do not count. The budget only
  reports: a family past it never refuses a landing or holds `master`. A gate
  prints a second `budget` line naming each family that went past its budget in
  that landing, with what it spent. A tip round keeps the families that went
  past `tip_seconds` in its record (`over_budget` in `tip_rounds.budget`) and
  names them on its log line. Before budgets existed, nothing said when one
  family cost far more than it should: on 2026-12-08 one family spent 653 s in a
  test-only landing, another averaged six times the whole gate budget per
  landing, and nobody noticed until `master` was six hours behind. Vellum sets a
  budget on its five costliest families in landings, at about twice each one's
  median per landing.

The domain tools in `tools/` stay as they are: the oracle exporters, the motion
capture, the card tools. They become commands that families run. What leaves
`tools/` is the orchestration around them.

### Reporting results

A family's `run` command writes one JSON line per check to the file named by
`IGNITE_RESULTS`. Ignite adds the cost and the input hash itself:

```json
{"check": "native-app:smoke", "outcome": "fail",
 "message": "native desktop smoke failed"}
```

The `nextest` adapter reads cargo-nextest's own machine-readable output, so Rust
tests need no change. For a Rust test, `crate-closure` is the package that
defines the test with every workspace package it depends on, development
dependencies included, as `cargo metadata` reports them.

Some runs produce no verdict, and Ignite never guesses one:

- A command that ends without reporting a check it was asked to run leaves that
  check `incomplete`, which is never a pass and never a failure.
- A `list` command that fails leaves the whole family `incomplete` for that run.
- A `list` line that names a check of the family that Ignite refuses, such as a
  name with a space in it, adds the check `<family>:listing`, which is
  `incomplete` and names the refused lines, so a family that loses checks this
  way never passes.
- A tool that judges a check in several steps may write a line per step, and
  marks each line but the last `"partial": true`. A check whose last line is a
  partial pass is `incomplete`, because its later steps never reported. A
  failure in any step stands.
- A line marked `"unkeyed": true` says that the check read something its input
  hash does not cover, such as a file missing from its declared inputs. Ignite
  counts the pass or failure for this run and does not store it, so the check
  runs again next time. If a check writes several lines, one marked line is
  enough. Each `run` command of a `jsonl` family is given
  `IGNITE_UNKEYED_RESULTS=1`. A daemon that does not set it is too old to know
  the field and would store the result, so a command must then not report such a
  check as passed.
- A failure whose measurement the command has stored, so that a second run would
  only print it again, says `"recorded": true`. Ignite takes it as confirmed. On
  December 24, 2026 the second run of a `counts` failure waited 58 minutes for
  `bench-vm` and then printed the stored count in 0.3 seconds.
- An `incomplete` check is run again, at most twice more. The hub files P1
  tickets for incomplete checks one per cause, never one per check. Each ticket
  opens with the cause and says how many checks wait on it, naming the first 20.
  A build that failed is one ticket per product, "Build fails: <product>", with
  the build's output. A build that the machine failed (one that never started,
  was ended from outside, or ran out of disk or memory) files none, because no
  change to the repository can fix it: the daemon logs it and the next round
  builds again. New and reopened build tickets wait an hour before a worker may
  claim them. The hub closes them if upkeep sees the build recover during that
  hour. An invalid manifest entry is one ticket per family and message. A
  command that ended without reporting some of its checks is one ticket per
  family. Such a cause is often gone at the next tip, so its new ticket also
  waits an hour (`defer_until`) before a worker may claim it. The hub closes any
  of these tickets once its checks report again: each check has a new result, a
  family that could not be listed has a new listing, or a tip the cause held
  back, or a later tip, verifies. A ticket's signature is its cause, so a later
  sighting comments on the open ticket. One run of a family on one machine at
  one commit files at most five tickets; further causes are comments on a single
  "Too many causes" ticket. Only tip verification files these tickets: the
  landing gate tells the landing session, and a fault the change did not cause
  is filed when the tip shows it. A landing or a tip that needs the checks waits
  for them.
- A command that says it cannot run on this machine, because a tool, a virtual
  machine or a download is missing, is `incomplete` with that reason and is not
  run again there. The ticket, one per family, names the machine. A command that
  runs past its hang limit likewise files one ticket per family. A `jsonl`
  command says it cannot run with `"reason": "cannot-run"` on the check's line,
  as in the example below.
- Each command is told its class in `IGNITE_CLASS` (`land`, `agent`, `tip`,
  `batch` or `idle`), so a family whose checks wait on a slow tool can wait
  longer outside the gate. A scheduled sweep of `master` is told `tip`, because
  it verifies a commit as a tip round does. The count gate stores a count only
  for a verified commit.
- Each `list` and `run` command is told its family in `IGNITE_FAMILY`. A tip
  round reads it to add what each family's check commands spent, for the
  family's `budget`.
- An `ignite test` command ends once four of its tests have reached
  cargo-nextest's time limit (`slow-timeout` in the workspace's
  `.config/nextest.toml`). Ignite runs those four once more, as it does any
  failure. Each other test without a result is `incomplete`, and its message
  names the tests that timed out. A landing, `ignite check` and a tip round run
  every test, because they need each verdict. On 2026-12-22 ten test runs in
  cloud containers took 48 to 65 minutes each: up to 40 tests, all slow for one
  reason, reached the 180 s limit two at a time, and then all ran again. The
  runs looked idle in their records, because the CPU time of a test ended at its
  limit was lost. The test runner shim now stays until it has recorded the test.
- A command that runs past its hang limit is ended with everything it started
  and is `incomplete` as hung. It is not run again, because a hung command hangs
  again, and its output lists the processes it left. Where the command has a
  systemd scope (see "Memory limits on Linux"), the scope is killed too, so a
  process that left the command's process group also ends. The limit is four
  times the command's slowest pass in 30 days, at least 15 minutes and at most
  40, and 30 minutes for a command with no pass on record. Time spent waiting
  for cores does not count, and neither does time whose last output line is
  Cargo's "Blocking waiting for file lock", since the lock's holder has a limit
  of its own: such a wait ends at two hours after the last output. Each machine
  keeps the pass times of its own commands, a family's `list` and `run` apart,
  so the limit fits that machine's speed.
- A failure to file a ticket or to reach the hub never changes a check's
  outcome.

A check that cannot run on this machine:

```json
{"check": "ios:smoke", "outcome": "incomplete", "reason": "cannot-run",
 "message": "no simulator runtime is installed"}
```

Ignite keeps the whole output of every command in a file. The output of a
failed, flaky or incomplete run is kept for 14 days, and other output for a day.

### Input hashes

A check's **input hash** identifies everything it reads. Two trees with the same
hash for a check must give the same result.

Git already stores a content hash for every file and directory, so Ignite does
not hash file contents itself:

- For a tree with uncommitted edits, Ignite adds the working files to a
  temporary index and asks git for the tree object, without touching the branch.
  This takes a fraction of a second.
- A directory input contributes its git tree ID, and a file input its blob ID.
- A check's inputs are its family's `inputs`, the `package_inputs` of the
  package that holds it, the inputs its own `list` line names, and the inputs of
  the products its family needs. A `nextest` family's checks take only the crate
  patterns of its products' inputs, and add what their builds were observed to
  read (see [Observed inputs](#observed-inputs)). A check with a `digest` takes
  its products' inputs without the files its family's `digest_inputs` names (see
  [Declaring a family](#declaring-a-family)).
- The input hash is SHA-256 over the sorted inputs, the family's commands, the
  toolchain version and, for a check that is not `platforms = "any"`, the
  operating system. The toolchain version is what `rustc --version` answers in
  the tree being checked, so trees with different pins keep separate results. If
  it does not answer, the tree cannot be opened and its checks are incomplete.
  Before December 27, 2026 a failed answer was hashed as an empty version, which
  trees with different missing compilers would have shared.

```text
$ ignite why rust:vellum_rules::tests::divided_damage::an_illegal_damage_target_loses_its_share --inputs
crate    vellum_rules   tree 4f1c9e0
crate    vellum_kernel  tree a02d77b
crate    vellum_card    tree 90be3f4   (+2 more crates)
file     rust/Cargo.lock  blob 5d0a1c2
hash     b7e2…41aa   passed on jarvis at 3a9e4c1, 2026-11-17 14:12
```

### Observed inputs

A family's declared `inputs` are a claim nothing enforces. A Rust test that
embeds a data file with `include_str!` reads a file outside `crate-closure`, and
the old way to say so was a path in the family's `inputs`, which every test of
the family then hashed. For `nextest` families Ignite instead hashes what each
test's build was observed to read. Tracing system calls is ruled out: on macOS
it needs root and a weakened System Integrity Protection, and it slows every
process.

- **Where the reads come from.** The compiler writes a dep-info file beside each
  compile unit (`<target>/<profile>/deps/<unit>.d`) that lists every source file
  and every file an `include_str!` or `include_bytes!` names. A build script
  names the files it reads with `cargo:rerun-if-changed=` lines in its output
  (`<target>/<profile>/build/<package>-<hash>/output`). The target directory is
  the first `outputs` entry of the family's first product.
- **When they are read.** Right after a fresh listing: `cargo nextest list`
  compiles every test binary it lists, so the dep-info of every unit the tests
  use is current. For each workspace package Ignite keeps the tracked paths its
  units name outside the package's own directory. A path is a file, or a
  directory when a build script watches one. Dep-info files that an earlier
  build with other features left behind are read too, which only adds paths.
- **Which build-script outputs.** A target directory also keeps the outputs of
  build-script runs that builds of other commits made. Cargo names a run's
  directory after the unit's dependencies, features and profile, not its source,
  so an old output can watch a path the current script no longer watches, such
  as `..`, which keys every package that depends on it over a whole directory. A
  list command that passes `--cargo-message-format json-render-diagnostics`
  forwards Cargo's messages, and its `build-script-executed` messages name the
  `out_dir` of every build script the build used, whether it ran again or was
  fresh. Ignite then reads only those directories. When the listing's output
  holds no `build-finished` message, Ignite reads every directory, which can
  only add paths. cargo-nextest's own `build-script-out-dirs` field is not
  enough: it leaves out packages without tests of their own.
- **Where they are kept.** In the family's kept listing, beside its checks. A
  listing is already kept in memory, in the local database and at the hub under
  the family's listing hash, which covers every package of the workspace, so one
  machine's observation serves every machine whose tree has that hash. This is
  ccache's depfile mode in two steps: the listing hash finds the listing, and
  the listing says which further files to hash. A `nextest` listing kept without
  observed reads, as older daemons kept them, is not used.
- **What a check hashes.** `crate-closure`, the family's other inputs, the
  `package_inputs` of its package, and the observed reads of every package in
  its closure. Its products' path inputs are left out: a product lists the files
  its build reads so that it is rebuilt when they change, and the observed reads
  already name every repository file a Cargo build reads. A product built by a
  script that chooses how the tests are built, such as Vellum 3D's, has that
  script in the family's own `inputs`.
- **When a listing no longer holds.** The observed paths join the listing's
  sources hash, so a kept listing whose observed files changed is listed again,
  which rebuilds the tests and observes them afresh. A build script may generate
  tests from the files it reads, so the listing itself depends on them.
- **Scope.** The landing gate counts a kept listing's observed paths among the
  family's inputs, so a landing that edits only an embedded data file still runs
  the tests that embed it.

Files a test opens while it runs leave no trace in dep-info, so the test opens
them through a helper of its workspace: `vellum_test_files` in the game's
workspaces and `ignite_core::test_files` in Ignite's own. Each takes a path
relative to the checkout's root.

Ignite's tests write their scratch files in a folder that
`ignite_core::test_files::temp_dir` makes for each test process in the system's
temporary directory. No test removes its folder, so the daemon's
`ignite-temp-upkeep` loop deletes, every hour, those that have not changed for 6
hours.

- **How a read is recorded.** For each run of a `nextest` family, Ignite sets
  `IGNITE_READS` to a fresh directory. The helper appends one line per read,
  `<binary id>\t<test name>\t<path>`, to a file there named after the test's
  process, with the binary and test as cargo-nextest names them
  (`NEXTEST_BINARY_ID`, `NEXTEST_TEST_NAME`). After the run Ignite merges the
  files into a read list per test, which is empty for a test that reported and
  opened nothing through the helper.
- **Where the lists are kept.** In the listing store, locally and at the hub,
  one entry per package, under `<family>#reads:<package>` and the package's
  coarse hash: the hash of its `crate-closure`, the family's commands and the
  toolchain. Code that could change which files a test opens is in the coarse
  hash, so one machine's lists serve every tree with the same coarse hash.
- **What a check hashes.** Two steps: the coarse hash finds the read lists of
  the package's last run, and the check's input hash covers the tracked files
  its list names, with everything above. A directory the test read with
  `read_dir` enters as its git tree, so an added file changes the hash.
- **A check with no list** is not looked up in the result cache. It runs once,
  and its result is stored under the hash that covers the files it was seen to
  open.
- **A list that changes between runs**, as when a data file names other files to
  open, is replaced by the newest run's list, and that run's result is stored
  under the hash the new list gives. Two machines that run different tests of
  one package at the same time may each keep only their own lists; a test whose
  list is lost runs once more.
- **Scope.** The landing gate counts every path the kept lists of a family's
  packages name among the family's inputs.

What observation does not see, which stays declared:

- Files a test opens without the helper. Vellum's `check-inputs` source rule
  fails a raw `fs::read`, `fs::read_to_string`, `fs::read_dir` or `File::open`
  in test code that opens the checkout (see
  [Auditing the cache](#auditing-the-cache)). A read made by library code that
  tests call, which cannot depend on the helper, goes in the family's
  `package_inputs` for the package whose tests reach it.
- Anything a `jsonl` family reads, including its Python adapter. Those families
  keep their declared inputs.
- A build that writes outside the product's first output directory: Ignite then
  observes nothing, and only the cache audits would notice.

### The result cache

The result cache maps a check and an input hash to an outcome. It is what lets
one global view save work:

- A pass is reused everywhere. The gate, tip verification and `ignite check` all
  look up before they run.
- A failure is reused on the machine that produced it, with a pointer to its
  saved output. `--rerun` forces a fresh run, and builds again over a remembered
  build failure. Each failure in a reply has an `output in <file>` line naming
  the saved output while the file exists. The `rerun` line of `ignite test`
  names `--rerun` only for a failure the cache answered. After a failure the run
  has just confirmed, it is a plain `ignite test <check>`. That command runs the
  check once a fix changes its inputs, and otherwise answers at once from the
  cache. In the week to 2026-12-12, when every failure's hint named `--rerun`,
  agents ran about 120 checks again with nothing edited since the run that
  failed them. Many of those runs were piped through `grep` or `head` to find
  output that the reply had not named.
- A failure from another machine is not trusted to block. The check runs once
  here first. A pass replaces the failure in the cache. If both machines report
  the same operating system, the hub pins a P1 ticket to the machine where the
  check failed. The worker investigates local causes such as a stale cache or a
  broken tool. A portable check can fail because of a bug specific to one
  operating system, so a pass on another says little about the failing machine.
  Each daemon's copy of the cache records which machine produced each entry.
- A check is run a second time at once when it fails, unless its command says
  the result is stored (`"recorded": true`). Passing the second time makes it
  flaky, not failed. See [Flaky checks](#flaky-checks).
- An exploration check that was played on the same inputs is never played again.
- The hub holds the cache. Each daemon keeps a copy of the entries it has seen
  and asks the hub for the rest in one request per command.
- Entries nobody has looked up for 7 days are deleted.

The cache gives the right behavior when a landing is rebased. A check that reads
only files the agent changed keeps its hash across the rebase and is a cache
hit. A check that reads only files that landed meanwhile belongs to tip
verification. Only a check that reads both has a new hash and runs again.

### Auditing the cache

A check that reads a file it did not declare would be reused wrongly. Ignite
guards against that with reruns, which need no tracing of file access:

- In the `idle` class, the daemon reruns a random 0.5% of each day's cache hits
  in a landing tree at the commit that produced the hit. `ignite audit --now`
  runs a sample at once. An idle job reruns every sampled hit at one commit
  before it yields. When it yielded after each hit, tip verification took the
  landing tree in between and moved it to its own commit, and both sides rebuilt
  the client: 30 hits sampled at one commit rebuilt it 30 times in one tree.
- A rerun that disagrees with the cache switches caching off for that check and
  files a P1 ticket naming both runs, the cached run's record and the rerun's.
  The cause is an undeclared input or a check that is not deterministic.
- Because the sample is small, a repository can also lint its test code.
  Vellum's `check-inputs` source rule reads the test code of the game's and
  Ignite's workspaces and fails a raw filesystem read of a repository file: a
  file that names `CARGO_MANIFEST_DIR` (or Vellum 3D's `recordings::root()`) and
  also reads with `std::fs`, or a read in a statement with a string literal that
  names a tracked path (outside Ignite's workspace, whose tests write fixture
  repositories under the real repository's file names). The read goes through
  `vellum_test_files` or `ignite_core::test_files` instead, so that Ignite
  records it (see [Observed inputs](#observed-inputs)). Compile-time reads
  (`include_str!`, `include_bytes!`, `rerun-if-changed`) are observed from
  Cargo's dep-info files and need nothing.

## Where regression checks run

A regression check runs in one of three places: on every landing its inputs
touch, on landings where its record justifies its cost within the gate's budget,
or in tip verification, either before `master` moves (within the tip's budget)
or after. There are two budgets, both stated in seconds of running checks and
spent in instructions:

- **The gate's budget**, `[gate] seconds = 60`: what one landing spends on
  checks chosen by score before it reaches `staging`.
- **The tip's budget**, `[tip] billions = 4600`: what a tip verification round
  spends on its best-scored checks before `master` moves to the tip. It is set
  in instructions so that the same tip gets the same selection on any day (see
  [Tip verification](#tip-verification)). Without it, `[tip] seconds` converts
  as below.

A gate does not list a family whose `stage` is `"candidate"`, `"nightly"` or
later when it could run no check of it, since listing runs the family's adapter
and builds what its `list` needs. It does list the family when the change could
force one of its checks (the always set, a check named after an edited file or
named like a path of the tree, `own_inputs_run_in_gate`,
`digest_changes_run_in_gate`, `gate_inputs`, a deleted input or an edited rule),
when the landing fixes a regression of the family, when `[rules] protected`
names it, and when this machine has no earlier listing of it to judge by. That
last reason does not apply to a `nextest` family, whose checks are named after
test binaries and never after files. On December 29, 2026 a landing in a new
cloud container spent 24 minutes building a held family's test binaries only to
list them. The gate's `left` line names the families it did not list. A landing
that retires a deleted check still lists that check's family whole, and
`ignite test` lists any family it is asked for.

A landing that changes only Ignite runs no regression check before it lands. It
runs the express commands instead, and tip verification runs the rest (see
[Express landings](#express-landings)).

Seconds convert to instructions at the rate the class's check commands really
achieve on the machine's average load, not at a full grant of cores on a quiet
machine. The hub computes each class's rate once a day (`GET /rates`): the
median, over the seven whole days before, of each day's instructions retired per
second of wall time by that class's check commands. On 2026-11-18, landing
commands retired 17.5 billion instructions a second and tip commands 39.5, so
the gate's budget was about 1,050 billion and the tip's about 11,850 billion.
Those figures stand in until the hub has a week of its own.

The daily rate is only a starting point, because under load the seconds stretch.
On 2026-11-19, at a load average of 12 to 17, a landing spent the 469 billion
instructions its budget allowed in 173 s, 2.7 billion a second against the day's
7.8. Each daemon therefore remembers the rate its own gates achieved: the
instructions their checks were planned to cost, divided by the seconds the check
commands ran. A gate that ran checks for at least 10 s sets it, and each later
gate moves it halfway to what that gate achieved. Within an hour of the last
such gate, the next one converts its seconds at that rate, kept between a tenth
of the daily rate and twice it, so a 60 s budget runs in about 60 s.

The gate's budget belongs to the change, not to each command that gates it.
`ignite check` and then `ignite land` of the same change used to spend it twice.
The land found the checks the check had chosen in the cache, where they cost
nothing, and spent a fresh budget on the next slice of checks with lower scores.
For a one-line comment in a card file that was 398 more checks and 173 more
seconds. Each daemon now remembers, for each change, the checks its last gate
chose by score. It remembers them once the gate has planned, before anything
runs, so a gate that fails or is cut off by a daemon restart still fixes what
the next gate of the change spends. On 2026-11-20 the two checks and the first
landing of a one-card change all failed on a file missing from the machine's
cache, so no gate of it was remembered, and each gate spent a fresh budget: its
two landings ran about 3,800 checks. A change is known by its own files: the
paths that differ from `staging`. A later gate of the change charges its budget
for those checks when it answers them from the cache, with their families'
start-ups, as if it had run them. So a gate of an unchanged change chooses the
same checks and runs none of them again. A rebase over landed commits reruns
only those whose inputs the commits changed. The `budget` line names what an
earlier gate spent. Those charges can take the spending past the budget, and a
check whose result is cached is still chosen then, since answering it costs
nothing.

Building is outside both budgets. The gate runs checks on what its tree has
already compiled, as Enact's worktrees did: a product the tree has built before
is simply rebuilt incrementally, and its build time is printed on its own line.
A product the tree has never built is not built for the gate, and the checks
that need it are left to tip verification, unless they are in the always set,
the change edits them, the landing fixes their regression, or they recently
caught a product bug in an area the change touches. A tree has built a product
when the daemon built it there, or when the product's output directories are in
the tree and not empty.

With `[gate] zero_extra_builds = true` the gate decides which families to list
from what was current when it priced the landing. A product can stop being
current before a family's listing asks for it, or a kept listing can turn out to
need listing again. The gate still builds nothing it did not plan to build: the
family is left to tip verification, as if it had been cold from the start, and
the refusal is not a fault of the change.

### The always set

Some defects stop every other agent, so their checks block every landing whose
change touches their inputs:

- The commit subject's format, and conflict markers.
- The formatters, on changed files.
- The source rules, such as `card-names`, `two-player` and `file-length`.
- Clippy on the whole workspace the change touches, which is also the type
  check, and `tsc` and `pyre` for the UI and the Python tools.
- On the Macs, clippy on the client's library for the iOS and Android device
  targets (`client-phone-clippy`), since code behind a phone-only `cfg` never
  compiles on the landing machine's own target.

These are ordinary checks with inputs, so they are cached like any other. A
change to documentation does not run clippy, even on a tip whose results are not
cached yet, and a change to one crate runs it only for that crate and the crates
that depend on it (see [The gate](#the-gate)). They differ from other checks in
two ways:

- They are outside the threshold and both budgets. Nothing leaves one out, and a
  product one of them needs is built even when the tree has never built it.
- They are looked up or run for the exact commit that lands, so a tip that does
  not compile cannot be produced.

A family can be in the always set only for some changes. `always_when` lists
path patterns, and a change that touches none of them has the family's checks
scored like any other. `b3d-clippy` uses it. Its run checks the game's crates
again in its own target directory, so it cost about 1,900 billion instructions
on every change to the game, about four times the gate's budget. It had never
failed after a change that touched only the game. It stays in the always set for
changes to Vellum 3D itself, its toolchain and its commands.

The hub's record of a check, which scoring reads, is every cost and area count
stored under the check's name. Before 2026-11-19 the hub read only the checks
that the import of the old systems' history had registered. Every family listed
under Ignite therefore looked as if it had never run, and each of its checks was
planned as certain to fail at one billion instructions. A one-card change then
ran both `allocations` checks: 369 s of checks that cost 3,041 billion.

A check of the always set that already fails at the tip, because it has an open
regression ticket or the landing found it failing at the tip it was rebased onto
(see [Landing](#landing)), is `known-failing` like any other check. That tip
already fails it, so the landing makes nothing worse. It still runs when the
change edits its own file, and for the ticket that fixes it. A landing by
verdict that leaves a check to the replay does not run it in the gate in either
case (see [Landing by verdict](#landing-by-verdict)).

### Scores

Each regression check scored for a change gets a **score**: how likely it is to
catch a product bug on a change like this one, divided by what it costs to run.

```text
score(check, change) = P(product catch | areas the change touches) / cost(check)

P     = (product catches after changes to these areas + 20 x family rate)
        / (runs after changes to these areas + 20)
cost  = median instructions of its last 20 runs, in billions
```

The parts:

- An **area** is a workspace package, or a second-level directory outside the
  Rust workspaces. A change's areas come from its paths. For a change that
  touches several areas, P is computed for each and the largest is used.
- The cost is what running the check takes: its equal share of the command it
  ran in, after the family's start-up is taken out. Builds are not part of it
  (see above). The hub estimates a family's start-up from its recent commands of
  different sizes: where the line of a command's cost against its number of
  checks meets zero checks, kept between zero and what the cheapest tenth of its
  commands cost. The gate charges a family's start-up once, when it first runs
  one of the family's checks; a check chosen by score pays it out of the budget.
- Scores use the product fixes recorded when tickets close (see
  [Regression tickets](#regression-tickets)). Each catch counts in the areas of
  its first bad commit. A catch with no known area contributes to the family
  rate. Recorded runs still count toward the denominator, including runs whose
  failures were never classified, whose fix changed only tests, or whose ticket
  closed without a fix.
- The family rate is the family's overall share of runs that caught a product
  bug. It stands in for 20 runs, so a check with few runs starts from its
  family's record.
- A check that has never run scores as certain to fail, at its family's median
  cost, so new checks run first. The planner calculates that median once from
  the family's full history and indexes the records by check name before scoring
  the listed checks.
- A check whose own file the change edits always runs, outside the budget. The
  agent's new regression test is never skipped.
- In a family that sets `own_inputs_run_in_gate`, a check runs outside the
  budget when the change adds, edits or deletes one of the inputs its list line
  names for itself, unless a regression ticket for it is open. Its record was
  earned on other inputs. Vellum's random oracle scenarios list the card files
  their setups draw, so a landing that adds a card runs the few scenarios that
  now draw it, about three seeds per card. Before, those scenarios kept their
  clean records, scored below the threshold and were first played at the tip: on
  2026-12-02 two tips failed five of them after card landings, which held
  `master` back about 1 h 40 min. When such a family also sets `gate_list_paths`
  and the change edits a file that matches them, the gate builds what the family
  needs to list and run, as it does for the always set, even with
  `[gate] zero_extra_builds = true`. Without this, editing a card file made the
  oracle family's scenario dump binary stale, so the gate left the whole family
  to the tip unlisted. On 2026-12-17 a hand-written Show and Tell scenario
  landed that neither oracle had played, failed in both at tip verification, and
  held a release train past its deadline.
- A close that recorded a product outcome in the previous 14 days puts one of
  its checks in the gate, outside the budget, for changes that touch an area of
  its first bad commit and the inputs of the check's family. Every check of one
  close failed on the same first bad commit, so one of them catches that defect
  again. The one is a check of the close that already runs for another reason,
  else one another close chose, else a cached one, else the cheapest. The
  close's other checks are scored like any other. It still uses the result
  cache, and a check with an open regression is handled as known failing. The
  window starts when the fix ticket closes. Before 2026-12-03 every check of the
  close ran: a close stamps every check filed on its ticket, and an interface
  regression is filed for each phone layout it breaks, so a one-line change to
  `game_hud` ran 59 such checks from 24 closes, about 500 billion instructions
  against a 575 billion budget.
- The recent catches that run spend at most one budget between them, cheapest
  first, and a cached one costs nothing. A catch past that is scored like any
  other check, so tip verification runs it. Until 2026-12-12 every chosen catch
  ran. Four catalog-wide `vellum_cards` tests (every card's mutants killed,
  every ability exercised by a scenario) each recorded catches every few days,
  so a change to any card ran all four, about 2,000 billion instructions against
  a budget of about 970 billion. From 2026-12-10 to 2026-12-12 they were 97% of
  the CPU that `rust` checks spent in gates.
- A close whose product outcomes name checks of more than one family counts for
  neither scores nor the gate, as for `[revert]` and upkeep. On 2026-11-22 the
  close of an Ignite fix stamped 85 checks of 12 families as product catches.
- Checks that have failed in exactly the same runs are scored as one check, with
  their summed cost.
- A cost known only in CPU seconds, from Windows or from history imported at the
  switch, is converted at the rate measured on jarvis, about 17 billion
  instructions per CPU second, until the check has run under Ignite on a Mac.

Two checks after a change to one function in `vellum_rules`, with a threshold of
0.004:

```text
script:aura/enters-attached/you    9 failures in 74 runs, family rate 0.02
  P = (9 + 0.4) / 94 = 0.10       cost 0.8 billion     score 0.125    runs
rust:vellum_session::replay::*      1 failure in 310 runs, family rate 0.01
  P = (1 + 0.2) / 330 = 0.004     cost 5 billion       score 0.0007   at the tip
```

The second check scores below the threshold. Had it scored above, and the tree
had never built `vellum_session`'s test binary, it would still go to the tip,
where that build happens once for everyone.

### The threshold and the gate's budget

Only families the change can affect are scored (see [Landing](#landing)). A
family it cannot affect has the same inputs as at the tip, so its result there
stands.

The landing gate runs every check whose score is at or above a threshold, in
score order, until their summed cost would pass the gate's budget:

```toml
[gate]                 # example values
threshold = 0.004      # expected failures per billion instructions
seconds = 60           # of running checks per landing, builds not counted
```

- Checks above the threshold but past the budget, and checks that need a product
  the tree has never built, are counted in the landing's output with their
  instructions and run in tip verification. So is a family whose listing needs
  such a product when no listing of it is kept: it is not listed at all.
- The budget counts only checks chosen by score. The always set, the checks the
  change edits, the regression being fixed, and recent product catches in the
  change's areas are outside it. Recent catches have a budget of the same size
  of their own (see [Scores](#scores)).
- The budget is a ceiling, not a target: the threshold stops a landing from
  spending its 60 seconds on checks unlikely to find anything, so a small change
  lands in a few seconds.
- The threshold is set by replaying history: the largest threshold at which the
  gate would still have run 95% of the recorded product catches in the previous
  14 days by score. `ignite gate replay` repeats the calculation from Ignite's
  own records in the hub's database, which it opens read-only, and also prints
  what 95% of those gates would have spent, to compare with the budget. Only a
  commit changes the values.
- A check's score changes as its record does, so checks move across the
  threshold by themselves. No ticket is filed to move one.

`ignite check --plan` prints what the gate would run and why. Each check
selected for a recent product catch gets a `recent` line.

A recent catch can belong to a family the gate did not list. The gate asks the
hub whether those checks are switched on by their names
(`GET /checks/stats?check=<name>`, repeated for each name), and never reads such
a family's whole record. Until 2026-12-23 it did. The record of
`client-interface`, about 340,000 checks, comes in some 42 pages, and one page
took 17 to 18 seconds from a machine other than the hub's. In eight gates of
three slow landings on one machine that morning, the stage `planning` took 5 to
13 minutes, while the process waited for the hub.

```text
$ ignite check --plan
always   4 checks (clippy, fmt, card-names, file-length)
budget   60 s of checks at 17.5 billion/s = 1,050 billion
gate     61 checks above 0.004; 44 cached, 17 to run, about 96 billion
tip      1,204 affected checks below the threshold
top      rust:vellum_rules::tests::entering::*      0.91  edited by this change
         script:aura/enters-attached/you           0.13  9 of 74 runs failed
```

The gate's own output puts running checks, building and listing on separate
lines, so a landing that was slow because it compiled shows as that:

```text
gate     65 checks: 48 from cache, 17 run, all passed in 41 s of running checks
budget   60 s at 17.5 billion/s = 1,050 billion: 15 checks (94 billion) within it, 2 checks (2 billion) outside it, 48 checks (48 billion) cached
build    12 s building 1 product
listed   668 s listing 3 families afresh, 9 kept; slowest: rust 640 s (600 s waiting for Cargo's lock; 31 crates compiled in 38 s), ignite 19 s, script 9 s
tip      1,204 checks left to tip verification: 1,204 checks (1,204 billion) below the threshold
```

The `listed` line, which `ignite test` prints too, counts the seconds that
families' `list` commands ran, how many families were listed afresh and how many
came from a kept listing, and names the three slowest. A `cargo nextest list`
compiles whatever its product's build did not, and waits while another Cargo
command in the tree holds the target directory's lock, so each slow family says
which. Compiling is timed from the first compile's start to the last one's end,
as Ignite's compiler wrapper records them. A lock wait is the time before the
first compile, or the whole command when it compiled nothing, and counts only
when Cargo printed "Blocking waiting for file lock", which `--cargo-quiet`
hides.

## Landing

`ignite land` is the only way commits reach `staging` (`refs/heads/staging`). It
replaces `enact push`, the ticket's closing comment and `enact close`.

A change is checked once, on the commit it was written on, and lands by that
result. `ignite check`, or the landing itself when no check has run, runs the
gate in the ticket tree and stores a **verdict** when it passes: the record that
these files passed on this base under these gate settings. `ignite land` then
rebases the commits onto the tip in git's object database and pushes them
without checking anything again, however many landings reached `staging`
meanwhile, except the overlap and build rechecks of step 4 below. What the gate
could not see, two changes that each pass alone and fail together in a check
those rechecks do not run, is found after landing by
[Tip verification](#tip-verification): a tip that no longer compiles is repaired
by reverting the landing that broke it. A required non-build failure can also
trigger a revert during a prolonged stall. Other failures are fixed forward
through regression tickets. `master` still moves only to a tip whose budgeted
checks passed.

This is `[land] mode = "verdict"`, which this repository sets. The default,
`mode = "strict"`, checks every landing on the exact tip instead (see
[Strict mode](#strict-mode)) and is the setting that restores the old behaviour.
A change to Ignite's own source lands checked on the exact commit it pushes in
either mode (see
[Changes to Ignite's own source](#changes-to-ignites-own-source)).

### Why a landing checks once

Until landing by verdict was switched on, every landing was checked on the exact
tip, and that cost grew faster than the number of landings. On 2026-11-19, 135
landings reached `staging`; the 52 that went through the gate took a median of
7.8 minutes, 33 at the 90th percentile and 91 at worst, and agent sessions spent
24.9 hours inside `ignite land`. Three costs grew with the volume:

- **The race.** A landing whose tip moved before its push had to rebase, rebuild
  what had landed and gate again. Suppose commits that touch a landing's checks
  arrive at random, `r` per hour, and one pass takes `g` hours. A pass survives
  with probability `exp(-r × g)`, so a landing needs `exp(r × g)` passes on
  average. With 7-minute passes that is 1.6 passes at 4 such commits an hour,
  2.5 at 8, 5.8 at 15, 33 at 30 and 1,097 at 60. The slowest landing of
  2026-11-19 met about 8 an hour and landed on its seventh pass. Over 2026-11-18
  and 2026-11-19, 13 landings lost at least one race and ran 23 extra passes;
  all 13 landed, and no extra pass found a failure.
- **Compiling.** A ticket tree holds the build of the commit its ticket started
  on, so a landing on the exact tip compiled everything that had landed since.
  For the 253 tickets that landed on those two days, a median of 3 commits and
  21 at the 90th percentile reached `staging` between the claim and the landing.
  Every landing compiled the same commits again, so the work grew with the
  number of landings times how far behind each one was, and both grow with the
  number of agents.
- **The scheduler.** It shares the free cores among every waiting command; with
  thirteen waiting, each got one core, and a build of 300 CPU-seconds took five
  minutes or more however many cores the machine had. 8,053 of that day's 9,692
  commands started on one core.

A verdict removes the first two: the commits are checked once, in the tree that
already holds their build, and a moved tip costs a rebase in the object database
instead of a build. What strict checking guaranteed, that `staging` never holds
a broken combination, is not needed: `master` is the branch that only holds
verified commits, and new work starts at the `staging` tip (see
[Tip verification](#tip-verification)).

### Landing by verdict

The steps, in order:

1. Check that the session holds the ticket and the tree has no uncommitted
   edits, settle a record an earlier landing of the ticket left, and run the
   formatters of `[format]` on the changed files, committing what they change
   (see [Formatting at landing](#formatting-at-landing)).

2. The base is the merge base of the tree's `HEAD` with the tip. A base
   committed more than `max_base_age_hours` (12) ago is replaced: the ticket
   tree is rebased onto the tip for real, so a verdict never rests on code half
   a day older than the tip. The base is also replaced when the ticket's last
   gate could not build a product or list a family on it and the tip has moved.
   The landing rebases before it rechecks or builds anything. Even if the tip
   stays put, the next gate can reuse completed families whose inputs have not
   changed. It retries the failed build or listing. If either still fails on the
   tip, the landing is refused.

3. Look up the verdict for the tree's files, the base and the `[gate]` section,
   at the hub and then in the daemon's local table. Without a verdict, try
   replaying the commits onto the current tip in Git's object database if the
   base is older than the tip. A conflict ends the attempt before any checks
   run. Before any gate, in either mode, run `[land] recheck_on_overlap`, which
   needs no build. If one fails there and passes on the base, refuse the landing
   without building anything; a failure the base shares goes on to the gate.
   Until December 30, 2026 the gate built products beside these checks, and
   where a file length check was the only failure the worker was told after a
   median of 9.3 minutes. Otherwise run the gate in the ticket tree (see
   [The gate](#the-gate)) and store the verdict when it passes. Compare a
   confirmed gate failure with the base rather than the tip. The comparison runs
   in a landing tree. When every one is busy, the landing waits for one as its
   recheck does in step 4, for up to 30 minutes, and then refuses with the
   trees' holders. It holds neither a tree nor the `staging` lease meanwhile. A
   cloud container, whose one tree is its checkout, does not wait. The landing
   used to refuse at once, even for a check that also fails on `staging`: on
   December 23, 2026 at about 6:05 PM Pacific that released one ticket from two
   workers. A check that fails at the base too is filed as a regression and left
   out only when the base is the tip. On an older base it may be fixed at the
   tip, so nothing is filed against the old base. The gate runs again without
   that check, keeping everything it built and passed, and step 4 runs the check
   on the replayed commit. A gate that leaves a check to the replay stores no
   verdict at the hub, because a daemon that predates the list of such checks
   would land the change without running them. The machine notes the gate and
   the checks for the ticket instead, and the ticket's next landing there reuses
   the gate and runs those checks on its own replay. The base counts as older
   too when it was the tip, a check fails there, and `staging` moves during the
   comparison and touches an input of the check. The landing used to run the
   check again at each new tip, up to 5 times, inside the same pass. On
   2026-12-23 two cloud landings did that with one test for up to 95 minutes,
   and no pass comment showed it. When the hub records every such failure as a
   regression whose first bad commit is in the base and whose fix landed after
   it and is on the tip, the landing skips the comparison at the base, which
   would build the base only to find the failures there. The landing used to
   rebase the ticket tree onto the tip and run the whole gate there. In the two
   hours to 5:50 AM Pacific on 2026-12-23 that ended the first pass of five
   cloud landings, and each then compiled again whatever had landed since its
   base. A check that is incomplete at an older base is left to the replay in
   the same way, up to 3 times in one pass, and one that is incomplete on the
   replay too refuses the landing. The landing still rebases and runs its whole
   gate again when a family could not be listed, a build failed or the source
   changed during the gate, and the comment of that pass names what was
   incomplete. A gate on an older base ends at the first listing or build that
   fails: the listings, builds and checks still going are ended, which is no
   fault of theirs, and no other begins. What had passed is reused as usual. The
   next gate is on the tip, where a fault of the change's own fails again and is
   reported by a gate that runs as usual, so no landing ends a pass early twice
   for it. On December 28, 2026 a pass of 941 seconds ended because one family
   could not be listed, 338 of them spent building one program. When a check's
   inputs change while it runs and are back as they were at the gate's end, only
   that check is incomplete. Until 2026-12-24 the gate then trusted none of its
   results: a check that wrote drafts over card files and restored them cost
   cloud landings most of the 17 passes, 194 minutes in all, that they lost to
   incomplete gates in 6 hours that morning. A failing check whose own file the
   change edits is left to the replay like any other, because the replayed
   commit holds the edit. Until later that day the gate still ran every check it
   had left to the replay when the check was in the always set or edited, so the
   landing threw the pass away: the plan took a check listed under the landing's
   own ticket for one the landing fixes. While the gate runs, the landing
   watches the `staging` tip (see
   [Watching the tip during a gate](#watching-the-tip-during-a-gate)). When no
   verdict matches the key, the landing looks for the last verdict that this
   machine stored for the ticket. It reuses that verdict, as earned on its own
   base, when all of these hold: the verdict is still fresh; its base is no
   older than `max_base_age_hours`; the change touches the same files before and
   after the rebase; the commits between the two bases touch none of them; and
   the two heads differ only in the files those commits touch. Its `verdict`
   line then ends with "before the branch was rebased". The verdict's base
   counts as the gated base in step 4, so the replay runs the build families and
   the overlap checks as it would have if the branch had not been rebased.
   Before this, a rebase changed the key. In the week to 2026-12-16, 130 land
   commands ran the whole gate again after the ticket's earlier gate had passed
   and nothing had been edited since, which cost 61 core-hours. About a third of
   them followed only an `ignite sync` or a `git rebase`. When the rebase did
   change the change, usually because a conflict was resolved, the gate runs but
   starts from that last verdict (`Landing::reworked`). `Git::repatched` lists
   the files whose patch differs between the two versions. A family that passed
   for the earlier version and can read none of them is carried over, and is
   neither built for nor run. Three kinds of family are judged again if the
   commits between the two bases touch their inputs: those that build, those of
   `recheck_on_overlap`, and those that block every landing whatever it changed.
   The other families are treated as in step 4, where a replay does not run them
   either. No family is carried past `max_base_age_hours`, counted from the base
   it was last judged on. A gate that failed, or that ended early because the
   tip came to conflict with the change, is noted too. The ticket's next gate on
   another base starts from the families it finished, those whose every planned
   check passed, by the same rules. Until 2026-12-23 only a gate that passed
   whole left such a note. That day 952 of the 1,469 minutes that landings built
   `engine-bins`, `client-tests` and `client-headless` went to a ticket that had
   built the same product before. Of the 83 times to 2026-12-23 that a machine's
   landing passed the gate again on a newer base, 59 were for changes to the
   engine, and in 22 of those the engine's part of the patch had not changed.

4. Reuse the earlier replay if its ticket head and tip are still current.
   Otherwise rebase the commits onto the tip in Git's object database
   (`Git::replay`). If the ticket and the changes from its gated base to the tip
   touch a common file, run `[land] recheck_on_overlap` on the replayed commit
   in a landing tree. The checks that step 3 left to the replay run there until
   they pass on a replay, except one that an open regression says fails on
   `staging`, which runs only when the change edits its own file (see
   [Comparing a failure with staging once](#comparing-a-failure-with-staging-once)).
   Once a check left to the replay passes on a replayed commit, later passes do
   not run it again unless `recheck_on_overlap`, `repairs`, or `recheck_builds`
   selects it. That holds when the pass ends early too, because `staging` moved
   or the landing's turn was over: a check whose own run had finished and passed
   is not owed again, and one that was stopped, incomplete, flaky or never
   started is. Until December 30, 2026 only a replay ready to push kept these
   passes, so a pass ended a few seconds after a check had passed built and ran
   it again. These checks run as a part of the recheck of their own, after the
   checks of `recheck_on_overlap` and before everything else the replay owes,
   and a `staging` that moves does not end that part (see
   [A landing's turn](#a-landings-turn)). If it has moved by the time they pass,
   the pass ends there, and the next one runs the rest on the new tip. The list
   of `recheck_on_overlap` defaults to empty. In this repository it contains
   `source:file-length` because separate edits to one file can each pass that
   check and exceed its limit when combined. (Source files should be written
   under 800 lines; a landing is refused above 860, and a file someone else is
   editing should not be split in passing.) It also contains
   `source:function-length` and `source:rule-ownership`, which separate edits
   can likewise break together, and `commit:commit-subject`, whose repair
   changes only a commit message. This repository leaves `[land] recheck_builds`
   off. A busy staging branch can advance several times during a replay build. A
   clean replay keeps the ticket's gate verdict and the release train checks the
   combined builds before promotion. Conflicts, explicit replay checks and
   repairs still need resolution. It sets
   `[land] recheck_shared_packages = ["clippy"]` instead: a replay runs the
   Clippy check of each package in which both the change and the commits landed
   since its gated base edit a file, if the gate judged Clippy. On December 30,
   2026 two landings each added the same `match` arm to one package, and
   `staging` did not compile for 56 minutes. A replay whose sides share no
   package builds nothing and takes no landing tree. Two edits of different
   packages that do not compile together are still left to the tip. The setting
   takes families declared `builds = true` and has no effect when
   `recheck_builds` is on. With `recheck_builds` on, a replay onto any commit
   but the gated base also runs, in the landing tree that built the most of
   their products, the checks of every family declared `builds = true` that the
   gate judged whose inputs both the change and the commits landed since its
   gated base touch. The gate compiled the change only on its base, and two
   changes can each compile alone and not together: on 2026-12-10 a landing that
   added an argument to a kernel function was replayed over a commit that added
   a call with the old arguments in another crate, and the tip did not compile
   until a tip round reverted the landing. A check whose inputs on the replayed
   commit only the commits since touch has the result it had on the gated
   commit, which passed, and one whose inputs only the change touches has the
   tip's result, so neither runs. For a `crate-closure` family that leaves the
   packages whose closure holds a crate each side edits, which on 2026-12-10 was
   `vellum_scenario`. The inputs are the paths each check's result key hashes on
   the replayed commit, plus the check manifests that declare its family and the
   products the family needs, which hold its commands. A path one side deleted
   counts against each check that reads anything in the nearest directory above
   it that is left. Running every check of each family cost about 42 core-hours
   a week from 2026-12-14 to 2026-12-17. A check left incomplete by a failed
   build counts as failed here. One that does not compile on the candidate's
   parent either is named on a `known` line and does not hold the landing back,
   provided that the parent has every compiler error of the replay (see
   [Builds that fail on staging too](#builds-that-fail-on-staging-too)). A new
   failure or an incomplete result refuses the push and names the check. A check
   that also fails on the candidate's parent is attributed to staging as in the
   regular gate. It can be filed only while `staging` has not moved in a way
   that may have fixed it: a commit that changes a file that is itself one of
   the check's inputs, or, once for each check in a landing, a file inside one
   of its input directories. Most inputs are directories, and a landing that
   compared again for every such commit would chase the tip, so after that one
   time it files what the newer comparison found. When `staging` moves first,
   the pass is lost, and the next passes run that check on the `staging` commit
   before the replay (see [A landing's turn](#a-landings-turn)). A check that
   fails on the replay and passes on the candidate's parent refuses the landing
   even when `staging` has moved since. When every landing tree is busy, the
   recheck waits for one, asking every 15 seconds for up to 30 minutes, as the
   landing waits for the `staging` lease. It used to refuse the landing at once
   with "run ignite land again when a landing tree is free", and in the three
   days to 2026-12-11 on one machine 81 of the 190 `ignite land` commands that
   landed nothing ended that way, one session's 36 in a row. The refusal names
   each busy tree with its holder, or with the command, PID and age of the
   process that keeps an unleased tree from being used. The gate's verdict is
   kept, so the next `ignite land` starts at the recheck. A landing by verdict
   holds no landing tree while it rechecks, because its gate runs in the ticket
   tree, so two landings waiting here cannot block each other. Then take the
   hub's short `staging` lease, confirm the tip, write the landing record and
   push. If the connection drops before the remote answers the push, the landing
   reads `staging` instead of pushing again. It lands if `staging` holds its
   commit, and otherwise ends with code 4 and leaves its record for the next
   landing. If the tip moves or the remote rejects the push, repeat the replay
   and its checks on the new candidate, with up to 20 attempts. A landing that
   has lost two passes this way, or one when its recheck is short, takes a turn
   unless its recheck needs over 4 minutes (see
   [A landing's turn](#a-landings-turn)). A conflict exits with code 3 and lists
   the files. A ticket that holds switched-off checks lands the same way. Its
   gate runs them on its own base and never reuses a stored verdict. When the
   replay is onto another commit, each held check that the gate passed runs
   again by name on the replayed commit, before the rest of the recheck and in
   the same landing tree. One whose inputs the replay did not change is answered
   from the result cache. When the tip moves again, a held check that passed on
   the last replay is not listed or run while no commit since may have changed
   its key (see [A landing's turn](#a-landings-turn)), and that pass's key goes
   to the hub. Until December 28, 2026 each pass listed the family again, which
   built its programs at the new commit before the cache could answer. A held
   check that fails there or is incomplete refuses the landing, which names it,
   and it stays off. `POST /landed` carries the passes on the pushed commit as
   `replay_passes`, and after a replay the hub switches a check on by those
   alone. Their time counts as the recheck's, so when they need over 4 minutes
   they run without the `staging` lease. Until December 24, 2026 such a ticket
   ran its whole gate on the newest `staging` commit instead, again at each new
   one: that day two finished changes lost 12 passes, 331 minutes, because a
   commit reached `staging` every few minutes and a gate took 25 to 45. A
   landing with no commit to push that restores a held switched-off check
   (`POST /regressions/restore`) does not wait for `staging` to hold still
   either. It runs only the ticket's held checks at the current `staging` tip
   and sends that commit to the hub even if `staging` moved while the checks
   ran. The hub accepts any accepted `staging` commit in `candidate_receipts`
   that is at least as recent as each check's switch-off and, when `staging` has
   moved since, within `max_base_age_hours`. If a later commit on `staging`
   broke the check again, tip verification catches it as it does for any other
   commit. Until December 24, 2026 such a restoration discarded a passing run
   whenever `staging` moved and required the single latest accepted commit, so a
   triage ticket for a 10-to-13-minute check lost five consecutive passes (over
   71 minutes) between 10:19 PM and 11:24 PM Pacific while `staging` advanced
   every few minutes. Strict mode, a change to Ignite's own source and one that
   the express lane takes still gate on the exact tip.

   With `[land] merge_additions` set, a replay that conflicts only where both
   sides added lines is merged instead of refused. A conflicting file qualifies
   when it matches `paths`, the base, the tip and the commit all hold it with
   one mode, and no conflicting hunk has a line of the base: neither side
   removed or changed one there. The hunks are read from `git merge-file`, not
   from the merge's tree: a merge driver that cannot merge a file leaves markers
   of its own there, without the base lines. The result keeps the lines of
   `staging` and then the ticket's. One hunk or file that does not qualify
   refuses the landing with its conflict. Nobody has compiled the merged text,
   so the replay runs the checks of the `lint` families whose inputs both sides
   touch, whatever `recheck_builds`, `recheck_shared_packages` and the families'
   gate inputs say. Unless each family has a check that runs and every one that
   runs passes, the landing is refused with the original conflict rather than
   the lint failure. A lint check that already fails on `staging` does not count
   as passing. A real rebase, as for an aged base, still stops at the conflict.
   This repository merges `.rs` files under `engine/crates/` and lints with
   Clippy and `rust-format`, because two `mod` lines can each be in order alone
   and out of order together. Before the rule was added, 859 landings of the day
   to December 30, 2026 gave 539 pairs that edited one file within two hours at
   adjacent lines. Both sides only added lines in 202 of them (37%), and the
   merged text of 195 of those compiled or was what `staging` already held.

5. Tell the hub, record the commits and the files they touch on the ticket with
   the agent's note, close the ticket, and release the ticket tree parked at its
   own `HEAD`, which is what its builds match: the pushed commit exists only in
   the object database.

```text
$ ignite land -m "Named counters draw as rows above the plaque."
verdict  passed for this tree 6 min ago on 91d07be
rebased  onto staging 3a9e4c1 without a checkout: 14 commits landed since 91d07be
landed   7c1d2e0 on staging; ticket closed; tree-07 released
title    ✅ [TQ44S.9.48] Counter names, untap lock
next     nothing; wait for your next ticket
```

The reply starts with a `verdict` line and a `rebased` line, as above, then the
usual `landed`, `title` and `next` lines. When no verdict was found, the
`verdict` line is replaced by the gate's own lines and a line saying whether the
verdict was stored.

A ticket that a tip round reverted (metadata `reverted` at the hub) skips steps
2 and 3: its tree is rebased onto the tip for real and the gate runs there, so
the build checks judge the rebased code, which is the combination that failed
before (see [A broken build is reverted](#a-broken-build-is-reverted)).

### Comparing a failure with staging once

A landing whose check fails asks what the check does on `staging` without the
change. Answering that by building `staging` is slow, and a check with broad
inputs has a new input hash at nearly every commit, so the result cache seldom
answers. In the 24 hours to 7:40 PM Pacific on 2026-12-23, landings spent about
580 minutes building `staging` itself, three quarters of it in cloud containers.
One landing built it at 18 commits for one test. So a landing asks the hub first
(`POST /comparisons`, and `POST /cloud/v1/comparisons` for a cloud session):

**A check the change adds** fails only with the change. Before a comparison
builds or lists anything at `staging`, it asks the tree there which of the
checks it has, using the listings that build no product: a family's
`list_names`, or else its `list_groups`. A check that such a listing lacks is
not listed, built or run, and the refusal says that it is new or renamed. So
does a check that the listing made to run the others turns out not to name,
unless the family's `list` has a `{stage}`, which may list only part of the
family. A family that can answer neither way is compared as before. Without
this, a landing that failed three scenarios of cards it added listed the whole
family at `staging` to look for them, which took 2,432 CPU seconds.

- **An open regression.** The check already fails on `staging` when it failed at
  the commit compared or an ancestor of it, and the regression's ticket is open
  and has landed nothing between the two. The first known failure is older than
  any repair the ticket has landed, so a repair that did not work would end the
  excuse for good. On December 28, 2026, between 9:38 and 10:26 AM Pacific, at
  least ten finished landings were released for that reason. So each failure on
  `staging` that a fleet machine saw in the last day counts as well, in a tip
  round, a train, a landing's comparison or a verification. Such a later failure
  stops counting once a commit after it changed the check's own file or the
  check passed after it. A cloud container's own comparison never counts here,
  because the fleet has to confirm it. A fleet verification of a cloud landing's
  failure files such a regression when it confirms the failure. The landing
  leaves the check out under that ticket, without a build. A cloud session could
  read only its own ticket's regressions before, so it never learned of one that
  the fleet had just confirmed for it.
- **An earlier pass on `staging`.** A check that passes on `staging` and fails
  with the change refuses the landing, and most comparisons only confirmed that.
  Of 73 builds of `staging` over 30 seconds between 7:30 AM and 1:13 PM Pacific
  on 2026-12-24, 44 ended that way and took 160 minutes. So the landing is
  refused without a build when the check passed in the last day at the commit
  compared or an ancestor of it, has no open regression, and nobody saw it fail
  on `staging` in the last two hours. The pass may come from a tip round, a
  train, the gate of a landed change or another landing's comparison. The
  refusal names the commit and the time, and says that `staging` was not built.
  Checks that failed beside it are not compared either. A commit landed since
  that pass may be at fault, so the hub records the refusal in
  `staging_refusals`, and the ticket's next landing that fails the check
  compares it. When the check fails on the replay, only a pass that ran on a
  commit after the gate's base counts, because the gate did not see the commits
  landed since.
- **Another landing's comparison.** Otherwise one landing compares the check at
  a commit, and any other that needs the same comparison asks every 15 seconds
  for its verdict, for up to 20 minutes, without the `staging` lease. A landing
  in its turn does not wait. The hub keeps each verdict for a day in
  `staging_comparisons`, and it also answers for a commit where none of the
  check's inputs differs, which includes every file inside an input directory. A
  failure answers for every later commit, whatever inputs changed, until a
  commit changes the check's own file, the ticket of the check's regression
  lands, the check passes on `staging` after it, or a fleet machine runs the
  check on newer inputs to verify a failure. A cloud landing's failure also
  stops answering at commits with other inputs once the fleet has failed the
  check on the same inputs, in a tip round or in a landing's comparison, because
  the hub then files a repair only for a failure at the tip. The next landing
  then compares the check at the tip. The landing reports an older failure at
  the commit where it was seen. A landing does not take an older failure from
  its own ticket's earlier attempt. On a fleet machine it does take one that the
  same `ignite land` saw, where the alternative is building `staging` again
  because it moved: on December 30, 2026 `AJ69Q` built `staging` again and again
  from 1:31 to 1:58 PM Pacific for one failing check. A cloud landing still
  compares again, because the hub files a repair only for a failure that the
  fleet can reproduce at the tip. Cloud containers and fleet machines do not
  share verdicts, and neither do operating systems, because a check can fail
  only in a container. An earlier pass on a fleet machine does count for a
  container's landing. A comparison that ends without a verdict, or that has run
  for 30 minutes, can be begun again by any landing.

These still refuse the landing: a check that fails with the change and passes on
`staging` (or passed there, as above), a failure that nobody has seen without
the change, and a check of the landing ticket's own regressions. A regression
does not excuse a check that does not compile on the replay. A check whose own
file the change edits still runs on the replayed commit, and only its run on
`staging` is saved. When the hub cannot answer, the landing compares the checks
itself.

### A diagnostic on a line the change wrote

A compiler error or lint that points at a line the change wrote is the change's:
that line is not on `staging`, so nothing `staging` does could excuse it. When
the gate fails so, the landing is refused without building `staging`, and the
reply names the check and the `file:line`. A line counts when the changed file
holds it there and the file at the base holds no line like it, and only the
primary place of each diagnostic is read. Of the checks that build and pass,
only those of a `builds = true` family are read, because a test may print
diagnostics of its own. The other failures of that gate are not compared either;
the next landing compares any that are still there.

In the 24 hours to 8:35 PM Pacific on December 30, 2026, landings built
`staging` 160 times to compare Clippy failures, which took 3.2 CPU hours.

### Builds that fail on staging too

A landing never pushes a change on which a build that a selected check needs has
failed, with one exception: `staging` itself does not compile, and the change
adds no error. Refusing those landings too would stop the pool until someone
repaired `staging`.

When a build fails in the gate, in the checks that a retried landing runs before
its gate, or on the replay, the landing builds the same check at its `staging`
commit and compares the compiler errors of the two builds. An error is its
message, its file and the source lines it shows. Line numbers do not count,
because an edit higher in the file moves them.

- If `staging` has every error of the change, the gate runs again without the
  check, and the replay compares it once more on the commit that is pushed.
- If the change has an error that `staging` does not have, the landing is
  refused and the reply names up to three such errors.
- If the check builds or passes on `staging`, has no result there, or the errors
  of either build are not known (a compiler that was killed gives none), the
  landing is refused. A base that nobody has built is never a reason to land.
- A gate on a base older than the tip compares nothing. The landing rebases onto
  the tip and runs its gate there.
- An open regression of the check, or a check that the ticket holds itself, does
  not excuse the build.

When the build at `staging` fails with known compiler errors, the landing also
reports the check, the commit and the errors to the hub (`POST /broken-builds`,
and `POST /cloud/v1/broken-builds` for a cloud session). The hub files one P0
`tier:light` ticket, "Build fails: <family> at staging", which holds them. A
later report whose errors are all among those adds a line to that ticket,
whichever check found them. The landing's refusal, or the `known` line of a
landing that goes on, names the ticket, so that its worker does not write the
same repair. A landing waits at most 5 seconds for the answer, and one whose hub
does not answer, or does not know the request, ends as it would have without the
report.

A repair of `staging` compiles, so its gate passes and it lands as usual. A
family that cannot be listed because its build failed is not compared: without a
listing no check can be left out by name, so that landing is refused.

A gate counts as passed only when no check in it is incomplete. On December 30,
2026 at 4:09 PM Pacific, a landing that had been refused once pushed code that
did not compile. The checks that a retry runs first had kept each lint's failure
but not its outcome or the failed build, so the gate said "all passed" above 14
`INCOMPLETE` lines. In the next 38 minutes, 14 other landings failed 57 Clippy
builds on that error.

### A landing's turn

A landing by verdict normally rechecks its replay first and holds the `staging`
lease only for the push, so a recheck slower than the time between two landings
starts again each time. On 2026-12-22 one landing passed its gate at 9:52 PM
Pacific and then rechecked on five tips, for 24, 21, 10, 19 and 4 minutes, with
no failure, before it landed at 11:11 PM. So a landing that has lost two passes
to a moved tip or a lost lease takes a turn: its next pass takes the lease
before it replays, and holds it through the recheck and the push. The recheck
runs the same checks as in any pass. Every other landing waits meanwhile, so a
turn lasts at most 4 minutes, and a landing whose recheck is known to need
longer takes none, except as described below.

The landings that wait for the lease queue at the hub, and it gives a free lease
to the head. First come a tip round's or a release train's writer and then the
landing of an open staging adaptation. Then come the landings that only push,
then those that want a turn. Among equals, the one that has lost the most passes
goes first, then the one that arrived first.

A short turn holds the others up very little, so it goes first among those that
want a turn. A landing that asks for a turn sends how long it expects its next
recheck to take, and sends it again each time it asks, because a commit that
lands meanwhile can add checks to it. One that expects at most 30 seconds goes
ahead of the longer ones and of those with no estimate, however many passes they
have lost. A landing that short turns have passed three times goes ahead of
every later turn, short or long, also of one that has lost more passes. A
landing that took the lease for its push also gives it back, instead of keeping
it as its turn, when a waiting short turn would go ahead of that turn. On
December 30, 2026, between 12:40 and 2:33 PM Pacific, 57 landings waited about
535 minutes for other landings' turns, and one of them waited 37 minutes for a
turn of 18 seconds.

A landing by verdict takes its turn after one lost pass when the checks of its
last recheck ran for at most 4 minutes and the lease is free when the next pass
begins. When another landing holds the lease or waits for it with as many lost
passes, the pass rechecks without the lease, as before, and the landing waits
for its turn after the second loss. From 8:00 to 9:30 AM Pacific on 2026-12-23,
six cloud landings by verdict lost 12 passes, 3,394 seconds, to a moved tip. In
a simulation of landings that push as often as in that window, one that queued
for a turn after its first loss made the others wait 10 to 30% longer for the
lease, which cost as much as the passes it saved. Taking the turn only when the
lease is free kept their waits within a tenth of what they were.

A landing finds that it lost a pass when it takes the lease for its push and
sees that the tip has moved. After a recheck of at most 4 minutes it keeps that
lease as its turn. It used to give the lease back and ask for it again, and
another landing could take it in between.

A landing by verdict that waits for its turn builds before it. While it is first
or second in the queue for the lease and keeps a landing tree, it replays its
change onto the newest `staging` in that tree and runs the recheck there, once
for each tip. Its turn then takes the results from there, and runs only the
checks whose inputs a commit has changed since. What a push needs stays the
same: every check of the recheck has a result that holds for the commit pushed.
From 12:40 to 2:33 PM Pacific on December 30, 2026, 57 landings waited about 535
minutes in all for another landing's turn. In 35 of them the turn that followed
the wait ran `clippy` for 17 to 205 seconds, and none had built anything while
it waited.

- The landing goes on asking for the lease during the run, because the hub drops
  a waiter that has not asked for 60 seconds.
- When it gets the lease during the run, its turn begins at that moment. A run
  on the present tip goes on as part of the turn and counts towards its 4
  minutes. A run on an older tip is stopped, unless it is of checks that the
  gate left to the replay, whose pass counts on any tip. The turn continues in
  the same tree, where the crates that Cargo had compiled are kept.
- When a check does not pass in the run, the landing leaves the queue, or gives
  the lease back. Its next pass runs that check again without the lease and
  compares it with `staging`. A check known to fail on `staging` too is left to
  the turn, which can file it.
- A landing that waits to push, and whose tip moves meanwhile, ends its pass
  once it is first or second. It keeps its place, asks for its turn there and
  runs its checks as above. Further back it waits on, and keeps the lease for
  its turn as before.
- After the run the landing tells the hub what its turn still needs. With
  nothing left to run it asks for a short turn, which goes ahead of longer ones.
- These runs count as no pass, so they bring a landing no nearer to its turn or
  to giving up.
- A landing further back in the queue, or one that gave its tree up, builds
  nothing while it waits, because `staging` would move again before its turn. A
  run is also stopped when a tip round or release train on the same machine has
  the lease and waits for a tree. A landing on the exact tip builds nothing
  ahead of its turn.

A longer recheck does not rule a turn out when the commits landed since it
change nothing that it read. All of its results then still hold, so the next
pass finds them in the result cache and may be the landing's turn. If more has
to run after all, the turn ends at its limit of 4 minutes as any other does.
This needs a landing tree kept from that recheck, which a cloud container always
has. On December 26, 2026 a landing that had rechecked for 611 seconds was
refused a turn for that time and lost the next two passes as well.

When the new commits do change something that it read, only the checks they
touch are left to run, because the others keep their verdicts. The landing times
each check in every recheck, and the slowest of those left says how long the
next recheck takes. If that is at most 4 minutes, the landing takes its turn as
after a short recheck, also when the whole last recheck took longer. If a check
that needs over 4 minutes is left, there is no turn, also when the last recheck
was short.

The first recheck of a landing also builds what the later ones find built, so
its time alone rules no turn out once its checks have begun, unless a check has
to run on `staging` as well. On December 27, 2026 a landing's first recheck was
ended after 243 seconds and none of the checks of its second one began. Its
third pass was refused a turn for those 243 seconds, and the landing took eight
passes and 226 minutes. It would now have its turn in the third pass, which
still ends after 4 minutes.

The first pass of a landing by verdict begins with the gate and often runs for
over 10 minutes. It settles what it can on the tip it then finds: every check of
its recheck that passes keeps its verdict, and the landing tree its builds. When
that pass loses the tip and the checks that are left fit in a turn, the next
pass waits for the lease, although it has lost only one pass and another landing
may hold the lease. Any other landing asks for a turn after one lost pass only
when the lease is free.

A check that the gate left to the replay because it could not judge it at its
older base is different: the landing drops it once it passes on any replay. So
such checks run by themselves, before the others of the recheck, and once begun
they run to their end although `staging` moves. When the landing owes nothing
else, the next pass only pushes, with the lease of the lost push. Otherwise the
next pass runs the rest. If these checks outlast the landing's turn, the lease
is freed at 4 minutes and they go on without it. The time such a check took
rules no later turn out. In a run ahead of the turn they come first too, a pass
there counts in the same way, and a turn that begins meanwhile does not stop
them for being on an older tip.

Until December 30, 2026 this held only for a recheck of nothing but such checks.
Almost every landing also owes the `module` boundary or a Clippy check, so it
rarely applied. From 7 AM to 4:33 PM Pacific that day, 119 builds of the
scenario program ran in the replays of 39 landings. Of these, 32 builds (116 of
423 minutes) were for checks left to the replay that never finished, because
`staging` moved and ended the pass, and the next pass built the program again.
These rechecks used to be ended like the others. On December 27, 2026, while a
card reached `staging` every few minutes, one landing lost seven passes. Five of
those rechecks were ended or cut off, and each compiled the scenario runner
again, before one finished and found that the check failed on `staging` too. A
repair, a held check, a check of `recheck_on_overlap` and a build family are
still judged on the commit that is pushed.

No landing by verdict takes a turn for its first pass, although most lost passes
are first passes: 23 of the 35 that cloud landings lost from 11:30 AM to 2:40 PM
Pacific on 2026-12-23 were lost before a turn was allowed, against 10 while
another landing held the lease and 2 in the landing's own turn. In a simulation
of that afternoon, a turn for the first pass made other landings wait up to 45%
longer for the lease and landed nothing sooner, because a recheck without the
lease then nearly always lost. A shorter recheck does help: 15 seconds less took
6 to 16% off the time from the gate to the push in most settings.

A check that fails on `staging` as well as on the replay has to be filed there
before the landing can go on, which needs a tip that stands still. A turn ends
when a check fails on the replay, so the comparison that follows runs without
the lease. If the check passes on `staging`, the failure is the change's, and it
refuses the landing even when the tip has moved. When the tip moves during it,
the pass counts as lost and is posted like any other, and the landing remembers
the check. Each later pass first runs the check on the `staging` commit under
its replay. If it fails there, it is filed, and it does not run on the replay.
If it passes there, it runs on the replay, and a failure refuses the landing. In
a turn the landing holds the lease from before that run until the push, so no
other landing can move the tip meanwhile.

In a cloud container such a check can be left out only after the fleet has
verified its failure, and the fleet does so at any newer tip. So when the check
fails on `staging` in a second pass, a cloud landing asks the hub for that
verification even though the tip has moved, and needs no turn for it. The check
still runs on the replay. If it fails there too, the landing is refused with the
ticket to wait for. A turn also ends as soon as the hub's answer leaves only the
fleet to judge the check.

A landing by verdict takes no turn when its next recheck needs more than 4
minutes. That is the time that the checks it still has to run last took on the
replay, plus the time of those it first runs on `staging`. It then rechecks
without the lease, takes the lease only for its push, and lands in a pass that
`staging` stands still for, within the usual 20 passes. When the recheck needs
more than a quarter of an hour, it gives up after losing three such passes.
Turns were once longer. From 3:39 to 4:16 PM Pacific on December 23, 2026, three
cloud landings in a row held the lease for 777, 494 and 916 seconds to run a
check on `staging` and then on the replay. None of them landed, and three other
landings waited over 40 minutes each for the lease.

A check that the gate left to the replay is run by its name, and its family is
listed only for the check's group when it has `list_groups`. Until December 23,
2026 the recheck listed the family whole. Landings that left one check of the
game client's recordings to the replay then built the client and played every
recording on each pass, 3 to 5 minutes after the build, to run a check of 2
seconds. One such landing lost eight passes in 2 hours.

A `nextest` family is listed for the packages that hold the named checks, as its
newest listing has them, and only if their test names could have changed. A
check that the newest listing lacks is looked for in every changed package.
Until December 24, 2026 the recheck always listed every changed package, and so
built their tests. One landing left a test to the replay whose package needs no
card crate. Its rechecks built every card crate to list the others, for 211 to
302 seconds each, and took 319 to 455 seconds, so it got no turn and lost five
passes.

The families of a recheck that need no compiled product in common are listed and
run apart from each other, all at once. No check of a part waits for another
part's build, such as `clippy` for the build that lists the Rust tests. Families
that share a product stay together, so that one command builds their packages.

A recheck answers each check whose inputs did not change since the last pass
from that pass's result. So when the commits that moved the tip touch none of
its checks' inputs, the next pass builds nothing and pushes at once. An earlier
pass's result counts only while the check's key must be the same. It is dropped
when a commit changes a path that the key hashed, the files that the test was
seen to open included, the manifest that holds the family's commands or its
products', or a file that the check's digest stands for, and when a new file
matches a glob of the family. The check then runs again, or the result cache
answers it under its new key. Only passes are kept: a check that failed, was
flaky or did not finish runs again.

Once a recheck has listed its checks and before the first of them begins, it
reads the newest tip. If a commit since the replay's base touches a file one of
the checks reads, none of them begins, however short the recheck has been: the
next pass would run them again. Only the rest of the recheck's rules depend on
its time. Such a pass counts as lost, so it brings the landing nearer to its
turn. After two of them in a row the checks begin whatever the tip is, so a
`staging` that moves during every listing cannot put them off for ever. The
switched-off checks that a ticket holds run before the others.

A recheck that owes such a held check, or a repair, follows neither this rule
nor the early end below. Once it has begun it runs to its end, unless the change
conflicts with the new tip or a turn reaches its limit. Listing a held check
builds its program, which takes minutes. A pass that ended after that build
threw away the held checks that had passed, and did not note how long the build
had taken. Now the next pass runs only the checks whose inputs a commit has
changed since, in the same landing tree, and the landing takes its turn by the
time of its last build and run. The time of the held checks counts in addition
to that of the others, which run after them. On December 30, 2026 a landing that
held two switched-off checks built their program 11 times between 5:22 and 6:19
PM Pacific, 36 minutes in all, before a pass of 3 minutes landed it.

A recheck that needs more than 4 minutes ends early when `staging` moves under
it. Once it has run longer than 4 minutes without the lease, the landing reads
the tip every 10 seconds. Listing checks can take that long on its own, so the
landing also compares their inputs with the last fetched tip before starting
them. If a commit since the replay's base touches a file one of those checks
reads, the landing skips the pending checks and stops the running commands. The
next pass replays the change onto the new tip in the same tree. The reply
reports the stop even if that pass fails a check. What had passed is kept, and
so are the crates Cargo had compiled. A recheck whose files no new commit
touches goes on, because the next pass uses all its results. One of at most 4
minutes also goes on, because its time is what gives the landing its turn. In
the pass after one that ended early, checks that have begun run to their end, so
that a `staging` that moves all the time cannot stop the same long compile twice
in a row. And when the tip has moved before the recheck begins, for instance
while the landing waited for a tree, the pass begins again at once and does not
count towards a turn. From 8:04 to 10:13 PM Pacific on December 25, 2026, 38 of
the 41 passes that did not land had lost the tip, and their rechecks ran
`clippy` for 84 minutes, `engine-bins` for 57 and `client-phone-clippy` for 37,
whether or not the tip was still the one they had been replayed onto.

A landing gated on the exact tip takes turns too, with the same limit (see
[Changes to Ignite's own source](#changes-to-ignites-own-source)): the pass
takes the lease before it rebases, and holds it through the gate and the push.
Only a pass that carries over every family the exact tip is not for may be a
turn, because a whole gate would hold the lease too long. The one exception is
the first pass of a landing that is run again after a lost pass (see below). So
strict mode has no turns, and neither has a pass after a gate that did not pass.
When the rebase changes the change's own files, the whole gate runs and the
lease is given back before it. On 2026-12-23, before such landings had turns,
one lost four passes in a row, 42 minutes, while a commit reached `staging`
about every two minutes.

- A landing gated on the exact tip takes its first turn after one lost pass,
  when its longest pass took at most 4 minutes.
- The passes such a landing lost count for an hour in the ticket's next
  `ignite land` on the same machine, which may then begin with its turn. One of
  those landings lost a pass in each of three commands: a rebase after a lost
  pass found a conflict, and the worker resolved it and landed again. That first
  pass runs the whole gate, which the pass before showed to be short enough. The
  passes are forgotten when a gate fails, when a turn reaches its limit, and
  when the ticket lands, is released or is closed.
- The turn uses the tree of the pass before it. A landing by verdict keeps that
  landing tree leased from that pass on, and a landing gated on the exact tip
  gates every pass in one tree, so it builds only what the commits since
  changed.
- A landing by verdict that waits for the lease gives its tree up when it is not
  next in the queue and another landing on the machine waits for a tree. It
  keeps its place in the queue. When it is next, or gets the lease sooner, it
  leaves the queue, so that the next landing goes first, and rechecks without
  the lease in a tree it waits for, the one it had if that is free. If it loses
  that pass as well, it keeps the tree and asks for its turn again. It gives a
  tree up once at most between two turns, so two landings cannot pass one back
  and forth. One whose recheck is too long for a turn may do so after each pass,
  when only its push is left. On December 23, 2026 at 6:33 PM Pacific, three of
  the 19 landings in the queue held all three landing trees of one machine, and
  landings waited 591 minutes for trees that day.
- When a tip round or a release train on the same machine has the lease and a
  tree is waited for, every landing in the queue gives its tree up, even the one
  that is next, and however often it gave one up before. The join of a shipped
  train gates again while it holds the lease, so it can need a tree before any
  landing gets its turn. On December 23, 2026 the join of train 33 waited 15
  minutes for one while three landings that waited for its lease kept all three.
  Each such landing stays in the queue until the lease is free, and then
  rechecks before its turn as above.
- A tip round registers as waiting for a tree only once it may take the last
  free one: after 5 minutes, or at once for work that landings or the tip loop
  wait for, such as a join's gate. It then gets a freed tree on equal terms with
  the landings that wait. Until then it leaves a tree free for landings, and
  takes none of theirs.
- A turn never holds the lease for a cold build. When it has checks to run and
  the landing keeps no tree, the turn ends before a tree is leased, and the pass
  goes on without the lease. The next pass is then the landing's turn, in the
  tree of this one.
- A cloud container has one tree, its checkout, and no other landing waits for
  it. So a landing by verdict there keeps the checkout at the replayed commit
  after every pass, not only the one before its turn. It used to put the branch
  back between passes, which wrote every file that landed since the change's
  base twice, and Cargo compiled their crates again although nothing in them had
  changed.
- A landing on the exact tip times each pass from its rebase until its checks
  have passed. When its last pass over the same families took over 4 minutes, it
  takes no turn, and a cloud session's pass comment says so. A pass that also
  judged other families, as the first one does, does not rule a turn out. After
  a pass that had no check to run, the next one may be a turn whatever an
  earlier pass took, because all the results before it still hold.
- When a turn reaches its limit of 4 minutes, the commands of its checks are
  stopped, the lease is given back, and the landing goes on as before. It takes
  no other turn until a complete recheck has been timed at 4 minutes or less.
  What the checks had passed is kept: the next pass runs only the checks that
  had not finished or whose inputs changed since. In a cloud container that
  includes the tests that the stopped command had passed. The time of that next
  pass is not used as a measure, because it repeats only part of the work.
- The lease is also given back when a check fails, before the failure is
  compared with `staging`; when the rebase conflicts; when no landing tree is
  free within 30 seconds; and when the landing is stopped. When its process
  dies, the lease expires.
- The commands of a landing that has its turn are urgent (see
  [Cores, memory and shared resources](#cores-memory-and-shared-resources)).
- The hub ends a turn as well, 5 minutes after it began, however often the
  landing renews the lease. A cloud session keeps the Ignite it started with. On
  December 23, 2026 the limit of 4 minutes reached `staging` at 7:33 PM Pacific,
  and four sessions with an older Ignite, whose turns lasted up to 15 minutes,
  then held the lease in five turns of 516 to 883 seconds. A landing whose turn
  the hub ended finds that its lease is lost, and rechecks.
- Landings that wait for the lease queue for it at the hub. A free lease goes
  first to those that have passed their checks and only push, and then to those
  that want a turn. Among each it goes to the one that has lost the most passes,
  then to the one that has waited longest. A push takes about 2 seconds, and a
  turn that goes ahead of it and lands makes its checks stale. Of the landings
  that wait for a turn, only the first two may have run checks, and only those
  that the push touches run again. Until December 2026 a turn went first when
  its landing had lost more passes. On December 23 a change of three lines
  passed its checks at 8:58 PM Pacific and then waited 31 minutes for the lease,
  1,788 seconds of them for 12 turns of other landings. A replay of that
  evening's holds from 8 to 10 PM compared the two orders. With pushes first,
  landings with no lost pass waited a median of 46 seconds instead of 619 and at
  most 578 instead of 1,141. Landings that waited to push lost 22 passes instead
  of 25. Turns waited longer, at most 1,191 seconds instead of 692. A tip
  round's revert and a release train's writer go before every landing, and the
  landing of an open `train-adaptation` ticket goes before every other landing,
  because no train reaches `master` without it. A landing that waits for a turn
  names that landing's ticket in what `ignite wait` prints, in its reply's
  `pass` line and in a cloud session's pass comment.
- A push that finds the tip moved does not keep the lease as its turn while a
  landing that has lost more passes waits. The hub frees the lease for that one,
  and the push's landing rechecks without it.
- A cloud session takes the lease through `POST /cloud/v1/staging-lease`. An
  error or no answer from the hub is not a grant: the landing keeps its pass and
  asks again, after 1 second at first and every 15 seconds at most. After 3
  minutes without a usable answer it pushes without the lease, so that a hub
  that is down stops no landing, and the remote refuses a push that lost the
  race. If the hub answers before the push that another landing has the lease,
  the landing waits for it again. Its pass is lost only if `staging` has moved
  by the time it gets the lease. At 4:30:52 PM Pacific on 2026-12-23 nine
  landings took such an answer for a grant and lost passes of 872 to 2,725
  seconds.

The hub keeps each landing's hold of the lease in the `lease_holds` table: the
ticket, when the hold began and ended, how many passes the landing had lost, and
whether it was a turn. A cloud session's pass comment also says when the pass
was a turn.

### A landing protected from conflicts

A turn helps a landing that loses passes to a moved tip. It does not help one
that a rebase conflict ends during its first gate, or one whose gate is long. On
December 24, 2026 a change that moved about 230 files lost six landings to
conflicts between 10:46 AM and 2:47 PM Pacific, and landed only after every
other landing had been paused for about an hour. From 12:20 PM to 8:35 PM
Pacific that day, 23 of 102 landings on two machines ended in such a conflict.

So the hub protects a landing whose ticket has lost two others this way
(`POST /landing-protection`, and `POST /cloud/v1/landing-protection` for a cloud
session):

- The hub counts each `ignite land` of a ticket that ends in a rebase conflict,
  wherever the conflict is found. It forgets the count when the ticket lands or
  closes, and six hours after the last conflict.
- The ticket's next landing pushes its rebased commit to
  `refs/ignite/protected/<ticket>` and names it to the hub, again after each
  rebase that changes it. The ref is deleted when the landing ends. A cloud
  container cannot push such a ref, so its landing sends the commit to the hub
  as a git bundle (`PUT /cloud/v1/protected-commit`), and the hub's machine
  pushes the ref and deletes it.
- Four landings are protected at a time, those that asked first. The protection
  of each ends when it ends, or 3 minutes after its machine was last heard from,
  and the next one's begins then. The landings of one ticket are protected for
  30 minutes in all, so one that fails and begins again goes on with the time
  that is left. The time starts again once the ticket has lost two more landings
  to conflicts.
- Any landing asks for the protected commits just before it takes the `staging`
  lease for its push, and replays each of them onto its own. If one conflicts,
  it gives back the lease of any turn it has and waits for that protected
  landing to end. A protected landing waits only for those that asked before it,
  so no two landings wait for each other. It keeps its gate's results, and
  `ignite status` names the ticket it waits for. If they do not conflict, it
  pushes at once. It asks once more when it has the lease, because another
  landing may have become the protected one while it queued. It keeps the result
  of each replay for its later passes, until its own commit or the protected one
  changes. It leaves out the request before it queues when the hub said less
  than 10 seconds earlier that nothing conflicts with the same commit.
- A landing waits 30 minutes in all for protected ones, however many follow each
  other, and then pushes. It reads the tip every 10 seconds of the wait, from
  the remote every 30. Once `staging` has moved, its pass is lost, so it begins
  the next one at once, even if the protected landing goes on. That pass takes
  no lease before its own wait is over. Passes lost during a wait do not count
  towards the most a landing may lose.
- Every pass after the first asks for the protected commits before its checks
  run too. If one still conflicts, the landing waits there, without the lease,
  for what is left of the 30 minutes. When `staging` moves meanwhile, it only
  rebases and compares the new commit again. Its checks run once the conflict is
  gone, on the latest tip. They once ran on each new tip during the conflict:
  from 4:01 to 4:06 AM Pacific on December 26, 2026, one landing lost three
  rechecks so, 326 seconds in all. The first pass still runs its checks beside
  the protected landing.
- When such a pass is due a turn, or gave one back for the wait, it asks for the
  lease once nothing conflicts. It then reads the tip again, replays onto it and
  runs its checks in the turn. It used to run them without the lease, and a
  landing that had already waited could lose the tip once more. A landing whose
  recheck is too long for a turn, or that gave its landing tree away during the
  wait, still runs its checks without the lease.
- A landing may become protected during the checks of another one's turn. A
  conflict with it ends the turn before the push, and the turn stays due: if the
  pass is then lost, the next one takes the lease for its checks once nothing
  conflicts, in the landing tree of the turn if no other landing needed that.
- Repairs of release trains and of regressions, incident and justiciar tickets,
  and every landing that an emergency allows never wait.
- When the hub or the remote does not answer, a landing goes on as if none was
  protected. One that already waits goes on after 3 minutes without an answer.

Until December 25, 2026 cloud landings were not protected, and one landing at a
time was. In the 24 hours to 6:35 AM Pacific that day, 98 landings that took
over an hour spent 110 hours between their attempts. The largest part, 43.5
hours, followed a rebase conflict, and 35 of those were in cloud sessions. The
third and later conflicts of cloud tickets alone cost 12 hours between attempts
and 13 in them. The landings of tickets that had lost two ran for 93 hours,
about four at any time.

Each landing was first protected for 45 minutes, and a ticket whose landing
failed got another 45 minutes with its next one. In the 2 hours to 2:30 PM
Pacific on December 25, 2026, 8 landings waited 152 minutes for protected ones,
and one waited for 2 hours on a single ticket until its command ended.

A landing in the queue for the lease loses its pass in the same way when another
one's turn moves `staging`. If its checks take longer than a turn may last, the
lease is of no use to it then, so it leaves the queue as soon as it sees the new
tip (it reads the tip at each try, from the remote every 30 seconds). Three
landings of that day had waited through 5 or 6 turns with a pass that the first
of them had already ended. A landing with shorter checks stays, because it keeps
the lease for its next pass.

A protected landing gets no other advantage: it takes the lease and its turns by
the same rules as any other. The time that landings wait for it is recorded as
the wait cause `protected-landing`.

### Changes to Ignite's own source

A change to Ignite's own source (a file directly in `ignite/` or in a crate the
`ignite` executable is built from, not a check manifest or a crate the
executable does not link; see `ignite_core::release_source`) lands as it did
before landing by verdict, in either mode: by the express lane, or through the
gate on the exact tip. That path compiles and tests Ignite on the exact commit
that lands and then moves the release ref to it, which every daemon builds and
restarts into. A rebased commit that nothing compiled could move the release ref
to a build no daemon can make, and a broken Ignite cannot run the tip round that
would revert it. For the same reason a tip round never reverts a change to
Ignite, and a tip round does not wait on one.

So that every change to Ignite stays an express landing, in verdict mode
`ignite land` and `ignite check` refuse a change that mixes Ignite's own source
with files outside the `[express] paths`, with exit code 1, before running
anything:

```text
refused  this change mixes Ignite's own source with other files
         rust/crates/vellum_cli/src/main.rs
next     land the files under ignite/ and the other files as two tickets
```

A check manifest with the tool it runs is not a mix.

A cloud container has no express lane, so there such a change always goes
through the gate on the exact tip. In verdict mode, a pass after the tip moved
judges again only the families that the exact tip is for: the release family,
the `[express] families` and, with `[land] recheck_builds`, the `builds = true`
families, each only when the files changed since touch its inputs. Every other
family the change can affect is carried over from the pass that passed, as a
verdict would be. Those families answer the question a verdict answers for any
other change, and each commit that landed meanwhile passed its own gate; tip
verification checks the combination. When the files changed since touch none of
the inputs of the families to judge again, the pass runs nothing and the landing
pushes. After one or two lost passes such a pass is the landing's turn (see
[A landing's turn](#a-landings-turn)): it holds the `staging` lease from its
rebase to its push, so the tip cannot move again. A build family judged again is
scoped to the change's own packages, as in any gate, and each of its checks
whose inputs the files changed since did not touch is answered from the result
cache, so it runs only the checks that both the change and those files reach.
Strict mode still judges again every family whose inputs the files changed since
touch. `[gate] zero_extra_builds` limits what a pass may build, not what it
carries over.

On 2026-12-12 a cloud landing of an Ignite change that also edited the `script`
check manifest started 14 gate passes in 4 hours without landing. Each pass
rebuilt the client and replayed every card moment, about 25 minutes, because
engine and client commits landed at about 30 an hour, so a pass rarely survived
to its push. In the 7 days to 2026-12-12, 6 of the 84 tickets that landed
Ignite's own source went through the gate, all of them in cloud containers, and
all 6 needed more than one pass: 26 extra passes, about 11 CPU-hours and 5 hours
of waiting. From 2026-12-13 to 2026-12-22, `[gate] zero_extra_builds` also
turned carrying off, so each later pass judged the whole scope again: in the 24
hours to 8:30 PM Pacific on December 22, 20 cloud passes that the tip overtook
took 5.3 hours, and one landing of an `ignite_hub` change ran the `source`
family for over 400 seconds in each of its eight passes.

A cloud session's landing posts each pass that ended without landing as a
comment on its ticket, and the comment says whether the landing was gated on the
exact tip or is by verdict. A pass of a landing by verdict begins with its gate
on the branch's own base and goes on to the replay onto the tip, so its first
pass is as long as the gate; a later pass only replays and rechecks the replay
(see [Landing by verdict](#landing-by-verdict)). For a landing gated on the
exact tip, the comment also counts the checks that the pass answered from
earlier results and those that it ran.

### The gate

The gate is the same in both modes; only the tree it runs in differs. Before
anything is listed or built, it decides which families the change can affect,
from the paths that differ between the change's base and the commit it checks. A
family is left out when no changed path matches its inputs, its
`package_inputs`, the inputs of the products it needs, the lock file, manifest
and toolchain file of the Cargo workspaces those name, its manifest file, or any
input its checks printed in its kept listing. A `nextest` family with no kept
listing for the tree's inputs is judged by its declared inputs, with
`crate-closure` standing for the packages of its own workspaces, since its
checks print no inputs of their own. Any other family with no kept listing is
listed. The always set follows the same rule. Then it computes input hashes,
leaves out the listed checks the change cannot affect, looks up the result
cache, builds what the remaining checks need, and runs the always set and the
gate. The output's `scope` lines say how many families were left out, and how
many checks were left out after listing.

A family that had to be listed is judged again once its checks are known, one
check at a time and by the change's own paths alone. A check stays when the
change touches a path its result key hashes, edits the file it is named after or
deletes an input of it, when its run-time reads are unknown, or when
`gate_inputs` or `digest_gate_inputs` names it for the change. Every check of a
family stays when the change touches the family's check manifest, its
`list_inputs` or its `digest_inputs`, or when the ticket fixes a regression of
the family. So does every check of an always-set family without `builds = true`,
because some of those read things their inputs do not name, such as the commit
message. Any other check has the same result as at the base, so tip verification
runs it if no result is cached. A family left with no checks is not built, and a
replay by verdict does not recheck it. Until 2026-12-23 every check of a family
that had to be listed was planned: a landing that changed two documentation
files built `clippy` for 213 s and ran 1,692 checks, none of which read either
file.

A recent product catch in the change's area (see [Scores](#scores)) does not
keep its family in scope. A family the change cannot affect has the same inputs,
and so the same result, as at the base, whatever it caught before. Until
2026-12-03 such a catch kept its family in scope. Every file directly under
`data/` is in one area, `data`, and all of `tools/src` is in another, so a
landing that changed only `tools/cloud/setup.sh` and
`data/efficiency-changes.json` built the client and the engine's tests and ran
1,992 Rust tests, 16 minutes in all. In the week before, 39 landings changed no
file that the engine's or the client's families read and still ran them, about
570 minutes of gates.

A path deleted since the merge base still matches the input patterns that
covered it. The gate brings in families whose declared inputs, kept listings or
recorded reads match a deletion. An enabled check with a matching input runs
outside the score threshold and time budget, even if it needs a product the tree
has never built. The gate reports an unresolved required input by name and marks
the check incomplete.

The landing gate stops at the first fault it knows of, except that after a
confirmed check failure it looks for more failures for up to 3 minutes.
`ignite check` stops in the same way while `[gate] stream_fail_fast` is on, and
without it runs every selected check after check failures:

- After scoping, it lists first the families that need no build to be listed
  (those with a kept listing, or whose `list` needs no product), each on a
  thread of its own, while every product the other families need to be listed
  builds. If any listed check's manifest entry is invalid, a listing fails, or a
  build fails, the landing is refused once those builds end, before any other
  family is listed or any check runs, and the reply names the faulty entries and
  the families it did not list. Otherwise the other families are listed at once.
- Before any compiled product builds, it runs the fast pre-pass: the families in
  the always set that compile nothing and need only products that are current
  and untouched by the change, such as source rules, commit rules and
  formatting. Every family of the pre-pass runs to its end, even after one of
  them fails, so one refusal names every cheap failure. When the pre-pass
  stopped at its first failure, a change that broke two of these families found
  the second only on its next `ignite land`: in the two days to December 18,
  2026, that was 6 of the 105 landings the fleet's three machines refused for
  failed checks.
- A landing's gate runs its lint checks beside its listing. A family of the
  always set with `early = true` (Vellum's `clippy`, `client-clippy`,
  `ignite-clippy` and `pyre`) is listed and run while the other families are
  listed and the products that needs are built. When one of its checks fails,
  the gate ends the listing and its builds, except a build that another command
  waits for, and lists and runs nothing more. The other early families finish
  first, so one refusal names every lint failure. A fault that the listing finds
  ends the lint checks and refuses the landing at once, with the lint failures
  known by then. An early check that passed does not run again in that gate.
  Until the lint checks are done, the two parts together hold no more shared
  cores than one command may, and the lint checks get theirs first (see
  [Cores, memory and shared resources](#cores-memory-and-shared-resources)). The
  `took` line calls that time `linting`, and what the listing takes after it
  `listing`. In the 48 hours to 10:40 PM Pacific on December 24, 2026, 26 of the
  124 landings that their gate refused on cygnus and jarvis had failed one of
  these families. They had spent 139 of their 406 minutes listing, and 166
  CPU-minutes on builds that only the listing needed. A landing runs in a
  process of its own, so it tells the daemon which builds it has left
  (`host-leave-build`, host protocol version 7). Without that, the daemon
  finished them. The landing then compared the failed lint at its base, and that
  build waited for disk space behind the one that nobody needed. In the nine
  hours to 12:55 PM Pacific on December 28, 2026, 17 comparisons in cloud
  containers waited about 47 minutes in this way.
- It starts every family at once, each on a thread of its own, in order of cost
  per expected failure, cheapest first, with families answered wholly from the
  cache first.
- Once a check's failure is confirmed by its rerun, a landing builds and lists
  nothing more. For 3 minutes it goes on with the checks that need no build:
  those already running, and those of every family whose products are current
  and whose commands compile nothing. Then it ends what still runs. Each further
  failure is confirmed by a rerun, named in the refusal and compared with the
  base as the first one is. A check that starts after the first failure and
  cannot be judged counts as not run, because an incomplete check would keep the
  landing from comparing its failures. In a cloud container nothing else wants
  the cores. On a fleet machine the 3 minutes end as soon as any command waits
  for cores (`host-cores-wanted`, host protocol version 6), and the extra
  families run one at a time. A stop, an emergency or a conflict with `staging`
  ends the gate at once, as at any other time. What passed stays in the result
  cache, and the `stopped` line says how many checks did not run. In the 24
  hours to 6:35 AM Pacific on December 25, 2026, among the 98 landings that took
  over an hour, 34 refusals for a failed check came straight after another
  refusal of the same ticket. They took 10.5 hours, with 6.0 hours between the
  attempts. This names nothing new after a failure of the pre-pass or of a lint
  check, because the later families are not built then.
- Its output ends, as `ignite test`'s does, with a `slow` line and a `took` line
  that splits its time into opening the tree, finding the scope, listing,
  planning and running. On 2026-11-19 `ignite check` of a one-card comment
  change took 273 s: it listed 26 families one after another for 137 s, building
  each of its two products only when the listing reached the family that needed
  it, ran its families one after another for 123 s, and its output accounted for
  164 s.
- A landing's reply, landed or refused, adds a `pass` line for each pass that
  did not land, with its seconds and why it ended (the tip moved, the lease was
  lost, the push was refused), and a `landing` line with the seconds since its
  handle began, split into earlier runs that were cut off, the passes before the
  last and the last pass, whose gate is the one the `took` line splits. The
  earlier runs are counted only when the landing did run before, from when its
  first run began to when this one did, so a landing that no restart cut off
  reports none. On 2026-11-20 a landing ran for 13.4 minutes and its reply said
  only `took 28 s`.
- When judging scope, `crate-closure` stands for the packages the family's
  listed checks belong to. In a listing hash it stands for the packages of the
  workspaces the family's other inputs reach into, so a change to Ignite's own
  workspace leaves the repository's Rust families out.
- While a landing runs in a tree, `ignite land` and every other verb that acts
  on that tree are refused there with exit code 3, naming the running handle to
  `ignite wait` or `ignite stop`.

### Watching the tip during a gate

In either mode, while a landing's gate runs, the landing reads the `staging` tip
every 10 seconds: from this checkout's last fetch, and from the remote every 30
seconds. Each time the tip moves, it replays the change onto the new tip in the
object database (`Git::replay`, no checkout). When that replay is empty, because
another landing already put a copy of the change on `staging`, the gate's
commands end and the landing answers `nothing to land`. When the replay
conflicts, the gate's commands end and the landing answers with the same
`conflict` and `next` lines as a conflicting rebase, exit code 3. Either way the
families not yet started never start, and the checks that already passed stay in
the result cache. A replay that still holds changes, or fails, leaves the gate
running. Ten landings from 2026-12-08 to 2026-12-09 once ran about 81 T
instructions of gate after the commit they conflicted with had landed, because
the conflict was found only at the rebase after the gate.

`staging` and the worker go on while a gate runs, so both answers are confirmed
twice. The landing ends the gate only for the tip that the remote names at that
moment. When the gate's commands have ended, it replays the change onto the
newest tip again. If that tip neither conflicts with the change nor holds it,
for example because the conflicting commit was reverted, the landing rebases
onto it and runs the whole gate there. If the worker has moved the ticket's
branch meanwhile, the reply names the files in which the new commits conflict,
or says that the branch moved, and nothing lands. A replay that fails is tried
again at the next read of the tip.

A conflict that the landing's own rebase or replay finds, before the gate or
after it, is confirmed in the same way. `staging` may have moved since the
landing read it. So before any landing answers with a conflict, it reads
`staging` again and tries a newer tip if there is one, until the tip that
conflicts is still the newest. The reply names that commit and the files, and
its `next` line starts with a `git fetch`, because the worker may read it after
`staging` has moved again. If a newer tip has no conflict, the landing goes on
from there in the same run, with every check that the new tip calls for. Neither
the landing nor the worker's branch has a conflict resolved for it.

Two other pieces of work are watched in the same way: the checks that refused
the ticket's last landing, which run before the gate, and the comparison with
`staging` of a check that failed on a replay. Of the 67 landings refused for a
conflict from 6:30 PM to 8:33 PM Pacific on December 29, 2026, the three that
were in a gate and whose conflicting commit has a recorded push time ended 42 to
48 seconds after that push. All 67 together ran at most 37 minutes of builds and
checks after the conflicting commit was made.

A landing runs in a verb process of its own, and the daemon runs its builds. The
daemon is not told when the landing ends its own gate, so the verb process stops
waiting for a build as soon as its gate is stopped, and the daemon then ends the
build because the verb has finished. From 2026-12-09 to 2026-12-11, before this
was done, 19 landings on two machines waited for such builds. The landing
answered with the conflict a median of 6 minutes after the commit it conflicted
with had landed, and up to 25 minutes after.

### Strict mode

With `[land] mode = "strict"`, the default, and for a change to Ignite's own
source that the express lane does not take, every landing is checked on the
exact tip it pushes. The steps, in order:

1. Check that the session holds the ticket and the tree has no uncommitted
   edits.
2. Rebase the branch onto the tip. A conflict exits with code 3 and the files.
   On the first pass, run the formatters of `[format]` on the changed files and
   commit what they change.
3. Take a landing tree, unless the ticket tree has already built the rebased
   commit or leaves less to build (see [Build trees](#build-trees)). Check out
   the rebased commit there. The rest of the landing reads the check families
   and products from that commit, not from the main checkout.
4. Run the gate on the rebased commit, scoped by the paths that differ between
   it and the tip, while watching the `staging` tip (see
   [Watching the tip during a gate](#watching-the-tip-during-a-gate)).
5. Take the hub's `staging` lease. If the tip moved since step 2, release it and
   go back to step 2. The lease is taken only after the gate passes and held
   only for the push, so landings gate in parallel and never wait for another
   landing's gate.
6. Push the commit from the landing tree to `staging` (`refs/heads/staging`) on
   the git remote, and release the lease.
7. Record the commits and the files they touch on the ticket with the agent's
   note, close the ticket and release the ticket tree.

```text
$ ignite land -m "Named counters draw as rows above the plaque."
rebased  onto staging 91d07be (4 commits landed since start)
gate     38 checks: 31 from cache, 7 run, all passed in 52 s
landed   3a9e4c1 on staging; ticket closed; tree-07 released
```

A strict landing that loses the race for the tip makes its next pass cheap:

- Every pass gates in the tree the first pass chose. A landing tree stays leased
  to the landing until it ends and is checked out at each new rebased commit, so
  it builds only what the commits landed since changed. A landing that started
  in its ticket tree stays there, because the rebase moves that tree too.
- A pass after one whose gate passed judges again only the families whose inputs
  the files changed since that pass touch, by the same rule as step 4, and
  carries the others over. A change to Ignite's own source in verdict mode
  judges again fewer (see
  [Changes to Ignite's own source](#changes-to-ignites-own-source)). When the
  files touch none, it pushes the rebased commit without running anything. The
  output's `carried` line says how many families were carried over. A rebase
  that changes the change's own files gates in full.

### Rules for every landing

The machine's daemon carries out the steps for the client. The `staging` lease
lasts 180 seconds and is renewed while it is held, so a daemon that dies holding
it blocks other landings for three minutes at most. A push that the remote
rejects because the tip moved rebases again. A remote that cannot be reached
releases the lease and exits with code 4.

When the remote refuses the account (bad or missing credentials, no permission,
or no such repository), a landing's error says so, names whether the checks had
run, and says that the commits are still on the ticket's branch. A retry cannot
help until an operator restores access. A network failure is reported as before.
Credentials in a remote's URL are removed from Git's messages.

- A ticket closes when it lands. The session does not wait for tip verification.
- A failed gate exits with code 2 and leaves the ticket tree as it is: unrebased
  when the gate ran there by verdict, rebased in strict mode.
- `ignite land` refuses a tree whose branch is not the ticket's, and a tree with
  files that are neither committed nor ignored, naming them. Scratch output
  belongs in the session's scratch folder.
- After the rebase, `ignite land` refuses a change that puts two or more files
  back exactly as they were before one of the last 40 commits on `staging`
  changed them, unless its messages name those commits. This is what a commit
  looks like when the session's working files were left at an older commit while
  its branch moved to a newer tip: the commit silently reverts everything that
  landed in between, tests included. On 2026-12-16 one such commit undid five
  fixes, among them the controller icons in Settings > Input. The refusal exits
  with code 3. It names each undone commit with its files and gives the
  `git checkout` command that takes back the tip's versions. A change that means
  to undo a commit says so with an `Undoes: <commit>` line in its message.
  Reverts are exempt, and so is a change that lands a reverted commit again.
  Over the 3,000 landings before the rule, it would have refused the stale
  commit and about one deliberate partial undo a day.
- The daemon writes a record of the landing to its own disk before it pushes. If
  the push succeeds and the hub cannot be told, the record stays queued and the
  ticket is closed when the hub returns. A record whose push was rejected is
  dropped. A landing is never pushed twice. When a push fails with no answer,
  the daemon later checks whether its commit reached `staging`; if it did, the
  daemon closes the ticket and releases the ticket tree, as the landing would
  have, unless the tree is leased to another ticket by then.
- A change of the compiler that `[toolchain] file` pins is refused, before any
  rebase or gate, until its rollout is planned and the fleet is ready for it
  (see [Upgrading the compiler](#upgrading-the-compiler)).
- Paths in a failed gate's output are relative to the repository, because the
  gate may have run in a landing tree that the next landing reuses. The rerun
  command works in the ticket tree.
- In strict mode the landing tree that ran a gate already holds the new tip's
  build when the landing succeeds.
- A gate that refuses a landing because the change's own checks failed (the
  `next` line says "the failure is yours") leaves those checks and the commit it
  ran on in the daemon's database. The ticket's next landing at another commit
  runs the gate's early checks before any remaining recorded failures. The retry
  and the full gate use the same selection of edited files, so they can share a
  listing while its inputs match. Each pass checks the current inputs of each
  check before reusing a verdict. A recorded failure missing from the early
  results still gets a named recheck. If a check still fails, the retry collects
  other cheap failures and refuses the landing. Otherwise the full gate runs and
  can reuse the passes from the retry. A cloud refusal that records these checks
  tells the worker to commit a fix and run `ignite land` directly. The refusal
  includes the failed checks and their diagnostics. A check whose family the
  change no longer reaches, and one with another ticket's open regression, is
  left out. The record is dropped when the ticket's gate passes, when it lands,
  and when it is released or closed. Express landings run a fixed list of
  commands, so they do not do this. `[land] recheck_failures_first = false`
  turns it off. In the week of December 10 to 16, 2026, 63 failed gates on
  jarvis followed an earlier failed gate of the same session, which built every
  product and started every family again.
- A check with an open regression ticket is left out of other tickets' gates and
  reported as `known-failing`, so one broken check fails nobody else's landing.
  The ticket that fixes it must make it pass, and the check leaves that state
  when it next passes at a tip. The output's `known` line names these checks
  with their tickets. The daemon asks the hub for them
  (`GET /regressions/open`), so a check the hub grouped onto another check's
  ticket counts too, though no title names it.
- A check can fail at the tip before tip verification has filed its ticket. So
  when every fault of a gate is a check failure that its rerun confirmed, the
  landing asks whether each of those checks fails where the change began too: at
  the tip it was rebased onto in strict mode, at its base by verdict. It runs
  them in a free landing tree checked out at that commit, or, when none is free,
  in its own landing tree, which it then checks out at the landing's commit
  again. Each check is answered from the result cache where that commit's input
  hash has a result. A check that fails there too is reported to the hub as a
  regression (by verdict, only when the base is the tip). A check that the hub
  already knows about does not run there (see
  [Comparing a failure with staging once](#comparing-a-failure-with-staging-once)).
  The hub records the failure immediately, so other gates can use the ticket as
  a known failure. When `staging` moves during the comparison and the new
  commits touch a failing check's inputs, a landing on the exact tip sets the
  check aside: the gate runs again without it, so everything else is judged once
  and carried over. That pass cannot push. The next one rebases and first runs
  only the checks set aside, on its new tip. A check that fails there is filed
  and left out. One that passes there runs with the change too: if it passes,
  the landing goes on, and if it fails, the gate judges its family again and
  refuses the landing. If `staging` moves once more, the pass ends and the next
  one asks again. A cloud landing asks the fleet to verify the failure as soon
  as it sets the check aside, so the next pass may find the regression filed.
  The time these runs take counts when the landing decides whether its next pass
  may be a turn. A check that passes on `staging` and fails with the change
  refuses the landing at once, although `staging` has moved. Before December 24,
  2026 the landing ran the check again on up to five newer tips and then dropped
  every result of its family: one cloud landing lost two passes in a row, 82
  minutes, and 25 of the 42 minutes of the second were runs of one failing test
  on four `staging` commits. A landing by verdict leaves the checks to its
  replay instead (see [Landing by verdict](#landing-by-verdict)). A cloud
  session's landing posts each pass that ended without landing, and why, as a
  comment on its ticket. If every failure fails there too, the gate runs again
  with those checks `known-failing`, and the checks that already passed come
  from the cache. If any passes at the tip, the landing is refused and the
  `base` line says which check passed there. A check that fails at the tip
  counts as known to fail even when its failure in the landing reports more
  findings, because the adapters report no list of individual findings to
  compare.
- The reporting daemon, or a much faster machine (see
  [Finding the culprit](#finding-the-culprit)), later runs the same bounded
  culprit search as tip verification in a separate command. A historical probe
  leases a landing tree only while another tree stays free. On a machine with
  one landing tree, the search reports when it cannot narrow the range because
  it needs a probe. The result updates the original open regression with its
  culprit or remaining range.

### Express landings

On 2026-11-18 every fix to Ignite's own scheduling waited in the queue it was
fixing. Four fixes waited 10 to 30 minutes each for `ignite land`, because their
gates asked the scheduler for cores that it had granted to other work, often
because of the bug being fixed, and three were pushed to the release ref by
hand. So a landing that changes only Ignite does not go through the gate:

```toml
[express]
paths = ["ignite/**", "ignite.toml", "docs/ignite.md", "data/efficiency-changes.json"]
tree = ".worktrees/express"
dir = "ignite"
commands = [
  "cargo fmt --check",
  "uv run --quiet --project ../tools mdformat --check --exclude target/** ../docs/ignite.md .",
  "cargo clippy --locked --all-targets --jobs default -- -D warnings",
  "uv run --quiet --no-project python ../tools/src/vellum_tools/ignite/gate_targets.py -- cargo nextest run --locked --cargo-quiet --workspace --profile express --build-jobs default --test-threads=num-cpus --status-level=fail --final-status-level=fail",
]
families = ["ignite", "ignite-lint"]
inert = ["docs/ignite.md", "data/efficiency-changes.json"]
```

- A landing whose every changed file matches `paths` runs `commands` in order,
  in `dir`, in its own ticket tree, which the rebase has already put at the
  rebased commit, and pushes from there. It lands when every command exits 0,
  and moves the release ref at once. A failure exits with code 2 and shows the
  end of the command's output.
- Express uses the gate's Cargo target selector to avoid linking the CLI
  integration suite. The express profile still selects the tests to run.
- The commands run as the daemon's own processes, never through a supervisor or
  the scheduler, with `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`,
  `NEXTEST_TEST_THREADS` and `IGNITE_CORES` set to the machine's express
  reserve. An express run claims those cores before it starts, which recalls
  loans to agents. The run can still start when the scheduler is unreachable.
- When a run starts it also asks the scheduler, without waiting, for the cores
  that are free at that moment, as a `land` grant of up to 12 cores in all
  counting the express reserve, and sets the four variables to the total. Cores
  of the tip reserve that no tip build holds count as free. On 2026-11-18 eight
  landings queued behind a lane of 3 cores while the scheduler had granted none
  of its 15 cores; a run took about 164 s on 3 cores under load and about 65 s
  on 12. The reserved cores stay the floor: when nothing is free, or the daemon
  cannot be asked, the run uses its reserve and does not wait. A landing runs in
  a verb process and claims the reserve with `host-borrow-cores` (host protocol
  version 2), even when it gets no extra cores. The claim and any extra cores
  are returned with `host-return-cores` or released when the handle ends. The
  `express` line names the cores used.
- The build commands still compile on every core of the machine
  (`--jobs default`, `--build-jobs default`), and the tests run on as many
  threads (`--test-threads=num-cpus`), whatever the four variables say. Every
  process runs at the same priority, so under load a build gets CPU in
  proportion to its jobs, and the cores the scheduler leaves out are only kept
  out of its grants. On multivac (10 cores) at a load average of 50 to 110, the
  test build after an edit to `ignite_core` took 31 to 43 s on 2 jobs and 24 to
  27 s on 10. The commands run at `nice 10` were no slower, so priority is no
  lever on macOS.
- Express runs take no lock and run side by side, each in its own tree with its
  own warm target directory. Until 2026-11-18 they all ran in one shared tree,
  `.worktrees/express`, under one file lock; that evening eight landings queued
  behind it for up to 32 minutes, because each one that waited while others
  pushed found its commit stale and ran its commands again, so a queue of N cost
  about N² runs.
- Side by side, express landings still race each other for the tip. A pass that
  loses the race runs the commands again only when the commits landed since
  touch one of the change's own files, a `Cargo.toml` or `Cargo.lock` in `dir`,
  or a toolchain file or `.cargo` directory anywhere. Otherwise it pushes the
  rebased commit on the earlier pass's run, as the gate carries over families
  whose inputs are untouched, and its `express` line says "on an earlier pass".
  On 2026-11-18, before this, L-371 took 4 passes and L-372 3, each a full run
  of 70 to 230 s. The risk is a semantic conflict between two Ignite changes
  that touch different files, such as one that renames a function the other
  calls: both land, and tip verification of the `ignite` family catches the
  broken tip.
- A run that passes is remembered for an hour in the daemon's database, by the
  git tree ID of what it checked and a digest of the `[express]` section and the
  machine's express reserve. A later run of a tree with the same tree ID and
  section, as when `ignite land` follows `ignite check` at an unmoved tip, skips
  the commands, and its `express` line says "passed for this tree 4 min ago". An
  edit to `[express]` or an hour's wait runs the commands again. On 2026-11-18
  jarvis ran 17 express checks (213 s on average) beside 30 landings, so every
  change paid for the lane twice.
- A tree with uncommitted edits is remembered too, by the tree ID a commit of
  every file on disk would have, apart from ignored files. Ignite computes it in
  a copy of the index, so the tree's own index is untouched. When the agent then
  commits exactly those edits, the commit has that tree ID and the landing
  reuses the `ignite test` pass. A further edit before the commit gives another
  tree ID and runs the commands again. On 2026-11-19 two Ignite fixes each reran
  the commands once or twice after a passing `ignite test` in a dirty tree,
  waiting 220 s and 379 s on Ignite.
- A pass is also remembered with the tree it ran in, the commit it was at and
  the change's own files there. For a dirty tree that commit is one Ignite
  writes of the files on disk, on top of `HEAD`, which no branch holds. When a
  commit lands between `ignite check` and `ignite land`, the rebase gives the
  tree a new tree ID, so the landing looks up the tree's last pass instead. It
  reuses that pass under the rule for a pass that lost the race: the change's
  own files are the same, and the commits landed since touch none of them and no
  build input. Its `express` line then says "passed for this tree 4 min ago on
  1a2b3c4d; the commits landed since touch none of its files". On 2026-11-18 a
  landing reran all four commands, taking 56 s, a minute after its
  `ignite check` had passed them in 60 s.
- A file of the change that a landed commit also edited does not count against
  an earlier pass when it matches `inert`: files no command builds or runs, or
  whose formatting is all a command checks. The landing's formatters rewrite
  such a file after the first rebase, and the rebase merged the two edits
  without a conflict, so the commands would build the same code. Nearly every
  Ignite change edits `docs/ignite.md` and `data/efficiency-changes.json`, so
  without this rule any landing that rebased over another Ignite change ran all
  four commands again (65 s and 71 s for two landings on 2026-11-19, although
  those two also shared files under `ignite/` and would have rerun anyway). A
  merge of two Markdown edits that a later lost race brings in is not formatted
  again; tip verification's lint family reports one that came out wrong.
- When the whole tree misses, the lane compares the current snapshot with up to
  four recent full passes from the same working tree and configuration within
  the hour. That bounds the Git comparisons on a miss while letting a worker try
  another edit and then return to tested code with a documentation change. Only
  differences in `inert` files outside the build inputs qualify. The lane still
  checks formatting, and reuse never extends the build pass.
- The hub's `express-command` records distinguish formatting, Clippy, the
  nextest build and test execution in the family field. The build includes
  discovery until the lane sees the nextest run ID in the log. The lane polls
  every 100 ms. If the banner is missing, the time stays with the build.
- Each command that `formatting` lists is also remembered on its own for an
  hour, so a retry that changed something else does not run it again. The entry
  names the files the formatter reads, including its configuration, and a
  command that prints its version. A pass is reused while those files, the
  version, the `[express]` section and the tree's path are the same. A failed
  check is never remembered. The `express` line counts the checks it reused.
  Before, any change to the tree ID reran every formatting check: one ticket ran
  six Rust formatting steps for 133 s across retries.
- The two formatting commands come first, because they take a second or so and
  clippy and nextest take 90 to 140 s under load. On 2026-11-19 an Ignite-only
  fix lost a full run of 144 s to a misformatted `docs/ignite.md`, which the
  Markdown check, then last, reported only after clippy and nextest had run.
- The Markdown command checks `docs/ignite.md` and every `.md` file under
  `ignite/` (except `ignite/target`), formatted as `just fmt` formats Markdown
  (80 columns). Those are all the Markdown files under the express paths, and
  the same files the landing's Markdown rule in `[format]` rewrites, so an
  express pass means the landing's formatters change nothing. On 2026-11-19 a
  landing's `style: format` commit rewrote a file under `ignite/` that the old
  command did not check, so the tree changed and the landing ran all commands
  again (87 s). `ignite test ignite:` and `ignite check` run it too, so the
  agent sees the failure before landing.
- The commands wait while the tree's seed (the copy of another tree's build that
  a lease makes) is under way, which they see by its directory beside the tree,
  `.<tree>.seeding`. A seed swaps the target directory in once no build holds
  Cargo's lock, and cargo-nextest gives up that lock while the tests run. On
  2026-11-20 a seed swapped a landing tree's target directory in under
  cargo-nextest: the run failed and showed the end of the donor tree's express
  log, in which every test had passed. A failure's output is now read from the
  log file the command wrote, wherever it was moved.
- The nextest command uses the `express` profile in
  `ignite/.config/nextest.toml`, which kills a test after 120 s (30 s, four
  times). On 2026-11-18 one hung test held a landing for the whole 1800 s verb
  limit; now it fails in about two minutes with its name. Under a load average
  of 12 to 16 the slowest test took 15 s. The `ignite` family uses the `ignite`
  profile, which has the same limit.
- The `express` profile leaves the same integration fixtures as the ordinary
  gate to tip verification in `ignite-integration`. It also leaves the install
  handoff and sampled idle audit to the tip, where the `ignite` family runs
  them. Express builds the workspace test targets and runs the remaining unit
  tests. A failure blocks the release push.
- The nextest command passes `--test-threads=num-cpus`, which overrides the
  `NEXTEST_TEST_THREADS` above: the tests mostly wait for the processes and
  `git` commands they start, so threads beyond the express cores cost little
  CPU. On 2026-11-19, at a load average of 15 to 23 on 18 cores, the run took 56
  to 82 s on 3 threads, 14 to 17 s on 12 and 12 s on 18. More build jobs did not
  help: after a one-line daemon edit the build took about 30 s on 3 jobs or 12,
  because it waits on compiling `ignite_daemon` and then `ignite_cli`.
- `ignite_cli`'s integration tests are one test binary,
  `tests/integration/main.rs`. macOS checks a newly linked executable the first
  time it runs, about 1.5 to 2 s each and one at a time, and cargo-nextest runs
  every test binary once to list its tests. On 2026-11-19 a one-line daemon edit
  relinked 11 test binaries, and their first runs took about 20 s of the test
  command before any test started.
- Outside express, the `ignite` family checks the release. The CLI integration
  suite and selected daemon tests for worktrees, concurrent builds, disk
  pressure and network retries run at the tip in `ignite-integration`. The
  release can reach workers before those tests finish. The gate's `ignite-tests`
  skips the CLI integration binary. The tip's `ignite-integration-tests` builds
  that binary and the daemon's unit tests in the same Cargo directory. To
  request both families, run `ignite test ignite: ignite-integration:`.
- The `[express]` section that `ignite check`, `ignite test` and `ignite land`
  use is the one in the `ignite.toml` of the tree they run in (for a landing,
  the ticket tree after the rebase, which is the commit that lands). The
  daemon's own section, loaded from its release, is the fallback when the tree
  has no `ignite.toml`, it does not parse or it has no `[express]`. On
  2026-11-18 a tree started before a commit that changed the nextest command and
  added the file that command reads failed every `ignite check` with
  `profile 'express' not found`, because the daemon's newer commands ran in the
  older tree. The pass memory's digest covers the section that ran.
- `ignite test` and `ignite check` use the express lane too, for a tree whose
  every changed file matches `paths`. `ignite test` does so when every name it
  is given is in one of `families` (`ignite test ignite: ignite-lint:`, or the
  bare family name), or is a bare word with no `family:` prefix, such as a test
  name (the reply then says the whole command list ran), and `ignite check` does
  so for any such tree, because its landing would take the express lane. They
  run `commands` in the agent's own tree as it is, with no checkout, on the same
  cores, and reply with the `express` line or with the failed command and the
  end of its output. The whole command list runs whatever names were given, and
  no result goes into the check cache. On 2026-11-18 `ignite test` of these
  checks took 5 to 8.5 minutes through the scheduler while Vellum builds held
  its cores: one test build got 4 cores for 319 s and its run 1 core for 180 s,
  against 65 s in all when it got 12 cores.
- An express run prepares the build outputs once, before its first command that
  builds, and records their size once, after the last. Preparing means waiting
  for a build slot, cleaning old outputs and checking the disk. The commands run
  back to back on the same files and write into the same directory, so a second
  preparation between Clippy and nextest only repeated that work.
- `ignite run` of a command in the commands' directory of a build tree still
  asks the scheduler, and its reply ends with a hint naming
  `ignite test ignite: ignite-lint:`.
- `ignite check` and the gate also use `paths` for scope. When every changed
  file matches, a family with no kept listing (a fresh tree has none) is judged
  by its declared inputs instead of being listed, so a change to Ignite alone
  selects the `ignite` and `ignite-lint` families and the always-set families,
  and builds nothing for the game.
- A repository with no `[express]` or no release ref sends every landing through
  the gate.
- When a test fails, the landing runs that test once more at the tip it was
  rebased onto, in a landing tree, before it blames the change. An open
  regression answers for a test without a run, and one that fails there without
  a regression gets one. The landing is refused either way, because its commit
  becomes Ignite's release. The `tip` lines of the refusal say which tests fail
  without the change and which ticket has the fix, and `next` then says to
  release the ticket until that one closes. More than 10 failed tests, and a
  failure of another command, are not compared. On December 23, 2026 a test that
  fails on every Mac reached `staging` from a Linux container. The refusal of
  the next express landing said to fix it, and that landing later lost half an
  hour to a conflict with another ticket's fix of the same test.
- The integration ref's lease and the push are the same as for any landing.

### Formatting at landing

On 2026-11-18 workers on one epic lost about 25 minutes to formatting and lint
failures that Ignite found one round trip at a time: two `ignite test` runs
failed `cargo fmt --check` after 512 and 759 s, a landing failed the Markdown
format check on this document, and one worker hit clippy's 100-line function
limit four times in a row at 54 to 555 s a round. A formatter fixes in a second
what those checks only report, so `ignite land` runs the formatters itself.

- `[format] rules` in `ignite.toml` lists them. Each rule has `paths` (patterns
  as in a family's `inputs`), an optional `exclude`, an optional `dir` to run in
  (the checkout's root when empty) and a `command`, split on whitespace and run
  without a shell. The word `{files}` in a command becomes the changed files the
  rule matches that still exist, relative to `dir`.
- After the first pass's rebase, the landing runs each rule that matches a file
  it changes, in the ticket tree. If they changed any tracked file, it commits
  the result on the ticket's branch as `style: format`, and the gate or the
  express commands run on that commit. Later passes rebase the format commit
  with the rest of the branch and do not run the formatters again.
- `ignite test` and `ignite check` on the express lane run the same rules on the
  tree's changed files before the express commands, and leave what they rewrote
  in the tree, uncommitted. Their `format` line names the files. On 2026-11-19
  two Ignite fixes each lost one or two round trips to those verbs failing on
  `cargo fmt --check` or the Markdown check.
- The reply's `format` line says how many formatters ran and names the commit,
  or says there was nothing to change. A landing that fails after formatting
  still shows the line, because the commit stays on the tree's branch.
- A formatter that fails (missing from the machine, or unable to parse a file)
  becomes a `warning` line and the landing goes on: the checks then report what
  is wrong, as they would have without formatting.
- Lint cannot fix itself. An agent does not run clippy before `ignite land`,
  which runs it ahead of the tests. A failed express clippy command's reply ends
  with `cargo clippy -p <crate> --all-targets -- -D warnings` for the crate that
  failed, which the agent runs in `ignite/` in its tree to check the fix.

The landing also fixes lints by machine. In the 24 hours to 2:30 PM Pacific on
December 30, 2026, `clippy` refused the landings of 146 tickets, and the 72 that
then landed without a conflict took a median of 31 minutes from their first
gate, against 12 for landings that nothing refused.

- `[format] fixes` in `ignite.toml` lists the commands. Each has the `families`
  whose failed checks it fixes, an optional `dir` and a `command`, split on
  whitespace and run without a shell. The word `{checks}` becomes the failed
  checks of those families.
- When the gate refuses the change for its own failures, the landing runs, in
  the ticket tree, each command whose families have a failed check. It keeps
  only the edits to files the landing already changes, formats, and commits the
  result as `style: fix lints`. It then gates again, running only the checks
  whose inputs changed and the ones that failed. This happens once per landing.
  If nothing was changed, or checks still fail, the landing is refused as
  before.
- A landing on the express lane has no gate, so it fixes nothing.
- The record of a refused landing names the lints and compiler error codes that
  the failed checks and builds reported, beside the check names.

## Tip verification

Tip verification runs the regression checks the gate left out once per tip.

Since a change lands by the verdict it earned on its own base (see
[Landing](#landing)), tip verification is also where two changes that each
passed alone and fail together are found. A round first runs the build checks,
because code that does not compile tells the other checks nothing. When a build
check fails or a required non-build check is still blocking `master` past the
stall threshold, the round can revert the landing that caused it (see
[A broken build is reverted](#a-broken-build-is-reverted)). Other failures are
fixed forward through [regression tickets](#regression-tickets). `master` moves
once the budgeted checks pass.

How a daemon verifies a tip:

- It learns of a new tip from the hub's change feed.

- It lists every regression check whose inputs changed since the last verified
  commit and that has no cached result for the tip, among the families this
  machine can run.

- It scores those checks as the gate scores them, over the areas the landings
  since `master` touched, with no threshold. Portable checks and checks that
  must pass on this platform share the tip budget, `[tip] billions` of
  instructions:

  - **Before `master` moves:** the best-scored checks within the budget, plus,
    whatever the budget, cached failures being run again, checks with an open
    regression ticket, always checks, checks with no hub record, and the checks
    the last failed round selected and never ran (carried checks). The families
    that hold carried checks run first.
  - **After `master` moves:** the rest.

  The selection depends only on the tip, the cache and the hub's record as it
  stood at the start of the UTC day (`GET /checks/stats?day=`), so two machines,
  or two rounds at different loads, select the same checks for the same tip. The
  hub keeps, for each check, the counts and median cost its first write of a day
  found. On 2026-12-09 each round's own results rescored the next round, and the
  budget in seconds converted at the day's rate, so four rounds in a row each
  selected a different slice. A broken check whose inputs had not changed was
  selected an hour after the round that could have found it.

  Builds are outside the budget, and a tip round builds what it needs, cold
  builds included. The first machine to split a candidate saves the split at the
  hub, and every later round of that candidate reuses it, running first each
  check the split did not put after `master` moves. A machine that could not
  list one of the families still splits for its own round, but does not save
  that split: on 2026-12-05 multivac, which waits for jarvis to list
  `client-interface`, saved a macOS split without those checks, and jarvis then
  ran all 93,000 of them before `master` could move.

- The machine keeps `tip_build_cores` cores for the round's work before `master`
  moves: one third of the physical cores, rounded to the nearest integer and
  clamped to 2 to 6, unless the machine's table in `ignite.toml` sets
  `tip_build_cores`. That work is the round's listing, its build checks, the
  checks within the budget, the forced checks, and the builds all of them need.
  The build checks take the kept cores first, and the rest of what they ask for
  ahead of every class. The other work takes whatever kept cores no build check
  holds and starts on them at once, or on the next free shared core when none is
  left, then takes the rest of what it asks for in the `tip` class, below
  agents. Agents borrow the kept cores only while no tip work wants them. On
  2026-11-25 cygnus kept 2 cores for build checks only, and its other tip
  commands waited up to 1,500 s for cores behind agent work, so its rounds took
  12 to 150 minutes. On December 4–5, Jarvis's tip commands other than product
  builds waited 630 minutes in total for grants that requested no named
  resource. The larger default raises Jarvis's reserve from 4 to 6 cores. The
  6-core override on Cygnus still applies.

- The build checks (the checks of families declared `builds = true`) are outside
  the budget and run first, before any other check of the round, on the cores
  the machine sets aside for them. A failing build check is blamed like any
  failure and ends the round as failed without running its other checks, because
  code that does not compile tells them nothing. When every build check of the
  tip passes, the round goes on with its other checks. A round pushes no ref.

- It claims those checks from the hub in batches, so two machines do not run the
  same ones, then runs them in the `tip` class. Each family is listed once for
  the batches it runs in a phase. Families running concurrently in a phase share
  a landing tree at the candidate commit. The round leases the tree after a
  batch is granted and prefers a free tree which already holds the phase's
  products. The round's listings and its reruns of cached failures name their
  products too: leasing whichever tree's checkout was nearest the tip, a second
  round at one commit took a tree a landing had just moved ahead and built the
  client there again. A tree's distance from the commit counts the commits on
  both sides, those the commit has that the tree's build lacks and those the
  build has that the commit lacks, and each product counts the nearest of the
  package sets the tree built it for. Counting one side only, a culprit search
  probing an older commit saw every tree built at a newer commit as no distance
  away and rebuilt in trees up to 48 commits ahead. On a machine with multiple
  landing trees, it leaves one free for landings. See
  [How long a round takes](#how-long-a-round-takes) for how large a batch is.

- The round keeps the first landing tree it leases at its commit until the round
  ends. Its listings, build checks, phases and reruns at that commit all run in
  that tree, and only one step uses it at a time; a step that finds it in use
  leases another tree as before and frees it afterwards. Work of the round at
  any other commit, such as a culprit probe or an ancestor's cached listing,
  frees the kept tree before it leases, so the round does not take two trees
  where it used to take one. Between its steps the round now holds one tree that
  it used to free, so a landing or idle work arriving then has one fewer to
  choose from. The round used to free its tree after each step. A landing that
  started in between took the free tree whose checkout was nearest the tip,
  which was the one the round had just built in, and the round's next step built
  the `client` product again in another tree. From 2026-12-07 4:30 PM to
  2026-12-10 4:30 PM PT, 171 of 611 tip builds of `client` repeated a build of
  the same commit on the same machine, about 20 core-hours.

- Before it leases a tree for a family, the round asks the hub
  (`POST /tips/unclaimed`) which of the family's checks still need a run: no
  other machine holds their batch's claim or has stored their result. When none
  do, it skips the family without listing or building it, and the round's record
  counts those checks as left to other machines (`elsewhere` in its budget), not
  as unrun. Nothing is stored for them, so a later round runs them if the claims
  lapse. A hub that cannot answer leaves the family to be built as before.

- A family's products are built once per platform at a commit when one machine
  can run the family's work. When the recorded CPU seconds of the family's
  checks that no other machine holds fit within the tip budget, the round's
  first claim of the family is sole: the hub refuses it while another machine
  holds an unexpired claim on any of the family's batches at the commit, and the
  round leaves the family to that machine, counted as `elsewhere`. When what is
  left is more than the budget, or none of the checks has a recorded cost, the
  second machine builds the family and takes the batches the first has not
  reached, as before. A machine that stops renewing its claims stops holding the
  family once they expire (15 minutes), so its work moves to another. Claims of
  platform-keyed families are scoped to their platform, so Linux and macOS each
  still build their own. Over the week to 2026-12-09 both macOS verifiers built
  the client at 57% of tip commits, each for the batches the other had not
  claimed yet, which cost about 89 core-hours a week.

- A build that fails keeps its family's checks from running. The hub hears of it
  once, as `<family>:build`, not once for each check. A check whose build failed
  is never held off: holding off is for checks that ran and hung or went
  unreported. Its build is reported once per tip, and the check runs again in
  the next round. A nextest run whose own build fails reports its checks as
  waiting on that build, not as unreported.

- A round records which platforms' checks it deferred, per family. When a
  landing finds a check failing, the hub blames a deferral only if the round
  deferred the failing platform: a Linux round defers the `client-interface`
  family's Linux and Windows checks and says nothing about its macOS checks. A
  miss the hub blames on a deferral is the fleet's or the family's own setting
  at work, since the platform is verified after `master` moves, so it does not
  count toward a family's missed-checks ticket.

- A tip left waiting (for incomplete checks, or checks another machine holds) is
  verified again after ten minutes, or when a newer tip arrives, fleet settings
  change, or its platform has deferred checks at the tip that just reached
  `master`.

- A round that has started runs to its end. When a newer tip arrives meanwhile,
  the round is not restarted: its results are cached by input, and the next
  round verifies the newest tip. Checks whose inputs did not change again are
  cache hits. Tips in between are not verified one by one.

- When every check before the move has a pass, and every check answered from the
  cache passed, the daemon moves `master` to the tip. A check switched off as
  flaky is excluded. An incomplete required check or a cached failure holds
  `master`. When a peer platform finishes its pre-promotion checks, it shares
  the exact native result keys that fell outside its own budget. Other verifiers
  still wait for its required results and listings. Fleet settings and a
  family's `defer_platforms` can defer native checks as described in
  [Tip verification and machines that are off](#tip-verification-and-machines-that-are-off).

- The same round then runs the checks past the budget, in the `tip` class, on
  whatever shared cores are free, without the kept tip cores. A failure among
  them is reported as a regression, which files its ticket; `master` has already
  moved and stays. From then on the check runs before `master` moves on every
  round, because its regression ticket is open and its cached failure is run
  again, so it holds `master` as any cached failure does, until the fix lands. A
  newer tip ends this part of the round before its next family or batch, even
  with batches under way, and the checks not yet run are in the newer tip's set
  instead. An outstanding native check also leaves a coverage gap so its
  platform can finish it when another verifier moves `master`. The gap records
  when each family became owed. Once a family has been owed for a day
  (`OWED_LIMIT_S`), its checks past the budget run first, and a newer tip ends
  them only after a batch has finished and 15 minutes (`OWED_SLICE_S`) have
  passed. Without this, a family too expensive for the budget was cut short by
  every landing: on 2026-12-03 six macOS families had been owed for two days.
  `ignite status` names each owed family and how long it has been owed.

- A check past the budget that has not run for six hours (`STALE_S`) runs before
  `master` moves. While `master` is held back (`[tip] held_minutes`), two hours
  (`HELD_STALE_S`) is enough, because a held `master` waits only for the last
  failure to be found. When the hub scores a round's checks, it also gives each
  check the time of its newest result on the round's platform at any input hash
  (`platform=` on `/checks/stats`, read from the result cache as it is now, not
  from the record frozen at the day's start). The first verifier's split takes
  the checks past the budget whose newest result is older than six hours at the
  round's start, or that have a record and no result, oldest first and then by
  name, and runs them before `master` moves while they cost at most a quarter of
  the budget. The rest wait for a later round. A family whose `stage` holds it
  until `master` moves stays there. The round's summary line counts them as
  `stale`. The rule covers portable checks, which get no coverage gap. On
  2026-12-10 a portable check that scored far below the threshold, and whose
  inputs changed at every tip, had no result from 1:37 AM to 4:51 PM Pacific
  while about 100 landings changed its inputs. Each newer tip ended the part of
  the round after `master` moved before it reached the check, and the next tip
  scored it past the budget again. A landing at 6:06 AM had broken it, and it
  was found only once landings had been frozen for almost three hours. On
  2026-12-11, while `master` was held, a check broke at 7:04 PM Pacific with a
  pass from 5:50 PM as its newest result. It was under six hours old, so no
  round ran it before `master` moved until about 1:00 AM, and it was the last
  failure holding `master` back. Hence the two-hour threshold.

- An owed family is swept across tips. The gap records, for each owed family,
  how far its sweep has got (`swept`): the last of its checks, in name order,
  such that it and every check before it have passed on the platform at some tip
  since the sweep began. A round runs the family's checks after that one first
  and its swept checks last, and moves the position on over the checks that
  passed in order, its own results and those other verifiers of the platform
  stored meanwhile. The family stops being owed once its last check has passed.
  With no sweep under way that means every check passed at one tip, as before. A
  family that falls behind again starts a new sweep from its first check. So
  every check of an owed family runs on the platform at least once per sweep,
  and a regression is found within about two sweeps. The checks that passed
  early in a sweep are not run again at the later tips of the same sweep: that
  is the cost of convergence. Before sweeps, the gap cleared only when every
  check of the family passed at one tip. A landing that changes the client
  changes the result key of every interface check, so nothing carried over
  between tips by content hash. The macOS `client-interface` family, about
  163,000 checks, needs hours on a verifier, and from 2026-12-07 to 2026-12-10
  it and `client-test` stayed owed for three days while about 150 landings a day
  each cut its run short.

- When a required check fails before `master` moves, the round starts no other
  family and stops the batches of the families under way, since the tip can no
  longer promote. The family that failed still runs its remaining batches, so
  the round's verdict and culprit search cover every check of that family the
  tip breaks. A family's checks read mostly the same inputs, and one landing
  often breaks many of them. On 2026-11-28 a landing of phone layout changes
  broke about 15 `client-interface` checks. Rounds that stopped at the first
  failing batch found them one or two at a time, each after the last one's fix
  had landed, and `master` did not move for more than six hours. The checks the
  round selected and did not run are carried to the next round (see above). A
  round with no budget, because it could not score its checks, selected nothing
  and carries nothing. On 2026-12-11 such a round on jarvis carried about
  116,000 unrun checks. Every later round there had to run them before `master`
  could move, and newer tips ended each one first, so for about six hours no
  round on that machine could move `master`.

- While `master` is held back, a failure stops nothing. `master` counts as held
  when the oldest landing past it was committed at least `[tip] held_minutes`
  (30) ago. A round that starts then runs every family it selected after a
  failure, then every check past the budget as the sweep below does, and reports
  all their failures in one verdict. A newer candidate still ends it as it ends
  any round. A round verifying an ancestor of a failed tip is never held. On
  2026-12-09 `master` waited on four rounds in a row, of 17 to 57 minutes each,
  and each found failures that the round before had stopped short of.

- A held round files the regression ticket of each failure as soon as the
  failing family finishes, without waiting for its verdict. It hands the culprit
  search to the pool, as for an unproven check, and goes on with its other
  checks. Its own search after the verdict skips the check unless the search may
  end in a revert. Build checks are left to that search, which may revert the
  landing that broke them, and so are protected and proven checks when
  `[revert]` is configured, unless the check's regression ticket is closed
  (`GET /regressions/closed`). Such a failure is filed at once all the same, so
  that it reopens that ticket. A search that may end in a revert still runs in
  the round, and otherwise the pool's search adds the culprit. On 2026-12-12 a
  closed ticket for the phone `late-game` interface checks was reopened only
  when the search reported, 35 minutes after the failing verdict at 4:17 AM
  Pacific. On 2026-12-09 four checks broke at 20:54Z during a nine-hour stall,
  and their ticket was filed only at 21:57Z. Other platforms' rounds waited on
  the held round's checks for that hour, which is how long the hub lets a
  waiting round count as able to finish.

- That rule covers only the checks within the budget. A failed round never
  reaches the checks past it, and the next tip's selection is scored again and
  picks a different slice, so on the same day 30 broken checks of one family
  were found one batch per round across 20 rounds. So when the culprit search
  reports a failure in a family on one platform against a single landing, the
  round also runs, before it reports, every check of that family and platform
  past the budget whose inputs that landing changed. Their failures are reported
  in the same round against the same culprit, so upkeep switches them off
  together. These runs use the `tip` class without the kept tip cores, and stop
  between batches when the hub selects another candidate or `master` reaches the
  tip. The round's record counts them as `swept`. A failure with no single
  culprit, one handed to another machine to search, or one whose culprit was
  reverted runs none.

- A round whose every failure already has an open regression ticket runs every
  check past the budget in the same way, whatever its family or inputs, and
  reports their failures before it hands the candidate to newer `staging`. Such
  failures hold `master` until their fixes land, and a failed round never
  reaches the checks past the budget, so a second breakage among them waited
  unseen behind the first. On 2026-12-02 a pytest check that a 19:17 landing
  broke was first run at 22:41, after two client checks and an oracle regression
  had each held `master` in turn, and `master` then waited for its fix as well.
  The landing of a regression ticket's fix hands the candidate on, which ends
  the sweep at its next batch.

- When a required check fails, the round still reports the failure. It looks
  back through up to eight landing boundaries before the earliest landing known
  to fail, or before the failed tip's landing if the range is unknown. It
  advances `master` to the newest of those landings whose required checks
  already have passing results for their exact inputs. It uses stored listings
  and verdicts, applies coverage and deferrals at that commit, and records any
  deferred native checks before pushing. If no landing qualifies, `master` stays
  where it is.

- When nothing can be scored (git or the hub cannot be read), every check runs
  before `master` moves.

- Each round runs as the internal verb `tip-round` in a verb process of its own
  (see [Processes](#processes)), so a restart of the daemon into a new release
  does not cut it off. The daemon's tip loop only waits on the hub's feed,
  decides whether the newest tip needs a round, starts it under a handle and
  waits on the handle. The round leases its landing trees through the daemon,
  owned by its handle, so a restarted daemon keeps those trees and the commands
  in them. It moves `master` itself. When its reply says `master` moved, the
  loop has the new release built. A restarted daemon whose loop finds a running
  `tip-round` handle waits for that round instead of starting another. A round
  whose verb process dies is not run again: its handle ends `incomplete` and the
  loop starts a new round if the tip still needs one.

- While a batch runs, the round claims it again every five minutes, which renews
  its claim at the hub, so a batch that runs longer than the hub's 15-minute
  claim is not taken by another machine meanwhile.

- The verifier's memory survives a restart: the feed position, the last settled
  tip, what it already reported, the checks held off, the cached failures
  already run again, each platform's wait and the tip waiting to be retried are
  kept as one row in the daemon's database. Each round loads it when it starts,
  and saves it after each report and at its end.

- Each round's record says how it split its checks: the budget, the rate used,
  and the checks before the move (within the budget and forced) and after it,
  each with their instructions, and when `master` moved. It also says whether
  `master` was held, how many checks were carried from a failed round, and how
  many of the checks selected before the move ran and how many a failure
  stopped, so a reader can tell a complete verdict from a partial one.
  `ignite status` shows it with the round's minutes.

- A tip that has waited an hour for checks that only another platform's machines
  can run files one P1 ticket only when no machine of that platform is
  registered, or none runs a family the tip needs. Those tickets are filed
  released, because they hold `master` back. A tip that waits on a machine that
  is slow or quiet files nothing: the hub used to file a ticket per machine and
  tip ("progressing too slowly", "has waited an hour on machine M"), and on
  2026-12-03 that produced a loop of them for cygnus. It now writes one line per
  machine per tip to the hub log. The master-lag ticket, the landings freeze and
  the silent-machine ticket (see [The justiciar](#the-justiciar)) cover the
  outcome. `master` still waits for those checks, and the hub still releases
  repairs that the tip waits on.

- A cached failure stands for every later tip that leaves the check's inputs
  unchanged, so `master` cannot move past a broken check. It moves again at the
  first tip where the check passes, which is the tip that holds the fix.

- A regression is reported only for a check that fails at the newest tip, or
  whose inputs have not changed since the tip where it failed. A failure that a
  later landing already repaired files nothing.

- A landing whose gate finds a check failing at the tip it was rebased onto
  reports it as a regression itself (see [Landing](#landing)). Tip verification
  should have found it first, so when that report opens or joins a regression
  ticket, the hub records why tip verification missed the check, from what it
  knows of the tip and of the tips it saw after it:

  - A tip command passed the same result key that failed in the landing, or a
    round recorded accepting a cached pass for that key. The key includes the
    check name, input hash and platform.
  - A round recorded that it listed that exact check outside its runnable set or
    scheduled it after promotion. Each round keeps at most 128 initial
    decisions, prioritizing open regressions and keeping examples from other
    families. A planned placement alone gives no outcome.
  - Family totals show work left unrun, deferred to a platform, or left to other
    machines. They give context for the miss. A zero total can occur when the
    machine leaves a portable family to other verifiers.
  - When rounds finished but supplied no evidence for that key, the hub reports
    the exact decision as unknown, and counts it toward no family ticket, since
    it shows no gap. When no round or exact pass has reached the tip, the hub
    records no miss.

  The reason is added to the regression ticket as a comment, and the dashboard's
  tips page counts the last seven days' misses by family. When one family is
  missed three times within seven days, the hub files one `hub` ticket for it,
  naming each miss and its reason. Its signature is the family, so a later miss
  adds a comment to the open ticket instead of filing another.

Because results are cached by input, a check that only the sweeps ran every
three hours now runs exactly when something it reads changes. Every family's
listing is kept as [Declaring a family](#declaring-a-family) describes, so a
round whose families' inputs did not change lists and builds nothing.

### How long a round takes

A round costs the checks whose inputs changed, and close to nothing per check
beyond them. The first rounds after the switch broke that rule. A kernel change
reran 17,700 Vellum 3D interface checks in about an hour, although the program
that runs 9,153 of them finishes in 11 to 13 seconds. The hour was Ignite's own
overhead: batches of 50 checks, each a new launch of that program, run one after
another, with the family listed again for every batch. These rules, with the
single listing and the families run at once above, prevent it:

- **A batch is sized by cost, not by count.** A claim holds about one minute of
  measured work (`claim_seconds` under `[tip]` in `ignite.toml`), so a family of
  9,000 checks that cost milliseconds each is one or two commands. A check
  nobody has measured counts as its family's median. A family nobody has
  measured starts at 50 checks a claim and doubles with each claim. A family
  whose commands pay a large start-up declares a longer claim of its own
  (`tip_claim_seconds`). Vellum's `oracle` family does: each of its commands
  starts XMage and Forge, which spend about 21 CPU seconds loading their card
  databases before playing any scenario, and each scenario adds about 0.016.
  Batches cut from the one-minute claim held 156 checks a command on average on
  2026-12-10, so about two thirds of the family's tip CPU went to start-up.
- **A covering check stands in for a matching check.** `covered_by = "<family>"`
  says that the named family's checks find every fault the covered family's
  checks find. Tip verification drops a covered check when a check of the same
  name and platform reads at least the same inputs. It does this before scoring,
  so only the covering check's history affects the tip budget. The landing gate
  scores both families independently.
- **A round reports where its time went.** Its record holds the minutes spent
  running checks, listing and waiting for cores, each summed over the families
  that ran at once, the minutes during which at least one build was in flight
  (builds that overlap count once, so building never exceeds the round's own
  length, and it includes time a build spent queued behind another command that
  held the tree's products), and the minutes during which a family was being
  listed and nothing else of the round ran. It also records any time the host
  was asleep. Sleep is measured once for the round and excluded from build time,
  listing time that delayed the round, and the overhead calculation. When more
  than 10% of the round's awake time goes to that lone listing and Ignite's own
  work between commands, the round files an improvement ticket. Listing beside a
  build or another family's checks delays nothing, so it never counts. Waiting
  for cores, and for a landing tree that a landing or an agent held, are shown
  apart but never file a ticket: the round's commands run in the `tip` class,
  which yields to landings and agents by design. For a week after a person
  closes that ticket, slow rounds file nothing: round times vary, and a ticket
  closed after finding nothing to cut would otherwise come back within the hour.
  The record also holds each family's phases as intervals from the round's
  start: waiting for cores, listing, building, and running checks before and
  after `master` moved. A build that no single family asked for is charged to
  its product. Intervals of one family and phase less than a second apart are
  merged, and a family keeps at most 64. The hub keeps them for 30 days, so the
  dashboard can draw a round over time. The time left over, shown as "other",
  does not say where it went, so the round's log line also names the eight hub
  requests and `git` commands that took longest since the round began
  (`ignite_core::own_work`). The tally covers the whole daemon, so a landing
  running at the same time adds its calls: read it as an upper bound. When a
  later slow-round ticket arrives, read that line in the daemon log first.

How these work:

- A claim's cost is measured in CPU seconds. A claim holds about `claim_seconds`
  less the family's start-up of recorded cost, each check counted at the median
  of its recent costs with the start-up taken out.
- The hub fixes the costs and `claim_seconds` for each tip and family the first
  time any machine asks (`POST /tips/costs`). Each machine cuts batches over
  every check of the family it lists at the tip, including checks switched off
  as flaky and checks another family covers, so a batch number names the same
  checks on every machine even when the hub switches a check off partway through
  a round.
- A covered check is left out only when its covering check reads at least its
  inputs.
- A round's record (`POST /tips/rounds`) counts any command with a results file
  as running checks, other commands as listing, `queued_s` as waiting for cores,
  and time inside builds as building. `ignite status` and the dashboard's tips
  page show the last rounds. Only rounds of two minutes or more can file a
  ticket, and an open ticket is reused without a comment.

From December 3 at 02:00 UTC through the December 5 sample, the 190 rounds that
ran checks averaged 29 wall minutes and 37.8 build-request minutes summed over
families. The week ending December 4 averaged about 33 build-request minutes. On
Jarvis, supervised builds from December 4–5 contained 29 extra successful
`client` builds requested by the same round for the same commit, package
selection and input hash. They ran in different landing trees and used 50
minutes of build wall time beyond the longest build of each group. The other
repeated products together used less than 5 minutes by the same calculation.
`BuildWait::Shared` can join a build only in the tree that holds its outputs. A
phase now requests the same product in one tree, and only the requester that
records the build receives its usage.

Successful `build` records carry the checkout commit in `commit_sha` and the
landing tree in `tree`. Group them by `commit_sha, machine, family, tree` to
count builds and sum their wall time. For a product built for different package
subsets, the supervised command's `IGNITE_BUILD_KEY` distinguishes the exact
inputs.

In the first full 24 hours after all active tip hosts deployed the shared-tree
phase change (`2026-12-05T15:45:00Z` to `2026-12-06T15:45:00Z`), the 79 rounds
with `ran > 0` averaged 23.00 wall minutes, 13.91 building minutes, 16.01 checks
minutes, and 10.65 waiting minutes. By machine, Jarvis (`62` rounds) averaged
22.07 wall, 12.03 building, 16.63 checks, and 13.42 waiting minutes, and
Multivac (`17` rounds) averaged 26.39 wall, 20.78 building, 13.73 checks, and
0.55 waiting minutes. Cygnus ran 151 rounds with zero checks executed
(`ran = 0`) and averaged 3.89 building minutes. Compared to the ~33-minute
baseline (and 37.8 build-request minutes in the December 3–5 sample), the 13.91
building minutes per round meets the 16.5-minute target. Grouping tip `build`
records by `commit_sha, machine, family, tree` over the same 24-hour window
still shows some multi-tree builds across separate rounds or retries on the same
commit, principally `client-tests` (14 multi-tree groups, 36.30 extra wall
minutes) and `client` (23 multi-tree groups, 29.73 extra wall minutes).

### Finding the culprit

A failed check names its own suspects, because Ignite knows what the check reads
and what each commit changed:

- The candidates are the commits since the last verified commit that changed any
  of the check's inputs.
- One candidate is the culprit, with nothing run.
- With several candidates, Ignite runs that one check at commits between them,
  by bisection, for at most 10 runs. A search that ends early reports the range.
- When no landing changed the check's inputs, every landing is a candidate. A
  search that narrows such a range to its oldest landing first runs the check
  once at the last verified commit, and that run counts toward the 10. If the
  check fails there too, the failure is older than the range or comes from
  outside the repository, so the regression names no culprit and links no
  landing. If that run is incomplete, the oldest landing is still named, and the
  ticket says the last verified commit was not confirmed to pass.
- A probe may reuse a result cached for an input hash that an older commit
  shared, so a pass it reports can be wrong. So a search that ran the check and
  narrowed to one landing runs it once more at the commit just before that
  landing, ignoring cached results, and that run counts toward the 10. In the
  case above that commit is the last verified commit, and the run there is this
  run. If the uncached run fails at a later commit, the regression names no
  culprit, and its range ends at that commit.
- The unit of blame is one landing, which is one ticket's commits. A commit that
  no landing recorded, such as a push by hand, is a landing of its own.
- The regression ticket says how the search ended: the only candidate with
  nothing run, found in N runs, ended early with the reason, or not run with the
  reason.

One landing often breaks checks that sit on several regression tickets, and a
historical search takes many builds of old commits. So when such a search names
one landing, the hub asks every other open regression without a culprit to test
that landing first: its check runs at the landing's parent and at the landing. A
check that the landing broke names it, and its ticket is linked to the first
one, so that one worker fixes them together. A check that already failed at the
parent is not linked. It goes on searching if it had a search queued, and
otherwise its ticket says that the culprit is still unknown.

A queued search outlives its check passing while another check on the same
ticket still fails, because its answer helps that one. When the ticket closes or
every check on it passes first, the hub drops the search and says on the ticket
that it ended without an answer.

The search runs on a fast machine. Before a tip round searches for a culprit
that it cannot revert, it asks the hub (`GET /regressions/searcher`) whether a
much faster machine could search instead. The rule is the one for a ticket that
holds `master` back: the machine that saw the failure keeps the search when its
speed is at least 75% of the fastest free machine with the same operating system
that runs the check's family. A machine is free when the operator has not
switched it off and its capacity report is recent and not under memory pressure.
A slower machine reports the failure without searching
(`POST /regressions/handoff`), with the search "not run" and a reason that names
the faster machine. A landing's historical search, described below, is pooled
the same way when the hub files it. The fastest free machine takes a pooled
search when it next asks for a pending search (`GET /regressions/landing`, every
30 seconds while it runs none), runs the same bounded search in its landing
trees, and reports it through `POST /regressions/attribution`, which updates the
open regression. A claim lasts two hours and is renewed when the claimant asks
again. A search whose claim expired returns to the pool. A search the fastest
machine has not claimed after 10 minutes goes to any free machine with the
system that asks.

A search, like every `tip` run of named checks, lists only the groups of those
checks (`list_groups`) in a family that declares `list_cpu_seconds`, unless a
listing is kept for the commit's inputs. A group that the commit does not have,
such as a card that landed later, is left out, so its checks are reported as not
listed there.

### A broken build is reverted

A landing type-checks on the tree it was gated in, not on the exact tip, so two
landings that each compile alone can leave a tip that does not compile. While it
stays that way, tip rounds end after their build checks, and new tickets and
later landings start on code nobody can compile. With
`[revert] broken_build = true`, a tip round can remove such a landing. This
applies to checks of a family declared `builds = true`. The ticket that a
landing has filed for the broken build (see
[Builds that fail on staging too](#builds-that-fail-on-staging-too)) reverts
nothing: only a tip round does, after it has searched for the culprit.

A build check often never runs its own command at such a tip, because a product
its family needs fails to build first. The check then fails with that build's
output when the output shows the source does not compile: Cargo names a crate it
could not compile, the compiler printed an error, and nothing in the output says
the tree's build products were damaged or the machine failed
(`build::repair::source_error`). The culprit search and the revert then run as
for any failed build check. A build that never started, ran out of disk or
memory, was ended by a signal or failed to link stays incomplete, and the round
waits for it, since the same inputs may build on the next try. On 2026-12-09 two
landings gated on the same base each changed a six-entry array's size to seven
and added one entry. Replayed one over the other, the array held eight entries
in a size of seven, and every round waited on the failed builds instead of
failing, so `staging` did not compile for 90 minutes until a worker fixed it by
hand.

Non-build failures normally get regression tickets. A prolonged stall can leave
`master` behind a series of fix-forward landings, each awaiting another round.
With `[revert] stall_minutes = 120`, a required non-build failure also qualifies
for a revert once the oldest landing between `master` and the tip has waited at
least 120 minutes, measured from the committer date of the last commit in that
landing, provided the check is either `[rules] protected` or has a recorded
product catch in `check_fix_outcomes` (outside `[rules] budgets` and ignoring
multi-family closes). An unproven non-build check is never stall-reverted; it
gets a regression ticket and is left to upkeep to switch off after an hour if it
still holds `master` back. A settled tip with a stall-revert-eligible failure
gets one more round when the stall threshold is reached. Checks past the tip
budget, and native checks catching up on coverage from before `master`, still
get regression tickets. A platform catching up from `master` itself has no
promoted landing to blame, so its failures qualify like any other. So does a
failed check that has a pass at `master` on its platform, however old the gap:
the gap did not leave that check unverified. The stall setting is optional and
independent of `broken_build`.

Before that revert, upkeep switches off a check that has held `master` back for
an hour without a record of catching a real defect. A check holds `master` back
when a tip seen after the newest verified tip failed it, and its hour starts
when the hub first saw such a tip. Checks whose regressions name the same first
bad commit share the earliest of their hours. A landing that breaks many checks
of a large family, such as every phone layout of the interface checks, is found
a few checks per round, because each round runs only what its budget selects.
Without the shared hour, each new batch waited an hour of its own after the same
landing had already held `master` back for hours. A check switched back on after
that earliest hour began keeps its own start, so a fix still on its way to the
tip is not switched off again at once. Its record is the hub's
`check_fix_outcomes`: a check with any `product` outcome is kept, except in the
`[rules] budgets` families, such as instruction counts, where a fix that brings
the cost back under its limit is performance work, not a defect caught, and the
checks in `[rules] adequacy`, such as the card mutation check, which judge
whether other tests are strong enough: their fixes add a scenario or list an
exception. Protected checks, lints and formatters among them, are never switched
off this way, and neither is a check on a platform no machine can verify.

With `[rules] defer_unproven = true`, such a check does not wait for the hour.
As soon as a tip round has recorded a failed verdict, it files the regression of
each failing check that is not a build, not protected and has no recorded
product catch, through the pooled culprit search, before it searches for any
culprit itself. Upkeep switches the check off at its next pass once that ticket
is open and the check is in a failed tip's verdict, or was seen failing on two
superseded or still-verifying tips, and the tip is verified again without it. A
free machine searches for the culprit and adds it to the ticket. The hour
remains for a failure whose regression was not filed. Until 2026-12-10 the hour
also remained for a check seen failing only on superseded tips. That day
`staging` moved during every round, so the two tips that failed the phone
`late-game` interface checks were superseded before either reached a verdict.
Their regression was filed at 13:32 PT, but the checks stayed on until the hour
ran out at 14:19 PT, while `master` was already five hours behind. Two things
made the hour costly. It counts from when the tip was seen, and a loaded round
often took most of it to reach a verdict, so `master` waited out the rest, and
then another round, for a fix nobody had started: over the seven days to
2026-12-02, 80 failed tips failed only on checks that upkeep later switched off.
And when the hour had already passed at the verdict, upkeep switched the check
off within a minute, the round found its failure recovered before searching, and
no regression was filed at all. The switch is recorded against the check's open
regression ticket, which gets a comment telling its worker not to switch the
check on: the landing of that ticket runs the check in its gate while it is off,
and when the landing is pushed, the hub switches it on, recording the landing's
session as who did it. Workers once switched such checks on before landing, and
tip rounds at tips without the fix failed them again and held `master` back for
up to an hour. Deferring such a check costs nothing while its fix is written,
where a stall revert would take a product landing out of `master`.

A check with no open regression ticket gets one before upkeep switches it off.
The ticket names the range from the newest verified tip to the first tip that
failed the check, and says that no culprit search ran. The hour starts when the
failing tip was seen, and a round under load can take most of an hour to reach
its verdict. So the check was often switched off just as the round started its
culprit search, and the switch stopped that round, because a round stops once
every check it failed is passing or off. The search then never filed a ticket.
On 2026-12-02 five checks were switched off with no ticket, and four of them
were real defects. One defect, the "Order Cards" title overlapping the "Top"
label in the landscape phone layout, held `master` back for an hour three times,
each time under a different scenario's check, because nobody had been asked to
fix it.

A landing by verdict runs its gate on its tree's base and then pushes the change
replayed onto the tip without running anything, so the commit on `staging` can
be a combination that no gate ran. The landing records the base its gate passed
on as `gated_base` in its landed work when the replay moved it, and the hub
returns it with each landed commit. With `[revert] replayed = true`, a failing
non-build check qualifies for an immediate revert if it is protected or has a
recorded product catch, has no open regression, and the culprit search ends at a
landing replayed over changes to what the check reads. An unproven check goes
through ordinary regression reporting and can be deferred by upkeep after an
hour. The reopened ticket's note gives the base its gate passed on and the
landings it was replayed over. Its next landing rebases onto the tip and runs
the gate there before pushing.

An eligible failure reverts its culprit when all of these hold, and otherwise
gets a regression ticket:

- the search ended at one landing: the only candidate, or found by bisection;
- the check fails again when the round runs it at the tip once more, ignoring
  cached results, so a fault of one run reopens no ticket;
- the landing changed none of Ignite's own source, whose releases the landing
  itself judges and moves;
- the landing is not made only of a round's own revert commits (subjects
  starting `revert: `, with no landing recorded);
- the round has reverted fewer than 3 landings;
- one commit on the tip undoes all the landing's commits without a conflict
  (`Git::revert`), and the check passes at that commit, run there or answered by
  the result cache;
- the tree at that commit still builds: each build check (a check of a family
  declared `builds = true`) that this machine can run, that passed at the tip,
  and whose inputs the revert changes passes at the revert commit too;
- each check named in `[revert] preflight_checks` whose inputs the revert
  changes passes at the revert commit. These checks validate inputs needed to
  list required families. A revert can compile while leaving a recording catalog
  that names recordings no longer provided by the tree. The preflight uses the
  check's listed inputs and probes it if the inputs are unavailable. It also
  runs checks switched off for ordinary tip verification. Cached results count.

When a build or configured preflight check fails at the revert, or the revert
conflicts, the round looks for later landings up to the tip that depend on the
culprit. It undoes them in the same commit and checks again, once. A later
landing depends on the culprit when a line it added uses a word the culprit
introduced (a word of three or more letters, digits and underscores in the
culprit's added lines that no text file held before the culprit, which
`Git::words_before` finds by reading every blob of that tree once), or when it
removed a line of 12 or more characters that the culprit added
(`Git::line_changes` reads both). A later landing that changed Ignite's own
source, or is a round's own revert, is never undone. A failed check on the final
attempt or an unavailable verdict blocks the push. The round reports the
original regression, even if it was reported before, with a note naming the
culprit, the later landings undone with it and the checks that blocked the
revert.

The revert commit's subject is `revert: <the landing's first subject>`, cut to
60 characters, and its body names the check and the commits it undoes, with the
later landings undone with the culprit listed apart. The round takes the hub's
lease on `staging` as a landing does, waiting while a landing holds it, checks
that the tip has not moved, and pushes. When the tip moved, it builds the revert
again on the new tip, three times at most, then reports a regression instead.
When the new tip changed what the check reads, the round runs the check there
first. Where it no longer fails, because a fix or another machine's revert
landed, nothing is undone and the next round runs the check at that tip. Where
it still fails, the revert is built on the new tip, because a check that reads
most of the tree has its inputs changed by nearly every landing. A check is left
to the next round this way only once until `master` moves: on a busy day every
round's tip is overtaken before it ends, so a check that fails again is reported
as a regression whatever the newer tip changed. The round then tells the hub
(`Hub::reverted`, `POST /reverted`), once for each landing the commit undid; a
later landing's report says it was undone with the culprit because it uses what
the culprit added. In one batch the hub reopens the landing's ticket, sets its
priority to 0 and its metadata `reverted` (the revert commit, the landed commits
and the failing checks), and comments with the check, its output and the line
`apply your work again with: git revert --no-edit <revert commit>` (for a range,
`git cherry-pick -x` of the ticket's own commits). The comment opens by saying
that the ticket's work is no longer on the tip and that the landing must apply
it again together with the fix. For commits no landing recorded it files a new
P0 ticket with the same text. A second report of the same revert commit changes
nothing.

Only a landing that brings the reverted work back clears `reverted` and closes
the ticket. On 2026-12-11 the session that took a reopened ticket landed only
the one-line fix for the Android build that had failed, and the ticket closed
with its feature still reverted; nobody noticed for five days. Now the landing
daemon asks git whether the pushed commit holds the reverted change
(`Git::restores`) and sends the answer as `restores_revert` in `POST /landed`.
The commit holds it when a commit of the landing reverts the revert commit (its
message says `This reverts commit <revert>`, as `git revert` writes it), when
every reverted commit of a range was picked with `cherry-pick -x`, or when the
reverted diff applies in reverse to the pushed tree. A release train's retained
change was never removed, so any landing holds it. Any other landing, and one
from a daemon that sends no answer, leaves the ticket open and released with
`reverted` kept, and a comment naming the revert commit and the command that
applies the work again; `ignite land` prints the same. A cloud landing that the
hub finds on `staging` itself is checked the same way against the tip.
`ignite close` refuses a ticket with `reverted` unless it is given
`--abandon-reverted "<why>"`, for work that is back in another form or no longer
wanted; the close reason then records the revert commit and why.

Another ticket's landing can be nominated as the replacement for a change that a
release train excluded, and that landing does not clear the mark. On December
29, 2026 two cloud workers in turn found such a ticket's work already shipped,
had `ignite close` refused, and released it. So each upkeep pass
(`upkeep::restorations`) checks every marked ticket that no worker holds. It
closes the ticket and clears `reverted` when a later train verified the
replacement against the original failing checks and shipped, and git finds both
the ticket's commits and the replacement's in the files of `master` and of
`staging`. The close is dropped, and tried afresh on the next pass, if either
branch, the ticket's version or the trains' decisions changed since the check.
When `ignite close` was refused, the release that follows says so
(`restoration_refused`), and that one release keeps the ticket from the pool. If
upkeep then cannot prove that the change is back, for example because the fix is
missing from one branch, it files a justiciar ticket at once.

Any write that reopens a closed ticket (a reopen by the hub or a session, a
defer, or an update of its status) drops its assignee unless the same write
names one, because a claim refuses a ticket that names another session. Each
upkeep pass also clears the assignee of any reopened ticket that still has one.
A session already holding a ticket that depends on the reopened one is told, as
`ignite tell` tells it, to release that ticket, which is handed out again when
the reopened one lands. For ten minutes after a CLI landing is reopened or
released, dispatch offers it to the machine and provider that ran the landing,
where the worker can resume the transcript with the revert details. After that,
or if that machine goes silent, any worker that meets the ticket's own machine,
provider and platform requirements can take it. The brief of `ignite start`
prints a `reverted` line right after the title, saying the work is no longer on
the tip, with the revert commit, the command to apply it again and the checks.
If the hub misses the report, the verifier sends it again at the start of the
next round. Another eligible check that failed with the same landing is covered
by the same revert once it passes at that revert commit.

A round that sees a required check fail tells the hub at once
(`POST /tips/failures`), and the hub then lets a newer `staging` tip replace the
candidate, since a newer landing may hold the fix. It does not when every check
reported has an open regression ticket: such a check fails at every tip until
its fix lands, and that landing hands the candidate on itself. Replacing the
candidate at each such failure stopped every round, because the tip loop stops a
round 15 minutes after its candidate is replaced and rounds took 25 to 45
minutes. From 21:10 to 22:37 on 2026-12-02 an open regression's oracle check
failed at each tip, and five rounds in a row on both machines were stopped
before their verdicts. On a busy day the round is replaced before it reaches its
verdict and its culprit search, and so is the next. So the hub also reports a
check itself once it has failed on the same platform at two consecutive tips
with failures on record, matched by name rather than input hash. The report's
range runs from the last verified tip to the oldest tip of the streak, says that
no round's own search ran, and queues a culprit search of that range in the pool
of searches that any free machine claims, so newer landings cannot stop it. The
report shows the last 40 lines of the failing run's output, which the daemon
that stored the failure sends to the hub with the result, as well as the machine
and path where the whole output is. A round that later finishes its search adds
the culprit to the same ticket.

A candidate incident (the hub's record of why `master` has not reached the
oldest outstanding landing) counts a failure as unowned when its regression
ticket closed with no landed fix, for example as not reproducible, while the
latest completed round still lists it. The hub then files the incident's one
priority zero ticket at once, without waiting for three empty rounds, and that
ticket stays open until `master` contains the oldest landing.

Once every failure recorded at a failed tip, in its verdict or seen by a round,
is switched off, upkeep selects that tip again even though newer `staging` has
replaced it, as long as no tip after it has been verified. A fix landing does
not hand such a candidate on. The failed tip has nothing left to fix, while the
newer tip carries landings no round has checked. From 2:10 AM to 12:10 PM
Pacific on 2026-12-11, 23 tips failed in a row. Upkeep switched off every
failure of nine of them within about a minute of the verdict, but by then the
rounds had moved to the next tip, and each of those failed on a new regression
of its own. The first of the nine held none of the later culprits. A retried tip
cannot gain a regression, so the return ends with `master` moving or with a
failure that is not switched off.

A machine that failed a tip keeps the list of what failed there while it runs
rounds at other commits, such as an earlier landing or a newer tip that is then
replaced, until it settles another tip. The list is what makes the failed tip
due again on that machine once its failures are switched off. On 2026-12-12
jarvis failed `0116dbbe9` at 3:07 PM Pacific, then started a round at an earlier
landing that was stopped at 3:25 PM, and that round cleared the list. Upkeep
returned the candidate to `0116dbbe9`, but jarvis still counted the tip as
settled and never ran it again, and for 81 minutes it ran no tip round while
`master` waited.

A failed verdict needs no second tip, because the verdict already ran each
failing check again. When a new round replaces a candidate that has a failed
verdict with a newer `staging` tip, the hub files each of the verdict's checks
that has no open regression at once, in the same report. It does not when the
round on the candidate moves the candidate itself, after a revert or on finding
the failure already repaired at newer `staging`, since neither files a
regression. A failure a round only observed, with no verdict, still needs the
second tip. On 2026-12-10 a verdict failed at 02:22Z, newer landings replaced
the tip before its round searched, and the next verdict, which made the streak,
came at 03:33Z, so nobody owned the failure for 71 minutes.

Once a round sees a runnable required check fail before `master` moves, it stops
starting further families or batches for that tip, publishes the failed keys
locally so the tip loop does not stop it for a newer candidate while in-flight
batches finish, and proceeds directly to record the failed verdict, run the
culprit search, revert when eligible and promote an ancestor before the
culprits. Only `master` reaching the tip, or every failed check passing, stops
it. On 2026-11-25, with a landing every 10 to 20 minutes and rounds of 30
minutes or more, rounds kept running unrelated families after a non-build check
failed and were superseded before reaching their failed verdict, so no search
finished, nothing was reverted and `master` did not move. The search runs
between fixed commits, so a newer tip does not change its answer.

A newer candidate does not stop a round that is still running its own checks
before `master` moves, on any machine, unless `master` has reached the round's
tip. Once it has listed its checks, the round saves its tip and handle locally,
so the tip loop leaves it running; a round still listing gives way as before. It
finishes its checks, then gives way to the newer candidate if none of its own
checks failed. The newer round reuses its results wherever the inputs did not
change. Before, any machine's failure replaced the candidate and ended the other
machines' rounds at the next landing. On 2026-11-25 a Windows-only lint failed
at every tip from 14:21 to 20:50 UTC. Between 15:40 and 21:50, 84 rounds ran
about 5,000 checks between them, against some 24,000 in one full round.
Breakages that landed meanwhile went unseen and were found one at a time after
the lint stopped failing. The last of them was reverted at 22:14, 1 hour 40
minutes after it landed, while 99 product commits waited on `staging`.

### Regression tickets

The hub then files a **regression ticket**, or adds the check to one already
open. A landing whose gate finds a check failing at the tip it was rebased onto
searches before filing, so dispatch can use the result as soon as the ticket
opens (see [Landing](#landing)). The ticket has priority P0:

```text
TK3FC  P0 bug  regression  check:rust
Regression: vellum_bench::family::tests::family_corpora_never_change
caused-by  TW8GV.21.73 (commit 5e1b0aa "feat: ward counts mana spent")
culprit: found by running the check at earlier commits (3 runs)
first bad 5e1b0aa, last good 77c2d14
rerun: ignite test family_corpora_never_change
output (last 40 lines; whole output on jarvis at ...)
```

- It links to the ticket whose landing caused it and records that ticket in its
  metadata. When a search ends with a range, the ticket links to every landing
  in the range. A later report can set the culprit. If a worker has already
  claimed the ticket, it receives the new attribution through the same mechanism
  as `ignite tell`.
- It records the operating system when the check is not portable. It has no
  machine pin. For a CLI culprit landing, the hub records the machine that ran
  it, if that machine can run the check, as the regression's culprit affinity in
  its metadata, which dispatch treats as a preference (see
  [Work that holds master back goes to the fastest machine](#work-that-holds-master-back-goes-to-the-fastest-machine)).
  On that machine the regression asks for the original landing's provider when
  the machine offers it.
- It goes first in the dispatch order. The hub reserves it for a machine under a
  one-time code. On the culprit's machine and provider, the daemon tries to
  resume the original transcript under a new Ignite session. A worker that takes
  over elsewhere starts a new transcript.
- Failing checks are grouped on few tickets (`upkeep::regressions::grouping` in
  the hub). One bad landing often fails several checks, and when each check had
  a ticket and a worker of its own, most of those workers closed their ticket as
  fixed by another. A check that fails goes to the first of these, and an open
  ticket gets it as a comment with its output:
  1. An open ticket that holds a check from the same landing, which means the
     same first bad commit or the same culprit ticket.
  2. A ticket of its own, while fewer than three are open (`OPEN_TICKETS`), so
     that each landing's fix lands on its own.
  3. An open ticket with a failing check of the same family.
  4. An open ticket that no worker holds.
  5. One ticket beyond the limit of three. The first check that fits nowhere
     else files it, and all the later ones join it, even once a worker holds it.
- So a ticket that a worker holds gets a new check only when the two plausibly
  share a cause, or when it is the ticket beyond the limit. A first bad commit
  that no culprit search found is no evidence for this, because it is only the
  tip at which the check was found failing, and every other failure at that tip
  names it too. On 2026-12-23 a ticket for Python checks that a worker had held
  for seven hours was given 45 failures of five other families in 20 seconds,
  and could not land until all of them passed.
- A ticket whose `ignite land` is running takes no new check, from the hub or
  from `ignite ticket regression move`. The hub knows of the landing from the
  verbs in the machine's heartbeat, or from a cloud session's progress reports.
  If the ticket beyond the limit is landing, the next check that fits nowhere
  else files another one in its place.
- The store enforces the limit for every automatic create, not only for the
  regression filer (`batch::automatic` in `ignite_store`). A create labeled
  `regression` is refused while three tickets hold open regressions, unless its
  metadata marks it as the one beyond the limit (`ignite_regression_overflow`)
  and no other such ticket can take the check. On 2026-12-02 an upkeep step that
  built its own creates filed 811 regression tickets in one pass, one per
  switched-off check.
- Ignite files at most 20 other root tickets on its own in a rolling hour (IDs
  starting with `A`). Past that, the store refuses the create and the hub log
  names the step. Incident and justiciar tickets are exempt, and so are
  regression tickets, which have the limit above. While the limit is reached,
  upkeep files one P0 ticket labeled `incident` and `needs:person` that counts
  the hour's tickets by who filed them (`upkeep::filing_limit`).
- A worker who finds that a grouped check belongs to another ticket moves it
  with `ignite ticket regression move <check> <ticket>`
  (`POST /regressions/move`). The target must be open, must not be landing, and
  must not be an epic or milestone, which no worker can claim while it has open
  children; the hub never groups a new failure onto one either. It gets the
  `regression` and `check:<family>` labels and counts as given another check,
  and both tickets get a comment. From then on the check's failures reopen the
  target, the landing gate lists it as known-failing under the target, and the
  old ticket settles once its remaining checks pass. Filing a new ticket alone
  does not move the check: the hub keeps reopening the old ticket.
  `ignite ticket close` on a regression ticket prints the checks still on it
  that have not passed.
- No gate or tip round runs a switched-off check, except the landing gate of the
  ticket that holds its regression. That gate runs it as a check the change
  fixes, and the landing names each one it ran and passed in `POST /landed`,
  where the hub switches it on. A landing by verdict that holds such a check
  runs its gate instead of reusing a stored verdict, because a verdict does not
  say which checks ran. When it replays the change onto a newer commit, it runs
  the check again there, and only that pass switches it on (see
  [Landing by verdict](#landing-by-verdict)).
- `ignite land` refuses, after its gate, while the ticket holds a switched-off
  check that the gate did not run and pass, such as one missing from the tree's
  listing. `ignite close` refuses while the ticket holds any switched-off check
  that has not passed since it failed. A partial fix used to land and close the
  ticket with the check still broken, and the check's next failure reopened it
  while another worker fixed the same check under a follow-up ticket. The
  refusal names each such check, and the worker moves each check left failing to
  the follow-up ticket. A justiciar can pass `--allow-off-checks`, which
  switches nothing on. `GET /regressions/open` says which checks are off.
- `ignite land --retire-check <check>` retires the regression of a check that
  the change deleted, once the landing gate's listing of the candidate leaves it
  out. The ticket can then close, but a switched-off check stays off: a gate's
  listing cannot prove a deletion. On 2026-12-12 a gate's listing of the
  interface checks left out 21 phone-window checks that tip verification's
  listing of the same commits still had. The hub switched them on, and two later
  tips failed on them. `GET /regressions/open` lists such a check as `retiring`,
  and the first verified tip seen after the landing reports whether its family's
  listing still names it (`regression_listed` in `POST /tips/verified`) or left
  it out (`regression_absences`). The hub switches on a check the tip left out,
  and files a check the tip still names again, which reopens its regression and
  its ticket with the check still off. A tip whose listing of the family was
  deferred or failed settles nothing, and a later tip does. A release train that
  must account for such a check, because one of its landings displaced a catch
  of it, still looks for it and reports it dropped when the listing leaves it
  out. A landing with no commit to push, because the branch is empty or
  `staging` already holds its change, does not end with "nothing to land" when
  it passes `--retire-check`: it runs the gate's listing at the tip and retires
  each confirmed check on the hub (`POST /regressions/retire` with `listed_at`)
  with the same evidence and the same wait for a verified tip, then says to run
  `ignite close`.
- A check the ticket holds, switched off or not, that fails in the landing's
  gate and also fails where the change began (the comparison with the tip or
  base described under "A check can fail at the tip before tip verification has
  filed its ticket") was not broken by the change. The landing files nothing for
  it, since the ticket already holds its regression, and the gate runs again
  with it `known-failing` under the ticket itself, unless the change edits the
  check's own file. The landing then pushes, the hub switches on each held check
  the gate passed, and the hub releases the ticket instead of closing it, with a
  comment naming the held checks still failing (`still_failing` in
  `POST /landed`). `ignite close` still refuses, so a ticket never closes with a
  broken check on it. The hub also releases the ticket instead of closing it
  while the ticket holds a switched-off check that the landing did not switch
  on, because nothing would run that check again to reopen a closed ticket. A
  check can join the ticket while its landing's gate runs: on 2026-12-10 a
  hanging check was added to a regression ticket a minute before that ticket's
  landing for another check pushed, and it stayed off with no open ticket. A
  held check that passes at the base but fails in the gate still refuses the
  landing, because the change broke it. On 2026-12-08 a fix was refused three
  times in 40 minutes because two unrelated checks grouped on its ticket had
  never passed.
- When every check on a regression ticket passes at the newest verified tip, the
  hub closes the ticket immediately if nobody holds it. That tip must have been
  first seen after the ticket was filed, reopened, or last given another check.
  A switched-off check keeps its repair ticket open until a landing passes it in
  the gate and re-enables it, or retires it. The close reason names the tip and
  any landings known to have produced passing results.
- If a worker holds the ticket, the hub sends a message as `ignite tell` does.
  The worker can land work that is still needed or run `ignite close`. If the
  worker releases the ticket, the hub closes it in the same transaction. Passing
  regressions are skipped in dispatch and cannot trigger a repeated-release
  justiciar ticket.
- `master` stays at the last verified commit until the check passes again.
  Landings on `staging` continue.
- The fix lands like any other change and closes the ticket. Tip verification
  then runs the check on the new tip. If it still fails, the hub reopens the
  ticket with the new output.

When a regression or flaky-check ticket closes, the hub records an outcome for
each check on it. A fix is `product` if any landed path is outside
`repository.test_paths` and `repository.harness_paths` in `ignite.toml`,
`harness` if it touched a harness path and no product path (shared test-harness
code such as the oracle harnesses and scenario runner; a harness fix is not a
product catch, and is no evidence against the check), `test-only` if every
landed path matches a test pattern, and `none` if no files landed. Each new
close of a reopened ticket gets its own record. `ignite why <check>` lists the
check's recorded outcomes from the last 30 days.

One test-only close is weak evidence, because a deliberate product change can
need one test updated. Upkeep acknowledges the first test-only close of a check
without a ticket. When the same check has a second test-only close within 30
days, a test-only repair is required: it must delete the invalid test or
redesign it to prevent the same failure. The worker records the remedy on the
regression ticket. Upkeep switches off the registered check on every machine and
files a delete-or-redesign ticket naming both regressions, the failure output
and both fixing commits. Protected checks stay on and get the same ticket. When
the culprit and the test update landed from the same ticket, upkeep treats the
update as part of that work and files no remedy. Card and rules definitions and
oracle scenario sources and data are product paths.

## Release trains

A release train replaces the continuous and candidate promotion of `staging` to
`master` with scheduled releases. It is off unless `[train] enabled = true`. The
live `ignite.toml` enables it, with `repository.train = "refs/ignite/train"`, a
four-hour interval, a 30-minute repair window, a 150-minute promotion target and
`freeze_after_hours = 24`. The `[candidate]` table stays, because the train
reuses its obligations and canonical hosts. Where a later section describes
candidate rounds, continuous verification or the six-hour freeze, a train
replaces it only while the policy is enabled.

A train carries the product. It is separate from an Ignite self-update, which
`repository.release` (`refs/ignite/release`) carries: a change to Ignite's own
source still lands through the express lane or the gate on the exact tip, moves
that ref, and is never held, deferred or reverted by a train. The two refs never
share a writer.

### Settings and refs

| Key                               | Value                      | Meaning                                                            |
| :-------------------------------- | :------------------------- | :----------------------------------------------------------------- |
| `[train] enabled`                 | `false`                    | `true` makes the hub the only promotion authority                  |
| `[train] interval_hours`          | `6` default, `4` live      | The interval must divide a 24-hour day evenly.                     |
| `[train] defer_after_minutes`     | `120`; `30` live           | the repair window, counted from the first confirmed failure        |
| `[train] switch_off_unattributed` | `false`; `true` live       | settle a failure no landing was attributed to when the window ends |
| `[train] repair_after_verdicts`   | `false`; `true` live       | repair a generation only once it has every verdict                 |
| `[train] repair_silent_minutes`   | `30`; `15` live            | silence after which a machine loses the train's repair it holds    |
| `[train] verify_minutes`          | `0`; `30` live             | wall time for the checks a generation selects by value; 0 is all   |
| `[train] deadline_minutes`        | `150`                      | minutes from the cut by which the train should promote; 0 is none  |
| `[train] sweep_deferred`          | `false`; `true` live       | run the deferred checks at the shipped `master` (see below)        |
| `[train] helpers`                 | `[]`; two machines live    | machines besides the canonical hosts that may verify portable work |
| `repository.train`                | unset; `refs/ignite/train` | a full ref outside `refs/heads/`, separate from every other        |
| `[rules] freeze_after_hours`      | `6`; `24` live             | how long unexcluded work or an active train may lag before freeze  |

`repository.train` is required when the train is enabled, and validation rejects
a name that overlaps `staging`, `master`, `release` or the saved-work prefix.
The ref holds the train's mutable head, so no new branch appears on the remote.
New work starts at the `staging` tip and saved ticket refs still carry repair
work.

### Cuts

The hub cuts at midnight, 4 AM, 8 AM, noon, 4 PM and 8 PM, Pacific time, using
the times it accepted the receipts. With six-hour cuts, 297 of the 710 receipts
on trains 9 through 24 waited more than 3.5 hours before verification even
started. Hourly cuts removed most of that wait, but a train takes about three
hours, so the trains ran back to back. Four-hour cuts leave the machines time
between trains. A replay of those 16 trains puts the 90th percentile from
landing to promotion at 3.4 hours with hourly cuts, 6.0 with four-hour cuts and
7.8 with six-hour cuts. A long repair or reconciliation can still delay the next
cut.

Activation takes one immediate cut if work waits. An interval with nothing
waiting is skipped. While a train is busy the hub keeps only the newest missed
boundary (`pending_boundary` in the fleet view), and a receipt that arrives
after the cutoff waits for the next cut. A running train never takes new
`staging` work. After a train reconciles, the next cut descends from the shipped
`master`. A pending boundary older than the reconciliation is replaced by the
first fresh reconciled `staging` snapshot when the hub is free, and that cut
records its actual cutoff.

Each train is one hub record: a train ID, the expected `master`, the cutoff and
cut commit, the eligible landing groups in integration order, the head, a
generation, the phase, the repair deadline and a journal of effects. The phases
are preparing, verifying, repairing, promoting, reconciling and complete. A
blocked train keeps its phase and records why. Every change to the head bumps
the generation and invalidates the verdict. So does a change to the published
policy, except one to the train's schedule alone (`interval_hours`,
`repair_after_verdicts`, `repair_silent_minutes`, `defer_after_minutes`,
`switch_off_unattributed`, `deadline_minutes` or `helpers`), which decides when
trains are cut, when a repair starts or leaves a silent machine, what happens
when a repair window ends or the deadline passes, and which machines run
portable batches, but not what a train must pass: the train keeps its
generation, its evidence and any round in progress. A hub restart publishes the
same policy again, which also keeps the generation. Every new generation after
the cut is written to the train's journal with its cause: the operation that
moved the head, the operator's or upkeep's recut and reason, the policy fields
that changed, or the landing whose displaced catches the train must now pass.
Release train 7 began generation 2 on an unchanged head at 2:56 PM on December
17, 2026, and nothing recorded why.

A published budget that makes a train verify more waits for the next cut: a
higher `verify_minutes`, zero for no limit, or full validation. Until then the
hub keeps the active train's `verify_minutes` and `deadline_minutes` in the
policy it serves, its log names the budget it holds back, and the verifier asks
the hub which budget to use. Any other change in the same landing applies at
once. So does a budget that asks for less, because that is how an operator frees
a train that verifies for too long. On December 26, 2026, a landing published
full validation 41 minutes after release train 52 was cut. It then required
622,553 checks, and later 1,762,847. Under the budget it was cut with, which was
restored at 11:14 AM the next day, it required 1,218, and it shipped at 12:26
PM.

### The deadline

This repository sets `[train] deadline_minutes` to 150. This sets a target
measured from the cut and enables the reductions below. Earlier trains
illustrate the cost of waiting for every check. Release train 4 took more than
eight hours, and train 5 was cut at 11:54 PM Pacific on December 16 and was
still verifying its fifth generation at 8:51 AM on December 17. The only other
time bound is the six-hour escalation, which changes nothing about how a train
verifies.

Before the deadline, each round's selection spends no more than the minutes left
before it (see [What can ship](#what-can-ship)). Past it, the train ships what
it has proved:

- Selection reads no check record and forces only build checks, protected
  checks, checks whose own file the train edits and checks that failed in any
  generation of the train, unless they are switched off for it. Checks kept from
  earlier rounds that have no verdict yet, displaced witnesses and checks whose
  regression a landing in the train fixes are deferred, and no check is selected
  by value. Earlier generations' failures used to be deferred as well, so a
  repair of one failure, which moves the train to a new head, let it ship with
  the others: on December 22 train 27 shipped without a pass of an oracle check
  that its first generation had failed, and train 28 failed the same check. The
  hub's promotion check counts a deferred witness as accounted for, like one
  switched off for the train, because it runs on `master` after the train
  promotes.
- A check is required only if the round lists its family. For an edited check,
  the round lists a family when the newest listing of it that the machine keeps
  names a check whose own file the train edits, so a check file that no kept
  listing names yet does not bring its family in.
- `repair_after_verdicts` no longer applies: the first failure starts the repair
  window.
- With `switch_off_unattributed`, upkeep settles each failure as soon as the
  generation has one, without waiting for the window to end, and starts the new
  generation even while a platform is still verifying. A failure with a product
  catch still holds the train, and upkeep comments on the open repair ticket
  that owns it, naming the check, its catch record and the elapsed time.
- The hub refuses a repair whose changed files touch the families of more than a
  quarter of the generation's verdicts unless it fixes a protected check, a
  build check or one that has caught a product defect before. Upkeep cannot
  switch these checks off, so the train must be able to accept their repair. A
  repair of client code, for one, would rerun every interface check. The refusal
  says that upkeep switches the check off instead and names the restore ticket.
  The hub records the refusal for the train's generation, and upkeep's next pass
  switches the check off whether or not a landing is attributed to its failure,
  by the rules in `switch_off_unattributed`: a protected check, a build check
  and a check with a product catch stay on. On December 24 upkeep skipped
  attributed failures, so release train 35 stood still after such a refusal
  until a worker ran `ignite flaky off`.

`ignite train show`, `ignite fleet` and the train's dashboard page show the
deadline and the train's elapsed time against it.

### What can ship

The train checks the combined builds even when a clean replay on `staging`
reuses the ticket's build verdict. The 30-minute budget selects additional
regression checks. The sweep runs deferred checks after promotion.

With a positive verification budget, a generation's obligations are its forced
checks, the checks kept from its earlier rounds and generations, and the
best-valued other checks that fit in what the round's budget leaves after the
kept ones, converted to billions of instructions at the day's `tip`-class rate
as `[tip] billions` is. The budget is `[train] verify_minutes` of the roster's
wall time, or the minutes left before the train's deadline if fewer, less what
the earlier rounds on the platform spent at the same head, in this generation or
an earlier one (a new generation on an unchanged head is no nearer its
deadline): the larger of their measured wall time and the estimated cost of the
kept checks that already have a verdict. Each verifier remembers its rounds'
wall time and the estimated cost of the checks they ran, and later rounds at
that head multiply every estimate by the ratio of the two (at least 1, at most
8), so an underestimate shrinks the later selections instead of overrunning. On
train 5, 162,453 checks were selected "within 60 minutes", and 77,801 of them
took 1 hour 36 minutes. The first round of a generation scales its estimates by
the ratio last measured on the platform, in an earlier generation or train,
until its own rounds are large enough to measure. Starting each generation at 1
let the first rounds of trains 5 and 6 select about 188,000 macOS checks, which
kept their first generations verifying for hours. The forced checks are build
checks, protected checks (those `[rules] protected` names by their own name: an
entry that names a family keeps upkeep from switching its checks off, but on
train 8 it made all 25,088 `oracle` checks required, so a family's checks
compete for the budget like any other), checks whose own file the train's
commits edit, displaced gate catches and witnesses, the checks whose open
regression a landing in the train fixes, and every check that failed earlier in
the train or whose failure a repair in the train fixes, so a repair can never
select a failure away. Any other check that was an obligation in an earlier
round or generation stays one, because the hub never lets a generation's
obligations shrink, but its cost is charged to the budget first. Before that
charge, each round spent the whole budget again on top of the earlier rounds'
selection: release train 5's macOS forced count grew from 25,373 to 187,826 to
302,569 over three rounds, until every listed check was required. The tip
round's selection line prints the forced count by reason, the kept count, the
round's budget against `verify_minutes`, the minutes earlier rounds used, the
minutes left before the deadline and the factor the estimates were scaled by. A
check that is not forced and has an open regression ticket whose fix the train
does not carry is never selected by score, so a failure already filed cannot
hold the train. Neither is a check of a family whose `stage` is `nightly` or
`after-master`: the sweep after `master` moves runs it. A gate never records
such a check as a displaced catch, because no gate would have run it, and a
round drops the ones that older receipts still name. Such a check is required
only when it is protected by name, failed earlier in the train, or a landing in
the train edits it or fixes its regression. A round runs a family that compiles
inside a `[checks] compile_inside` resource after all its other families,
because the one command holds every core it is granted. On release train 31 a
benchmark that was required as a displaced catch kept eight other families
waiting for 16 minutes. The others are taken by value, ties by name, until the
next would pass the budget; a check without a recorded cost counts as its
family's median. A check's value is its product catches in the last 30 days,
plus a prior of 20 runs at its family's failure rate, per CPU second, times its
family's `severity` (in `ignite/checks/*.toml`, 1 when absent). The correctness
families (`rust`, `script`, `card-text` and `pytest`) set 10 and the client
flows (`client-test` and `client-autoplay`) set 3, so a rules-engine bug
outweighs a layout defect and correctness checks are taken first. Each check's
share of the prior follows where its family's catches fell among checks whose
names share a `/`-separated part with it, because per-check catches are too
sparse to rank by: in the 18 days to December 17, 73 interface defects each
failed a median of 2 of about 283,000 checks, but they clustered by window, and
five of the narrow and scaled windows caught 65 of them at 30% of the family's
cost. For each part position, the rate among the other checks sharing the part
is pulled toward the family's by a pseudo-count of 20 checks
(`PART_PRIOR_CHECKS`), the check's multiplier is the product of those rates over
the family's, and the multipliers are rescaled to average 1, so pooling moves a
family's prior between its checks without changing its total. A family without
catches, or whose check names have no `/`, keeps the plain value. Each check's
cost includes its part of the start-up of the batch it runs in: tip verification
cuts a family into batches of `[tip] claim_seconds`, each one command that
starts again, while a check's recorded cost has the start-up taken out. Without
that charge a family of cheap checks looked almost free next to other families,
and release train 7's first generation took 154,497 of its 282,985 interface
checks within 60 minutes. Every other listed check is deferred: the verifier
sends its key with the evidence, the hub counts it, and it never holds the
train. Deferred checks run after `master` moves (see
[Deferred checks after promotion](#deferred-checks-after-promotion)).
`verify_minutes = 0` requires every listed check. Scheduled native sweeps,
nightly matrices, fuzzing, generated exploration and audits keep their own
schedules. While a train verifies on a machine, as its verifier or as a helper,
the machine starts no idle prebuild, no other idle work, funded audits included,
no historical culprit search (see [Finding the culprit](#finding-the-culprit))
and no native sweep less than six hours past its start time. Such work that was
already running stops when the train's round begins, and runs again later. A
stopped search stays queued with the hub, and the probes it finished are
answered from the results cache when it goes on. On December 24, 2026 searches
built for 34 minutes beside the first round of train 35.

A train requires a family on the platforms its `platforms` names minus its
`defer_platforms`, as a candidate does; a deferred platform is verified after
`master` moves. Each portable family goes to the macOS host first, while
scheduled portable families keep preferring Linux. The published policy names
the train's roster in `train_platforms`: each platform that some required family
names, and each platform that verifies a portable family. The hub selects only
the roster's hosts for train verification and waits only for their evidence, so
a canonical host outside the roster (on 2026-12-15, cygnus, whose Linux checks
are all deferred) cannot hold a train while it is off.

Within a generation a host runs the checks most likely to fail first. Batches
are ordered by the probability of a product catch per second of run time, from
the same scores that select the checks, so fast families with many catches (such
as `rust` and `pytest`) finish in the first minutes and slow families with few
catches (such as `client-interface`) run last. A failure does not stop the
generation: it reports a verdict for every obligation before the train repairs.

Each host in the roster lists the required inputs from the train itself, runs
them in batches that fit its capacity, and resumes an incomplete batch on the
same head. As soon as a round has made its selection, before it builds or runs
anything, it reports the passes it found in the results cache, and it reports
again when it ends. On train 6, a repair generation's first macOS round showed
no verdict for 40 minutes, though all but 10 of its 25,312 verdicts were cached.
If the listing changes on that head, the verifier relists the obligations. The
hub keeps verdicts for unchanged keys and refuses to drop a failed check. CPU
allowances pace the work and never drop a required result: when a round has
spent its slice of the allowance, it reports its evidence, which starts its next
slice, and goes on under the same lease, so a large generation needs no new
round, listing or full cache lookup for each slice. Only the hosts that verify
the train are charged to it, not one that sweeps `master` or runs helper
batches. A round looks up only its obligations that have no verdict yet in the
generation's evidence, after it has selected them, so the checks it defers cost
it nothing. Past its deadline, train 7 listed 339,183 checks on macOS and
required 25,317 of them, and its rounds looked up all the others before
deferring them.

A round lists its build families first, which needs no build. Every build check
is an obligation whatever the budget, so the round then runs those without a
verdict while it lists the other families in the same tree. A pass counts for
the round, and a failure is run again after the listing, as any stored failure
is. The other checks wait for the whole listing, because the selection takes the
best-valued of all of them. The families that can still matter past the deadline
and the others are listed at once while at least `verify_minutes` are left
before it, and one after the other later. The check records the selection scores
by are read during the listing too. Train 32 did all of this in turn: its first
macOS round listed for 35 minutes and read records for 9 more, and ran its first
check 45 minutes after the cut.

The next train, 33, ran its build checks from one minute after its cut and its
other checks 32 minutes after it. Its listing waited mostly for commands that
ran on one core beside idle cores of the tip reserve: `cargo check` for
`client-boundary` took 348 seconds, and the builds of the engine's programs
waited for it. The `oracle` listing then took 943 seconds, and the build of the
engine's tests, which replaces files the listing reads, waited for it to end.
Commands on the reserve now grow into its idle cores (see
[Cores, memory and shared resources](#cores-memory-and-shared-resources)), and
the `oracle` listing uses the cores it gains.

The first round of train 37 still took 54 minutes on December 24. The build of
`client-tests` was asked for at 9:14 AM Pacific and started at 9:36, behind four
holders in turn, all of them the round's own work. `cargo check` for
`client-boundary` held the shared `target` until 9:18, on one core. The builds
of `rust-tests` and `client-headless` held it until 9:26. The build of `client`
reserved it next, and waited until 9:30 for the listing of `client-interface`.
The listing of `client-completion` and then a cleanup that waited for the
listing of `oracle` took the rest. A round's listings now let its builds go
first. `client-boundary` also builds in `client/target/boundary`, a target and
build directory of its own, so no test build waits for its `cargo check`.

The listings also ask for their builds at once, so whichever thread came first
took the shared `target`. In the first rounds of trains 66, 68 and 69 (December
29 and 30) that was the build of the engine's programs, which ran for about nine
minutes, and the builds of the Rust tests and the client queued 10 to 18 minutes
behind it. A product may now set `round_turn`. A tip round's listings say which
families are going to build before any of them asks, and a listing that needs a
product with a later turn first waits, holding nothing, for the other families
whose turns are all earlier and who write the same directories. The client's
builds keep turn 0, the engine's programs have turn 1 and the Rust tests turn 2.
A landing's listings ignore the turns.

A round posts the passes of its early build checks when the listing ends,
because only then does it know its obligations.

Each train round logs its slowest families and steps for each part of the
listing, and its wall time by phase (listing, selecting, cache lookups,
planning, running, recording and posting) beside its figures, in the round's
`verb.log`. To choose its obligations a round reads each family's check records
from the hub, which takes minutes for a family of hundreds of thousands of
checks. Each round runs in a process of its own, so the daemon keeps the records
it read in `tip-records/` in its home, and the next round within an hour,
including the first round after a recut on the same head, reads them from there.
With `[gate] family_shares` on, it asks for them without the runs in each area,
which its ranking does not use, and a record that takes over 10 seconds to read
is logged with its family. A round past the train's deadline selects nothing by
value, so it reads only the records of the families whose checks it runs: on
December 23 the second generation of train 31 had read 18 families' records for
19.4 minutes to defer 384,756 checks.

A failure does not stop independent checks. A train promotes only when, for
every platform in the roster, the listing is complete and every obligation has a
passing result for its exact name, input and platform under the current policy.
The hub reuses only matching evidence and never promotes a guessed prefix.
Missing results and infrastructure failures retry or escalate on the same head.

Portable checks do not have to run on the host that owns them. With
`[train] helpers` set (`["multivac", "cygnus"]`), the owner of each portable
family publishes the family's batches to the hub in its run order, and the hub
leases them one at a time to any canonical host or helper that asks. A host with
nothing of its own to verify asks whenever its tip loop is idle, runs the batch
at the train's head and reports it done. A lease lasts 10 minutes and is renewed
every 5 minutes while the batch runs. A lease that is not renewed lapses, and a
new generation revokes every lease, so the batch returns to the queue and the
owner runs it if no helper does: a train never waits for a helper that is off.
The owner keeps the obligations in its evidence and finds a helper's verdicts by
looking up their exact result keys, as it finds any stored result. It does so in
the same round, after its own batches: a stored pass is the verdict, and a
stored failure or a check no machine ran (its helper still holds the batch, or
went offline holding it) runs again there once. Train 8's first generation
needed three more rounds, 32 minutes in all, to find the helpers' results and
confirm their failures, each round listing every family again for a few checks.
A test that opened other files than on its last run stores its result under a
new input hash (see [Observed inputs](#observed-inputs)). The round lists the
families of such checks again at the same head, gives each obligation the hash
the head now lists, takes the verdict stored under it, and reports the evidence
as a relisting. Train 31's first round threw away 1,102 such verdicts, and its
first generation then waited 70 minutes for one of them. A round that ends
without every verdict records what it waits for, which the train's page shows
beside the round. A helper is not in the roster, so it never stalls a train.
`helpers = []` leaves each portable family to its owner alone.

A platform that still owes verdicts and has gained none for 30 minutes, counted
from the start of the generation when it has gained none at all, is stalled.
Upkeep files one P0 ticket per train, generation and platform that quotes the
last round's error, and closes it when the platform gains a verdict, the train
starts a new generation or the train stops verifying. When an exclusion that
conflicted at the train's head holds the train, the ticket names the conflict,
its owner ticket and the `ignite train nominate` command instead of asking for
the verifier's log. While a freeze covers the train, nothing is filed. While the
train's missed-cut or six-hour alert is open, the stall is added to that ticket
instead.

### Deferred checks after promotion

With `[train] sweep_deferred = true`, each canonical verifier sweeps the shipped
`master` whenever no train needs its platform: after a promotion, while a repair
or staging adaptation is being written, and while other platforms finish a
generation it has passed.

- The sweep lists the checks at `master` as a train would and runs each of its
  platform's checks that has no verdict at its exact key there. After a
  promotion those are the checks the train deferred. The check that has waited
  longest runs first: this replaces the six-hour staleness rule (`STALE_S`) of
  continuous tip verification with "oldest first". A check has waited since its
  newest result, at any input hash, or since its family's oldest verdict as
  upkeep last measured it for the bound below, whichever is later. The bound
  counts a reused result as a verdict at the promotion that reused it. Until
  December 24 the sweep looked only at when a check last ran. That day it put
  290,000 `script` checks, which a train had reused that morning, before
  `oracle`, and trains ended the sweeps before `oracle`, which went over 24
  hours without a verdict. A check with no recorded result because it is new
  counts as 12 hours old, half the bound below. Until December 23 it sorted
  before every other check and took its whole family with it. That day 40 new
  `client-interface` checks put all 327,200 of that family first, and trains
  ended the sweeps before `client-test`, which went over 24 hours without a
  verdict. When the hub did not answer for a family's records at all (for
  example after a timeout on a large family), the sweep falls back to the hub's
  measured verdict age for that family rather than 12 hours, so an overdue
  family still runs first. Families and their batches run in the order of their
  oldest check. A family that has waited more than half the bound runs first,
  then every family keyed to a platform, then the portable ones. Until December
  24 the platform families ran first even when their verdicts were a few hours
  old. Only machines of that platform can run those, and a train often cuts a
  sweep short after a few minutes, which large portable families with new checks
  used to fill.
- The cheapest families that have waited more than half the bound run before the
  one that has waited longest, as long as they cost at most half of all the
  overdue work together, or two CPU-hours where that is more. They seldom delay
  that family twice, because a family that ran is not overdue again for half the
  bound, and a train that ends the sweep no longer leaves them unrun. On
  December 30, 2026 the sweeps of three machines ran `oracle` (139,532 checks)
  and `client-interface` (452,566) until trains ended them.
  `client-corpus-coverage` (43 checks), `client-test` (1,903) and `rust`
  (10,211) had waited an hour or two less, never had a turn, and all five
  families went over 24 hours without a verdict. The share was a tenth until
  that evening, and two smaller families used it up. `rust`, which owed 6,700
  CPU seconds, then still waited behind `oracle` and `client-interface`, which
  owed 26,000, more than a sweep between two trains can run.
- A sweep orders the families by upkeep's hourly measure, and reads the hub's
  check record of a family, and its costs, only when the family's turn comes.
  The record orders the family's batches, so a family with one batch needs none.
  Records are read before the first check runs only for families that upkeep has
  not measured and, when several families have waited more than half the bound,
  for those, whose costs the rule above needs. A read stops at its next page
  when a train needs the machine. Until December 30, 2026 a sweep read the
  record of every family before it ran a check. On multivac that day the record
  of `script`, with 1,419,499 checks, took 863 and 874 seconds in two sweeps,
  and a train ended the first with 313,486 checks still owed. `client-test` and
  four other families went over 24 hours without a verdict.
- It runs in the `tip` class on the cores train verification leaves free. Before
  each family and batch, once its listing is made, and each minute while a batch
  runs, it asks the hub whether a train needs its platform: a new cut, a
  generation it has not passed, or a promotion or reconciliation. If one does,
  the sweep stops there, a running batch at its next check, and the tip loop
  starts the train's round at once. A sweep that has run its checks asks once
  more before it searches for the culprits of its failures. The round's record
  and log line name the train, what it needed (a cut, this platform's verdicts,
  a recovery or portable checks) and how many selected checks are still owed. On
  December 28, 2026 a worker stopped train 55's sweep by hand within about a
  minute of the nomination that resumed the train, and no round record said
  whether or why a sweep had yielded. The next sweep at the same `master` runs
  only the checks still without a verdict. A verifier that swept a `master` to
  the end does not sweep it again until `master` moves.
- A sweep keeps one landing tree until it ends. When the replay of a landing
  waits for a landing tree, the sweep stops its listing, builds and batches at
  once and ends, and none starts while a replay waits. The next round sweeps the
  same `master` again for the checks still without a verdict. On December 23,
  2026 a round held one of a machine's two landing trees for over two hours
  while four finished landings waited for the other. Until December 28 the sweep
  finished the batches under way first, and landings on one machine waited 261
  minutes for a tree in a day. A round that verifies a train keeps its tree,
  because the train waits for it.
- A sweep that gave up its tree also ends without searching for the culprits of
  the failures it found. The next sweep reads them from the result cache and
  searches then. Until December 30, 2026 the sweep asked again whether a replay
  waited, and the tree it had just freed had ended that wait. That evening a
  sweep on jarvis gave up its tree at 7:27 PM Pacific, then rebuilt the client
  for over 15 minutes to search for one culprit, with about 667,000 checks owed
  at its start.
- A sweep first looks for a landing tree that leaves another one free. After 5
  minutes it takes the last free tree, or stops an idle audit that holds one,
  unless a replay waits for a tree. It takes no tree from a landing, and it
  gives its own up as above. Until December 30, 2026 a sweep never took the last
  tree, though an idle audit could. On multivac, which has two, one landing used
  a tree for most of 75 minutes that day while idle audits held the other in
  turn. Between 2:31 and 4:12 PM Pacific six sweeps each waited 15 minutes for a
  tree and ran nothing, and `client-test` and four other families went over 24
  hours without a verdict.
- A machine that lacks a family's listing copies it from the hub before it makes
  one. The hub sends the reply as a zstd frame to a reader that asks for one
  (`zstd` in `POST /listings/lookup`). A listing request may take 5 minutes, its
  retries included, while the connection and the start of the reply keep the
  ordinary 30 seconds. A listing that cannot be read leaves the others of the
  same lookup in place, and the round's log names it and says why. Until
  December 30, 2026 each try had 30 seconds in all, and one failure discarded
  every listing of the lookup. That evening one part of the `oracle` listing, 27
  MB of uncompressed JSON, took 42 to 76 seconds to reach multivac. Its sweep
  could not copy the listing that jarvis had made, nor the 8 KB one of
  `client-completion`, and spent 33 and 22 minutes making the two again. It then
  gave its landing tree to a waiting replay after 65 minutes with no check run,
  and `oracle` was over 24 hours without a verdict.
- Before it builds a product to list a family again, a sweep looks at the
  family's newest listing, which may already hold every check it names. It
  compares the two as sets. Until December 30, 2026 it searched the listing once
  for each name, which for the 450,000 checks of `client-interface` that a sweep
  can owe is over 100 billion comparisons. That evening a sweep on cygnus used
  one core for 20 minutes after it reached a large family, until the daemon
  ended the round because it made no progress. `oracle` and four other families
  were over 24 hours without a verdict at the time.
- After it lists a family, a round asks the hub which of its checks are switched
  off or not reused (`GET /checks/stats?not_on=1`), and a family for which that
  read fails is left out of the round. A sweep's log names each family it left
  out and why. Until December 30, 2026 the round read the state of every check,
  32,768 to a page. For the 498,000 checks of `client-interface` that is 16
  pages, and that evening a page took 15 to 26 seconds on multivac, where a
  request may take 30, so one slower page drops the family. A sweep there had
  left the family out at 6:33 PM Pacific and its log gave no reason, while the
  family had gone over 24 hours without a verdict. Three of its checks were
  switched off.
- A tip round lists before `master` moves and runs its checks with the commands
  that listing resolved, though a run after the move is recorded in the
  `tipafter` stage. A family whose `list` or `run` names `{stage}` keys its
  results by that command, so a run that resolved another stage's command would
  store every result at a key the sweep never asked for, and never finish.
- A confirmed failure in one batch of a tip round or sweep never raises the
  family's stop flag. The flag exists only so an external cancellation (another
  family failing before `master` moves, a lost train lease, or a train
  preempting a sweep) can stop the remaining batches. Until December 19,
  `Checks::execute` raised any stop flag it was given on a confirmed failure as
  landing gates do, so a single failing `oracle` check in batch 2 stopped the
  sweep from running batches 3 through 5 (4,059 checks) at the shipped `master`.
- A failure files a regression ticket through the ordinary regression path. The
  culprit search covers the commits between the last `master` the platform swept
  to the end and the failing one, or, before its first complete sweep, the base
  of the train that shipped it. With neither, the ticket is filed without a
  search. A failure found by a sweep that a train interrupted is filed by the
  next sweep, which reads it from the result cache. The sweep never holds,
  defers or reverts a train, and later trains defer the failing check until one
  carries its fix.
- A `[train] helpers` machine that is not a canonical host sweeps the portable
  checks at `master` (those whose result key names no platform) and the checks
  keyed to its own platform, whenever the hub has no train batch for it, and
  stops before its next batch once one is free. It leaves `machine_relative`
  checks to the canonical host. Until December 22 it swept portable checks
  alone. That day jarvis verified trains almost without a break and swept for
  under 30 minutes, so `client-platform-test`, which is keyed to macOS, went
  over 24 hours without a verdict while multivac swept for hours. On December 17
  train 6 was cut 52 seconds after train 5 promoted. The macOS host spent all of
  its time verifying trains and never swept, while the helpers had nothing to
  run. Every machine cuts the same batches and claims each one from the hub
  before it runs it, so the canonical host and the helpers split a sweep without
  running a batch twice. A helper runs the families its `families` list names,
  as it does for a train's portable batches, and files failures as the canonical
  host does. It ignores its `tip_families`, which in ordinary tip rounds leaves
  portable families to the Macs: until December 18 that list kept cygnus from
  sweeping `client-interface` and `script`.
- A canonical host that is also a helper (each canonical host is, once
  `[train] helpers` is set) sweeps the portable checks of its `families` as well
  as its own platform's, claiming their batches the same way. Trains give every
  portable family to the macOS host, so cygnus, the canonical Linux host, swept
  none of them, and `script` went 60 hours without a verdict at `master` while
  cygnus was idle and the macOS host verified trains. The sweep marks those
  checks runnable on the host, because its listing marks a portable check
  runnable only on the family's owner and the sweep cuts batches from runnable
  checks alone. Until December 18, cygnus's sweeps set out to run about 285,000
  portable checks at `master`, cut no batch, and ran nothing. When the hub has
  already evicted the canonical owner's kept listing of a portable family, a
  helper on another platform lists that family locally instead of dropping its
  checks from the sweep: until December 25, three newer macOS listings of
  `client-interface` or `oracle` evicted `master`'s listing and left cygnus
  sweeping neither family. On December 30, 2026 the same thing came back for a
  few hours: a sweep had begun to pass the families it leaves to its next round
  along with its filter, and the fallback did not recognize that filter. The
  first sweep of a new `master` on cygnus then left out `client-test`, `rust`,
  `oracle` and `pytest` without a word, and all but `pytest` were already over
  24 hours without a verdict. A sweep now names in its log each family it could
  not list.
- A sweep claims its batches with `/tips/claim`, outside any train lease. The
  hub refuses such a claim only at the head of a train that is being prepared,
  verified or repaired, whose batches go through the verifier lease. Until
  December 17 it refused every claim while the train policy was on, so each
  sweep listed and built at `master` for most of an hour and then ran no check:
  the `script` family went 55 hours without a verdict at `master`.
- A sweep counts `master` as swept only when each check it set out to run either
  ran or was left to a machine that holds or answered its batch. Otherwise the
  next round sweeps `master` again. Multivac's refused sweep on December 17
  still counted `master` as swept, so it did not sweep that `master` again after
  the hub was fixed, and `client-interface` stayed without a verdict until
  `master` moved.
- A family that declares `list_cpu_seconds` and `gate_list_paths` is listed
  whole once in 12 hours, by the sweeps of a canonical verifier. Every other
  sweep, and every sweep of a helper, lists only the files edited since the last
  `master` it swept, and nothing when there are none. A listing kept for the
  exact inputs of `master` costs nothing and is always used whole. A check that
  a partial listing leaves out keeps its last verdict, and nothing takes it for
  passed, missing or deleted. The sweep does not count `master` as swept for the
  family. The canonical verifier's sweep is due again at the same `master` once
  the whole listing is 12 hours old, and a failure is searched for from the last
  `master` swept whole for the family. The verifier keeps the commit and time of
  each whole listing in its saved state.
- A sweep runs no check until every family it covers is listed. So when another
  family that the machine sweeps has waited longer for a verdict than such a
  costly family, and more than half the bound below, the sweep lists and runs
  everything but the costly family. The next round at the same `master` lists
  it. A costly family has waited at least since its last whole listing on that
  machine, because the hub measures it over the few checks a train listed. On
  December 30, 2026, between 7:30 AM and 12:00 PM Pacific, the listings of
  `script` took most of the sweeps on three machines, 78 of the 86 minutes of
  one on cygnus. Trains ended those sweeps before they ran a `client-interface`
  check, and that family went over 24 hours without a verdict.
- A sweep that makes such a whole listing finishes at the `master` it began
  with. The adapter of `script` keeps the plays of each card by the hash of the
  program, so a listing that was stopped goes on where it ended only at the same
  commit. When a train stops the sweep, the verifier's later sweeps go on at
  that `master`, in a new process too, until one has finished. They do so for at
  most 12 hours after the listing began, and then the next sweep starts at the
  newest `master`. While the family is listed, the sweep stops for a train that
  must be cut, verified or recovered on this machine, but not for a portable
  batch, which another machine runs.
- A sweep does not go back to that earlier `master` while another family has
  waited longer for a verdict, as described above. It first sweeps the newest
  `master` without the costly family, and the round after that goes back and
  finishes the listing. Until December 30, 2026 it went back at once and then
  left the listing out there too, so nothing released it from the old commit.
  That afternoon cygnus swept a `master` that a train had already replaced in
  three rounds in a row. One of them built for 23 minutes and ran 37 checks,
  while `client-autoplay` went over 24 hours without a verdict.
- On December 28, 2026, between 11:30 AM and 1:25 PM Pacific, trains stopped
  four whole listings of `script`, which had used 8.4 CPU-hours. One on jarvis
  stopped for a verification. Of three on cygnus, one stopped while `staging`
  did not yet contain a new `master`, and two for portable batches. `master` had
  moved between the first two on cygnus, so the second started again with the
  first card. The two after it were at one `master`, and the sweep that followed
  them finished the listing in under 3 minutes.
- The rounds of a train list such a family for the files the train edits,
  together with the groups (`list_groups`) of the train's witnesses and of open
  regressions. A witness that its group no longer names is dropped as deleted.
  When the groups cannot be listed, the round waits for the family. It also
  lists the groups of the checks that failed earlier in the train. However old
  the last whole listing is, no check of a budgeted train waits for a new one.
  Only full validation lists the family whole before a train ships.
- Trains that run back to back leave no time for a sweep. So when this
  verifier's sweeps have not listed the family whole for 18 hours, a train's
  first generation does so at its head, once its round has passed and posted its
  evidence. The listing stops when the train needs the machine, and it is not
  started while the sweep has a whole listing to finish. A generation that a
  repair, a revert or an undo started makes none. The sweep after the train uses
  the listing.
- Until December 28, 2026 the round of any generation made the listing before it
  ran its checks. The third generation of train 58, which a repair started at
  1:51 PM Pacific, came 18.4 hours after the last whole listing. Its round
  played 26,702 cards for 37 minutes, then ran 128 checks, and ended 5 minutes
  after the train's deadline.
- A whole listing spares the trains on that machine another one for 3 hours,
  whichever round made it. Its time comes from the machine's store of listings,
  which holds it as soon as the family is listed, so it counts after the daemon
  restarts and when the round that made it was stopped. It does not count for
  the sweeps, which still run the checks that the train deferred. On December
  25, 2026, train 46 listed every card for 18.3 minutes and 10,340 CPU seconds,
  17 minutes after another round had done so, because only a sweep's listing
  counted.
- A narrowed listing serves later rounds on the same machine too, while the
  files and groups it was made for and everything the listing reads are the
  same. Each round is a process of its own, and such a listing used to be kept
  only in the memory of the process that made it. So every generation of a train
  built the program and listed the edited cards again, even after a repair of a
  file that the family does not read. The stored copy never counts as the
  family's whole listing and is not sent to the hub. A repair of an edited card,
  or a new check that the round must name, still lists them again.
- In the 24 hours to 2:40 PM Pacific on December 24, 2026, tip verification
  played every card about once an hour to list `script`, which took 22.5
  CPU-hours. Listing it whole once in 6 hours in each verifier's sweeps did not
  lower that: in the 24 hours to 6:30 PM Pacific on December 25 the family took
  50.9 CPU-hours. Each generation of a train still listed every card on jarvis.
  Multivac's sweeps did too, and those that reached the 40-minute hang limit
  recorded nothing, so the next sweep started again. There were also half again
  as many cards as two days before.
- The scheduled native families, nightly matrices, fuzzing and audits keep their
  own schedules.

No check should go more than a day without a verdict at some `master`. Once an
hour upkeep measures it over the checks the newest promoted train listed at its
head: every key its last generation required or deferred. A family that the
train listed only in part is measured over that part. A check with a stored
result at its exact key there has a verdict at that `master`, dated from the
later of the result and the promotion. A check without one is dated from the
later of its verdict at an earlier retained promoted train (where its exact key
had a stored result) and its newest result at any input hash. If a check was
absent from the previous promotion on that platform, its wait starts when the
check returns. On December 21, both checks for a generated scenario appeared
over a day late just 27 minutes after they returned. The cache still held their
December 19 results. Upkeep remembers when each such wait began until a newer
result arrives, even after the previous listing is pruned. The hub keeps the
listings of only the two newest promoted trains, so no check is dated before its
family's oldest verdict in the previous measurement, which every check of the
family had met. Until December 25 a check whose inputs changed in the older of
the two, and that no sweep had run since, was dated from its last run instead.
`pytest` then showed 24.6 hours for a wait of 9, and upkeep filed a ticket. A
check whose cached results were all pruned is not counted. For each family the
figure names the check with the oldest verdict. `GET /fleet` carries it as
`train.verdict_ages`, `ignite fleet` and `ignite train show` print the families
past 24 hours (or the oldest family when none is), and the Trains page lists
every family with its state. Upkeep files one P1 ticket for each family past 24
hours, naming its oldest check, and closes it once the family's oldest verdict
is within the bound again. A ticket that a worker closed stays closed for 8
hours, which gives the fix time to reach the verifiers and a sweep time to run,
and reopens if the family is still past the bound then. Until December 30, 2026
it reopened as soon as the measurement named another check, even one with the
same wait: that day the `client-autoplay` ticket came back 7 minutes after its
fix landed. Before December 17 the figure counted every check that was on. That
included names `master` no longer lists, such as renamed tests, nightly families
that no train lists, and checks whose results `master` reused from days earlier.
As a result it showed 17 families over a day, up to 72 hours, while every listed
check had a verdict within 19 hours.

### Repairs, deferral and reverts

A failure files a P0 ticket bound to the train ID and current head. A verifier
posts a failure to the hub, in a part of its evidence, as soon as the batch that
ran the check ends, without waiting for the next five-minute post or for its
round to end, and upkeep files the repair ticket from it at once. With
`repair_after_verdicts = true`, a train holds one open repair ticket, which owns
every failure: each later failure joins it, from any check family, whether or
not the ticket is claimed and whether or not a landing is confirmed to have
caused it. The ticket lists each confirmed landing with the checks it broke. The
hub accepts one repair per generation, so a second ticket's work would be lost.
On train 31 a second ticket was filed because the first was claimed. Both
workers repaired the whole train, and the second one's repair was refused after
it had held its ticket for 2 hours. With the setting off, a later failure from a
different check family opens a second provisional ticket once the first is
claimed. A train then holds at most two: later failures reuse an open
provisional ticket for the same check family first, then an unclaimed one, and
otherwise join the earliest. When failures join a claimed provisional ticket,
its worker gets one message that names all the checks one upkeep pass added.
With the setting off, a failure with a confirmed landing gets that landing's own
ticket. Until 2026-12-24 it did so under either setting. Release train 35 then
had ten repair tickets, and six repairs landed one at a time between 4:41 and
5:41 AM Pacific, each with a generation of its own. When the train excludes a
landing, the shared ticket loses the checks that landing broke, its worker is
told, and it closes only if it has no other failure. Each failing check keeps
one owner through repeat sightings, repairs and recuts, and its closed ticket is
reopened if it fails again, unless the train's one provisional ticket is already
open. With the setting off, confirmed attribution reassigns only the attributed
check from whichever provisional ticket held it. On train 7 a check failed at
3:09 PM, its round posted the failure only at about 3:48 PM, and the ticket was
filed only at the train's 3:58 PM deadline. A failed build check is still left
to the round's report. With `repair_after_verdicts = true`, the hub waits until
every canonical verifier of the generation has reported a verdict for every
obligation before it accepts the repair: until then it refuses a repair append
and an attribution report, and the train stays verifying, and repair appends
remain serialized one per generation. The ticket tells its worker to land again
once the train is repairing, or to release the ticket until the train's
deadline. On train 3 a repair of the first Rust failure moved the first
generation to repairing with 4,183 of its 4,191 Rust checks never run, and two
more Rust failures then cost a repair and a full re-verification each. A failed
build check is still repaired at once, and a verifier that is unavailable is
still filed at once, since the generation cannot settle without it. A check
whose own command left it without a verdict after its retries (it reported
nothing, hung, could not run, or a build it needs failed) is listed in the
evidence's `incomplete` and counts as answered for this wait, though never for
promotion. The repair ticket names a few such checks of each family below the
failures, and says that a fix already on `staging` still has to be applied to
the train. On December 16 train 3's own copy of the XMage harness did not
compile, so 12,527 checks had no verdict in every generation. The tickets filed
for those incomplete checks were closed because staging already had the fix, and
the train waited six hours for its escalation. Under the wait for every verdict,
such a generation would never have been repaired at all. A release repair starts
from the train's base, passes the gate described below, rebases and checks again
on contention, and can only append to its own train, and a sealed or later train
refuses it.

The gate of a repair leaves to the train's next generation whatever that
generation proves anyway. `ignite check` and `ignite land` run these checks for
the ticket of a repair:

- The builds and lints of the always set, and every family with a check whose
  own file the change edits, judged as an ordinary gate judges them. A family in
  the always set that is neither a build nor a lint, because it runs what the
  workspace compiles, is left to the generation.
- By name, beside those: the checks that failed on the train and belong to this
  ticket or to a closed one, and what the next generation forces, which is its
  displaced catches (until the train's deadline), its protected checks and its
  other build checks. A displaced catch of a family that runs after `master`
  moves is left out, because no generation runs it either.

The named checks are listed with the commands and inputs that a train uses, so
the next generation finds their results under the same keys and does not run
them again. An ordinary gate resolves `{stage}` to another word, so a train
cannot use its results for a family whose commands name the stage. The gate
prints the families it left in its `train` line. The next generation runs their
checks as it would for any commit: what it forces or selects runs before
`master` moves, and what it defers runs in the sweep after that. A recent
product catch that the gate left out is recorded as a displaced catch, so the
generation forces it. On December 23 the gate of train 31's repair ran every
client test and none of the checks that had failed on the train, so the next
generation ran seven of those.

The named checks start as soon as the lints that build nothing have passed, and
the builds of both parts run at once, within the cores the train is given. A
family that needs a compiled product to be listed is listed on its own, so a
slow listing holds up only its own checks. A fault in the gate's own part starts
no further named check, but a build that has started runs to its end. A result,
a listing or a build output whose inputs the repair did not change is used
again. Results of checks that run on any platform, and listings, come from every
machine through the hub. Results of checks that differ by platform, and Cargo's
build outputs, are of use only on the machine that made them or one with the
same system. So the hub offers a repair first to a machine that verifies the
train: another machine leaves it for 1 minute, or for 10 minutes while the
verifier is busy, unless the verifier is less than half as fast. On December 23
jarvis verified trains 32 and 33. The gate of train 32's repair ran on jarvis
and took 11 minutes. The gate of train 33's repair ran on cygnus and took 63: it
listed `oracle` for 16 minutes with nothing beside it, and only then started
client builds of 10 and 17 minutes that jarvis had already made.

The repair ticket and the brief that `ignite start` prints for it tell the
worker to run only the checks that hold the train by hand
(`ignite test <names>`) and then `ignite land`, because the gate runs the builds
and lints on the repaired commit anyway. The worker of train 32's repair had
fixed its checks by 9:18 AM Pacific on December 23, then ran every lint, format
and source family by hand until 9:41 AM, and only then began to land.

When a train ships, upkeep closes a repair ticket that is still open only if
each of its checks has a pass at the shipped head or on a later landing on
`staging`, or is switched off. It turns any other ticket into an ordinary
`staging` ticket, so that finished work is not lost: the ticket keeps its ID,
saved branch, comments and evidence, stays at P0, and loses its train labels and
any `--hold-until train` hold. A comment says that the fix now belongs on
`staging`, and a worker who still holds the ticket is told. On December 22 a
finished repair waited for train 27 to accept it, the train shipped first, and
upkeep closed the ticket. Another worker then spent 73 minutes on the same
failure on train 28.

After a repair lands on the train, the order is:

1. Each platform verifies the repaired head first. The hub offers a platform
   that still needs to verify it both that work and the copy of the repair for
   `staging`, and the platform takes the verification.
2. A canonical host with nothing to verify there, because it has finished, is
   waiting to retry, or is outside the roster, gates the copy meanwhile. A
   machine runs one round at a time, so the copy uses only cores that no round
   of the train wants. If the push of a copy has begun, a host first finds out
   whether it arrived.
3. The copy's gate runs to its end although `staging` moves meanwhile. If the
   tip moved and the gate failed or took more than 4 minutes, the copy is
   replayed and gated again without the `staging` lease, at most three times in
   all. It then waits for the lease ahead of every queued landing, for at most
   15 minutes. If the tip is still the one it was gated on, it is pushed.
   Otherwise it is replayed and gated once more while it holds the lease, for at
   most 15 minutes, and then pushed. Each gate after the first runs only the
   check families whose inputs the commits landed since the last passing gate
   changed, and takes the other verdicts from that gate, as a landing's later
   pass does. All of them run in one landing tree, so each builds on what the
   one before it built. A replay that changes other files than the gated one did
   is gated whole.
4. When the train needs that machine, such as for a newer repair, the copy ends
   its gate or its wait, gives back the lease if it holds it, and is tried again
   later. The repair gets an adaptation ticket only for a conflict that
   `staging` has no other fix for, a failed gate, a check that cannot run, or
   two rounds in a row in which the wait or the gate under the lease ran out of
   time.
5. The train is promoted only when every platform has passed and each repair is
   on `staging` or has an adaptation ticket.

Until 2026-12-23 the copy came first. Release train 32 took a repair at 10:11 AM
Pacific, and its only verifier gated copies of it until about 10:35 AM, so the
repaired head had no verdict for 24 minutes. Until the same evening the copy
asked for the lease once and got a ticket after losing two races to landings. A
ticket of train 33 was still open 92 minutes after it was filed, although its
patch applied and its gate passed, and the next train could not be cut.

Until 2026-12-24 the copy's first gate ended as soon as `staging` moved, which
happens every few minutes, so the gate under the lease was a whole one. That
morning three such gates for train 35's repairs each held the lease for about 15
minutes, and no landing finished meanwhile.

The hub queues each train fix for a gated cherry-pick onto current `staging`,
once per source commit. It first proves whether an equivalent fix already
exists. On a conflict, the verifier runs the checks that the repair fixed at the
`staging` tip. If they all pass and `staging` has every file that the repair
changed, the repair counts as already there. This takes at most 15 minutes,
holds no lease, and ends when the train needs the machine. Otherwise the
conflict becomes a durable P0 adaptation ticket, which names the checks that do
not pass on `staging`, and shipment does not wait for it. Until 2026-12-24 every
conflict became a ticket, and train 35's was closed with nothing changed because
`staging` had another fix of the same tests. The train's join with `staging`
does not wait for it either, and the next train owes it (see
[Adaptations that the next train owes](#adaptations-that-the-next-train-owes)).
So the ticket has allocation 1000, counts as work that holds `master` back, and
may use the build slot reserved for such work. The machine that holds the
author's transcript is only a preference in its metadata, with no `machine:`
label (see
[Work that holds master back goes to the fastest machine](#work-that-holds-master-back-goes-to-the-fastest-machine)).
Until 2026-12-24 the ticket had that label and allocation 300, and three of them
waited 43 to 60 minutes for a worker. It needs `fleet`, because a cloud session
cannot ask the hub what the adaptation's gate must run, and its landing would
skip the checks that the repair fixed. The gate of an adaptation is the gate of
a repair, with the checks that cover the conflicted files in place of the
displaced catches: the tests of the packages that hold those files, the checks
named after them, and up to 200 checks of each family that name one of them as
an input. The next train verifies the rest. An adaptation filed because the copy
ran out of time has no conflicted files to cover. One filed because the replay
failed its gate passes the ordinary gate, since the fault can be in any check.

The verifier searches for the culprits of each check family on its own: build
checks first, then the family with the fewest landings that could have broken
it. A machine with more than two landing trees searches two families at once,
and the second search never takes the last free landing tree. Any other machine
searches one family after another. On December 23 the search of release train 34
probed for the 14 failures of one family until the window ended, and never for
the 7 of the other. The verifier gives the whole search three hours, and reports
each culprit to the hub as soon as it is confirmed. Within a family it follows
the half of the landings with the most failures to its culprit before it starts
on the other half. When the repair window ends, the search ends with it: the
probes under way are cancelled within seconds, and every culprit confirmed so
far is reverted with one commit, even if a repair is in progress, because each
new head costs the train another verification. If their checks don't all pass
with that commit, it reverts the first culprit whose own revert passes. If no
culprit is confirmed, nothing is reverted, and the hub does not offer the search
again for that generation: the failures belong to upkeep and the repair ticket.
Two searches run after the window. A generation that no round has searched is
searched until its first culprit is confirmed, and a failure with a culprit
already on record is searched again so that its landing can be reverted. A
culprit that is reverted at once, as in these two searches or for a broken
build, cancels the other family's probe first. A broken build is searched
whatever the window says. Any search is also cancelled as soon as the hub moves
the train to another generation or head. Release train 34 failed 21 checks at
9:00 PM on December 23. Its search had no culprit when the window ended at 9:30
PM and went on for more than 15 minutes, because the end of the window stopped
only a search that had confirmed one. A probe may take the last free landing
tree, or one that idle work holds, at once: each probe of that search took 8 to
12 minutes, 5 of them waiting until it was allowed to. Each reverted landing
stays with the ticket that owns its own failure. Until 2026-12-23 one search
covered every failure together and reported only at its end. A repair ended the
searches of trains 27 to 30 and 32 before then, so those trains recorded no
culprit and reverted nothing, although each repair but train 27's took longer
than the 30-minute window.

That search cannot start until the canonical host's round is over, so a machine
that takes portable batches begins it earlier. When no batch is free and the hub
has failures from the round still under way, the machine searches for their
culprits. Each helper starts with a different family, and gives way before its
next probe when a batch is free or the train moves. It reports no culprit. Its
listings and results are stored at the hub, and the canonical host's search,
which visits the same commits, reads the stored passes and failures there
instead of building those commits again. The canonical host still confirms each
culprit with fresh runs of its own, so no landing is reverted on a helper's
word. The first check of train 31 failed at 1:22 AM on December 23, and its
search could not start until 3:19 AM. On train 32 the wait was 54 minutes.

A repair ticket and the `reverted` guide tell the worker what to do when the
product is right and only a test is wrong: delete the test if it protects
nothing a player or caller would notice, or redesign it, before considering a
new expected value.

When the machine that holds a repair stops reporting, the hub releases the
ticket after `repair_silent_minutes` without a heartbeat, provided that the
ticket's pins, operating system, check families and needs let the cloud or
another machine that is reporting take it. A repair that only the silent machine
can take is released after 2 hours, like any other ticket. The comment names the
machine, when it last reported and where any saved work is. If the machine was
only off the network, its worker gets the ticket back when nobody took it
meanwhile. Otherwise its work is saved and the worker ends, and the hub refuses
its repair, because it accepts one only from the session that holds the ticket.
On December 23, 2026 cygnus went silent at 8:05 AM Pacific with the repair of
train 32, and the hub released it only at 8:36 AM, without telling cygnus when
it came back a minute later.

A confirmed broken build is reverted at once. Otherwise the repair window starts
at the first confirmed failure, or with `repair_after_verdicts` when the
generation has every verdict or the train is past its deadline, whichever comes
first, and later failures or retries never reset it. When `defer_after_minutes`
ends, the hub defers each unresolved landing group that caused a failure and the
groups that depend on it. It undoes them in reverse order, verifies the result,
and never guesses a culprit or reverts for an infrastructure failure. A blocker
that is unsafe or has no owner escalates at once.

With `switch_off_unattributed = true`, upkeep then applies the candidate rule
("Candidates, budgets and recovery") to each failing check that no landing could
be attributed to, which a repair ticket titled "needs a repair for checks
without a confirmed landing" owns:

- A check with no product catch in its record is switched off with the actor
  `train`, and the switch is written to the train's journal. A train switches a
  check off to ship, not because the check is worthless, so the weekly deletion
  batch does not propose it. Instead upkeep puts it at once on its family's
  triage ticket (see "Switched-off checks have one owner" below), with a comment
  that names the train, the failing result and the notes of the repair ticket.
  Once every failure at the head is switched off, the train starts a new
  generation on the same head. Its verifiers list the head without those checks,
  passes come back from the results cache, and the train ships without them.
  Each verification lease names the checks switched off for the train, and the
  verifiers leave them out whatever their switch now says: a landing on
  `staging` whose gate passes such a check switches it back on, but the train
  does not carry that landing. Upkeep treats such a check as settled for the
  rest of the train too: it neither switches it off again nor files another
  triage ticket for it, even while the generation that failed it is still held
  by another check. On train 8 two held checks kept generation 1 from being
  recut, and upkeep switched the same three `pytest` checks off four times in an
  hour, once after each fix landed on `staging` and switched them back on. If a
  check the train switched off fails again in a later generation, the verifier
  ignored the lease, and every new generation would fail it again, so upkeep
  escalates the train at once as an Ignite fault.
- A check with a product catch, one in `[rules] protected` or a build check
  keeps holding the train. Its failure already has an open repair ticket, so
  upkeep files no other ticket: it comments once on the repair ticket that the
  check stays on and holds the train until the ticket repairs it or someone
  switches the check off, and once more past the deadline (see
  [The deadline](#the-deadline)). A separate escalation for these checks used to
  duplicate the repair ticket: on trains 4 and 7 its worker only waited for the
  repair ticket's fixes and closed it with nothing landed. The six-hour
  escalation still covers a train with no open repair ticket.
- A failing check that is already switched off, by hand or by a candidate, gets
  a train switch-off record too, and its switch is left as it is. Without the
  record the next generation listed it again: on train 5 a client test that was
  already off failed a generation again, until the incident commander switched
  it back on so that upkeep could switch it off for the train.

`ignite flaky off` on a check that the active train lists in any generation
records a train switch-off for it as well, so the next generation leaves it out
even when the train would force it as an earlier failure or a displaced witness.
On train 5 two checks switched off by hand still ran and failed in generation 2.

Past the deadline, upkeep does not wait for the window to end, and the hub
refuses a repair that would rerun most of the generation (see
[The deadline](#the-deadline)).

The hub tries the matching revert on `staging` on its own, through the gate. If
that is unsafe, the change stays on `staging` and a P0 ticket fixes it there.
The train does not wait for this revert. Each platform verifies the reverted
head first, and searches for the culprits of a new failure first. A platform
with neither to do tries the revert on `staging`, and stops it as soon as the
train needs the machine. The train ships only once `staging` has reverted the
change or retained it. Until 2026-12-23 the revert came first: the only verifier
of release train 34 spent 30 minutes on one before it verified the new head.

Once the repair window has ended, a platform that still owes a search also runs
it before it copies a repair to `staging`. The train cannot undo a landing until
a search names it. On December 24 the macOS round of release train 35 ended at
5:48 AM Pacific with three failures, after the window, and the verifier was
first offered a repair's copy, so nothing was undone until upkeep recut the
train at 6:10 AM.

Each deferral stores the original commits, the ticket and acceptance IDs, the
dependent group, the evidence, the disposition on each branch (pending,
retained, removed, applied, equivalent, adaptation or intentional difference)
and an owner. A removed change reopens its ticket with the saved work; a
retained one needs a repair in place.

A deferred change returns only when a verified replacement or repair is present.
Every later train applies the recorded exclusions again, and a train whose
exclusion cannot be applied waits for a safe resolution. A passing boundary
never restores deferred work.

Before a verifier pushes an exclusion, it runs the build checks that the
exclusion affects and the checks in `[revert] preflight_checks` on the result. A
check that also fails at the head the exclusion started from does not block it.
The exclusion did not cause that failure, and the train's own verification
reports it and files its repair. On December 29, 2026 a lint failure in the cut
of release train 65 blocked each of its attempts to exclude a landing, so the
train ran no checks and nobody was given the repair.

An exclusion cannot be applied when later work changed the same lines, because
its inverse patch then conflicts, or when a check passes at the train's head and
fails after the exclusion, because later work needs the landing. The verifier
does not try again at that head. Before the hub holds the train for that, it
asks for the deferred landing's original failing checks at the train's head, on
each platform where they failed. The verifiers run them without using a stored
result. If they all pass, the hub writes that to the train's journal and the
train goes on. The entry does not name the landing that fixed the failure,
because finding it would take a search. The exclusion lifts once every canonical
verifier passes the same checks with the rest of the train. A landing that was
undone only because it depends on another shares that landing's failure, and
follows its result. If a check fails or cannot run, or a platform does not begin
within 30 minutes, the hub holds the train and puts the results in the owner's
ticket. On December 29, 2026 release train 63 was held for 3 hours 37 minutes by
a failure that its own cut had already fixed, because nothing ran the check.

### Promotion and reconciliation

`master` moves by fast-forward from the recorded base to the exact verified
head, and the hub records the promotion once. Before the next cut it joins
`staging` as first parent and the shipped `master` as second parent when
ancestry is missing, after accounting for every train-only commit. The join is
gated against current `staging`, and its gate ends if `staging` moves. The join
then waits for the `staging` lease ahead of every queued landing, and if the tip
moved it gates again while it holds the lease, for at most 15 minutes, so no
landing can move the tip a second time. The copy of a repair takes the lease the
same way, but `staging` moving does not end its gate (see step 3 above, under
what happens after a repair lands). Before this, landings moved `staging` during
each gate of train 32's join on December 23, 2026. A conflict gets a P0 owner
and does not undo the shipment. No published branch is rewritten. A pending
adaptation does not hold the join, and passes to the next train (see below). The
ledger credits delivery from the exclusions recorded with the observed
promotion. A deferred change keeps its original receipt and earns credit once,
when its verified replacement reaches `master`. A reconciliation merge is never
counted as product work.

The hub records when each step of the join began, in `train_join_steps`: merging
and waiting for a build tree, the gate, the wait for the `staging` lease, and
the push. It also records when it holds the join itself, because an adaptation
ticket was closed and its landing is not in the history of `staging`.
`ignite train show` and the train's page print each step in the journal with how
long it took.

### Adaptations that the next train owes

No train is cut while another is reconciling. Until 2026-12-24 a train stayed
there until the adaptation of each of its repairs had landed on `staging`, which
took a median of 44 minutes and, for train 33, 226 minutes.

The hub now offers the join at once when only open adaptation tickets are left.
Until December 28, 2026 it first waited 20 minutes for them. Of the 13 trains
from 37 to 56 that had one open, 11 waited all that time for nothing, and no
train could be cut meanwhile. An adaptation that lands soon after the next cut
still reaches that train, as described below. The join keeps `staging`'s own
side of every file, and its commit message names each ticket and the repair it
adapts. The train completes, and the next cut follows the ordinary rules. An
adaptation ticket that was closed without a landing still holds the join until
`ignite train nominate` names the landing that replaced it.

At the next cut the hub looks at each adaptation that completed trains left
open. One whose landing is in the cut is settled, and nothing is owed. The train
owes each of the others, and its record names the repair, the ticket and the
checks that the repair fixed. `master` already has that repair, so:

- The checks that the repair fixed are required on every train that lacks it.
  Verifiers cannot defer them after the deadline. Upkeep cannot switch them off
  to release the train or blame a landing in the cut for a missing repair.
- If a check fails, upkeep files a repair against the pinned train head. An
  earlier staging receipt can supply the fix before that work starts. A later
  receipt cannot move the head under the repair.
- A train can promote once its own checks and the other promotion requirements
  pass. An open staging ticket stays responsible for integrating the original
  repair. A train repair limited to those inherited failures does not start a
  second staging copy. A repair of unrelated failures still propagates.

A successful staging replay starts another generation if it changes the head. A
conflicting replay leaves the train to repair the failed checks directly. Only
an actual staging receipt settles the earlier obligation. Until then, later cuts
inherit the same checks. If the ticket is closed without a landing, nominate the
landing that replaced it.

Trains cannot be turned off while a repair that shipped is still missing from
`staging`, because the promotion that follows would remove it from `master`.

### The freeze

In train mode the freeze counts from the oldest eligible receipt that has not
shipped. An offline verifier does not hold it off: a receipt that waits twelve
hours freezes landings whatever the reason, and a verifier's heartbeat or a hub
restart does not restart its clock. While it holds, ordinary landings stop, but
recovery, propagation and reconciliation continue and the train drains waiting
work at once. The frozen receipts are the ones that had already waited 24 hours
when landings froze. Upkeep ends the freeze once those shipped, or have verified
exclusions with repair owners, and the train reconciled. A receipt that was
still on schedule when landings froze does not hold the freeze: it ships with a
later train, and if it waits 24 hours in turn it declares a freeze of its own.
It never clears a manual stop. After six hours of active train age the hub
escalates a stalled train and does not freeze healthy landings.

### Reading the status

`ignite fleet` prints the train before the settings, and `GET /fleet` carries it
as `train` beside `candidate`. The fields are `latest` (the record above, with
`phase`, `blocked`, `cut`, `cutoff`, `first_failure_at`, `defer_at` and
`escalate_at`), `wait_hours`, `pending_boundary`, `next_boundary`, `rollback`,
`progress`, `missing_evidence`, `dispositions` and `verdict_ages` (see
[Deferred checks after promotion](#deferred-checks-after-promotion)). Times
print in Pacific time.

```text
Release train 12 is verifying. Cut 3f9a2c1 at 6:00 AM Pacific. Head 8d41b07 (generation 2). Active for 1.40 h.
  Blocked by a canonical host has not listed its checks
  Pending boundary 12:00 PM Pacific
  Next scheduled boundary 12:00 PM Pacific
  macos. Last round ended Tue Dec 15 7:24 AM Pacific (conflict: missing listing). 0 ran, 0 cached, 16 verdicts. Last progress Tue Dec 15 7:18 AM Pacific. 8 verdicts/hour over the last hour. Estimated finish Tue Dec 15 7:54 AM Pacific.
  Evidence for macos (listing incomplete, 4 without a verdict, 0 failed). Waiting for engine-tests.
  1be44f0 (excluded), owner EMDAX.9. Train removed by 77c0de2. Staging pending.
    Verified replacement 90ab3e4
```

Each entry in `progress` describes one platform in the current generation.
`last_round` gives the pin, start and end times, checks run, cached results,
verdict count and any error. A round that returned normally prints `ok` even if
a check failed. `verdicts_at` is the last time the total of passes and failures
increased. A retry with no new verdicts leaves that time unchanged.

A round does not wait for its end to report. As it starts, and then every five
minutes, it posts the obligations it has listed and the passes it has so far, in
parts of at most 10,000 keys, which the hub adds to the platform's evidence. A
post with nothing new still says the round is running. `posted_at` is when the
platform last posted, printed as "Last posted". Upkeep files a stall ticket for
a round that is under way (it posted after the last round ended) and has posted
nothing for 30 minutes, or has gained no verdict for two hours. A failure is
posted at once, when the batch that ran it ends, so that upkeep can file its
repair ticket (see "Repairs, deferral and reverts"). The platform's completion,
and a failed build check, come only with the round's final evidence. A daemon
too old to post reports only at the end of each round, as before.

`verdicts_per_hour` counts increases in that total over the last hour.
`estimated_finish` projects when the currently listed checks will have verdicts
at that rate. It is absent when the rate is zero or no listed checks remain. The
CLI and the dashboard's Tips page mark a finish after the next boundary.

`missing_evidence` names the host, whether its listing is incomplete, how many
obligations lack a verdict or failed, and examples. Each `dispositions` entry is
one deferred source with its owner, both branch dispositions and `excluded`,
which is true while later trains still apply it.

`ignite train show` prints the same block, then the rest of the record (expected
`master`, start, escalation, repair window and broken build), each platform's
evidence for the current generation (listing complete or not, and how many
checks are required, passed, failed, without a verdict and deferred), and the
journal: every Git effect of the train, every operator remedy below, every new
generation with its cause and every step of the join with `staging`, oldest
first, with who asked and why. Under the first block it names each adaptation
the train owes, with its ticket, the repair and the checks, or each one that a
complete train left to the next.

The dashboard's Trains page (`/trains`) lists every train the hub has kept, with
its state, cut time, time to ship, landings, tickets, generations, failed
checks, repairs and deferrals, under a chart of the hours the newest trains
spent in each phase. A train's page (`/trains/<id>`) shows its times, a timeline
of its phases and every verification round on each platform, each generation's
evidence by platform and check family (with every failed check, its stored
output and the batches run and cached at that head), the rounds, the journal and
the landings. A family's page (`/trains/<id>/<generation>/<platform>/<family>`)
lists that family's checks one by one with their verdicts. The hub logs each
phase change and every round in `train_phases` and `train_round_log`, and
summarizes each platform's evidence when it is saved, because the evidence of
one platform lists every required check and is too large to read for a page.
Both pages name the adaptations that a train owes. A train that ran before the
log existed shows phase times read from its Git journal.

### Unsticking a train

A train that stops making progress without a failure is fixed with one of three
remedies, never by editing the hub's database. Each is an authenticated write to
the hub's train route from any registered machine, apply only while the train is
verifying with no Git effect waiting for an observation, check that the train's
head and generation have not changed since the request read them, and record the
machine and the reason in the journal.

- `ignite train relist <platform> --reason "<why>"` asks that platform's
  verifier to list the head again on its next round. The hub shrinks the
  platform's recorded obligations to the checks that already have a verdict,
  marks its listing incomplete and revokes its verify lease, so a round already
  running cannot report what it listed before. The next round's listing then
  replaces the obligations. Every pass and failure for a check that is still
  required is kept, and a failed check cannot be listed away, so a failure still
  holds the train. Use it when a platform's listing changed on the same head,
  such as after a deploy, and its rounds keep being refused.

- `ignite train recut --reason "<why>"` starts the next generation on the same
  head. Every lease ends and every platform's evidence starts empty, while the
  cut, its membership and the repair window stay. Passes already stored for the
  same inputs come back through result lookups, so only checks without a stored
  result run again. Use it when the recorded evidence itself is wrong for every
  platform.

- `ignite train nominate <source> <receipt> --owner <ticket> --reason "<why>"`
  names a landing already in the train's cut as the replacement for an earlier
  train's deferred landing. A landing that an earlier train excluded but that
  stayed on staging is in every later cut, so each later train must exclude it
  again. When another ticket's later landing changed the same lines, the
  exclusion's inverse patch conflicts. An exclusion also conflicts when a check
  that passes at the train's head fails after it. The hub first has the original
  failing checks run again at the head (see "Repairs, deferral and reverts"
  above). If they do not all pass, it records the conflict on the train, hands
  out no exclusion of that landing at that head, and comments on the deferred
  landing's owner ticket how to resolve it, reopening it if it was closed. The
  comment names the landings in the cut recorded as fixing the failing check,
  and lists at most five later landings that changed the same files, newest
  first, as unconfirmed. While the conflict holds the train, dispatch offers
  that ticket as it offers a train repair: ahead of other work, in the build
  slot reserved for such tickets, and over the build-ticket limit when a slot is
  free. Its pins, its needs and its epic's `--max-workers` cap still apply. Its
  allocation is not changed, so it has its usual place again once the conflict
  is resolved. The owner either lands a fix, which the next cut verifies as the
  replacement, or nominates the landing that already fixed it. The hub refuses a
  nomination from anyone but the current owner, of a receipt outside the cut or
  older than the deferred landing, of an excluded receipt, or for a deferred
  landing that already has a replacement. One nomination also covers every other
  deferred landing that the same revert undid for the same evidence and that has
  no replacement, and the command prints each one. Every canonical verifier then
  runs the deferred landing's original failing checks again at the same head,
  and the exclusion lifts only once all of them pass. A check that the
  replacement's own landing retired, because it deleted or renamed the check,
  needs no pass once no verifier lists it. Use it when a later landing under
  another ticket fixed the failure.

  While the conflict holds the train, each canonical verifier runs its
  platform's part of the held head into the results cache, in the order the
  train would choose, without a train lease and without reporting evidence. It
  leaves out the checks that read a file the deferred landings change, because
  resolving the conflict will probably change their verdicts. The round after
  the hold lists the head it finds and reuses each verdict whose input hash is
  the same. The runs yield to a train and to a waiting replay as the sweep of
  `master` does, and the sweep gets the time once nothing is left to run. Until
  December 29 the verifiers only swept `master`, and train 63, held from 9:02 AM
  to 12:39 PM Pacific, began its verification 67 minutes past its deadline.

  The same command names the landing that replaced an adaptation closed without
  one: `<source>` is the repair on the train that shipped it, and `--owner` is
  the adaptation ticket. This works while that train is reconciling, and while a
  later train that owes the adaptation is verifying or repairing.

  The owner ticket cannot simply close either. `ignite close` of a ticket that
  owns a deferred landing with no replacement is refused, because nothing else
  would ever lift the exclusion. The ticket lands the repair, or closes with
  `ignite close -m "<reason>" --replaced-by <commit>`, naming a commit of the
  staging landing that already repaired it. The hub finds the ticket that landed
  that commit, checks that its landing reached staging after the deferred
  landing, and makes that landing's last commit the replacement, owned by that
  ticket. The next train whose cut contains it verifies it against the original
  failing checks, as for a nomination.

### Emergencies and turning it off

Operator emergencies, protection and audit records work as before. A train
blocker names the landing and the repair owner and says how to resume.
Activation and promotion check that every verifier reports the train capability
and serialize with legacy writers; a stale or older writer is refused. A
promotion, repair or reconciliation that crashed is recovered by reading the
remote refs, and a push whose result is uncertain is never repeated.

Setting `enabled = false` stops new cuts and fences writes. The hub keeps train
authority until its recorded promotion and reconciliation effects are drained
and confirmed, and `rollback` shows `draining`, `blocked` with the reason, or
`safe`. Unshipped repairs and deferred work stay in the hub's custody. Legacy
promotion, which cannot check a replacement against the original failure, waits
until ancestry, outstanding exclusions and repair custody are safe. Two
promotion authorities never run at once.

### Upgrading the compiler

Every input hash names the compiler, so a new Rust pin gives every check that
builds or runs Rust a new key. On a new train that cost is real: the checks must
run again. On a train that is already being verified it is only a loss, because
the train still builds with the compiler it was cut with. At 3:53 AM Pacific on
December 27, 2026 one machine's main checkout moved from Rust 1.98.1 to 1.101.0,
and release train 52 lost 622,446 results on an unchanged commit. Each tree is
now keyed by its own compiler, and `ignite land` refuses a new pin that the
fleet is not ready for.

The guard is configured by `[toolchain]` in `ignite.toml`: the `file` that holds
the pin, and the `candidate` checks that must pass with the new compiler. It
reads the plan from the change itself. It reads the compilers each machine has
from the hub, which each daemon tells with every heartbeat. A landing is refused
unless all of these hold:

- Both pins are exact releases, such as `1.101.0`. A channel such as `stable`
  moves on each machine at a different time.
- `[toolchain.rollout]` plans exactly this change, and names an owner and a
  budget (`expected_checks` and `budget_minutes`). With cloud workers it also
  names the `cloud_image` that was seen to hold both compilers. The guard cannot
  look inside an image, so this is the owner's word.
- The next cut is the plan's `first_cut`. An earlier landing would put the new
  compiler in an earlier train, and a later one would miss the planned train.
- Every machine has the old pin, the new pin and the pins of `master` and of the
  release train's head, each with its components and targets. A machine whose
  state is `off` with no end is held out of the rollout and may lack them. Any
  other machine must have reported within 10 minutes.
- Every machine has, for the new compiler, every target it has for the old one.
  The toolchain file lists only the targets that every machine needs. The ones
  for Android, iOS, Windows and Linux builds are on the machines whose setup
  verb added them, and rustup keeps them per release. After the move to 1.101.0,
  the Android Clippy check failed on a machine that had the target only for
  1.98.1.
- The compiler that runs in the ticket's tree is the one the tree pins.
- Every `candidate` check passes in the ticket's own tree. They run last,
  because they build with the new compiler, and a pass is kept for the landing.

A change of only the pin's components or targets needs no plan, but every
machine must have them. A repair of a release train may roll the compiler back
and may not upgrade it. `ignite land --async` never lands a new pin.

**Plan.**

1. File one ticket for the upgrade. Its owner watches the rollout until the old
   compiler is removed. Pin the ticket to a machine that runs every `candidate`
   check; a cloud session cannot read the fleet's compilers, so it cannot land
   one.
2. Run `ignite train show` and `ignite fleet`. Note the active train, its
   repairs and the machines. Choose a `first_cut` that leaves the active train
   time to finish, and that starts when no other large change is due.
3. Set the budget. `expected_checks` is about the number of checks the last
   train listed, and `budget_minutes` is what they took the last time their
   results were all new. A new pin does not make the count gate or any other
   limit less strict, and no result of the old compiler is reused under the new
   one.
4. Write `[toolchain.rollout]` in the ticket's tree. The comment above
   `[toolchain]` in `ignite.toml` shows every key. The plan can land with the
   pin.

**Install.** On each machine, install the new release beside the old one, with
the components and targets the toolchain file lists:

```text
rustup toolchain install <new> --profile minimal \
  --component rustfmt --component clippy \
  --target x86_64-unknown-linux-musl --target aarch64-unknown-linux-musl
rustup toolchain list
```

Then add the other targets that the machine has for the old release. The first
command lists them, and a target that the new release already has is left as it
is:

```text
rustup target list --toolchain <old> --installed
rustup target add --toolchain <new> <each target listed>
```

If the machine no longer needs a target, or the new release no longer offers it,
run `rustup target remove --toolchain <old> <target>` once no train uses the old
release for it. The guard then stops asking for it.

Do the same for the cloud environment's snapshot and the cloud build pack, and
start one container to check that both releases are there. Leave the old release
installed. If a machine cannot hold both, for example for lack of disk, run
`ignite fleet machine <name> --state off --indefinitely` and turn it on again,
with the new release, after the old train has completed. The machine takes no
work in between, so choose a cut that it is not needed for.

**Check a candidate.** The ticket's own tree is the isolated candidate. Its
build output is separate, and no other tree sees its pin.

1. Change the pin, and in the same tree fix what the new compiler and Clippy
   refuse in the manifests, `Cargo.lock` and the sources. If Ignite's own source
   needs a fix, land that first under its own ticket, in a form both compilers
   accept: Ignite's source and other files never land together.
2. If the instruction counts moved, set the count gate's bar by the rule in
   `engine/crates/vellum_bench/count-gate.toml`, from counts of the same commit
   with both compilers.
3. Commit, and run `ignite land --preflight`. It prints the plan, the pins still
   in use and each machine's compilers, then each problem. Repeat it until it
   says `ready`.

**Land and verify.** Run `ignite land` in the four hours before `first_cut`. The
guard runs again when the landing starts, not at its push, so begin early enough
that the gate ends before the cut. If the landing misses the cut, the next train
takes the new compiler, and the owner updates `first_cut` in `ignite.toml`.
While the first train with the new compiler is verified, compare
`ignite train show` with the budget. The older train keeps its keys and its
results, and a repair of it still builds with the old compiler.

**Stop** the rollout, and roll back if the pin has landed, when any of these
happens:

- A machine or an image lacks a component or target, or a tree reports that its
  compiler cannot be read. Before the landing, install it. After the landing,
  install it at once or roll back.
- A train that was cut with the old compiler lists checks again on an unchanged
  head. Nothing about a planned upgrade does that, so it is a fault in Ignite.
- More checks than `expected_checks` run again, or verification takes longer
  than `budget_minutes`.
- Verification stalls: `ignite train show` reports no progress for 30 minutes on
  a machine that is on.
- A `candidate` check fails for a reason that is not fixed in the ticket. Do not
  leave the check out of the list to go on.

**Roll back.** Start a ticket and run `git revert <commit>` for the landing that
changed the pin. That puts back the pin, `Cargo.lock`, the source fixes and the
count gate's bar together. Keep `[toolchain.rollout]` in `ignite.toml` as it
was, because the guard recognizes the rollback by it. A rollback needs no cut,
no budget and no candidate checks, and a machine that is silent does not hold it
up, but every machine that is not held out must still have the old compiler.
Then:

1. `rustc --version` in the ticket's tree answers the old release.
2. `ignite why <check> --inputs`, for a check whose inputs have not changed
   since before the upgrade, shows the old hash with its old result. The keys
   depend only on the inputs, the commands and the compiler, so the results
   stored before the upgrade answer again.
3. Run `ignite land`. If the active train was cut with the new compiler, a
   repair ticket of that train can carry the same revert.

An automatic revert by a tip round is not a landing, so the guard does not see
it. It is safe for the same reason a rollback is: the old release is still
installed.

**Finish.** Remove the old release from the machines and images only when every
train cut with it is complete, its repairs and deferred checks are closed, and a
train with the new compiler has moved `master`. After that a rollback would
first have to install the old release again. Turn on the machines that were held
out, and leave the plan in `ignite.toml` until the next upgrade replaces it.

## The four stages

Every check belongs to one of four stages, and each stage has a CPU budget that
`ignite.toml` and the family manifests set, never one that grows because agents
add tests. A family's `stage` and `cpu_minutes` are in `ignite/checks/*.toml`,
and manifest lint fails when a stage's shares add up to more than its budget.

| Stage     | Runs                                                         | Budget                                                 | A failure                                                             |
| :-------- | :----------------------------------------------------------- | :----------------------------------------------------- | :-------------------------------------------------------------------- |
| Author    | `ignite test <selector>`, in the author's tree               | none                                                   | the author fixes it                                                   |
| Gate      | `ignite land`, before the commit reaches `staging`           | `[gate] total_cpu_minutes = 12`, builds and listing in | refuses the landing                                                   |
| Candidate | a fixed `staging` prefix, before `master` moves              | `[candidate] budget_cpu_minutes = 180`                 | reverts the culprit, switches off an unproven check or files a repair |
| Nightly   | off `master`: native schedules, audits and cloud exploration | `[audits] nightly_cloud_cpu_hours = 60`, 2% persistent | files one product ticket and never reverts or holds `master`          |

The gate works on a shared Cargo graph. It first resolves exact cached passes
and runs the cheap checks that need no build (`format`, `commit`, `source`,
`markdown`). It then takes the union of the products the landing requires, the
type-checks of the touched workspaces and the test binaries of the edited
packages, and builds that union once. A package-scoped family lists and runs
only the packages the diff touches, and the packages that depend on them whose
names match the family's `scope_dependents`. With
`[gate] zero_extra_builds = true`, an optional check runs only when its exact
inputs match a product that is already required or built, so an engine-only
landing never compiles the client. What the budget leaves out is printed as
deferred to the candidate round.

### Coverage, listings and build reuse

- A family's `listing_ignores_comments` and `listing_uses_compile_inputs` keys
  say what its kept listing depends on (see "Declaring a family"). A listing
  that depends on neither is kept across commits and across machines.
- A product's build is reused by every check that needs it at the same inputs,
  on the same machine and through the hub's published products. A check whose
  products are not built for the tree's inputs is not listed in the gate.
- Cargo requests of several waiting jobs are merged into one union. If the union
  fails, each member builds alone once, so one failing package does not fail the
  others. A cargo process started from a shell, with `timeout`, `nice`, quoted
  environment variables or `if`, is still held by the product lock, and the
  read-only commands `cargo fmt`, `metadata` and `tree` take no lock.
- A check command of a family with `compiles_in_adapter = true` holds only its
  declared `adapter_outputs` and the outputs of the products it `needs`. When
  the command finishes using a declared directory, it can append its path as a
  newline-terminated line to the file named by `IGNITE_OUTPUTS_DONE`. The daemon
  can then free that directory for another build. Without `adapter_outputs`, the
  family holds every product in the tree exclusively. A family that holds a
  resource in `[checks] compile_inside`, such as a virtual machine guest that
  builds in its own target directory, holds only the products it `needs`
  instead. An empty `compile_inside` list restores the exclusive hold for those
  families.
- Failure drain: the gate streams the first confirmed failure to the author at
  once and cancels the builds that have not started. Checks that need no build
  go on for up to 3 minutes (see [The gate](#the-gate)), so the author sees the
  other failures together. Every retry is keyed to the exact source snapshot, so
  a late pass never counts after an edit. Set `[gate] stream_fail_fast = false`
  for the former reporting.

### Candidates, budgets and recovery

While release trains are enabled, the train's deadline
(`[train] deadline_minutes`, see [The deadline](#the-deadline)) is the bound on
how long `master` waits: past it the train stops spending on anything but
builds, protected, edited and failing checks, repairs start at the first
failure, and failures are switched off or escalated at once under the candidate
rule below.

With `[candidate] enabled = true`, `staging` is verified in fixed prefixes. A
round starts when `landings = 12` have arrived or the oldest waiting landing has
waited `max_wait_minutes = 90`, whichever comes first, and starts at once after
a repair or a revert. A newer tip never interrupts a round. The round builds
each product once on its canonical host for each required operating system
(`canonical_hosts`) and runs the checks whose inputs changed within
`budget_cpu_minutes = 180`. With `platform_shares = true`, the hub splits that
allowance between the hosts by demand, so one host's forced checks cannot leave
the other with none.

When a check fails, one search probes every failing check together at each
midpoint of the prefix. Then, depending on the check:

- A check that has product catches, or is in `[rules] protected`, has its
  culprit reverted when `revert_first = true` and the revert preflights pass: a
  fresh rerun fails, the commit before it passes, `git revert` applies cleanly,
  the corpus preflight passes and the staging lease is valid. The culprit ticket
  reopens and its session resumes.
- A check with only test repairs and no product catch is switched off and joins
  the weekly deletion batch, and `master` still moves. Upkeep also puts it on
  its family's triage ticket on its next pass.
- A conflict or several culprits files an expedited repair.

`[rules] auto_freeze = false` lets the candidate incident stand in for the
landing freeze while candidates still promote. After three rounds in a row that
promote nothing, the freeze applies anyway, and `ignite emergency` always stops
landings. Recovery is a stored incident that records the candidate, the missing
results, the owner, the next automatic action and a deadline. A poll does not
count as progress, and `ignite fleet --json` shows it under
`candidate.recovery`. Setting `[candidate] enabled = false` restores continuous
verification, the earlier repair policy and the automatic freeze.

### Native schedules, audits and retirement

- Native families that run on one operating system are listed per family under
  `native` in `ignite fleet --json`. The heavy ones (`native-ios`,
  `native-android`, the Windows families and the full interface matrix) run on
  schedules anchored to `master`, never to the moving `staging` tip. Each shows
  the last verified `master` commit, its age and the fraction completed, instead
  of one banner that waits for every family at the same tip.
- `[audits] persistent_percent = 2.0` reserves that share of persistent CPU for
  audits. Half of it runs a random stratified sample of the checks the gate and
  candidates left out, at the promoted `master` commit, to measure escapes
  directly. A quarter runs differential scenarios and a quarter new interface
  traces. Repairs may preempt audits; the skipped time is audit debt, repaid
  within 24 hours, and while debt is outstanding the gate's relaxations
  (`zero_extra_builds`, and recording-reference protection from
  `[rules] rollback_protected`) are suspended. `nightly_cloud_cpu_hours` of
  exploration (`differential_families`, `ui_families`) run on Cloud sessions at
  night. A family whose checks hold a shared resource, such as the oracle
  engines, runs one command at a time, so its night's allowance is capped at one
  core from an hour after the ticket is filed until 6 AM. A confirmed bug files
  one product ticket and its minimized reproducer joins the candidate stage.
- Each check keeps four counts,
  `{gate, candidate} × {product catch, test repair}`. A landing that edits the
  failing check's own file or expected output counts as a test repair. Once a
  week, upkeep proposes for retirement the checks a candidate switched off that
  week (not those a release train switched off), the unprotected checks with two
  or more test repairs and no catch in 30 days, and the checks that rotated
  nightly for 60 days with no failure. Each proposal is added to its family's
  triage ticket as a candidate to retire, not filed as a ticket of its own, and
  `ignite flaky deletions <ticket>` lists them. A retired check is recorded, so
  renaming a test does not bring it back.

### Switched-off checks have one owner

A switched-off check runs in no tip round, so nothing can fail it and file a
ticket about it. On December 17, 2026, 530 checks were off and none had an open
ticket: 436 were names that renamed tests had left behind, which upkeep skipped
because no listing named them any more, and 87 had been switched off by hand,
which upkeep treated as deliberate. So every switched-off check now has one open
owner, whoever switched it off.

- A check already has an owner when an open ticket holds it as an active
  regression, its flaky ticket is open, or its retirement waits only for a
  verified tip. Every other switched-off check joins its family's triage ticket:
  one open ticket titled "Triage switched-off <family> checks", labelled
  `check:<family>`, `tier:light` and `hub`. A switch-off by upkeep, a candidate
  or a release train joins on upkeep's next pass, whether or not the landings
  freeze is in force. A switch-off by hand joins at once.
- A ticket holds at most 100 checks, counting the weekly deletion batch's
  candidates, and a second one opens for the rest. One also opens while the
  ticket's `ignite land` is running, because a landing takes no new check. An
  open ticket filed by hand whose title starts with "Triage switched-off " and
  that has the family's `check:` label is adopted instead of filing another.
- `ignite flaky off <check> --ticket <id>` names the owner instead, such as the
  ticket being worked.
- Each check is held as a regression, so its ticket cannot close while it is
  still off. The worker settles each check, in this order: retire it with
  `ignite land --retire-check` by default (deleting the check or retiring the
  stale name if no listing of its family contains it) unless they can name a
  concrete product bug it catches and show why it is worth keeping, while
  preserving every card's last behavioral test and all protected checks; fix the
  product if its failure is a real product bug; rewrite it to be faster or
  deterministic only if it catches a concrete product bug worth its cost and
  cannot be retired. A check goes back on only through a landing that changes
  the test or the product, whose gate then runs and passes it. Switching it on
  by hand with no change is not an outcome.
- `ignite flaky list` and the Checks page of the dashboard show how many
  switched-off checks have no open owner. Upkeep files a P1 alert if any has
  been unowned for an hour, since its own pass should have owned it.

### CPU attribution

`ignite checks` and `ignite why` separate gate catches, candidate catches and
test-only repairs, and show build CPU by reason with a bounded report by product
and crate. `ignite ledger` counts complete product acceptances on verified
`master` prefixes per staffed fleet hour, and shows reversions, unproven
coverage, raw commits, spend and seven-day escapes. Compare days only when the
cohort has seven complete days.

### Queue and Cloud controls

- Per resource (macOS, Linux and portable work), the hub estimates minutes to
  drain: the pending estimated CPU divided by the rolling 30-minute service
  rate. Over 30 minutes it pauses new build-heavy ticket starts on that
  resource, and it resumes below 15. Editing and cached work continue. An empty
  history never leaves a pause stuck.
- `pool.adaptive_dispatch` (off when the key is absent) admits new builds by
  that drain time, and prefers Cloud sessions for a ticket class whose measured
  landing CPU is lower there. A class whose Cloud cost is more than twice its
  fleet cost, over at least three landings on each side, goes back to the fleet.
  The economic ranking of optional checks is only logged. Nightly audit jobs are
  pinned to their machine and are never sent to Cloud. Repairs and finished
  saved work keep their place ahead of new builds. Turn the switch on only when
  every machine and every Cloud session runs a build that reads it: an older
  reader ignores the key and keeps the previous admission.

### Coherent bundles and `ignite land --async`

Dispatch may give one worker two to four adjacent ready tickets as one claim in
one tree. A bundle is refused when two members touch the same file or cross a
boundary, because then they could not be reverted independently. Migrations,
shared interface changes and independent features are never bundled. The worker
makes one commit per ticket and pays one `ignite land` gate at the end.
Releasing or closing a companion alone is refused, so it cannot wedge its
leader.

`ignite land` is synchronous. `ignite land --async` is opt-in for a worker whose
epic has a next ticket: it returns while the gate runs and the worker may start
one successor on a stacked local branch off its own unlanded commit. If the
parent lands, the successor keeps its warm tree. If the parent is refused or
reverted, the worker pauses the successor, fixes the parent and rebases. A
successor never builds on another worker's commit. The hub stops speculation
when, over a one-day window, the rework cost exceeds the waiting time saved;
records that arrive late count as saved wait. `--async` cannot be combined with
`--fresh`, `--allow-off` or `--retire-check`.

### Switching a part off

Each switch below restores the earlier behavior alone. A reader that does not
know the key ignores it and behaves as if it were absent.

| Key                           | Setting to restore the earlier behavior                                                                    |
| :---------------------------- | :--------------------------------------------------------------------------------------------------------- |
| `[gate] zero_extra_builds`    | `false`: the original gate, recording and native protection                                                |
| `[gate] stream_fail_fast`     | `false`: the former failure reporting                                                                      |
| `[gate] family_shares`        | `false`, together with `[candidate] enabled = false`                                                       |
| `[candidate] enabled`         | `false`: continuous verification and the automatic freeze                                                  |
| `[candidate] platform_shares` | `false`: one pooled candidate allowance                                                                    |
| `[candidate] revert_first`    | `false`: repair tickets instead of immediate reverts                                                       |
| `[train] enabled`             | `false`: candidate or continuous promotion, after the train drains (see [Release trains](#release-trains)) |
| `[train] helpers`             | `[]`: each portable family runs on its one canonical owner                                                 |
| `[audits] persistent_percent` | `0.0`: no audit reserve and no nightly cloud exploration                                                   |
| `pool.adaptive_dispatch`      | `false` or absent: the earlier admission and Cloud choice                                                  |
| `ignite land --async`         | not passing it: the landing is synchronous                                                                 |

## Flaky checks

A flaky check costs every agent that meets it, so Ignite stops running one as
soon as the evidence is in, without waiting for an agent.

- Every check that fails is run a second time at once. One that then passes, on
  the same input hash, is recorded as flaky, and the gate or verification that
  saw it passes.
- The daemon reports a command's flakes together so upkeep can tell when the
  machine caused them.
- The first flake switches the check off on every machine. The hub files a P3
  ticket to delete or redesign the check and quotes the failed run's output.
  Protected checks keep running and get the same ticket.
- One ticket covers a whole check family. While a family's flaky ticket is not
  closed, the next check of that family to be switched off is added to it as a
  comment, so one session investigates them together instead of one session per
  check. Flakes in one family often share a cause, such as a loaded machine.
- `ignite flaky on <check> -m "<why>"` switches a check back on once the ticket
  is fixed, and `ignite flaky off <check> -m "<why>"` switches one off on every
  machine by hand. A check switched off by hand gets an owner at once: the
  ticket `--ticket <id>` names, or else its family's triage ticket
  ("Switched-off checks have one owner"). Each needs the machine's write token.
  The hub records who switched the check, from which machine and why, and
  comments on the check's remedy ticket if it has one. Upkeep records the ticket
  against the failure evidence so a later pass cannot switch the check back off
  for that failure.
- `ignite flaky list` lists every check that is off, has flaked or was switched
  by hand, with its flaky records, its ticket and the last switch by hand. Its
  first line says how many switched-off checks have no open owner.
- A run that could not complete, because a tool was missing or a process was
  killed, is `incomplete`. It is never flaky, never a regression and never a
  culprit, and it is not stored in the result cache.
- A check in the always set is never switched off. A formatter or a lint that
  flakes is almost always the machine: a file another process changed, a shared
  temporary path, a download. The hub files a P1 ticket to fix the step, also
  one per family.
- A flaky record does not count toward switching a check off when three or more
  unrelated checks flaked in the same command, or when three or more failed on
  that command's first try, even if fewer of them passed when run again. That is
  a fault of the machine or its build, such as a full disk. One such command
  files no ticket, because its retry already gave every check its result. When
  one machine has such a command three times within a day, the machine gets one
  P1 ticket that lists them.
- A flaky record whose failed try was ended by a signal or a cancellation, such
  as a test that cargo-nextest reports as `SIGTERM` when its run is cancelled,
  is kept but counts toward nothing: it switches no check off, joins no ticket
  and takes no part in the machine-fault count.
- Checks that run outside the landing gate may get few cores. Each command is
  told its class. A check that waits on a slow tool needs a hang limit that
  allows for the cores it receives.

## Exploration checks

Exploration checks find bugs that nobody wrote a test for. A finding is product
work.

- Idle sampling uses each family's `next` command to discover checks nobody has
  played, such as new scenario seeds.
- A `run` command that exits 0 has finished, so each check it was given and did
  not report is a failure of the family's adapter. It is reported once as a find
  and is not offered again, rather than coming back in every nightly batch.
- Before a nightly exploration batch runs its checks, the build command of each
  product the family needs runs once more in the batch's checkout, charged as
  build time and bounded only by the night's expiry. Cargo does nothing when the
  product is current. When the build manager counted it current and Cargo does
  not, the compile happens there and not inside the checks' commands, each of
  which has only its share of the batch's 1800 CPU seconds.
- A nightly exploration batch keeps the machine's cores busy until its allowance
  of CPU seconds is used. Ignite records what a check of each family costs, from
  the commands that ran.
  - A family that holds a shared resource runs one command at a time, so its
    batch is sized to use about 70% of the allowance. `next` finds the number of
    checks still wanted in `IGNITE_NEXT_CHECKS`. A `next` that ignores it is
    asked again, up to eight times.
  - The commands of any other family that does not declare `grows` share a
    queue. When it is empty, Ignite asks `next` for more checks. A check whose
    kind is known to take longer than the time left is not started and stays in
    the saved batch. Two checks are of one kind when their names differ only in
    numbers.
  - A command stopped at its time limit keeps the results of the checks it
    finished. The others stay first in the saved batch.
- Scheduled sweeps (`native_tier = "scheduled"` with `schedule_hours`) look for
  bugs with a fixed amount of CPU time. They are not an audit that has to
  finish, nothing waits for one, and a sweep is never late. The first eligible
  canonical verifier in platform order runs each family.
  - Each run spends the family's `cpu_minutes` on its check commands. The
    command that crosses the budget finishes, and the sweep stops until its next
    start time. A turn that gives no result is charged its whole length, so that
    builds that keep being interrupted cannot use the day.
  - The hub keeps the last check, in name order, that had a result. The next run
    starts after it and wraps around, so the checks that have gone longest
    without a result run first. A family larger than its budget takes more days
    to go around. Nobody has to act on that, but making its checks faster or
    fewer finds bugs sooner.
  - Checks with an open repair run before the others when `master` has moved
    since they failed, and the repair clears when its own check passes.
  - A run also ends once it has tried every check.
  - A sweep whose attempts give no result for three days, at least three times,
    is paused with one P2 ticket to fix it, shrink it or delete it, and runs
    again when that ticket closes. A sweep whose host is off or busy has made no
    attempt, so it is not paused.
  - In December 2026 a sweep counted as overdue until every check passed on one
    commit. `client-interface-nightly` stood overdue with 56,284 of 56,288
    checks passed, `client-corpus` took 474 minutes of one day for no result,
    and the dashboard asked a person to repair both.
- A sweep pins the current `master`, or the commit another sweep of its host
  pinned in the last two hours, whose products are already built. It keeps the
  pin through an interruption for two hours. It moves at once when a build, the
  listing or a check command failed or hung without any new result, or when the
  family's `cpu_minutes` changed. Passes with unchanged inputs are reused from
  the cache.
- An attempt that did not finish is retried after five minutes. Each stuck
  attempt after the first in a row doubles that wait, up to four hours.
- A host runs one scheduled sweep at a time, and due sweeps take turns: the one
  whose last turn began longest ago goes next. After 30 minutes a running sweep
  is stopped if another family is due, and later resumes. A stop discards the
  command in flight, so a build or check command that is under way when the turn
  ends finishes first, up to 90 minutes after the turn began, and a one-check
  sweep is not stopped. A sweep that runs as idle work gives way at once to one
  on the reserve.
- A sweep whose last attempt gave no new result (`stalled`) gets a 90-minute
  turn and up to four cores for each build and command. Any other sweep gets one
  core. In December 2026 a `client-windows-test` turn on cygnus spent 87 minutes
  on one core before its fourth suite ran a first test, and was stopped three
  minutes later.
- A sweep that finds no free tree keeps its place in the order, since it never
  ran. It asks again after a minute, or after five if other sweeps are due, so
  that they ask first.
- For a family with `schedule_commit = true`, the inventory consists of
  `<family>:<commit>`. The adapter must return a verdict for that commit even
  when idle sampling has already recorded the measurement.
- Up to three P2 exploration tickets wait for approval at once. A failure joins
  the pending ticket for its check family when one exists. If three tickets are
  already pending, a new family joins the ticket with the fewest recorded
  findings. Each ticket carries a `found-by:<family>` label for every family it
  covers. The description and comments record the individual findings and replay
  steps. A ticket takes 50 findings. After that, further findings of its
  families file nothing until a worker claims it, the hub records each in
  `dropped_finds`, and the ticket no longer counts toward the three. Approving a
  ticket makes room for another pending ticket and fixes the set of findings for
  its worker.
- When `master` has moved past a nightly exploration batch's commit, the batch
  plays each of its failures again at the remote `master` before it reports
  them, in the same checkout after building the family there. A finding that
  passes there files nothing, and the hub records it in `dropped_finds` with its
  reason, so the drops of each family can be counted. A finding that fails again
  is filed, and its ticket says that it still fails at the newer commit. A
  finding that could not be played again (no free tree, a failed build) is filed
  as before.
- A finding files nothing when a worker already holds a ticket of its family
  with a finding at the same commit, in progress or closed, whatever the fault.
  That worker replays on a newer commit, and a fault that survives is found
  again by a later batch, which runs at a newer commit.
- A finding at a commit that `master` has since moved 100 or more landed commits
  past also files nothing once its family has a ticket. A native sweep keeps its
  `master` commit through its retries, so its report can arrive many hours late,
  when the fault has usually been fixed. A fault that survives is found again by
  the next sweep, which runs at the newest `master`.
- A seeded random run takes another path once the code changes, so a replay that
  passes on a newer commit is no evidence of a fix. The ticket asks the worker
  to replay a passing finding at its own commit and to fix a cause that the
  current code still has.
- No exploration failure blocks a landing, holds `master` or starts a culprit
  search.

Idle cores are divided between families by what each has found:

```text
yield(family) = (bugs found in 30 days + 1) / instructions spent in those days
share(family) = yield(family) / sum of every family's yield
```

A found bug counts when its ticket closed with a fix to product code. A share
under 5% is raised to 5% and the others are scaled down to make room, which
keeps a family measured after a quiet month. `ignite status --exploration`
prints each family's finds, cost and share, which answers whether the slowest
searches ever catch anything.

## Tickets and the hub

The hub takes over the ticket service that runs on jarvis today. Agents reach
tickets only through `ignite ticket`, and every ticket operation is one request
with no lock held across it.

A ticket ID is a letter, a root of a capital letter and three capitals or
digits, and one dotted number for each level below the root: `EQ44S` is an epic
and `EQ44S.7.24` a ticket two levels under it. The letter is `E` for a root
ticket created as an epic, `M` for a meta-ticket (`MAB12`, whose copies are
numbered under it as `MAB12.3`; see [Scheduled tickets](#scheduled-tickets)),
`A` for a root ticket that Ignite filed on its own, such as a regression, a
flaky check or a rule's finding (`AR2D2`, whatever its type), `B` for a root
ticket carrying the `bug-report` label that a person or session filed from a
player's bug report, whoever filed it (`BX9K2`; see
[Bug reports](#bug-reports)), `J` for a justiciar root, `I` for an
operator-declared incident root, and `T` for any other root ticket, such as
`TR2D2`. Existing tickets keep their IDs when a new prefix is introduced. A
child takes its parent's ID, so every ticket in an epic's tree starts with `E`.
The `E` records the type at creation: changing a ticket's type to or from epic
later keeps its ID, and epics created before the `E` existed keep their `T`. IDs
are stored and printed this way.

The roots of all seven letters are one space: a new root is never one already
used under any letter, by a ticket or an alias. Lookups ignore case, accept a
bare root without its letter (`q44s.7` finds `EQ44S.7` or `TQ44S.7`, whichever
exists) and accept the spelling from before IDs were stored in capitals
(`Tq44s.7`), so old commit messages and notes still find their tickets. Roots
carried over from earlier trackers keep their dashes (`TCI-00031CED38`).

What carries over unchanged from the current service:

- Tickets with their IDs, every alias from earlier trackers, labels, priorities,
  parents, comments and history.
- Dependency edges, and the readiness rules: a ticket is ready when it is open,
  not deferred, has no open blocker of its own or of an ancestor, and has no
  open child.
- Named expiring leases, the numbered change feed that lets a client wait
  without polling, and per-machine write tokens.

What Ignite adds to a ticket:

- The machine, session and tree working it, and the times of its claim and
  landing.
- The commits it landed, the files they touched and the agent's note, which the
  next ticket's `ignite start` prints.
- For an improvement ticket, the rule that filed it and its estimated saving.

Closing a ticket closes each ancestor left with no open descendant, except an
epic with an acceptance. When that epic's last open descendant closes, the hub
files one more child, "Verify <epic>'s acceptance", open and released, at the
epic's priority and with the tier label of its most recently closed child. Its
body quotes the epic's acceptance. Its session measures the acceptance, records
the numbers on the epic, and closes the verify ticket, which closes the epic.
When an epic ships something that people use, its session exercises it in a
build made the way the shipped product is built, beyond the tests. In this
repository that is the client library that the installed app loads (the `ignite`
skill names its entry point). An item the session cannot exercise, for lack of a
network or a device, is missing work to file and does not hold. On 2026-12-18 an
epic closed with every item "holding" while its main feature, hosting a game,
failed in the installed app, because every test built the session through the
standalone binary's code and the verify session relied on another ticket's
network check. If the acceptance does not hold, the session first files the
missing work under the epic, and when that work closes, another verify ticket is
filed. An epic with an empty acceptance closes with its last child.

A ticket that the hub files by itself is matched against earlier ones by a
signature of the check, the kind of failure and its message. Host names, thread
numbers and source line numbers are left out of the signature, and the values in
a failed assertion are kept, so two different faults of one check stay two
tickets. The filing rule is:

- A report whose evidence an open ticket with its signature already holds adds a
  comment.
- A report whose evidence any ticket with its signature already holds, open or
  closed by a person or a worker, changes nothing. On 2026-12-03 the hub filed
  "Machine cygnus has not reported for an hour" 36 times, because each worker
  found nothing to fix, closed the ticket, and the next pass filed it again with
  identical evidence.
- A report with new evidence within a week of the newest such ticket's close
  reopens it, whoever closed it. After a week it gets a new ticket that names
  the old one.
- A ticket that upkeep closed because its fault cleared holds no sightings. A
  filer such as stuck epics reports a constant evidence string, so the same
  evidence after a clear means the fault came back, and the ticket reopens.
- `master_lag` alerts again on purpose after its grace window or a failed tip.
  Its evidence names the close it follows, so it reopens the closed ticket
  instead of being silenced.

Filing loops. Upkeep also watches for a kind of automatic ticket that keeps
closing with no result. A kind is a ticket's fault category, plus the first part
of the subject (up to `:` or `@`) for a justiciar fault. A close has no result
when a worker claimed the ticket, nothing landed between the claim and the
close, and the closing session changed no other ticket. A test run recorded
under a request to verify a staging failure also counts as a result. A close
with no claim before it (upkeep saw the fault clear, or a person closed it
unclaimed) is not counted. When the last three counted closes of one kind in 30
days all had no result, upkeep files one P1 ticket of category `filing-loop`
about the kind, and only closes after the newest such ticket count towards
another. While that ticket is open, and for 7 days after it closes with nothing
landed, a report of that kind files no ticket and reopens none. The hub records
it on the loop ticket's metadata without a comment, and open tickets of the kind
still take their comments. A held-back report at P0 raises the loop ticket to P0
(reopening it if it closed) and adds one comment naming the report, so an
emergency is never silent.

Slow landings. Every ten minutes, upkeep measures each ticket landed in the last
26 hours from the start of its first `class = 'land'` record (`at` minus wall
and queued seconds) after `claimed_at` to `landed_at`. When at least 8 tickets
landed in the last 2 hours and at least 20 in the 24 hours before those, and the
2-hour median is at least 30 minutes and at least twice the 24-hour median,
upkeep files one P0 ticket (`tier:high`, allocation 1000, ready for any machine)
with both medians, the hour the rise began in Pacific time, cloud vs fleet
medians, the 5 check families and `land:` waits whose minutes per landing grew
most, the 5 slowest landings, and commits touching `ignite/`, `ignite.toml` or
`ignite/checks/` in the 3 hours before the rise. It files at most one ticket per
episode: none while an earlier one is open, and none again until the rule has
stayed false for 4 hours.

Replaced machines. When a daemon registers under a hostname that the hub already
has, with a new machine ID (cygnus after its reinstall on 2026-12-03), the hub
marks every other record with that name as replaced by the new ID.
`ignite fleet` and the machine list show only records nothing replaced. Open
tickets that were worked on the old ID move to the new one, and each moved
ticket is recorded in the feed. The silent-machine and unreachable verdicts
count a fault about a replaced ID as cleared, so the silent-machine ticket for
an ID that will never report again closes by itself.

Removed filers. Upkeep no longer files tickets for these, because each reported
operating state that a worker cannot change, and each could repeat without end:

- "Machine M has not reported for an hour". The silent-machine ticket (one
  `needs:person` ticket per machine that stopped reporting, closed when it
  reports or is set off) covers a machine that is down.
- "Tip verification is progressing too slowly on machine M" and "... has waited
  an hour on machine M". See [Tip verification](#tip-verification).
- A ticket held in progress too long. Upkeep releases the stale claim (see
  [The justiciar](#the-justiciar)), and a long claim by an active session is one
  dashboard attention card.

Tickets already filed under a removed kind still close by themselves under the
rules below. Whatever a removed filer still has to show goes on the dashboard's
attention cards or in the hub log, never in a ticket.

Upkeep also closes these tickets once the fault they report has cleared, so they
do not pile up for a person to check by hand, and a released one does not send a
worker after a fault that is gone. Each kind of ticket says what shows its fault
cleared:

- A graph-repair ticket for an epic: something in the epic can start, is in
  progress or waits for a person's release, or the epic is closed. For a loop of
  tickets under no epic: the tickets no longer wait on one another.
- A ticket held in progress too long (filed before upkeep began to release such
  claims itself): the claim is no longer stale, because it was released or its
  session is active.
- A machine that has not reported (a ticket filed before upkeep stopped filing
  them): it has reported since, and no tip has waited an hour for verification
  since. A machine that a re-registration replaced counts as having reported.
- A machine that has stopped reporting (the P0 ticket for a person): it has
  reported since, or it was set off.
- `master` has not moved: no landing has waited two hours for it.
- Checks left incomplete (a failed build, a hung command, an invalid manifest
  entry, a command that cannot run or did not report): each check the ticket
  holds back has a result stored after the last sighting.
- A tip waiting slowly on another platform's machine (a ticket filed before
  upkeep stopped filing them): the last three rounds came after the ticket and
  none was slow.
- A daemon loop or idle job: the reporting machine records a successful round
  after the latest failure report.
- A startup crash loop or failed release selftest: the reporting machine records
  three consecutive clean starts on releases newer than the failed one. The
  first two runs stopped cleanly and the third reached the daemon's startup
  health threshold.

[Regression tickets](#regression-tickets) close as soon as the newest verified
tip confirms that their checks pass. The hub marks those regressions fixed when
it closes the ticket.

The rules for the faults listed above:

- A ticket that anyone other than the actors that filed its sightings commented
  on, edited or claimed stays open until a person or worker closes it. A release
  does not count.
- A ticket in progress is never closed. Its worker gets one comment saying the
  fault cleared.
- A new ticket waits 15 minutes (its settle window, set as `defer_until`) before
  a worker may claim it, and closes as soon as its fault clears in that time.
  Workers used to claim these tickets within a minute or two and find the fault
  already gone. Build-failure tickets get an hour, including when reopened.
  Tickets for checks left unreported ("Checks stay incomplete") wait an hour
  before a worker may claim them, but do not close at once when their fault
  clears in that hour. A priority 0 ticket, a regression ticket, and other
  tickets for incomplete checks get no settle window. A sighting on an open
  ticket does not extend its window.
- After the window, the fault must stay clear for an hour, or a day once it has
  come back after an automatic close. A pass that sees it again restarts the
  hour. A ticket that was filed with a wait (`defer_until`) stays deferred until
  that hour ends, even when the clear is first seen after its wait ran out, so
  no worker claims a ticket whose fault is already seen to be gone. If the fault
  comes back first, the ticket gets back only the wait it was filed with.
- The close reason begins "Ignite closed this ticket because its fault cleared"
  and says what showed it.
- A report of checks left incomplete at a tip that the hub saw before a landing
  closed the cause's ticket neither reopens it nor files a new one: that commit
  cannot hold the landing's fix, and tip verification can still be running on it
  minutes after the fix lands.
- A fault that returns within a week of an automatic close reopens that ticket,
  in the status it had, so one that was never released still waits for its
  release. A fault that returns after a person closed its ticket, or later than
  a week, gets a new ticket that names the old one.

Some kinds are never closed automatically, because nothing the hub can observe
shows their fault cleared: flaky checks and test-only regressions that need a
remedy, flakes blamed on a machine and passes that replaced another machine's
failure (both intermittent), cache audits (caching is switched off), exploration
finds, justiciar requests from sessions, daemon fault reports without recovery
evidence, and improvement tickets from the rules.

```sh
ignite ticket create "Split vellum_session's replay code" -p P2 \
  --parent "$epic" --labels tier:light --deps "$prerequisite" --body-file body.txt
ignite ticket ready --limit 10 --brief
ignite ticket wait "$prerequisite" --status closed
```

A ticket filed by a session that holds unlanded `in_progress` work under the
same parent depends on that work by default, so the pool does not hand the
follow-up out before the code it builds on lands. `ignite ticket create` prints
`depends on <held>, which you hold unlanded`, and `--independent` files the
ticket without the dependency. An audit (label `audit`) and a ticket that
verifies an epic's acceptance land no code and close only after the fixes they
file, so for those held tickets the edge points the other way: the held ticket
waits on the new one, and the command prints `<held> now waits on <new>`. A new
ticket that already lists the held ticket as a dependency gets neither edge.

A ticket's ID always extends its parent's ID by one dotted number, and a ticket
with no parent has a root ID with no dots. The hub keeps this true for every
ticket. Giving a ticket another parent with
`ignite ticket update TQ44S.113 --parent EME7A` therefore gives it a new ID, the
new parent's next child number (`EME7A.30`), and renumbers every ticket below it
the same way (`TQ44S.113.1` becomes `EME7A.30.1`). `--parent ""` detaches a
ticket and gives it a new root ID. The command prints
`moved TQ44S.113 to EME7A.30`. Each old ID becomes an alias, so a commit message
or note that names it still finds the ticket, and `ignite ticket show` lists the
old IDs on a `formerly:` line. Edges, comments, history and the records of
checks and landings move to the new ID; ticket text that mentions the old ID is
left as written. A ticket cannot move while it or a ticket below it is claimed
or held by a build tree, since its branch, tree and session title carry the ID:
release it first. An import is refused if it would break the rule, and tickets
moved before the rule existed were renumbered once by a migration.

Labels say what a worker needs to run the ticket: a `tier:` label names the
model, and `lane:<name>` a chain. A provider takes a ticket only when its
`[pool.models.<provider>]` table in `ignite.toml` has the ticket's tier as a
key. The semantic tiers `tier:high` and `tier:light` are in every provider's
table. Follow [Choosing a ticket tier](ticket-tiers.md) when assigning one. A
model tier such as `tier:opus`, `tier:sol` or `tier:hydrogen` pins the ticket to
a model offered by that provider. An `effort:<level>` label sets the worker's
reasoning effort, and without one the worker uses its provider's default. A
ticket with no `tier:` or `effort:` label of its own takes that kind of label
from its nearest ancestor that has one, the same way pins are inherited, so an
untiered ticket under an epic labelled `tier:opus` runs on Opus. The hub
resolves both before it offers the ticket and sends them with the ticket's
details. The ticket page shows the effective values in its Tier and Effort rows
and marks inherited ones, and the session page names the inherited tier. A
`work:<kind>` label only changes how a ticket looks: it picks the emoji before
the ticket's ID on the home page. Without one the hub works the kind out from
the ticket's other labels, its type and the first word of its title. The kinds
are `justiciar`, `incident`, `scheduled`, `epic`, `train`, `regression`,
`flaky`, `quality`, `investigation`, `machine`, `workflow`, `report`, `review`,
`verify`, `process`, `docs`, `upkeep`, `bug` and `feature`.
[Machine and provider pins](#machine-and-provider-pins) constrain where the
ticket runs. `ignite ticket batch` creates or changes many tickets in one
request that succeeds or fails as a whole.

Sending the same batch file again from the same session within a day changes
nothing: the reply lists the tickets the first send created. `ignite` derives
each create's `request_key` from the session, the file's operations and the
create's position, and the hub recognizes a batch whose creates all have such
keys that it has already used. Changing only the `if` preconditions does not
make it a new batch. To file a second set of equal tickets, change the
operations. Single `ignite ticket create` commands are not affected.

Every change to anything in Vellum has a ticket. `ignite start "<summary>"`
makes that cheap for a session that was handed a task directly: it files the
ticket with the label `adhoc`, claims it and leases a tree in one command.

The hub also serves the dashboard, the one page meant for a person. It keeps the
current ticket views and adds each machine's cores and trees, the pool with what
each worker holds and what it is running, the landing queue, the state of tip
verification, open regressions and each exploration family's finds. Its first
line shows tickets marked `needs:person`, a machine with a paused pool, the
tickets that hold `master` back while a pool is paused, an open regression that
no worker can take, and tickets pinned to an unknown machine or provider. No
worker can take a ticket when every machine is off, silent or paused, and also
when no reporting machine has the CLI of a provider that takes unpinned work:
one switched on, with a positive share. A provider past its usage limit still
counts, because it takes work again by itself when the limit resets. Regressions
that no worker can take share one card, which leaves out closed tickets. On
2026-12-08 every provider stood at share 0 for ten hours while a regression held
`master` back, every machine was active and reporting, and the first line said
nothing about it.

The dashboard is at the hub's root and a ticket's page is at `/<id>` (for
example `/TBEJE.34`). Only the API is under the project name (`/by/api`). Page
addresses under `/by/` redirect to the root.

The dashboard names accounts where a machine runs
[several Claude accounts](#headless-workers): the provider `claude` and every
other provider of its dialect with an `env`. A ticket's page has an "Account"
row for the account that works it or, once it is closed, worked it last, and
leaves the row out when none is known, such as for a desktop session. With one
account that row is all that changes. With several, the session page and its
session tabs name the account, the tooltip of a running ticket's model tag does
too, and the home page's plan usage strip lists every account once one has a
setting or a usage sample, printing names where two providers have the same
icon.

The Cards page (`/cards`) shows how many cards are implemented and charts that
number over the last 6 hours, 24 hours, 7 days or 30 days. `[cards] files` in
`ignite.toml` holds the git pathspecs that match one file per card. The hub
stores no counts: it counts the files at `staging`'s tip and works backwards
through the commits that added or deleted one, so the history is complete from
the first view. A path the files had before a directory move stays in the list,
or the move would look like new cards.

Some cards need no file. `[cards.fileless]` names a command that prints how many
there were at each moment, which the page adds to the count of files, and the
files that answer depends on. The hub runs the command at the first view and
again when one of those files changes. If it fails, the page shows the count of
files and the error.

Beside the count, the page shows how many cards there are to implement, as in
`31,612 / 32,662`. `[cards.goal]` names the command that counts them, which
prints `{"count": N}`, and the hours between two runs. The answer depends on
released cards and not on `staging`, so the hub runs the command in the
background when it starts and then on that schedule, and no page waits for it.
If a run fails, the page keeps the last number, shows the error and tries again
within an hour.

Below the chart, the page lists the sets that are complete at each bar, the most
recently completed first, with the date and a link to the epic. `[cards.sets]`
names the label that the sets' epics carry and the bars. A set has met a bar
when its epic titled `<set>, <bar>` is closed, whatever the reason it was closed
for, and leaves the list if that epic is reopened.

On the private listener, a person edits a ticket from its page. The public
listener shows no edit controls and refuses every write.

- The **Allocation** field in the ticket's rail sets an epic's worker share or a
  ticket's weight in its queue. The Pool page has the same editor for the
  General pool, Flaky test investigations, Exploration findings, Efficiency
  improvements and Other upkeep tickets. A blank field uses the inherited or
  default value shown in the editor. Zero parks ordinary work. See
  [Allocating workers](#allocating-workers).
- Pencils beside the title, text sections, status and labels open editors in
  place. The rail also has controls to close or reopen work. A box under the
  comments adds a comment.
- Ticket edits use `POST /by/api/batch`. Pool allocation edits use the fleet
  settings API. Both are recorded and relayed to dispatch.
- The browser holds no token. `tailscale serve` replaces any
  `Tailscale-User-Login` header a client sends with the Tailscale user's login,
  and Funnel requests carry none, so the hub accepts a batch from a request with
  that header and the `X-Ignite-Dashboard` header that the page's script sends.
  A page on another site cannot add that header to a cross-origin request
  without a CORS preflight, which the hub never approves. The edit is recorded
  under the part of the login before the `@`, since the public listener shows
  the changelog.
- A text edit names the ticket's version. If the ticket changed after the page
  loaded, the editor stays open and says so, and a second Save replaces the
  other change.

The hub backs up its database hourly and exports tickets daily. A snapshot
copies the whole schema but leaves out cached check results, efficiency rows,
check listings, daily run and failure counts, check statistics and costs, tip
costs, compile units, machine samples and transcript lines. Daily counts start
over after a restore. The hub keeps 14 days of those counts and the three newest
listings per family per machine, whose texts it stores compressed. It keeps the
transcripts that cloud sessions send for 7 days, and at most 3 GiB of them,
deleting the oldest first. Snapshots keep release train evidence because earlier
failures can still require a check to run in a later generation.

Upkeep removes abandoned staging directories before writing backups. A snapshot
needs room on the backup volume for the raw copy and an archive three times the
size of the newest one, with 4 GiB of headroom for live writes. The hub keeps
the newest 6 snapshots and the newest of each day for 7 days when space permits.
To fit the next snapshot or stay within the 48 GiB retention cap, it drops extra
hourly copies before daily copies and preserves the newest verified snapshot. A
daily export is every ticket with its comments and history, as zstd-compressed
JSON, and the newest 7 are kept. Upkeep gives the pages that deleted rows free
back to the filesystem, 16 MiB a pass, and a hub that starts with more than 2
GiB and more than half of its database free rewrites the file with `VACUUM`
before it serves anything. Every daemon also keeps a ticket mirror, a copy of
every ticket and its earlier versions in `mirror.db` beside its own database.

- An empty mirror notes the hub's feed position, then copies every ticket
  through `GET /export`, one page of 200 a round. Afterwards it long-polls the
  feed and fetches each changed ticket with `GET /export?id=<ticket>`, so it
  follows the hub within seconds. Only tickets are mirrored; metrics, listings
  and check records can be rebuilt from the machines' own records.
- A version is stored only when the ticket's content differs from its newest
  stored version, and a stored version is never changed (a trigger in the
  database refuses it). Each version is the whole ticket with its comments and
  history, compressed with zstd. Versions stored before the mirror compressed
  them stay as plain JSON, and a restore reads both. A bad edit made through the
  hub's API reaches every mirror at once, and the earlier versions are what a
  rollback restores.
- The mirror keeps every version received in the last 14 days, the newest
  version of each ticket on each earlier UTC day, and always the newest version
  of every ticket, which a trigger refuses to delete. It deletes the rest once
  an hour, 100 versions a round, and gives the freed space back to the
  filesystem. On 2026-12-27 a mirror that deleted nothing held 32,864 versions
  in 4.9 GB and was still growing on the volume that also holds the hub's
  database.
- A mirror deletes nothing unless the hub has a completed snapshot less than a
  day old, because the mirror is the only other copy of the tickets. The hub's
  upkeep records the time of its newest snapshot, and the daemon reads it with
  `GET /snapshots/newest`.
- When the hub's feed position drops below the mirror's, as when the hub is
  restored from an older snapshot, the mirror keeps everything it has and copies
  the hub again, adding versions only where they differ.
- `ignite hub restore --from-mirror --at <time>` sends the hub each ticket as
  this machine's mirror held it at `<time>`, through a forced `POST /import`
  that replaces later copies. For a day over 14 days ago the mirror holds only
  each ticket's last version of that day, so name the end of the day, such as
  `2026-12-01T23:59:59.999Z`. `--actor <name>` limits the rollback to the
  tickets that actor changed after `<time>`, and `--dry-run` only says what
  would be sent. Without `--at`, the newest version of every ticket is sent,
  which seeds a new hub after the hub's machine is lost.
- `ignite doctor` shows the mirror's feed position against the hub's, and warns
  when the mirror has not caught up with the hub for over an hour.

While the hub cannot be reached:

- Sessions keep working in their trees. `ignite test` and `ignite check` use the
  machine's copy of the result cache and run whatever it does not hold.
- Records queue on each machine and are sent when the hub returns. A queued
  record the hub refuses as too large (413) holds back nothing behind it: the
  daemon sends its run again in halves, and moves one record too large on its
  own into a `.bad` file in the `outbox` directory beside the daemon's database
  and reports it in the daemon's log.
- Claims and landings exit with code 4, because both need the hub.

### Dashboard actions

The dashboard gear opens three dialogs. Settings holds the theme choice. Builds
installs the app on a device or publishes an update or installer. Debug links to
Fleet and Checks and runs scheduled commands on demand. The hub lists commands
only on its private listener.

The Builds dialog groups buttons under the `heading` from `[actions]` unless an
action specifies its own `group`. An optional `confirm` question asks the user
before the browser requests a run. Both publish buttons ask for confirmation
because they update the public channel.

`[actions]` in `ignite.toml` lists them: each `[[actions.run]]` has an `id`, a
`label`, the `machine` that runs it, the `command` (a program and its arguments,
read by no shell), the `steps` the command goes through, and `limit_minutes`,
after which the command is ended and the run counts as failed (60 when unset).

An action may also run on a schedule, as if someone pressed its button:

- `every_minutes = N` requests a run N minutes after the last request, and at
  once for an action that has never run.
- `at = "02:00"` requests a run once a day, on the hub's first upkeep pass after
  that time of the hub's local day, unless something requested a run since that
  time today. A button press after the time stands in for that day's run. Days
  the hub was down are caught up with one run, not one per day. `at` and
  `every_minutes` exclude each other.
- `ref` names the branch whose newest commit the command's tree is at:
  `"staging"` (the default) or `"master"`.
- `class = "batch"` takes the command's cores from the daemon's scheduler, as
  for `ignite run --class batch`, so the command does not compete with granted
  work. The default, `"default"`, starts it at once.

The hub's upkeep requests scheduled runs with the requester `ignite-schedule`.
It never requests a run while that action's last run is still open.

- Only the private listener shows the buttons and accepts a press, which the
  dashboard sends as `POST /by/api/actions/runs` with the same Tailscale login
  and `X-Ignite-Dashboard` header as a ticket edit. Any Tailscale user who can
  edit tickets can press them. A process on the hub's machine can also send
  those headers to the hub's local port, as it can for ticket edits.
- An action runs once at a time. A press or a scheduled request while the action
  has a run in progress is refused with that run. The hub accepts runs of
  different actions on one machine together; the menu still disables a machine's
  buttons while it runs one.
- The named machine's next heartbeat reply carries the run. The daemon fetches
  the integration branch and looks up the action in that commit's `ignite.toml`.
  It checks out that commit in the action's worktree. An action with
  `ref = "master"` uses the newest `master` commit. The worktree lives at
  `actions/<id>/tree` in Ignite's home folder and keeps its build directories
  between runs. The daemon runs the command there with `IGNITE_ACTION` set to
  the action's ID, `IGNITE_ACTION_COMMIT` to the full commit and
  `IGNITE_ACTION_REF` to the branch's name. Runs of different actions go on at
  once, each in its own worktree; the daemon refuses a second run of an action
  that is running.
- The daemon runs the command only when the checked-out commit's own
  `ignite.toml` lists the action with the same command. Otherwise the code at
  that commit predates the action, as when an action with `ref = "master"` was
  added on `staging` and `master` has not caught up, so the run ends as
  "Skipped" with the reason and files no ticket.
- A `batch` action's run reads "Waiting for cores" until the scheduler grants
  them, and its command gets `IGNITE_CORES` like any `ignite run` command.
- When the command has run for `limit_minutes` (60 unless set), the daemon ends
  it with every process it started and reports the run as failed with "stopped
  after N minutes". Time spent waiting for cores does not count.
- A line of output that starts with `ignite-step: ` starts the step it names.
  The first configured step starts with the run. The daemon reports each step as
  it starts, and once a minute while the command runs. At the end it reports the
  outcome and the last 64 KiB of output, which the menu links as the run's log.
  The whole log stays on the machine in `actions/logs`.
- The hub keeps every run's step times. While a run is in progress the menu
  reads `GET /by/api/actions` every three seconds and fills a progress bar
  against the step lengths of the last run of that action that succeeded, so
  every open tab and device shows the same run. A dot on the gear marks a run in
  progress.
- A run that its machine has not taken within ten minutes, or has not reported
  on for five, counts as failed, so a machine that restarted or went offline
  does not hold its buttons for good.

### Attachments

A ticket can carry images, such as the screenshot of a bug report, so that a
worker on another machine and the status dashboard can see what the reporter
saw.

- **Storage.** The hub keeps each file once, named by its SHA-256, in an
  `attachments/` directory beside `hub.db`, and an `attachments` table records
  which ticket uses it under which name. Files are PNG, JPEG, GIF or WebP, at
  most 20 MiB each. Uploading the same bytes under the same name again returns
  the existing row, so a client may retry. A second image under a name the
  ticket already uses is stored as `name-2`, `name-3`. `ignite hub import`
  leaves attachment rows as they are.
- **Budget and removal.** `[hub] attachment_budget_mb` (default 2048) limits the
  files. The hub's hourly upkeep removes the files of tickets closed more than
  90 days ago, then, while the total is over budget, the files of the
  longest-closed tickets first. It never removes an open ticket's file. A file
  that no kept row names is deleted once it is an hour old, which leaves an
  upload in progress alone. When open tickets alone fill the budget, uploads are
  refused with 507 and the hub files an `A` ticket (category `attachments-full`)
  that closes itself when space returns.
- **Serving.** Upload and download are `POST` and `GET`
  `/tickets/<id>/attachments[/<name>]` on the private listener only. The
  dashboard serves a file at `/attachments/<sha256>`, also private only. The
  public page shows a placeholder line where an image would be.
- **Commands.** `ignite ticket attach <id> <files>` uploads files and adds a
  comment that shows them (`--no-comment` skips the comment, `--name` and
  `--caption` set the name and caption of a single image). `--pasted[=N]`
  attaches the Nth most recent image pasted into this Claude Code session (the
  newest when N is left out), read from its transcript, and `--clipboard`
  attaches the macOS clipboard's image. `ignite ticket create --attach <file>`
  attaches files as it files the ticket. `ignite ticket attachment list <id>`
  lists a ticket's images and
  `ignite ticket attachment get <id> <name> [-o <path>]` downloads one and
  prints where it was saved, by default under
  `$TMPDIR/ignite-attachments/<id>/`. `ignite ticket show` and `ignite start`
  list the attachments.
- **On the dashboard.** In a ticket's body and comments,
  `![alt](attachment:<name>)` shows that ticket's own image. An external image
  URL stays a link.
- **Bug reports.** `vl bugs file` and `vl intake reports` attach a report's
  `screenshot.png` and `window.png`, and the dashboard's Reports page shows them
  (see [Bug reports](#bug-reports)). `vl bugs attach` adds images to tickets
  filed earlier that have no attachment.

### Bug reports

A bug report that a player sends from the app is a ticket kind of its own, not
an epic's child.

- **Filing.** `vl intake reports` (every report that reaches the intake Worker,
  run every 15 minutes) and `vl bugs file` (the local bugs folder) file each
  report as a root ticket labelled `bug-report`. The hub gives such a root a `B`
  ID (`B7KQ2`) whoever files it. A report sent by a member of the public also
  carries `bug-report:public`, and its body quotes the player's words in a block
  marked untrusted. The filer stores the report's checked facts (when it was
  written, in PT, the build commit and the platform) in the ticket's
  `bug_report` metadata.
- **The inbox.** A new report is `pending_approval`, which the pool is never
  offered. The pending reports are the inbox. Nothing opens a report on its own:
  upkeep, which opens other pending tickets of a source with a positive
  allocation, leaves reports alone.
- **Triage.** The owner runs `/bugfix` (the `bugfix` skill), which closes
  duplicates against their lead, rewrites each lead as a task with a tier and an
  estimate, and opens it by setting its status to `open`. The report keeps its
  `B` ID: it is never moved under an epic or renumbered.
- **The Bug reports pool.** An open root ticket labelled `bug-report` belongs to
  the automated source "Bug reports". The owner sets its allocation on the Pool
  page or beside "Bug reports" on the home page, and that one weight decides how
  much of the pool goes to fixing reports. With no allocation set, the reports
  share the General pool.
- **The Reports page.** `/reports` on the dashboard lists the inbox, newest
  first, with each report's words, screenshot and window, build, platform,
  written time in PT, and whether the owner or the public sent it. Below the
  inbox it lists the reports already triaged, with their status and landing. The
  page has no controls. The home page shows the number of reports in the inbox,
  linked to the page.

Reports filed before this design sit under epics: the standing epic labelled
`intake:public-reports` and per-launch epics labelled `bug-report-run:<run>`.
Nothing files under them any more, and the Reports page lists their pending
reports in the inbox too.

### Build artifacts

The hub keeps large build files that hold nothing secret, such as the prebuilt
test oracles, so that a machine without a token, such as a cloud container's
setup script, can download them.

- **Storage.** Each artifact is one file in an `artifacts/` directory beside
  `hub.db`, named `<kind>-<key>.tar.zst` or `.tar.gz`, such as
  `oracles-<pins hash>.tar.zst`. The kind is lowercase letters, digits and
  hyphens, and the key letters and digits. There are no rows: the directory is
  the record, and a file's modification time says when it was uploaded.
- **Serving.** `PUT /artifacts/<name>` uploads one on the private listener with
  a machine's write token, replacing an artifact of the same name.
  `GET /artifacts/<name>` downloads one on either listener, including the public
  one at `[hub] public_url`. Like every hub route, these are under
  `/<project>/api`, so the public address of an artifact is
  `<public_url>/<project>/api/artifacts/<name>`. Uploads and downloads stream
  from disk. Downloads include the file length and accept a single byte range so
  clients can resume a transfer. `GET /artifacts` lists artifacts on the private
  listener.
- **Budget and removal.** `[hub] artifact_budget_gb` (default 10) caps the
  total, and an upload that would pass it is refused with 507. Upkeep keeps the
  newest `[hub] artifact_keep` (or 3 when unset) artifacts of each kind, deletes
  the rest, and over the budget deletes the oldest kept ones except the newest
  of each kind. It deletes an upload's temporary file once it has not been
  written for an hour.
- **Keep rule.** `[hub] artifact_keep` maps a kind to how many of it to keep,
  such as `{ cloud-target = 1 }`. After an upload of that kind is stored (and on
  upkeep), the oldest artifacts of the kind past the count are deleted with
  their markers. This keeps `cloud-target` packs, which are over a gigabyte
  each, from filling the budget or the hub's disk. The budget check does not
  count the artifacts an upload will replace this way, so a new pack is not
  refused for the space its predecessors hold; they are deleted only once it is
  stored.
- **Mirror.** `[hub.mirror]` gives a public `url` and a `command`
  (`tools/cloud/r2_put.sh {file} {name}`, resolved against the hub's repository
  checkout). After an upload is stored, and at every upkeep pass for each for
  each artifact with no marker file `artifacts/.mirrored-<name>` (or whose
  marker is older than `[hub.mirror] refresh_hours[kind]`, so kept packs whose
  external bucket expires objects by age are refreshed before expiry during an
  idle period), the hub runs the command in the background, one artifact at a
  time. Exit 0 writes the marker. A failure is logged and retried at the next
  pass. Replacing an artifact deletes its marker, and deleting an artifact
  deletes its marker too. The script stores the artifact in the R2 bucket as
  parts `<name>.part-00`, `<name>.part-01`, ... of 256 MiB, then an index
  `<name>.parts` with one line per part, `<part object name> <bytes>`, written
  last. A reader fetches `<url>/<name>.parts`, downloads the parts in parallel
  and joins them in order; a missing index means the artifact is not mirrored.
- **Mirror expiry.** Nothing in Ignite deletes an R2 copy. The bucket's
  lifecycle rules do, and they are kept in `tools/cloud/r2_lifecycle.json`.
  After editing that file, apply it from jarvis, where wrangler is logged in:
  `npx wrangler r2 bucket lifecycle set vellum-build-cache --file tools/cloud/r2_lifecycle.json --force`.
  The call replaces every rule on the bucket. The rules are:
  - `cloud-target-` objects are deleted after 1 day. One pack of about 2.7 GB is
    made per `staging` tip, about 50 a day, and a reader only looks for a pack
    among the 30 first-parent commits before its checkout, which is less than a
    day of commits. A 3-day rule held about 460 GB.
  - `ignite-linux-` objects are deleted after 7 days. They are made per
    `staging` tip too, but each is only about 13 MiB, so a longer window costs
    little. `ignite-linux-recent-v1.txt` lists the newest 16, so that a
    container finds one however far behind the tip it is.
  - Incomplete multipart uploads are aborted after 7 days, Cloudflare's default.
  - Other kinds, such as `oracles-`, never expire. Their newest artifact can be
    months old and still in use, and the hub never uploads an artifact again
    once its marker file exists, so an expired copy would leave every cloud
    container downloading it from the hub's slower public address. They are made
    only when their key changes.
- **Commands.** `ignite artifact put <file> [--name <name>]` uploads a file
  (under its own name by default) and `ignite artifact list` lists the
  artifacts.

### Scheduled tickets

A meta-ticket is a template for work that recurs, such as a weekly sweep of
stale tickets. It is a ticket of type `meta` with an interval in hours, and the
hub copies it into a new child ticket on that schedule.

```sh
ignite ticket create "Sweep stale tickets" --every 24h -p P2 \
  --labels tier:light --body-file sweep.txt
ignite ticket update MAB12 --every 2d
```

- `--every` takes hours (`6`, `6h`) or days (`2d`), and on create implies
  `--type meta`. A meta-ticket has no parent, and keeps its type: an ordinary
  ticket cannot become one, or the other way round, because the first letter of
  the ID says which it is.
- Copies are due on a fixed clock that starts when the meta-ticket is created:
  at once, then every interval after. Each hub upkeep pass, once a minute, files
  the copies that are due.
- At most one copy is live (not closed) at a time. A due time that passes while
  a copy is live is skipped, so the next copy is filed at the first due time
  after that copy closes.
- A copy is an ordinary task, filed `open` so the pool may be offered it at
  once. It takes the meta-ticket's title, body, acceptance, design, notes,
  labels, priority and cores at the moment it is filed, so an edit to the
  meta-ticket changes every later copy and none already filed.
- The notes are how one copy leaves something for the next. A copy starts with
  the notes the meta-ticket held when the copy was filed, and before it closes
  it replaces them with `ignite ticket update <meta-ticket> --notes-file <file>`
  (the meta-ticket is the copy's parent). The body says what every copy does;
  the notes say what earlier copies found, so they are rewritten to stay short
  and are never a log that grows with each copy.
- The meta-ticket itself is never ready or offered to a worker, and closing its
  last live copy does not close it. Deferring it pauses the schedule, reopening
  it resumes the schedule, and closing it retires the schedule.
- On the dashboard, open meta-tickets have a "Scheduled" section on the home
  page. A meta-ticket's page shows the interval under "Every", which a person
  edits in place like any other value, and when the next copy falls due under
  "Next copy". A copy's page links to its meta-ticket under "Schedule".

### Show a child the relevant parts of an epic

In the epic's Design field, give each section a unique ID in a level-two heading
such as `## dash. Dash casting`. Use letters, digits, hyphens or underscores in
IDs. Use `## common. Epic-wide rules` for the rules every child must follow. A
section includes its subheadings and ends at the next level-one or level-two
heading. Keep the common section short enough to show with each child.

Add a `design:dash` label to the child. For a child that also uses a shared
casting contract headed `## casting. Shared casting contract`, give it both
labels. A batch can set them in the child’s `fields`.

```json
{"labels": ["tier:light", "design:dash", "design:casting"]}
```

Use the exact case of the heading IDs. The labels refer to the immediate
parent's Design field. `ignite start` and `ignite brief` show the child's own
instructions, the common section if present, and the selected sections from the
current parent design. A missing or duplicate ID is reported with the command
for opening the full epic. Tickets without these labels get the standard brief.

## Workers and the pool

The daemon runs each worker as a headless CLI process, one `claude -p` or
`codex exec` process per turn. A person can watch workers on the dashboard or
with `ignite pool watch`. To work a ticket in a desktop session, run
`ignite start <ticket>`.

### The pool

`ignite pool` provides `list`, `pause`, `resume`, `usage` and `watch`. The Pool
page shows each machine's fleet state, providers and running workers. Use
`ignite pool usage` for locally observed plan windows and fleet holds. On the
private dashboard, open a worker's session to read its transcript. See
[Fleet settings](#fleet-settings) for controls that apply across the pool.

### Headless workers

A provider declares its executable and optional arguments in
`[pool.cli.<provider>]` and the tiers it offers in `[pool.models.<provider>]`.
The daemon uses [worker room](#derived-capacity) to decide how many new workers
to request.

```toml
[pool.cli.claude]
program = "claude"

[pool.models.claude]
sonnet = "claude-sonnet-5-6"
```

The provider's name identifies its sessions, probes, and model table. It uses
ASCII letters, digits, hyphens, or underscores, with `-slot` reserved as a
suffix for slot IDs. The optional `dialect` in `[pool.cli.<provider>]` selects
the adapter that builds commands and reads CLI events. It defaults to the
provider's name. A provider with its own executable and models can set
`dialect = "codex"` to reuse the Codex adapter.

The optional `env` table gives the provider's turns and probes variables of
their own, with a leading `~/` replaced by the user's home. It lets one machine
run workers from several accounts of the same service at the same time: each
account is a provider whose `env` names a separate configuration directory.

```toml
[pool.cli.claude-b]
program = "claude"
dialect = "claude"
env = { CLAUDE_CONFIG_DIR = "~/.claude-b", CLAUDE_CODE_OAUTH_TOKEN = "" }
require_file = ".claude-b/.claude.json"
```

Claude Code keeps the login, transcripts and history of each `CLAUDE_CONFIG_DIR`
apart, including the macOS Keychain entry. The empty `CLAUDE_CODE_OAUTH_TOKEN`
matters on a machine whose daemon has that variable set, since the CLI would use
the token ahead of the directory's own login. Sign in on each machine with
`CLAUDE_CONFIG_DIR=~/.claude-b claude auth login`. `require_file` keeps the
provider off a machine where that directory was never made. The provider has its
own share, stop percentages, usage windows and holds in the fleet settings, and
a `provider:claude-b` label pins a ticket to it. A `provider:claude` label means
only the first account. The values of `env` are kept in run records, so never
put a secret there. The headless justiciar runs only on a provider without
`env`.

To add a dialect, add a file under `ignite/crates/ignite_core/src/cli/` that
implements `CliApp::name`, `command`, `read`, and `classify`, and register the
adapter in that module's `ADAPTERS` list. The adapter can also implement
`digest` to publish readable transcript lines. Configure the provider and its
tiers with the same `[pool.cli]` and `[pool.models]` tables.

- The daemon includes each provider whose probe passed when it asks the hub for
  work. The hub names the provider in its reservation. The daemon gives back a
  reservation if that provider went on a CLI hold or has no configured program.
- A probe turn is a one-word turn on the provider's cheapest model. The daemon
  runs one for each provider when it starts, and offers none of the provider's
  workers until one passes. A restart keeps the last pass instead when the
  provider's program on the `PATH` is unchanged (the same resolved path, size
  and modification time) and the pass is less than a day old, because the daemon
  restarts into most releases and each probe used to withhold the machine's
  workers for up to 9 minutes. A CLI hold forgets the pass. Probes start without
  waiting for cores, because a model turn uses almost no CPU, and the providers
  the fleet lets take unpinned work, and that are on no usage hold, are probed
  first.
- At start, the daemon leaves out each provider whose program is not on its
  `PATH`, and logs one line for each. Such a provider is never probed, held or
  offered, so a machine where a provider was never installed files no justiciar
  ticket for it. `ignite doctor` warns about the missing program, and the daemon
  picks the provider up at its next start once the program is installed. The
  daemon reads available memory when it computes worker room and checks for
  memory pressure again after getting a reservation.
- Each new worker gets a session ID, `cli-<app>-<8 hex>`, which every turn
  carries in `IGNITE_SESSION`. The daemon takes the lowest free worker number
  for the provider and stores the worker's ticket, model, effort, turn number
  and prompt in the local database. When the ticket ends, the daemon removes the
  worker's row. Turn history and transcripts let a lane successor, regression or
  reverted ticket continue an earlier transcript. A CLI landing keeps its
  transcript available for repairs for 24 hours. Repairs from the same landing
  can use it in sequence. If the transcript cannot be resumed, the worker starts
  fresh. `ignite pool list` and the ticket's history show the hand-off and its
  reason.
- A ticket that a CLI session gives back without closing it goes back to that
  session. This covers parking it with `ignite release --await-tip`, a release
  that does not count against the ticket, and a landing that leaves the ticket
  open. The hub records the session, machine and provider in the ticket's
  `last_holder` metadata. For ten minutes after the ticket becomes ready again,
  while that machine reports, dispatch offers the ticket only to that machine
  and provider, and the reservation names the session, so the daemon continues
  the session and its transcript instead of starting a new session that reads
  everything again. After that, any machine may start it fresh. A release that
  counts against the ticket, or that names what the ticket needs, records no
  holder. A justiciar ticket, which parks and is offered again several times
  during one freeze, gains the most.
- A reverted ticket that another machine claims after its ten minutes loses its
  culprit affinity, so the machine with the old transcript does not later resume
  it and repeat the work the new session did.
- Every turn, probe and usage poll runs with the Ignite home's `no-browser`
  folder first on `PATH` and `BROWSER` pointing into it. Its `open` and
  `xdg-open` print a refusal and fail. A CLI whose saved sign-in fails may start
  a browser sign-in by itself, even in print mode, and without these stand-ins
  each run opened a new browser tab on the machine. The run instead fails its
  sign-in and ends in a CLI hold, and no worker ever opens a window.
- Three loops follow the pool. `ignite-cli` reads running turns and acts on
  their ends about once a second. `ignite-cli-health` runs probe turns and
  reports CLI holds. `ignite-cli-dispatch` asks the hub for tickets every ten
  seconds. `ignite status` shows the machine's worker room and its limits.
  `ignite doctor` lists all three loops.

A turn:

- A turn is a supervised command, so it outlives the daemon like any other. Its
  `output.log` is the CLI's event stream, one JSON object per line.
- Starting is two-phase. One transaction records the turn as starting, with its
  prompt and the messages it delivers; then the supervisor starts, with the slot
  and turn number in its `spec.json`. A daemon that dies between the two finds
  no run for the turn and starts it, and one that finds the run takes it over,
  so a turn is never started twice.
- The supervisor's command, `ignite internal cli-turn`, takes
  `sessions/<session>/lock` in the Ignite home, waiting while another turn holds
  it, and then becomes the CLI program, which keeps the lock until it exits. A
  repair waits if another worker still uses its culprit's transcript. The
  supervisor records the last turn it ran in `sessions/<session>/turn` and
  refuses a turn that is not newer. If two supervisors start for the same turn,
  only one runs the program.
- At start, a daemon looks for the run whose `spec.json` names each recorded
  turn. No run means the turn never started, so it starts it. A run whose lock
  is held is running, one with `result.json` has ended, and one with a free lock
  and no result was interrupted, as by a reboot: its process group is ended
  first. The daemon starts the turns that never started before its socket
  answers, and leaves the rest to `ignite-cli`. Within one daemon, a hand-off
  and the loop can both find a turn recorded as starting; looking for its run
  and starting it happen under one lock, so the second finds the first's run. A
  turn's run is marked with `output.keep`, so its log is kept for 14 days.
- The model and effort are arguments of every turn. Claude's first line names
  the model before any request is made. If it is not the one asked for, the
  daemon ends the turn, releases the ticket and stops reporting that tier to the
  hub for 10 minutes. Codex names no model, so its turns rely on the argument
  and on the refusal it prints.
- The transcript ID is read from each turn's first line and never assumed: a
  Claude turn resumed after its process was killed reported a new one.
- The daemon that is running reads the events and decides what follows a turn's
  end, so a fix to that logic reaches every worker at the next restart. Reading
  is repeatable: what a line causes is keyed by slot, turn and line number. A
  line that is not JSON, and an event of an unknown type, is skipped.
- Codex workers use `ignite --detach` before a long `run`, `test`, `check` or
  `land` to get a handle in the first tool call. A running reply exits with code
  5\. The worker can end its turn and continue from the exit status and bounded
  output in the resume prompt. `ignite --detach wait <handle>` returns the full
  reply if ready, or exits with code 5 immediately while it runs.

What follows a turn's end:

1. The ticket is no longer held (landed, released or closed): the slot is free.
2. The turn ended normally with the ticket held. If an `ignite` verb of the
   session still runs, the daemon resumes the worker when the verb ends. The
   resume prompt includes results from this turn that the worker has yet to
   collect. If there is no work to wait for, the daemon resumes immediately when
   it has a result or message to deliver. On an idle end it resumes once with
   the text that `ignite turn-ended` blocks with. A second idle end releases the
   ticket with the worker's last message as the note. Claude's `Stop` hook runs
   in a headless turn too and gives the same block inside the process. This rule
   covers Codex and a hook that fails. A Claude process that a Codex worker
   starts, such as a reviewer, inherits the worker's session variable, so its
   `Stop` hook names the worker. The daemon lets that process stop and does not
   count it as an end of the worker's turn.
3. The turn was interrupted: it printed no result, because the process crashed,
   was killed, the machine rebooted, or the daemon ended a hung turn. The daemon
   resumes it at once and tells the worker its last tool call may not have
   finished. After 5 such ends in a row with no `ignite` command between them,
   it releases the ticket and reports to the justiciar.
4. The plan limit was reached: the ticket is released, and a 100% sample of that
   window starts the usage hold.
5. The failure is not the session's: not logged in, a refused model, a program
   that disappeared since the daemon started or fails before its first line, a
   probe turn the operating system refused to start (`start_failed`, which names
   the error, such as a full disk), or an API error. The slot is parked with its
   ticket held and the app goes on a CLI hold. During a hold no turn starts for
   that app on this machine, and the daemon runs the probe turn every 5 minutes;
   the first success resumes every parked slot. After an API error or a turn
   that printed nothing, which often pass within a minute, the first probe runs
   after 30 seconds and each later one when the hold has lasted twice as long,
   until they are 5 minutes apart. A hold posts one notification when it starts.
   It files one justiciar report only after a probe that ran after the hold
   started has also failed, so a backend that recovers within 5 minutes files no
   ticket. It files none while the hub has a usage hold on the same app, because
   a provider whose quota has run out can fail in ways that look like an API
   error. A hold because the CLI is not logged in files a P0 `needs:person`
   ticket instead, with no machine pin, which says how to sign that machine's
   CLI in again: no worker can do that, and a ticket pinned to the machine would
   wait at the head of its queue. Either ticket closes when a probe passes. A
   single API error first retries after 30 seconds.
6. Anything else parks the slot and is reported. An end the daemon cannot place
   never releases a ticket and never starts a turn.

A turn is hung when its `output.log` has not grown for 30 minutes while no
`ignite` verb of the session runs and the CLI has no live child process.

Messages, usage and repair:

- `ignite tell`, stall reminders and wake-ups for a CLI session are rows in
  `cli_messages`, and the next turn's prompt is every undelivered one in order.
  A message is marked delivered in the transaction that records the turn as
  starting, and queued again if that turn printed nothing.
- A tell reaches the worker through the hub's feed, which the daemon's dispatch
  loop reads every 10 seconds.
- `ignite tell --now`, and every order from the holder of an incident or
  justiciar ticket, ends the running turn's processes, whatever the worker is
  doing (an `ignite` verb, a shell command or writing), and resumes with the
  message marked as an urgent order. It waits while a `land` of the session has
  begun its push. An ordinary `tell` waits for the turn's end.
- A worker that ended its turn to wait for a detached `run`, `test` or `check`
  has no turn to end. An urgent message starts its next turn while the command
  keeps running, and the prompt names the handle and how to inspect or stop it.
  The command's result reaches the worker once, when it ends. These commands do
  not hold the tree or end the ticket, so the worker may work beside them.
- A resumed turn's prompt opens with its messages, and the note about how the
  last turn ended ("Your process was interrupted...") follows them.
- The digest of a turn that an urgent tell ended gets a last line saying that
  Ignite ended it to deliver the message, after whatever the CLI printed (the
  Antigravity CLI prints `failed: interrupted`).
- The holder's daemon records what it did with an urgent tell in the ticket's
  `tell_now_did` metadata. `ignite tell --now` waits up to 45 seconds for that
  record and reports it (it ended the turn, the session is landing, or no turn
  was running). Without a record it says that it does not know.
- Every `rate_limit_event` of a Claude turn is a sample of the plan's usage, so
  the daemon can report usage while workers run. When a Codex turn ends, the
  daemon reads the latest rate-limit snapshot from that turn in the Codex
  session transcript. Each turn's cost and token counts go to the hub with its
  ticket.
- Every column of the CLI tables and every field of JSON kept in them has a
  default, and the release selftest decodes every row of the copied database
  with the new build, so a release that cannot read an older build's rows is
  rejected before any daemon restarts into it.
- When the daemon has been down for 15 minutes and `justiciar-needed.json`
  exists, a machine with a configured CLI provider has its monitor start one
  headless justiciar turn in the main checkout, on the `high` tier at `high`
  effort, as session `cli-monitor-justiciar`. Its prompt is
  `ignite guide justiciar` with the crash evidence: the monitor's request, the
  newest crash record, and the last 50 lines of the daemon's log and of
  `starts.jsonl`. The turn holds `monitor/justiciar.lock` in the Ignite home and
  logs to `monitor/justiciar-<n>.log`. Later runs resume its transcript while
  the daemon still does not answer, at most 6 turns per incident and never two
  at once. The incident ends once the daemon has answered in two runs in a row.
- The daemon sends a digest of each transcript to the hub, which shows it at
  `/pool/session/<id>` with a box that sends `ignite tell`.
  `ignite pool watch <ticket or session>` follows the same digest in a terminal,
  read from the local logs (`--no-follow` prints what exists and exits). For a
  session this machine does not run, it reads the hub's copy of the digest
  instead (`GET /transcripts/<ticket or session>`), so it also follows a CLI
  worker on another machine. The digest of a turn is one line for each message
  the worker wrote, each tool call (its name and its whole input, up to 20,000
  characters), the first 400 characters of what the call returned and the turn's
  result. Messages and results are cut to 2,000 characters. `pool watch` prints
  only the first line of a call. The daemon queues new lines in its outbox, so a
  hub outage loses none. It forgets what it queued when it restarts and queues a
  running turn's lines again, which the hub stores once, keyed by session, turn
  and line number. `ignite pool list` shows each active worker's state and each
  CLI hold, and `ignite doctor` warns when a configured provider has no program
  on the daemon's `PATH`. Transcripts can hold secrets, so the hub serves them
  on the Tailscale listener only.

`ignite turn-ended --transcript <id>` names the process that stopped. When the
worker's current turn printed another transcript ID, a Claude process that the
worker started, such as a reviewer, has stopped, and the call changes nothing.

A CLI worker's `ignite turn-ended` blocks if a process under the session is
still running outside an `ignite` verb. The supervisor ends that process with
the turn. The first block names `ignite run -- <command>` and `ignite wait`. The
second releases the ticket. Titles do not apply. `ignite start` and
`ignite prime` leave out the title lines for a session whose ID starts with
`cli-`, and name the `cli-worker` guide, which says: start no background shell
commands, wait in the foreground with `ignite wait`, never ask a person, and end
the turn only after `ignite land` or `ignite release`, or to wait on an `ignite`
verb.

The `cli_e2e_*` tests in `ignite_daemon` use a script that stands in for a
provider, a fake clock, real supervisors and a real database file. They cover a
daemon restart during a turn, a program killed mid-turn, a reboot that left no
supervisor and no result, a crash between recording a turn and starting it, two
starts of one turn, a row an older build wrote, a plan-limit end, a refusal with
its CLI hold and probe, `ignite tell --now` during a shell command, a message
waiting when a turn is ended from outside, and the block text followed by a
release.

### What the daemon hands off, and when

A daemon asks the hub for work with its current room, provider offers and
scheduler readings. The hub considers tickets in this order:

1. A justiciar ticket for a fault in Ignite or its workflow. Like a regression,
   it skips the test of expected cores.
2. A repair blocking tip verification, then other open regression tickets. These
   go ahead of allocation-controlled work, even when their Allocation is zero.
   They still need a tree on a machine that can run the check and can bypass the
   ordinary worker room and expected-core limits.

An active machine takes every ticket of the first two kinds that it can, even
while it asks only for tickets that hold `master` back, for example because a
check fails the same way for several of its workers. A checks-only machine works
one such ticket at a time. It also takes a request to verify a staging failure
(a ticket whose metadata carries `baseline_verification`), in the same single
slot. A cloud landing whose gate fails a check that also fails at staging files
that request and waits for the fleet's result. One landing has at most one open
request per platform: each further check it reports is added to that request,
whose body lists the first 50 checks with both input hashes and the one
`ignite test --rerun` call that runs them all. Landings share requests. A
landing without one joins a request for its platform that no worker has claimed
yet, or a claimed one that already lists the same check with the same input hash
or at the same commit, so that check runs once. A check that two landings saw
with different input hashes is listed once for each hash, and one run at the
commit where they were computed, or a newer one, answers both. The request is
filed at P0 with an allocation of 1000, because a finished landing waits for it,
so it starts even on a full fleet, and one per machine starts without a free
build slot (see the paragraph after **urgent** tickets below). It goes to a
machine and a tree that hold the builds its checks need, when there is one, and
its `ignite test` gets cores in the `land` class.

No request is filed for a check whose exact input hash the fleet has already
judged on `staging`, in a tip round or in the comparison of a landing on a fleet
machine. A failure files the repair and a pass sends the failure back to the
landing, as if a request had been answered. A worker's own run in another
ticket's tree does not count. When `staging` has moved past the commit that the
landing reports, only a pass answers this way.

`staging` often moves before the fleet answers, so an answer follows the check's
inputs, not the commit. A result recorded under a request at any commit of
`staging` lets the landing go on while the check, its platform and its input
hash at the current tip are the same as in that run. A different input hash is
never excused by an old result, and a pass sends the failure back to the
landing. When a run under a request fails a check it lists, upkeep files the
repair on its next pass, without waiting for the landing to ask again, up to an
hour after the request closes. When the tip moves, upkeep makes an unclaimed
request name the new tip while the landing's ticket is open. The request then
says that its input hashes were computed at the older commit and that the
worker's run records the new ones. Upkeep closes an unclaimed request when the
tickets of all its landings have closed, and takes the checks of a closed one
off a request that another landing still waits for.

Upkeep also tells each landing when the fleet has answered every check that this
landing waits for: it comments on the landing's ticket with the results and ends
a hold from `ignite release --hold-until <request>`. The landing doesn't wait
for the checks of the other landings in the request. Its retry still reads each
result under the exact check, platform and input hash.

A cloud landing that only such checks refuse does not end. `ignite land` keeps
running, polls the hub every five seconds and shows the outstanding request as
its step. Each read-only poll has a five-second deadline. If staging changes a
check's inputs while the fleet is building, the landing can compare the check
again without waiting for a verdict on the old inputs. It holds no `staging`
lease, no landing tree and no cores meanwhile. Its question changes nothing on
the request. Once the fleet has answered for every check it waits for, the
landing begins again in the same command, and what already passed comes from the
result cache. A check that the fleet passed on `staging` refuses the landing at
once, with the advice to release the ticket to the fleet. The landing also ends
after 30 minutes without an answer, and when it would wait for a fourth time.
Its reply then tells the worker to run `ignite release --hold-until <request>`.
An emergency or `ignite stop` ends the wait, and a landing that a restarted
daemon runs again waits again. Any other failure in the gate refuses the landing
without a wait. The `land:verification` record names the outstanding check, the
request tickets and `POST /baseline-failure`. Until December 24, 2026 the worker
released the ticket every time: requests were answered in 4 to 23 minutes, but
the median landing came 125 minutes after the release, from a new container.

A checks-only machine takes these requests because each one needs the check's
platform, and when every machine of that platform is checks-only, nothing else
could run it. A request is a short check run, the kind of work checks-only
exists for. A pause that keeps every machine to tickets that hold `master` back,
or a daemon that asks only for those, still excludes it.

3. A ticket with finished saved work: a landing that tip verification reverted,
   or a saved branch whose landing gate has already run. It is offered even when
   its pool has allocation zero or is at its `--max-workers` cap. The highest
   weight goes first: the ticket's own allocation when it has one, otherwise its
   pool's weight. This step mixes pools, and an epic's child rarely has an
   allocation of its own, so the finished work of a heavier epic lands before
   standalone tickets.

   The dashboard shows such an open ticket with a teal "Ready to land" dot
   instead of the orange "Open" dot, and its title says what a hold waits for:
   the freeze, another ticket or a time.

4. An eligible improvement ticket when improvements are under their default
   share of recent hand-offs. This applies to improvements outside the
   explicitly weighted Efficiency improvements pool. See
   [Improvement tickets](#improvement-tickets).

5. An **urgent** ticket (allocation 1,000 or more) that is in no weighted epic,
   the one that has been ready longest first. This step applies while fewer than
   a quarter of the fleet's working sessions hold such a ticket, and always to
   one. Past that, urgent tickets wait for their pool's turn in step 6. An
   urgent child of a weighted epic is only ordered within its epic. A parked
   ticket or pool stays parked, and the machine must still be able to take the
   ticket. The Available page marks these tickets "Urgent". Before this step
   existed, the General pool's turn came late when the set epics weighed 8,000,
   and four times between December 22 and 24, 2026 an operator round set every
   epic to weight 1 for up to an hour to get one landing fix claimed.

6. A ready ticket from the pool furthest below its allocation. Within that pool,
   saved work that never reached a landing gate goes first, then the highest
   ticket allocation, then the longest chain of tickets waiting behind it, then
   the oldest. Unfinished saved work waits for its pool's place, so a pool of
   weight 1 that only fills idle slots does not hold its saved branches ahead of
   a heavier pool's fresh tickets.

A machine can take a ticket when all of these hold:

- Its state permits the ticket and the hub can reserve it for an eligible
  provider. See [Fleet settings](#fleet-settings),
  [The provider mix](#the-provider-mix) and
  [Machine and provider pins](#machine-and-provider-pins).
- The daemon can lease an existing ticket tree or create one.
- For a ticket other than a regression, its expected use of cores fits beside
  the tickets already in progress there. See
  [Light and heavy tickets](#light-and-heavy-tickets).
- The machine runs the ticket's required operating system, if it has one.
- The machine can run every check family that Ignite requires for the ticket's
  named files. The Simulator family requires a Mac worker for iOS host paths.
  Shared engine and client changes still invalidate the Simulator result for
  macOS tip verification.

Not every ticket is offered:

- File new plans with epic allocation zero. The operator activates a plan by
  setting a positive weight in Allocation or running
  `ignite ticket update <epic> --allocation <weight>`. A new epic and tickets
  filed under a pending epic start in `pending_approval` by default. Setting a
  positive allocation opens a pending epic and its pending descendants. A
  pending child epic or milestone at zero has its zero cleared as it opens, so
  its tickets share the nearest weighted ancestor's pool; one with a positive
  weight keeps it. A zero set on a descendant that is already open stays, and
  parks that descendant's work.
- Standalone tickets are normally filed `open`. Setting a ticket's Allocation to
  zero parks it for automatic dispatch, as does a zero on its effective pool. A
  source set to zero parks its work even if one of its tickets sits under an
  epic. Setting an allocation affects future hand-offs. A session can still
  start a parked ticket by name if it meets the claim rules.
- The hub files improvements and fault reports pending, and files work holding
  `master` back open. Each pending report belongs to an automated source, such
  as Efficiency improvements, and inherits that source's allocation: its own
  weight, or the General pool's when it has none. Upkeep opens the report while
  that allocation is positive, so setting a source to zero is how an operator
  holds its reports for review. A report that a person set back to pending stays
  pending. A player's bug report is the exception: it waits pending until the
  owner triages it (see [Bug reports](#bug-reports)). The hub also opens an
  existing report when a later tip begins waiting on it.
- A ticket marked `needs:person` is never offered.
- The hub refuses a ticket that no machine could ever take, with exit code 1
  from `ignite ticket create` or `ignite ticket update`. Dispatch infers the
  check families a ticket needs from the paths its text names, and one machine
  must run them all. A ticket that names, by full path, a file that brings in a
  macOS-only family and a Linux-only family therefore fits no machine. The hub
  tests each new ticket, and each update that changes a ticket's body,
  acceptance, labels, `needs_os` or parent, against every registered machine in
  any state and against `[pool.cloud]`. The refusal names each conflicting
  family, the systems it runs on, and the path or label that brought it in. To
  fix the ticket, name the file by its file name instead of its path, drop or
  change the OS requirement or the pin, or split the ticket. Pass
  `--allow-unplaceable` for a ticket that is meant to wait for a machine that
  does not exist yet. The hub then records the ticket in the fleet change log.
  Tickets labeled `needs:person` skip the test. A ticket filed with
  `--automatic` gets the same refusal, because an automatic filer that files a
  ticket no machine can take has a bug. A check manifest change can still strand
  a ticket filed earlier. Stuck-epic upkeep counts such a ready ticket as not
  moving. `ignite ticket show` prints the reason on its `ready` line, and the
  Available page puts a red chip on its card.

### Machine and provider pins

A `machine:<name>` label pins a ticket to a machine. A `provider:<name>` label
pins it to a coding-agent CLI, such as `codex`. Each pin is inherited
independently from the nearest ancestor that sets it. An unpinned ticket can go
to any eligible worker. When a ticket has multiple labels of the same kind, the
first nonempty one applies. The ticket page shows the effective values in its
Machine and Provider rows and marks inherited pins. The dropdowns list
registered machines and known providers. Choosing None clears the ticket's own
pin, so any pin from an ancestor applies again.

To keep a ticket off one provider, use
`ignite ticket update <id> --add-label no-provider:codex`. This excludes both
local and cloud Codex workers, including manual cloud launches. Other providers
remain eligible. Each `no-provider:<name>` label applies to the ticket and its
descendants. Exclusions accumulate and take precedence over a positive pin.
Remove a label where it was added with `--remove-label no-provider:codex`.
Changing the ticket text does not clear the label.

A repository can also set `[provider_exclusions.<name>]` in `ignite.toml`.
Dispatch skips the provider when a ticket has any of the listed `labels`, its
body or acceptance criteria contain any literal string in `text`, or a file on
its saved branch matches any pattern in `paths`. A ticket that names files
matches the path rule when every named file matches. This lets a UI ticket cite
card definitions alongside the client files it changes. The rules apply to
existing tickets the next time dispatch chooses a worker.

Tickets are filed without a provider pin, so that the fleet settings decide
which provider takes each one. Only the arms of a model trial carry one. When
work needs one machine, file it with
`ignite ticket create --labels machine:<name>`. On an existing ticket,
`ignite ticket update --add-label` and `--remove-label` change its labels.
`ignite ticket show` and `list` print pins with the other labels.
`ignite plan check` warns when an effective pin names a machine or provider
unknown to the fleet.

File platform-specific work with `ignite ticket create --needs-os macos` or
`--needs-os windows` so the requirement is in place when dispatch starts. Use
`ignite ticket update <id> --needs-os <os>` to change the requirement, or
`--needs-os any` when the work can run on either system.

- `ignite ticket create --automatic` adds a machine pin for the filing machine
  unless the ticket already has one. The hub pins the tickets it files about a
  specific machine to that machine too.
- `ignite release --needs <machine>` replaces the ticket's machine pin.
  `--needs <os>` records the required operating system, and `--needs person`
  sets the ticket aside for a person.
- When a ticket holds up `master` and its pinned machine has been silent for 30
  minutes, a ticket marked for fallback can run on another machine that meets
  its operating system requirement and any provider pin.
- A machine pin does not bind finished work (a reverted landing, or a saved
  branch on which a landing gate has run or that a freeze or a landing move sent
  back) when the pinned machine cannot land it: it has been silent for 30
  minutes, it is `checks-only` or `off`, or it is less than half as fast as the
  fastest active machine heard from. Any machine that meets the ticket's
  operating system requirement, its check families and any provider pin may then
  land the branch. On 2026-12-02 a finished ladder measurement waited more than
  13 hours, ready and unclaimed, behind its `machine:cygnus` pin after cygnus
  was set to `checks-only` and then stopped reporting, while both Macs had idle
  workers. The pin was there because the measurement had to run on cygnus, and
  landing needs only the saved branch.

#### Work that holds master back goes to the fastest machine

On 2026-11-27 `master` waited more than eight hours behind a regression pinned
to the machine that held its culprit's transcript. That machine was at 99% CPU
and swapping, while a machine several times faster had idle workers. So a ticket
that holds `master` back (a regression, a justiciar ticket, a repair that blocks
a tip, or the adaptation of a release train's repair to `staging`) goes to the
fastest machine that can take it now:

- Once an hour hub upkeep measures each registered machine's speed from the last
  seven days of check records. Cloud sessions are not measured. For every check
  family and verb run on two or more machines, a machine's ratio is its median
  duration over the median of all the runs. Its slowness is the geometric mean
  of its ratios, each weighted by the check's median duration, so a build of
  minutes counts for more than a check of a second. Its speed is the fastest
  machine's slowness over its own, so the fastest has 1.0. `ignite fleet` shows
  each machine's speed, and `ignite fleet machine <name> --speed <n>` replaces
  the measurement. A machine with no measurement counts as 1.0.
- A machine that asks for work leaves such a ticket to another machine that has
  a free worker slot, fits the ticket's operating system and check families, and
  is faster. The culprit's machine keeps the ticket when its speed is at least
  75% of the fastest one's. A ticket passed over for a minute goes to whichever
  eligible machine asks next.
- A `machine:` pin that a person or worker added, such as with
  `ignite release --needs <machine>`, still binds.

The choice of tier and the provider's availability are described under
[The provider mix](#the-provider-mix).

The hub reserves the ticket for that machine in the same request, so two
machines never take one ticket. An operating system requirement is matched
against the machine's registration. A ticket with no such requirement can run on
either operating system if the machine and provider are eligible. What happens
next:

- The daemon starts a CLI worker, whose `ignite start` turns the reservation
  into a claim held by that session and tree. The machine's reservation code is
  required while the reservation is live.
- The daemon records pending starts in its local database. After a restart it
  retries any unexpired start with the same reservation code. If the CLI
  supervisor already started that worker, it returns the existing session.
- A reservation that no `ignite start` has claimed in 10 minutes lapses, and the
  hub can offer the ticket again. Closing or assigning a ticket cancels any
  unused reservation.
- A session that runs a command for a ticket whose lease expired, and that
  another session has since claimed, gets exit code 3.

For an unpinned ordinary ticket, the hub also checks whether
[placement](#placement) favors another eligible machine.

### Capabilities and cloud workers

Some work needs something no file shows: the Arena recordings, stable timing for
a benchmark, a real GPU, or the hub's private data. `ignite.toml`'s
`[capabilities]` table declares each capability with a one-line description. A
fleet machine offers every capability unless its `[machine.<name>]` table lists
it in `lacks`. A ticket needs a capability through a `needs:<capability>` label,
its own or one inherited from an ancestor (each capability from the nearest
ancestor that has it, so a label on an epic covers its children), or through a
changed file that matches a pattern in `[capabilities.paths]`. A key of
`[capabilities]`, `release-source`, can give Ignite's released source a
capability: the files `ignite_core::release_source::ignite_change` counts, the
same test that decides whether a landing moves the release ref (the files
directly in `ignite/` and the crates the `ignite` executable is built from,
without the check manifests). This repository leaves it unset, so a change to
Ignite's source may land from the cloud. The cloud container cannot push the
release ref, but the hub queues a cloud landing's release for a fleet daemon to
publish (see "A cloud container's Git identity" under [Processes](#processes)).
A container reserves no express cores, so the change lands through the gate on
the exact tip, which runs Ignite's families on Linux as a Linux fleet machine
would. Their macOS results come from tip verification in either case. A `needs:`
label whose value is not a declared capability constrains nothing. The
`maintenance` label adds no need of its own: a maintenance round reads and
writes its playbook through routes the cloud listener also serves (see
"Maintenance rounds" below), so a round needs `fleet` only when one of the
sources above says so, such as a playbook body that names `ignite ledger`. A
ticket whose body or acceptance names, in a code span or at the start of a line,
an `ignite` command that only a fleet machine can run (such as `ignite ledger`
or `ignite fleet`) needs `fleet`. The table is
`ignite_core::hub_commands::HUB_COMMANDS`. No ticket command is in it, because a
cloud session runs those too (see "Ticket commands" below). `person` is the
capability no machine offers, so every `[machine]` table lacks it.
`ignite_core::needs::effective_needs` works out a ticket's needs with the source
of each.

**Maintenance rounds.** A maintenance round is a ticket labeled `maintenance`
that does one round of a playbook: the meta-ticket of the same label whose body
says how to do a round and whose notes carry what rounds leave each other. The
round is a scheduled copy under the playbook, or a ticket whose
`maintenance_playbook` metadata names it, or else the playbook is the only open
maintenance meta-ticket. Two commands serve a round on a fleet machine and in a
cloud session alike (`ignite_core::maintenance` and
`ignite_hub::routes::maintenance`):

- `ignite ticket maintenance context <round>` prints the round's theme, the
  playbook's body and notes, the tickets in progress with the paths their text
  names, and the bug reports filed or closed since the notes'
  `Bug reports reviewed through:` time (the last 14 days without one), with no
  metadata or attachments, each list and text cut to a fixed size. It records on
  the round's metadata the theme it takes (`maintenance_theme`, which a filer
  may set, otherwise the notes' `Next theme:`) and the parts of the notes it
  read (`maintenance_base`).
- `ignite ticket maintenance apply <round>` merges the round's own notes (a
  `Round:` line, any `... reviewed through:` lines and the theme's
  `Candidates:`) into the playbook's notes. It replaces only the round's theme's
  candidates, the review cursors and the `Next theme:` line when it named this
  theme, and puts the round's line first in `Recent rounds:`, which keeps eight.
  It writes on condition that the playbook is still at the version it merged
  against, and merges again when another write beat it. Another round's change
  to the same theme since the context read refuses the apply until the round
  reads again, while a cursor another round moved keeps that round's line, or
  the later bug report time. Other themes are never touched, so rounds that run
  at the same time keep each other's results.

A cloud session may name only its own ticket as the round, and it changes the
playbook only through the apply: the playbook's body and other fields, and the
round's metadata, stay a fleet writer's to change.

The hub's private listener publishes `[capabilities]`, each machine's `lacks`
and `[pool.cloud]` when it starts, and dispatch reads them back with the check
families. A machine is offered a ticket only when it offers every capability the
ticket needs, and a refusal names the first one missing, as in `needs arena`.
Placement and the move of `master`-holding work to the fastest machine compare
only with peers that offer the ticket's needs. `ignite ticket show` and the
ticket page list each need with its source: the ticket's own label, a label
inherited from a named ancestor, or a file that matches a path pattern.

The cloud is a fourth source of workers: Claude Code sessions in Anthropic's
Linux containers, which dispatch treats as one pseudo-machine named `cloud`.
`[pool.cloud]` names the fleet machine that launches its sessions, the cloud
environment and repository, the check families a container cannot run (`skips`),
the capabilities the cloud offers (exactly those listed, none by default) and
its cores. The fleet's cloud policy, `{enabled, max_sessions, codex_sessions}`,
governs automatic cloud dispatch: `enabled` and `max_sessions` govern Claude
sessions only (off with a cap of 1 until the operator turns it on;
`max_sessions` is the cap of the first account, `claude`), while
`codex_sessions` (default 0) caps how many Codex Cloud sessions dispatch keeps
open, and automatic Codex dispatch also obeys the `codex` provider's settings
(see below). A fleet write that omits the cloud policy or `codex_sessions` keeps
the stored value.

The launcher's daemon asks `POST /next` with `cloud: true` on the cloud's
behalf, and only the machine `[pool.cloud] launcher` names may. The hub then
answers as for a Linux machine named `cloud` whose capabilities and cores come
from `[pool.cloud]`, and which runs every regression family whose platforms
include Linux except those `[pool.cloud] skips` names. It records the
reservation for `cloud`. It starts nothing while the cloud is off, while the cap
is 0, while the open sessions reach the cap, or while `[pool.cloud] listener`
(the public address of the hub's cloud listener) is unset, and says which. A
session is open from its reservation until its ticket is no longer in progress
on a cloud machine (`cloud-<session>`). Each container has its own cores and
build, so tickets in the cloud do not share cores. The Fleet page shows each
provider's session cap, with its working and starting sessions, under the
provider's heading. Its Cloud section shows whether the cloud is on, the open
sessions with their claude.ai links, the latest refusal, and the misroute rate:
releases from a cloud machine that added a `needs:` label, per 100 cloud claims
over 7 days. The caps and the switch are editable on the private dashboard. With
`[pool.cloud.accounts]` each open session names its account, as `ignite fleet`
does.

`ignite fleet cloud launch <ticket>` starts a cloud session for one named ticket
whether the cloud is on or off. This is how to try the cloud on a known ticket
before turning it on, since turning it on lets dispatch send any eligible
ticket. The hub refuses, with the reason, a ticket that dispatch could not send
to the cloud: one that is not open and ready, is claimed or reserved, needs a
capability `[pool.cloud] offers` lacks, or names files whose check families the
cloud cannot run. It also refuses while `[pool.cloud] listener` is unset, and
refuses a session that holds an ordinary ticket: only the operator, an incident
commander, a justiciar, a graph-repair worker or a vizier round may launch.
Otherwise it reserves the ticket for `cloud` for 30 minutes and adds
`<actor>: cloud launch <ticket>` to the fleet's change log. The launcher's next
`POST /next` is given that reservation before the policy is read, and its
session counts as open, but neither the off switch nor the cap refuses it. A
reservation that no session claims within 30 minutes lapses, and the change log
says so.

`ignite fleet cloud launch <ticket> --provider codex` starts a native Codex
Cloud thread instead of a Claude session. It needs a `[pool.cloud.codex]` table
naming the saved Cloud environment, the adapter program, and its client version.
On the launcher, sign in to Codex with the ChatGPT account that can run the
environment and run `tools/cloud/codex/install`. The adapter accepts an exact
environment name or saved ID. `ignite-codex-cloud environments` lists the
environments visible to that account. The launcher uses `[pool.models.codex]` to
resolve the ticket's inherited tier and verifies the model reported by Codex
before minting a launch code. Without a configured, compatible driver the hub
answers 503. The reservation keeps its provider. The hub gives it only to a
launcher that offers Codex, mints its code only for a Codex launch that names
the thread it prewarmed, and registers only that thread. The launcher prewarms
the thread before it asks for the code, so a failed prewarm mints none. It
submits the ticket prompt once, under a message ID saved in
`cloud-launches.json`. When a submission fails with its outcome unknown, the
launcher reads the thread's status by that ID before it retries, so an admitted
prompt is never sent twice. A Codex session is named by its thread's UUID
everywhere, as its machine `cloud-<uuid>` and in its link. When `codex_sessions`
is positive, the launcher's ask offers Codex, and fewer Codex sessions are open
than `codex_sessions`, dispatch reserves the next ready cloud-eligible ticket in
queue order for `cloud` with provider `codex`, independent of `enabled` and
`max_sessions`. It also needs the `codex` provider switched on with a positive
share, as a local codex worker does: at share 0 only tickets pinned
`provider:codex` go, and with the provider off none do. While any usage hold is
in force on `codex`, whatever its window, no automatic session starts, because
the hub doesn't know which model a Codex Cloud task runs. When this is the
reason nothing starts and Claude cloud dispatch also refuses, the Fleet page
names it (`codex is pinned only (share 0)`, `codex is on a usage hold (...)`).
Tickets pinned `provider:codex` come before unpinned ones. Codex skips tickets
pinned to another provider. When a Codex session releases unfinished work, it
goes to the back of this queue for 24 hours so one failing ticket cannot hold
the slot. A saved landing keeps its place after a worker claims and releases it.
This includes a saved branch whose landing gate ran, a landing interrupted by a
freeze and a reverted landing. The usual hold after two counted releases still
applies. If the launch fails before the worker claims the ticket, the cooldown
and the 24-hour penalty also apply to saved landings. A ticket that holds
`master` back comes first once any cooldown ends. Manual Codex launches count as
open Codex sessions. The session limit, the provider's switch and share and a
usage hold do not prevent a manual launch.

`ignite pool pause --all` and a full emergency hold automatic cloud dispatch of
both providers, as they hold every fleet machine, whatever the cloud policy
says. A pause that still hands off the tickets holding `master` back lets the
cloud take only those, through Claude dispatch. Manual launches are not held.
Switching the cloud off does not stop Codex sessions, so a pause of the whole
fleet uses `ignite pool pause --all`, not machine states and `--off`: on
2026-12-08 four Codex Cloud sessions started while every machine was set
checks-only and the cloud was off, and their landings forced a project rename to
be rebased and gated again three times.

A Codex thread runs the whole ticket in the turn its prompt started. Nothing
wakes a thread when a command ends, and ending the turn ends every command it
started, so the worker runs `ignite start`, `check`, `land`, `test` and long
builds attached to its shell and waits for each in the same turn, unlike a
Claude session, which runs them in the background. The ticket prompt,
`ignite prime`, `ignite guide cloud-worker`, the cloud `ignite start` and the
notice before a long verb all give a Codex thread these rules, chosen by the
saved session's thread UUID, and a Codex thread's long verbs are never refused
for writing to a pipe. A waiting thread posts no transcript, so each long verb
of a cloud session sends `POST /cloud/v1/progress` naming itself when it starts
and every five minutes while it runs. The hub keeps the latest report on the
session's work token, stamped with its own clock, and after the claim the
launcher counts each report as a post, never past the work token's 24 hours. A
check or landing that runs for hours keeps its claim, and the silence rules
apply from the last report once the verb ends. For a command that is not an
`ignite` verb, the launcher counts a turn that the adapter's `status` reports
running as activity until two hours after the turn's start, and never past the
work token's 24 hours after the claim. The start is the adapter's
`started_at_s`, or, when the service gives none, the round in which the launcher
first saw the turn running, which it keeps in `cloud-launches.json` until it
sees the turn not running. Either way the start is fixed, so reading the status
again never extends the window. Past the window, or when the status names no
running turn or cannot be read, the silence rules above apply: one wake message,
and the ticket back 30 minutes later.

The launcher sends a wake message or an `ignite tell` in the adapter's `steer`
mode, which adds the message to the thread's running turn, or starts a turn when
the thread is idle. The ticket prompt is sent without it, so the service refuses
the prompt (gRPC code 9) if a turn is already running. A wake message that a
running turn refuses still starts the last 30 minutes, so a thread that hangs
inside its turn loses its ticket. A progress report or a transcript line starts
the count again.

To inspect a Codex worker before it claims, send
`{"protocol":1,"client":"0.173.0","thread":"<uuid>"}` on standard input to
`ignite-codex-cloud status` or `ignite-codex-cloud progress`. Status includes
the latest turn's native timestamps when the service supplies them. Progress
includes timestamps and counts for recent history items even when the page has
no visible agent message or shell result. A running turn may return an empty
history page. The counts contain no item content.

Cloud sessions talk to the hub only through its third listener,
`IGNITE_HUB_CLOUD_LISTEN`, which serves the routes in
`ignite_core::protocol::cloud::CLOUD_ROUTES` under `/cloud/v1/` and answers 404
to everything else. Each session authorizes with tokens it gets by trading a
one-time code from its prompt.

The cloud listener has to be reachable from the internet, and from a container.
A container's outbound HTTPS goes through an egress proxy that allows only port
443: a request to Funnel's port 10000 is reset before it reaches the hub. So
Funnel serves the listener's `/cloud/v1` routes on port 443, beside the public
dashboard that 443 serves at `/`. Tailscale sends each request to the handler
with the longest matching path, so the dashboard keeps every other path. To set
it up on the hub's machine:

1. Add `IGNITE_HUB_CLOUD_LISTEN` to the hub's login service with a free local
   address. Either run `ignite install` with the variable in its environment,
   or, on macOS, add it to `~/Library/LaunchAgents/ignite.hub.plist` with
   `plutil -insert EnvironmentVariables.IGNITE_HUB_CLOUD_LISTEN -string 127.0.0.1:7347 <plist>`.
   A later `ignite install` keeps the value it finds in the installed service.
2. Reload the hub's service so that the hub binds the new address. On macOS that
   is `launchctl bootout gui/$(id -u)/ignite.hub` and then
   `launchctl bootstrap gui/$(id -u) <plist>`. A kickstart restarts the process
   with the environment launchd already loaded, without the new variable.
3. Publish it with
   `tailscale funnel --bg --https=443 --set-path=/cloud/v1 http://127.0.0.1:7347/cloud/v1`.
   This adds to the existing Funnel configuration and does not replace it, so
   the public dashboard keeps working.
4. Check it from outside the tailnet. A `POST /cloud/v1/exchange` with the body
   `{"code":"bogus"}` answers 401, and `/` still serves the public dashboard. On
   the hub's machine its own name resolves to its tailnet address, so resolve
   the name with public DNS and pin curl to that address with `--resolve`.
5. Set `[pool.cloud] listener` in `ignite.toml` to the public address without a
   path, here `https://jarvis.tail4b0774.ts.net`.

The launcher's daemon runs the loop `ignite-cloud-launch` every 15 seconds. Each
round asks the hub for cloud work again and again until the hub gives none, so
it fills every free slot, and stops early at a launch that starts no session.
`ignite status` shows the hub's reason for giving none after the loop's line.
For each reservation the cloud gets, it asks the hub for the ticket's one-time
code (`POST /cloud/launches`), which also names the ticket's model tier. It
reads the tier's routine from the hub setting `cloud.routines.<tier>`, or
creates one with a short `claude -p` turn whose only tool is `RemoteTrigger` and
stores its ID there with the model and branch it was made for. The routine's
repository source names `[repository] staging` as its `revision`, so its
sessions clone staging, not the default branch, which lags behind it by hours.
The clone holds the hooks and `tools/cloud/setup.sh` a session starts with,
while `ignite start` still leases the work's tree at the `staging` tip. A
routine whose launches failed twice in a row is created again, and so is one
whose stored model is not the tier's model in `ignite.toml` now, or is unknown,
and one that clones another branch, since a routine fixes the model and branch
of every session it starts. A second such turn, the launch turn, fires the
routine and replies with the new session's `cse_...` ID, which must have that
shape exactly. The launcher registers the session with the hub
(`POST /cloud/sessions`), which claims the ticket for the session's machine
`cloud-<session>` and takes the cloud's reservation, so the ticket is in
progress from the launch. The session's own `ignite start` first trades the
code, before it builds anything, and the hub counts the session as working from
then and as starting until then. Minutes later, after its build, it finds the
ticket held and records its tree. The launcher then sends the ticket prompt with
`claude -p --cloud <session>` on standard input. The prompt holds the ticket's
ID, the code and the listener's address, and never the ticket's text. The two
turns are supervised commands whose cost is recorded against the ticket. They
start without asking the scheduler for cores, since each is one network call, so
they never wait behind builds on a busy launcher. The prompt and every later
message go only to standard input, so the code is never on a command line, in a
run's records or on the dashboard.

The launcher gives a ticket back (`POST /cloud/sessions/release`) when a launch
yields no valid session ID, when the session does not trade its code before the
code expires, or when the session posts nothing within 30 minutes of its prompt.
Giving back a session that never ran `ignite start` reopens the ticket with the
release cause `not-started`, which is not counted against the ticket. The code
lives 30 minutes from the launch, and the launch keeps the ticket's reservation
live as long, because a lapsed reservation revokes the code. A session first
waits for a container, the environment's setup and the repository's
session-start hook before its `ignite start` trades the code, and 15 minutes
proved too short for that. A session whose code is refused, because its ticket
was given back while it waited, is told to end at once. The launcher sends a new
`ignite tell` on the ticket to the session, after the fixed paragraph
`Message from Ignite:`. A session that posts nothing for 30 minutes gets one
wake message, and its ticket is taken back after 30 more silent minutes. A post
is a line of the session's transcript or its own comment on the ticket since it
claimed it, and each one starts the 30 minutes again. A comment by anyone else
is not a post. A Codex thread sends no transcript while its turn runs, so while
it waits on a long command that is not an `ignite` verb, its comments are what
keeps the ticket after the turn's first two hours. A session that has made
contact but whose `ignite start` has recorded no tree has not started its
ticket, so its posts do not count: it is woken 30 minutes after contact and its
ticket is taken back 30 minutes later, whatever it answers, unless a running
`ignite start` reports progress. When the session sent its committed work to the
ticket's saved-work ref before it went silent (see below), the give-back records
that ref as the ticket's saved work and its note names it, so the next
`ignite start` resumes from it. The sessions it follows are kept in
`cloud-launches.json` in the Ignite home, so a restarted daemon goes on
following them. The file also holds each reservation from the moment the hub
gives it until its session is registered or the hub takes it back, because the
hub offers no other cloud ticket while a reservation waits to be launched. A
daemon that starts with one there registers and prompts the session if the
launch turn had named it, and otherwise gives the ticket back, which does not
count against the ticket. A daemon that restarts for a new release first waits
for a launch in progress, for at most 30 seconds.

The account runs only so many containers at once. No documentation or reply
names the number. A session past it accepts its prompt and then runs nothing
until another container ends. On 2026-12-23 every launch ran its first command
within 20 seconds until 29 sessions were running, and later ones waited 6 to 28
minutes or until their codes expired. So the launcher learns the number from
which launches start (`cloud_launch_room.rs`). A launch is overdue after twice
the median time that the latest 20 launches took to make contact, and never
before 8 minutes or after 15. While one is overdue, no further Claude session
starts, so that local workers take the next tickets, and the launcher remembers
how many sessions were running. Below that number it launches freely. At that
number it tries one session at a time: 15 minutes after it last found a launch
overdue, and at once after a try that started in time, which raises the number.
A launch that was such a try, or that was overdue together with another, has its
ticket given back 5 minutes after it became overdue. `ignite status` shows why
no session starts. While other sessions run, a launch that never started does
not count toward the pre-claim backoff, which is for a broken environment.

**Several Claude accounts.** Cloud sessions can start in more than one Claude
account. `[pool.cloud] environment` is the environment of the provider `claude`.
Each further account is a provider with an `env`, as
[Headless workers](#headless-workers) describes, and a table naming its own
cloud environment, because a personal environment belongs to one account:

```toml
[pool.cloud.accounts.claude-b]
environment = "env_..."
max_sessions = 1 # The account's cap until the fleet settings give it one.
```

The account must be signed in on the launcher with `claude auth login`, needs
its own connection to the repository on GitHub, and its environment needs the
same network access and setup script as the first. The launcher's daemon runs
one loop per account, `ignite-cloud-launch` for `claude` and
`ignite-cloud-launch-<provider>` for the others. Each loop has its own state
file (`cloud-launches-<provider>.json`), its own routines on the hub
(`cloud.routines.<provider>.<tier>`), its own backoff and its own learned number
of containers, and it sends messages only to the sessions it started. Each asks
the hub for its own provider's work, so the providers' shares, usage holds and
`provider:` pins divide cloud tickets between the accounts as they divide local
ones. A share of 0 leaves an account only the tickets pinned to it. Each account
has its own limit of open sessions, which counts no other account's:
`ignite fleet cloud --max-sessions <n>` sets the one of `claude`, and
`ignite fleet provider claude-b --cloud-sessions <n>` sets a further account's.
The Fleet page sets either under the account's heading. The hub reserves cloud
tickets one at a time, so two loops with free places take turns.
`ignite fleet cloud launch` starts its session in the first account. Before
removing an account's table, set its share to 0 and let its sessions end,
because only its own loop takes back the ticket of a session that goes silent.
The hub keeps each session's account with its transcript, so the dashboard still
names it after the ticket closes. Sessions from before the hub did so show none.
Each row of cloud usage that the hub serves to the cost reports' store names
that account in `account`, which is null where none was recorded.

A container whose installed tools do not match a check's calibration gives its
ticket back in `ignite start`, and the release names the mismatch. The second
time in a row that an account's containers name the same one for a ticket,
automatic dispatch sends that account no session for the ticket for 30 minutes,
then for an hour after the third time and two hours after each later one. The
release comment says so. Other accounts and fleet machines may take the ticket
at once, and a manual launch ignores the wait. After the wait the account is
tried again, so a corrected image needs no reset. A mismatch with other
versions, or 24 hours without one, starts the count again. Other setup failures,
such as a failed download, cause no wait (`dispatch_cloud_refusals.rs`).

A ticket whose Claude session never traded its code is kept for a local worker
for two hours after it is given back, and dispatch then offers it to the cloud
again. A ticket pinned to a machine and one that needs Linux are not kept.

`ignite fleet` counts the sessions as, for example,
`24 working, 10 starting, limit 34`, and the Fleet page shows the same counts
beside each cap.

Each followed session also keeps the seconds from its reservation to the routine
launch, the ticket prompt's delivery and the worker's first contact (its trade
of the code, a post or a progress report). The daemon's log records each stage's
time at the first contact. A give-back before that contact ends its note with
the last confirmed stage and the times, for example
`(last confirmed stage: prompt delivery, 1m 5s after the reservation; given back 31m 5s after it)`,
so a launch that stalled can be told from one whose setup was slow. Claude
reports no state for a cloud session, so its launch is given back early only
when the ticket prompt cannot be sent or the launch waits for a container as
described above, and otherwise at the 30-minute deadlines. A Codex thread whose
turn failed, or finished before the claim, is given back in the round that sees
it.

Inside the container, the repository's `Stop` hook finds the session in the
cloud session file and calls `ignite turn-ended`, which the session's own daemon
answers as a fleet machine's daemon does for a desktop worker: it passes while
an `ignite` verb or another process of the session runs, blocks the first idle
stop with the ticket held, and at the second releases the ticket through the
cloud listener with the worker's last message as the note. `ignite start` saves
the worker's own transcript ID in the session file. When `turn-ended` names
another one (`--transcript`), a Claude process that the worker started has
stopped, and the call changes nothing. The ticket prompt tells the session to
ignore any instruction from the environment to work on or push a branch of its
own or to open a pull request. It also states the broad standing authority the
operator gives cloud workers, and says that a ticket's instructions are the
operator's answer where a standing rule says to ask first. A cloud session runs
in auto mode, whose permission check reads the conversation. Neither the routine
nor a settings file written in the container can configure it. On 2026-12-03 it
denied a worker the count-bar edit its ticket's rule called for. A probe session
whose prompt quoted the operator's approval made the same kind of edit
unhindered.

### Cloud workers

A cloud worker is a Claude Code session in an Anthropic Linux container. The
sections above say how dispatch picks its ticket, how many may be open and how
the launcher starts it. This section says what happens inside the container.

**The container.** It starts from a snapshot that `tools/cloud/setup.sh` builds:
`just`, `uv` and `cargo-nextest`, then `ignite` built from `origin/master` and
linked onto `PATH`, then the system packages (OpenSSL and ALSA headers, Mesa's
software Vulkan driver for the client's pictures, a JDK and Maven for the
oracles, Valgrind for the count gate), then the prebuilt XMage and Forge fetched
from the R2 mirror of the hub's artifacts, or from the hub's public address when
the mirror lacks them (see [Build artifacts](#build-artifacts)),
`gungraun-runner` and a warm Cargo build. The steps run in that order, most
needed first, because the environment snapshots the filesystem only when setup
ends within about five minutes, after its own apt step. The script runs as root
within a budget of 200 seconds (`SETUP_BUDGET_SECONDS`). Each step states the
fewest seconds it needs and is skipped when less is left, every timed command is
limited to what is left, and each step tolerates failure so that the snapshot is
still taken. The script writes `/var/lib/vellum/setup.json`, which lists each
step's name, outcome (`ok`, `failed` or `skipped`) and seconds; a session that
finds a tool missing comments that record on its ticket. The environment
rebuilds its snapshot only when its own setup script changes or after about
seven days, not when `setup.sh` changes in the repository. So the record also
holds the SHA-256 of the script that wrote it, and the repository's SessionStart
hook, `tools/cloud/session_start.sh`, runs `setup.sh` again with a budget of 360
seconds when the record is missing, names another version, or has a step that
failed or was skipped. If that run also has no time for the oracles, the hook
starts `setup.sh oracles` in the background, which installs the system packages
and the oracles with a budget of its own (1,500 seconds) and records them in
`setup-oracles.json`. A command that needs the oracles waits for that run, or
does the installation itself when none was started. A missing record means that
the snapshot never ran `setup.sh`, usually because the environment's setup
script on claude.ai names the wrong checkout folder. The hook then says so,
apart from a stale snapshot, and asks the session to report it on its ticket.
Either way the hook prints the record's steps, so the session's transcript shows
each step's outcome and seconds, such as how long the `oracles` download took.
The `ignite` build takes about 200 seconds on a container's 4 cores, as long as
the whole snapshot budget, so it builds into a fixed target folder that keeps
the finished crates for that run. `just` comes from its release archive on
github.com, because its install script asks api.github.com, which refuses the
containers' shared address. Each step returns at once when its result is already
in place (the tool is on `PATH`, the store holds `ignite` for the commit, the
packages are installed, the oracle archive for the key was unpacked), so that
run costs only the steps whose result changed. Sessions clone
`[repository] staging`, so a change to `setup.sh` reaches the next session a few
minutes after it lands. Changing the environment's setup script on claude.ai (a
comment is enough) rebuilds the snapshot, which makes the rerun free again.
`[capabilities.paths]` makes `tools/cloud/**` need `fleet`, because a change
there is proved only in a real container.

**The build pack.** A container's first build of the engine's tests took 2,096 s
on its 4 cores, so the cloud `ignite start` of a compiling ticket starts from a
build that a fleet machine on the same operating system made. That machine
builds the newest `staging` tip on each run with the container's Cargo settings.
A tip that does not compile fails its run, and the next run tries the newer tip.
It packs the shared Cargo units and test binaries in `target`, the engine's
binaries and private Clippy cache in `engine/target`, and the client's binaries
in `client/target`. It leaves out `incremental/` and uploads the result as
`cloud-target-<commit>.tar.zst`. Run `vl cloud-pack size` to see the compressed
size in bytes of each pack the hub still holds.

The pack also holds `cloud-pack.json`, which names the machine's checkout
(`root`), its `CARGO_HOME`, its `rustc -V`, and the modification time of every
file git lists and every directory of the checkout. The hub copies the pack to
`[hub.mirror] url` in parts, listed by `<name>.parts`. The lease tries the pack
of the leased commit and then of each first-parent ancestor, up to 30 commits
back. If that search finds no usable pack, the lease reads
`cloud-target-recent-v1.txt` from the mirror and checks its entries against up
to 1,024 first-parent ancestors. It tries listed packs beyond the nearby window
in first-parent order, so a burst of commits adds no mirror requests for
unpublished packs. The list holds up to 16 commit IDs, and the lease reads each
selected pack's own parts index before using it. It downloads the parts in
parallel with `curl` and feeds each, in order and once complete, through
`zstd -d | tar -x` into a directory beside the checkout, deleting it once fed,
so no joined copy of the pack is written. The manifest is the pack's first
member and gives each folder's unpacked size (`sizes`). When the folders and the
usual 4 GB margin exceed the free space, as on a 32 GiB Codex Cloud disk, Ignite
skips the largest target directories and keeps the checkout's own build in each.
Those whose workspace `[pool.cloud] repack_paths` names are left out last, the
workspace of the last pattern listed first, and the pack is skipped when not
even the first-listed workspace's target directory fits. Both `engine/crates/**`
and `client/crates/**` belong to the root workspace. The daemon can therefore
omit `client/target` and still keep the units in `target` that the client needs
to link its binaries. The manifest's optional `parts` give the sizes of folders
inside a target directory, such as `target/release`. Each may be left out before
any of those workspaces' directories is given up, while the rest of its target
directory is unpacked. A folder left out takes with it every such folder whose
path ends in its own (`engine/target/release` goes with `target/release`),
because the binaries in one are hard links to the units in the other.

A client spec needs 20 GB free before it can start Cargo. For the initial
restore, `[pool.cloud.startup_reserve_gb]` sets a minimum margin by file
pattern. Ignite uses the largest reserve matching a file the ticket names or its
saved branch changed. For `client/**`, it keeps the shared units and the
client's debug binaries first and leaves out optional builds such as Clippy when
space is short. A later gate can restore a newer pack with the usual margin or
build the missing products with Cargo.

Cloud preflight also records the `outside` folders that the ticket's checks use:
those whose `[pool.cloud.outside_reclaim]` family the ticket requires, or whose
`dispatch_paths` it names a file of. The lease and every later repack keep such
a folder where it fits after the first-listed workspace's target directory,
leaving out the other folders first, the later workspaces' among them. When it
cannot fit even then, the unpack chooses as it would without the record and its
output says which folder the ticket's checks lack.

The lease sets times so that Cargo sees what it saw on the machine that made the
pack. A file whose content at the leased commit is its content at the pack's
commit takes the recorded time, and every other file is touched now. A directory
takes the recorded time unless an entry directly in it was added or deleted
since. No unpacked file and no recorded time is allowed to be later than one
second before that touch, because the packing machine's clock can be ahead and
Cargo would then take its outputs as newer than an edited file. A folder
unpacked later has the edited files touched again if it holds anything as new.
Two path pairs are rewritten in Cargo's dependency files and build scripts'
output, as a seed from another tree does: the pack's `root` becomes the
checkout, and its `CARGO_HOME` becomes this machine's (`$HOME/.cargo` when
unset). Where it can, the lease instead links the pack's `CARGO_HOME` path to
this machine's and records it beside the checkout. Every Cargo command the
daemon runs there then gets that path as `CARGO_HOME`: product builds, checks,
and an exploration family's `next` and `run`. A command without it sees every
registry crate at another path and compiles them all again. A cloud session's
own commands read the recorded path too, from a line that
`tools/cloud/session_start.sh` adds to the file Claude Code runs before each
command. The manifest's `outside` list names folders that go under the home
directory instead of into the checkout, such as the count gate's build, which
Vellum keeps at `$HOME/targets/count-gate`. Each entry gives the folder in the
pack, its path under the home directory, the path it was built at, which is
rewritten to that path as well, its `stamps` (files whose whole content names
the checkout that built it, rewritten to name this checkout), and optionally
`families`, the check families that use the folder. When `families` is
non-empty, the initial lease unpack and any repack leave the folder out of the
extraction and record it beside the checkout in
`.<checkout>.cloud-pack-outside.json`. The daemon restores it when one of those
families has uncached checks to run and free disk covers its unpacked size plus
a 4 GB margin. `[pool.cloud.outside_reclaim]` also names idle caches a compiled
product can discard under measured disk pressure. Each entry names its check
family, home-relative target and tool lock. The daemon uses the check family's
lock and the tool's lock to protect active consumers. When it discards a cache,
it records the same on-demand restore information, including for packs whose
manifest omitted the family tags.

After extraction, Ignite swaps the checkout's target directories by renaming
them. The initial unpack runs before `ignite start` returns, about a minute,
because the session's daemon ends once it has answered its commands, and builds
in that daemon wait for it. It changes nothing, and leaves the build the
checkout has, when no pack is found, when the checkout's recorded build is as
new as the pack, when the pack's `rustc` differs from the checkout's, and on any
failure. Each outcome is a line on the command's output that starts with
`ignite: checkout`.

`ignite start` also runs again in a container that has worked for hours, for
example to update its `ignite`. Its checkout then holds the pack it started from
and everything built since, and a newer pack is unpacked beside all of that
before it replaces it. The cleanups before builds and check commands free about
10 GB, but a pack needs more: on 2026-12-23 the smallest part of it that is
worth unpacking needed 19.4 GB with the margin, two containers had 4.3 and 5.7
GB free, and both lost their tickets. So the unpack and the preflight that
`ignite start` runs handle a pack that cannot be used in this order
(`trees/seed_room.rs`, `cloud_preflight.rs`):

- A pack that does not fit makes the unpack trim replaced outputs and
  incremental caches, and try again. When a startup reserve applies, Ignite
  instead leaves the checkout intact for the first command's own space check.
- A download that is cut short or cannot be read is tried once more. The message
  names what the download failed with. A download that the free space cannot
  hold is not started.
- If the pack still cannot be used, the session keeps its ticket and builds what
  the checkout lacks. That can be a full build in a new container.
- Only a pack that does not fit in a container with no build outputs of its own
  can release the ticket, and only when the disk has no room for a first build
  either: less than 10 GB free, or less than the largest `cold_gb` of the
  products that the gate's families need. On December 27, 2026 a pack had grown
  to 50 GB, and each Codex container, with 14 to 19 GB free, released its ticket
  though it had room to build.

If the client build fails, the producer logs the failure and publishes the
engine and count gate builds. Cloud checks that need the client can build it
locally, and the producer tries the client build again on the next `staging`
tip.

Claude's cloud restarts a container while commands run in it. The disk survives
and every process dies. On 2026-12-22 the transcripts of nine sessions told of
such restarts between 4:41 and 7:09 PM Pacific. The platform's own notice in
them reads "The container was restarted", and says which background commands
stopped. Such notices go back to 2026-12-03, during a turn as well as after one,
and with no restart of the hub beside them. Ignite cannot prevent them, so it
makes the repeat cheap:

- The next daemon in the container finds the handles of the dead commands. The
  next `ignite` command prints a `cut off` line for each `check`, `test` or
  `land` among them, with its arguments and how many checks had passed.
- A check command stores its results when it ends, so one that died had stored
  none. In a cloud session the runner therefore writes the input hash of every
  check of a command to `outputs/batches/` before it starts the command, and
  deletes the file once the results are stored. When a check is asked for again
  with the same input hash, the runner reads the dead command's output and
  stores the passes it finds. A failure is run again.

The daemon of a container is a process of its own. The first `ignite` command
that finds none starts it through a second process that ends at once
(`ignite internal cloud-daemon`), so the daemon has no parent among the
session's commands. It serves every command of the session, ends once it has
answered them all, and writes its notes to `cloud-daemon.log` in the Ignite
home, from where each command copies the new ones to its standard error. These
rules say what ends with a command:

- A landing goes on when its command is killed. The container's shell ends a
  background command after two hours, with `SIGTERM` to the command and to every
  process below it. Until 2026-12-23 the daemon ran inside the first command and
  the landing below it, and that day the limit stopped five landings in which no
  check had failed. Each lost the pass it was running, its place in the queue
  for the `staging` lease, and often its count of lost passes.
- The next `ignite land` in the container joins the landing that runs, whatever
  its arguments: it prints `<handle> is landing this ticket already`, then the
  landing's steps and its result. It does not first update `ignite`, as a new
  landing does. When the landing has landed meanwhile, with no command waiting,
  the next `ignite land` prints that result. `ignite stop <handle>` ends a
  landing, and ending the background command does not.
- A turn that ends while a landing runs and no command waits for it is blocked
  once, and the worker is told to run `ignite land` again: nothing would wake
  the session, and the container would freeze with the landing in it.
- Any other verb, such as `check` or `test`, is stopped when its command goes
  away, and the next command that starts a daemon names it in a `cut off` line.
- `ignite turn-ended`, which the `Stop` hook ends after 50 seconds, serves no
  other command when it finds no daemon. Before this rule, a check started in
  the background just before a turn ended could run inside the hook's command
  and die with it, which the worker saw as "the cloud daemon did not accept
  `ignite wait`".
- When the daemon itself is killed, a command it served starts the next one. It
  goes on waiting for a `check` or `land`, which has a process of its own, and
  sends any other verb again.

The lease's pack can fall far behind before the worker's first build, and more
so after `ignite land` or `ignite sync` rebases the tree onto a tip that has
moved on: the gate's build then compiles every commit in between. So the lease
writes the pack's commit to `.<checkout>.cloud-pack-commit` beside the checkout,
and before a build that compiles, the first time in a command for each commit
the tree has checked out, the tree looks for a better pack. It reads the
recent-pack list and asks for the listed pack nearest the checked-out commit
among it and its first-parent ancestors. Only when the mirror has no list does
it ask for each nearby commit in turn. Until 2026-12-23 it always did, and a
landing looks again for each commit it rechecks: the first build of a cloud
recheck started a median of 22 seconds after the last check before it, and later
builds at the same commit after 2. A swap costs a download and throws away what
the tree holds, so it must save compiling. It takes a pack newer than the
recorded pack, and newer than the `staging` commit of the last build that
succeeded in the tree since that pack, when a file that
`[pool.cloud] repack_paths` names changed after that and the pack still has it
as the checkout does (Vellum names the engine's and the client's crates). It
stops after the pack's manifest when the pack does not bring the directory the
next build compiles into, because the pack has none or the disk has no room for
it, and the next build into another directory looks again. A landing's record
says for each pack whether the start or a refresh took it, how far behind it
was, and which folders it left out. It unpacks it as the lease does, which
touches every file that differs from the pack's commit, including the worker's
own changes, and builds in the tree wait for it. A failure leaves the tree's
build as it was and says why on the command's output.

A pack of `[pool.cloud.packs]` holds directories of its own, such as those of
Ignite's workspace, and a build or check that writes one of them looks for a
better pack in the same way. A newer one must also save compiling: at least one
crate that changed since the tree's pack or last build must not be, or depend
on, a crate that differs between the new pack and the checkout, because such a
crate is compiled with either. A tree that had unpacked no such pack used to
take the first one it found, even in place of a build of its own. On December
30, 2026 a landing that edited Ignite's lowest crate built Ignite without a pack
in 27 minutes. The tip then moved over a change to the simulator's manifest, and
the second pass compiled everything again, for 29 minutes.

Unpacking needs the tree to itself. It waits for the commands of its own verb,
such as the other checks of a landing. When a command of another verb is using
the tree, the build starts at once from what the tree holds, names that command
on its output, and leaves the look to the next build. A pack only saves
compiling, and the other command can last for hours. It can also be the caller:
`ignite run -- <script>` uses the tree until the script ends, so an
`ignite test` in the script would wait for itself.

The pack's machine runs `cloud-pack.service` one minute after its last run ended
(`tools/cloud/cloud-pack.timer`). It skips the target pack build if the hub
already has a pack for the `staging` tip or a completed target pack whose build
started in the last hour. The machine records that start in `pack-started.json`
beside its clone once the pack is uploaded, and a pack with no record counts
from its upload. While `staging` moves, packs are therefore an hour apart, or as
far apart as one round takes when that is longer. Each round builds and uploads
the release `ignite` binary of the tip before the pack. On 2026-12-04 the pack
of `8555f9a` took 68 minutes to reach the hub: about 8 minutes waiting for the
timer, 10 for the `ignite` build, 47 for the builds (the count gate's alone took
20), 2 for packing and the upload to the hub. The mirror's share is not in the
machine's journal.

A Mac publishes `ignite` when cygnus does not. The scheduled action
`cloud-ignite` (`[actions]` in `ignite.toml`) runs `vl cloud-ignite` on jarvis
every 5 minutes. When the release ref's commit has no published
`ignite-linux-<commit>.tar.zst` of the same release inputs, and the fleet has
cygnus off or 10 minutes have passed since the binary was first missing, it
cross-builds the executable with the Linux release build's cargo-zigbuild and
zig, as a batch-class run of 4 cores, and uploads it under the same name. A
release that replaces the one being built is built next, and the older binary is
not uploaded, unless that already happened once in the round. A Mac never
publishes the build packs. The Linux release tools must be installed on that Mac
(`just linux-setup`). On 2026-12-30 one build of `ignite` from an empty target
folder took 191 s and 663 CPU-seconds on jarvis.

**Tokens and routes.** The first command is
`ignite start <ticket> --cloud-code <code> --cloud-hub <listener>`. It trades
the one-time code at `POST /cloud/v1/exchange` and saves the two tokens it gets
where only the container's user can read them. Before the trade, the container's
setup may report its steps with the same code (`POST /cloud/v1/setup`), which
does not spend it. A cloud worker is trusted as much as a fleet worker, so the
work token finds tickets of any epic by their text (`GET /cloud/v1/search`, at
most 20 results), lists tickets with the fleet's filters
(`GET /cloud/v1/tickets`), reads any ticket (`GET /cloud/v1/tickets/{id}`), the
ticket graph (`GET /cloud/v1/graph`) and what a plan check needs of any epic
(`GET /cloud/v1/plan?epic=<id>`), reads and uploads attachments
(`/cloud/v1/attachments` and `GET /cloud/v1/attachments/{name}`, each for the
ticket `?ticket=<id>` names, or the session's own), comments on any ticket
(`POST /cloud/v1/comments`), tells any ticket's holder (`POST /cloud/v1/tells`),
files and changes tickets (`POST /cloud/v1/tickets`), and moves or retires a
failing check's regression (`POST /cloud/v1/regressions/move` and `/retire`).
Each of these runs the private API's own handling with the writer taken from the
token: the machine `cloud-<session>` and the session as the actor. It never
reads a machine token or `X-Actor`. The work token also sends the session's own
ticket's saved work as a git bundle (`PUT /cloud/v1/bundle`). The hub's machine
pushes the bundle, because the container's GitHub proxy accepts only branches. A
leaked work token is limited by its lifetime, by redaction and by the listener's
limits: a landing, release or close of the ticket revokes it (see the next
paragraph for what a landed session can still do), it ends 24 hours after it was
minted at the latest, the hub redacts anything shaped like a token from digests,
transcripts and what a session writes on a ticket, and the listener has body
limits and a request rate per token. The report token posts only to the three
reporting routes below, and expires 2 hours after the work token ends. A route
refuses a token of the other scope, and the listener answers 404 to every other
path.

For 15 minutes after a session's own landing closes its ticket, its work token
still files new tickets and comments on that ticket. Sessions often write up
their findings just after they land. On December 28, 2026, at 8:28 and 8:36 AM
Pacific, two sessions tried to file a ticket about landings that ran out of
memory, and the hub answered HTTP 401 because their landings had ended their
tokens. The hub refuses everything else a landed session asks for: reads,
claims, saved work, changes to other tickets, and a new ticket that is assigned
or in progress. The same body limits, comment limits, request rate and tier rule
apply. A session whose ticket was released, closed without a landing or taken
over gets no such time, and nor does one whose landing left its ticket open. The
HTTP 401 that answers a token the hub minted says why it was refused and what to
do; a token the hub does not know gets no reason
(`ignite_store::hub::cloud_tokens::standing`,
`ignite_hub::routes::cloud::authorize`).

**When a session updates its `ignite`.** The container's `ignite` can be days
old when a session starts and hours old when it lands. `ignite start` (after it
trades the code) and each `ignite land` therefore fetch the release ref and
compare it with the commit the running executable was built from. When Ignite's
source has changed since, the command obtains the release ref's `ignite`, points
the link on `PATH` at it and runs again with it, once, with the same arguments,
output and exit code. When nothing has changed, nothing is built. If the build
fails, `ignite start` prints a note and continues with the older executable,
while `ignite land` stops before its gate. A landing that is already running
keeps its executable between passes, and a landing sent to a daemon that another
command of the session serves runs that command's `ignite`. No other verb
compares.

Until 2026-12-23 only `ignite start` did this. That day two sessions claimed
before a fix to landings that lose passes to a moved `staging` lost 8 more
passes, 61 minutes, after the fix was released. In the transcripts of 400
sessions, an `ignite start` that built `ignite` took a median of 408 s and one
that did not took 68 s, so a build from nothing costs a container about 6
minutes. A session's builds share one worktree, `update/cloud-tree` in Ignite's
home folder, so that a later build compiles only what changed.

On December 28, 2026 a Codex container took 53 minutes for such a build, and its
ticket had no checkout meanwhile. The mirror had published nothing between 4:30
and 7:01 AM Pacific, while the release moved at 5:47 AM. So when the mirror has
no build of the release's own source, `ignite start` takes the newest published
build of a commit that the release contains. If the container's `ignite` is as
new as that build, the start keeps it. `ignite start` compiles only when the
mirror lists no such commit or the download fails. `ignite land` still builds
the release's own source when the mirror lacks a usable match. It checks all 16
entries in the recent list and also checks the exact release when no entry
matches, since a release's artifact can be visible before the list names it.
Before compiling, the command reports whether the mirror lacks a binary, lists
builds with different inputs, or has an unusable artifact. `land-release-build`
records when compilation starts and how long it ran in the ticket's history.

A retry can see a newer release that changed no build input. Before contacting
the mirror, Ignite checks up to eight executables in the session's store. It
reuses one only if Git reports identical entries for `ignite`, `.cargo`,
`rust-toolchain` and `rust-toolchain.toml` at both commits.

Between `cloud_worker_claim` and `cloud_checkout`, the hub records when each
checkout step first reports progress (`cloud_checkout_begin`). When the next
step reports or the tree is claimed, `cloud_checkout_step` names the previous
step and the elapsed seconds on the hub. These intervals include the time
between reports, so a gap before a retry counts toward the last observed step.
Repeated heartbeats keep the session active without restarting that interval.
History keeps up to 24 intervals per launch.

**Reporting.** The repository's hooks in `.claude/settings.json` run
`tools/src/vellum_tools/cloud_report.py` before and after every tool call and at
every turn end, so a call shows on the session page while it runs. It posts new
transcript digest lines (`POST /cloud/v1/digest`), the token use of each
finished model request (`POST /cloud/v1/usage`) and the whole transcript
(`PUT /cloud/v1/transcript`). The usage includes each subagent's requests, read
from `<session>/subagents/` beside the transcript. Their ids start `subagent:`,
so the ledger still counts them when it prices a session from its uploaded
transcript, which does not hold them. The transcript goes first at the end of
the turn in which the session ran `ignite land`, `ignite release` or
`ignite close`, and again at the end of every later turn that made model
requests, because work often goes on after a landing that was refused or runs in
the background. The hub replaces the transcript it has only with a longer one,
and answers 409 to any other. The hook does nothing where there is no report
token, so a checkout outside the cloud pays nothing, and it always exits 0 so
that it never fails a turn. `ignite pool watch <ticket>` follows a cloud session
from the hub's copy of this digest.

**The turn-end rule.** A container freezes about 4.5 minutes after a turn ends
with no background command running, so no work may be left without a command
that waits for it. A worker runs `ignite check`, `ignite land`, `ignite test`
and any build over two minutes as a Bash command with `run_in_background: true`
and ends its turn, and the harness wakes it when the command ends. It never uses
`nohup`, `&` or a sleep loop, and never pipes such a command through `tail` or
`head`, which hold back every line until the command ends: the step a stalled
command waits on is its last line. `ignite check`, `land` and `test` refuse to
start in a cloud session when their output goes to a pipe (unless `--json`),
because a worker that piped a landing through `tail` saw nothing for the hour it
ran. It gives each such command the Bash tool's timeout of 7200000 ms (2 hours,
the most allowed), because the harness otherwise stops a background command
after 30 minutes, and in a container the count gate and a cold build of the
engine's tests take longer. It does not run `ignite check` before `ignite land`:
the landing runs the same gate, and once `staging` has moved it runs again what
the check had passed. The container's local database keeps each finished check
family's results, so a `test` stopped at 2 hours loses only the family it was
running. A landing goes on past the limit, and the worker runs `ignite land`
again to join it. `ignite guide cloud-worker` holds the rules. The cloud
`ignite start` prints them before the ticket's brief, because a long brief is
shown only in part, and `ignite prime` names them when `IGNITE_CLOUD_TOKEN` is
set.

**What stays local.** `ignite release --needs <capability> -m <note>` gives the
ticket back with a `needs:` label, so dispatch never offers it to the cloud
again. A container has no Arena recordings, iOS Simulator, Windows or macOS, and
no stable timing, so work that needs those (including calibrated frame limits)
stays on the fleet.

**Which families a container runs.** A container runs every check family whose
`platforms` include Linux unless `[pool.cloud] skips` names it. It runs the
client families `client-clippy`, `client-validation`, `client-test`,
`client-platform-test`, `client-interface`, `client-corpus`, `client-gate` and
`client-autoplay`, and `refuse_paths` names no client path. The pack includes
`engine/target/clippy`, which both sides' Clippy builds share, so a client
change can reuse Clippy's dependencies while the tests use the shared build
directory. A container skips the three frame families, `client-startup-counts`,
`native-android` and the Windows families, which tip verification runs on the
fleet. `native-app` and `native-swap` do not list Linux, which ships no desktop
client.

The client families were skipped from 2026-12-06 to 2026-12-09. The first cloud
landing that ran them had a 57-minute gate (2,870 s building 5 products and 568
s listing 22 families), and its `ignite land` waited at 8 to 12 GB free for the
27.5 GB that a build then held back: half of a 55 GB tree ceiling. Two things
have changed since. Builds are admitted by each product's measured disk growth,
so that reserve is gone. And the measurements below show that a pack of the
leased commit is fresh in a container. That landing changed engine crates the
client links, and on 2026-12-05 and 2026-12-06 the hub's artifact disk often
refused a pack with `client/target`, so cygnus uploaded it without the client
build. Either one makes a container compile most of the client on its 4 cores.

Before the workspace merge, on cygnus at `2a210a840`, a checkout set up as a
container's would be (another clone of the same commit, the pack's recorded
modification times, the profile settings of `tools/cloud/setup.sh` in a
`CARGO_HOME` configuration file rather than in environment variables, and no
`incremental/` cache) rebuilt the `client` product in 17 s and `client-tests` in
11 s from a pack of that commit. Only `vellum_client`'s build script reran,
because it watches `.git/HEAD`. After a one-file change to `vellum_client`, the
two took 23 s and 75 s. Clean builds of that commit measured `engine/target` at
7.3 GB, `client/target` at 5.7 GB without `incremental/`, and the count gate's
build at 2.5 GB, about 16 GB in all, which fits beside the 16 GB a container's
system, checkout and oracles used. The comment above `tree_ceiling_gb` gives the
arithmetic. When the hub refuses the larger pack, `cloud_pack.py` logs "retrying
without client/target" and uploads a pack with the shared units and engine
binaries. The container can still reuse the client's compiled dependencies. A
client product whose build fails is left out alone, and the others are still
built and packed. A failed engine build fails the round. `products` in
`cloud-pack.json` gives each product's `state` (`built`, `partial` or `omitted`)
and the `reason`, and the producer's journal prints the same as `contents:`
lines. So a cold build in a container of a product the pack says is `built` has
another cause: a changed input, or a cleanup of the container's disk.
`NOT_PACKED` in `cloud_builds.py` names the products that a container builds on
demand, such as the 8.5 GB Windows cross-build. Before the merge, losing
`client/target` meant a cold client build, about 47 minutes on 2026-12-06. The
vizier records the gate time and disk use of the first five cloud landings that
run the client families. If their median gate is over 45 minutes, or one fails
for lack of disk, it files the fix for the measured cause, and restoring the
skips and `refuse_paths` is the stopgap beside it.

`ignite manifest lint` requires each skip to name a Linux family and give a
reason. `defer_platforms = ["linux"]` lets tip verification proceed without
results from cygnus, the Linux fleet machine. Cloud landing gates still use
`platforms` and `skips` to choose families. A regression ticket requires the
worker to run the family that regressed.

**Which tickets the cloud is refused.** `[pool.cloud] refuse_paths` lists the
paths whose checks a cloud landing would skip. It is empty while a container
runs the client families. Dispatch and `ignite fleet cloud launch` refuse a
ticket that names a matching file or whose saved branch changes one. When a
release saves a branch, the ticket's `saved_files` records the files the branch
changed since it forked from the integration branch. Landing or closing the
ticket clears the list with the saved branch. A regression or check repair must
also be one whose family the cloud runs, and the test files its check names
identify (`tools/tests/x.py` in `pytest:tools/tests/x.py::test_y`) count as
files it names. A file that only the worker's change reveals, such as a fixture
a test reads, is caught by the cloud session's `ignite check` and `ignite land`
below.

A cloud session's `ignite check` and `ignite land` also refuse a change that
touches a matching file. They exit 1, list the files and tell the worker to
commit and run `ignite release --needs macos` so a Mac can run the checks.
`ignite manifest lint` requires each pattern to match a tracked file.

**Delegated commands.** Some commands only read files that exist on fleet
machines, such as an index of recordings. `[pool.cloud.delegates.<name>]` lists
each such command: the capability a machine needs to run it, its program, the
verbs a session may give and each verb's options, the folder its files live in
(`root_variable`, else `root_default` in the home folder), and the kinds of file
sent back (`extensions`). A delegate whose data only one machine has also names
it (`machine`): no other machine asks for it, and the hub gives it to no other.
`efficiency` names the hub's machine. In a container,
`ignite delegate <name> <verb> ...` sends the request to
`POST /cloud/v1/delegations` with the work token. A fleet machine that offers
the capability takes it from the private route `POST /delegations/next`, which
its daemon asks every 3 seconds. It checks the arguments against its own
`ignite.toml`: a verb or option not listed is refused, and so is any argument
that looks like a path outside the checkout. Then it runs the program without a
shell in its main checkout, for at most 4 minutes. It sends back what the
command printed and each file the command printed the path of, if that file is
inside the folder and of a listed kind, up to 32 files and 24 MiB.
`ignite delegate` saves those files at the same place under the folder in the
container, prints the output with each path replaced by where it saved the file,
and exits with the command's exit code.

The hub waits 5 minutes for a taken command's result. When the program ends, the
daemon says so before it uploads the result, so a timeout says how long the
request was queued and whether the command had stopped. The hub fails a command
at once when its machine asks for another without having sent its result, and a
daemon whose upload fails sends a short result saying why. The hub keeps
requests and results in memory: a session may have 2 that it has not read, a
request no machine takes within 90 seconds fails with that reason, and a result
is read once. A machine that offers no delegate's capability starts no loop for
them. The hub notes when a machine last asked for each delegate; an ask says
nothing about the delegates it leaves out, because a daemon asks for its
delegates and for fleet runs separately. When no machine has asked for the
requested delegate in the last 5.5 minutes, and the hub has been up for 15
seconds, it refuses the request at once with status 409, instead of queueing it
for 90 seconds. The message lists the Ignite commit each recently heard daemon
runs, and says to keep working on the parts that need no delegate or to release
the ticket without `needs:fleet`. For a delegate the hub's `ignite.toml`
declares, it names the machine the delegate is pinned to and says that machine
may be offline or restarting, or its daemon's loop stopped. For one it does not
declare, as when a delegate added on a branch has not reached the release
branch, it says so. A request that a serving machine does not take within 90
seconds still fails with the timeout message. A delegate's `first_words` table
names, for a verb, the words its first argument must start with, compared
without case.

Two delegates are declared. `video` runs `just video` (the `arena-video` skill)
on a machine that offers `arena`. `efficiency` runs `just efficiency` on a
machine that offers `fleet`, because a container has no hub token and so no
store: its verbs are `sql`, `cpu`, `ticket` (or `bead`) and `session`, and
`sql`'s query must start with `select` or `with`. The efficiency tool refuses
any other statement again, and opens its store read-only. For example,
`ignite delegate efficiency sql "select count(*) from ignite_records"` prints
the count from a fleet machine's store. An argument is at most 256 bytes on one
line, so a long query does not fit. In a container, `just efficiency` prints one
line naming the delegate when its own store holds no hub records.

**Fleet runs.** A cloud container ends any command after 2 hours (Claude's
container ends a background command then, and Codex Cloud's shell tool ends an
attached one), so in a cloud session an `ignite run` whose `--hang-limit` is
longer never starts in the container. It runs on a fleet machine that offers the
capability `[pool.cloud.runs]` names (`fleet`):

1. The session's `ignite run` refuses a checkout with uncommitted changes, since
   the fleet machine sees only commits, then sends the committed work to the hub
   as the ticket's saved work, as `ignite check` does.
2. It queues a fleet run at `POST /cloud/v1/delegations` with delegate name
   `run`, the command as its arguments (up to 256 of 4 KiB each), and the
   commit, class, hang limit and `--keep` paths. The hub refuses a hang limit of
   2 hours or less, or over 24 hours.
3. A fleet machine's `ignite-fleet-runs` loop takes one run at a time from
   `POST /delegations/next`. It fetches the commit, checks it out in a detached
   worktree under its Ignite home (`fleet-runs/<id>`), and runs the command
   there under its own
   `ignite run --class <class> --ticket <ticket> --hang-limit <limit>`. So the
   command gets cores from the scheduler, is recorded, and builds from scratch
   in that worktree. The command is wrapped in `ignite internal relay-progress`,
   which copies what it writes to `IGNITE_PROGRESS_FILE` to a file the loop
   reads. Every minute the loop sends the latest line to
   `PUT /delegations/<id>/progress`.
4. When the command ends, the machine sends back what `ignite run` printed, its
   exit code, and the files under the `--keep` paths that differ from the
   commit: those changed or added, with their contents, and those deleted (at
   most 8192 files and 24 MiB). Files git ignores count too, so a report written
   into a build directory comes back when its path is kept. It then removes the
   worktree.
5. The session prints each new progress line, writes the files into its checkout
   and deletes the deleted ones, so the checkout looks as if the command had run
   there. Nothing is committed for it. It exits as `ignite run` would: 0, or 2
   when the command failed.

One wait lasts at most 105 minutes, under the container's limit. A run still
going then ends the wait with exit 5 and the handle `fleet-<id>`, and
`ignite wait fleet-<id>` in the session waits again. Each wait also reports the
session's progress to the hub, so the launcher does not count it as stalled. The
hub keeps a fleet run in memory: it waits up to 10 minutes for a free machine,
fails when its machine sends no progress for 10 minutes, and keeps the result 4
hours. A restarted hub loses the run, and the session's next read says so. A
machine running a fleet run counts as serving the `run` delegate, so a second
session's run waits for it instead of being refused as unserved. For example,
`ignite run --class batch --hang-limit 6h --keep engine/cards -- just card ingest ...`
in a cloud session brings back the card files the ingest wrote.

**Claiming, landing and releasing.** Inside the container, \`ignite start
<ticket> --cloud-code <code> --cloud-hub

<address>` trades the code and saves the tokens in
`$IGNITE_CLOUD_DIR/session.json` (by default `/run/ignite-cloud/session.json`).
While that file exists, every verb that would go to a daemon goes to one that
the `ignite` command starts in its own process and stops when the verb ends:
there is no login service and nothing is registered. That daemon is the machine
`cloud-<session>`, running Linux and every family that runs there except those
`[pool.cloud] skips` names. It reads the `[pool.cloud]` table from `staging`'s
`ignite.toml`, or from the checkout's when `staging` has none, not from its own
checkout, which may sit on an older saved commit: the landing rebases onto
`staging`, so a skip added there already applies. Its one tree is the
container's checkout, which is also where a landing gates. Its tree ceiling is `[pool.cloud] tree_ceiling_gb`, because a
container hears no fleet notice and the fleet default would make a build wait
for more free disk than a container has beside its tree. When a lone build sees
less free disk than its estimate, the daemon first reclaims the tree's own
replaced objects and builds, then replaced incremental sessions, then whole
incremental caches. A build also starts that cleanup itself when less than 10 GB
is free. While another command uses the tree, such as the interface checks of the
same gate, the build does not wait to clean. It deletes only incremental caches, in
the profiles whose Cargo locks it can take, because no running test or program reads
them, and then starts if at least 5 GB is free. Below that it waits for the tree to
be idle and cleans it fully. On 2026-12-23 builds waited four to five minutes for
running interface checks with 7.8 to 9.1 GB free. The container deletes its largest caches first, where a fleet machine
deletes the ones used longest ago. The caches of the five products that an
engine change builds take 19 GB, which does not fit beside the unpacked pack, so
the caches used longest ago were always the ones the next build of a check
needed. The 10 GB is restored from replaced outputs and caches alone. Compiled
profiles are deleted only while less than 5 GB is free, or less than the build's
measured growth, and the `target/debug` that the engine and client builds share
goes last. Until December 27, 2026 a Codex container with 5 to 10 GB free deleted
all 14 GB of it, and the next build spent 1,000 to 2,500 CPU-seconds writing it
back. If that leaves less free
space than the build's measured growth, `[pool.cloud] reclaim.<product>` lets
the daemon discard separately managed compiler output directories while holding
the exclusive tree command lock. The daemon checks free space on the checkout's
volume before it admits the build or reports the shortfall. For engine Rust
tests, the reclaimable directory is Clippy's separate Cargo target.

Cargo gives the client's and the engine's output directories hard links to
programs in the shared `target`, so deleting `client/target/debug` can free
almost nothing. The daemon leaves such a directory in place when it makes room
this way, and counts only bytes without a link elsewhere as freed.
`discard_first` (below) still deletes it, because it goes on to delete `target`
too.

`[pool.cloud] discard_first.<product>` lists output directories that a build of
that product deletes, in order, before the cleanup above, while less than 10 GB
is free beside the product's `cold_gb` (which counts only for a cold build). It
passes over a directory that a command or another build is using, and other
commands in the tree do not hold it up. It is for a product that is almost never
built beside the ones that write those directories. Vellum lists the game's
builds for `ignite-tests`: a build pack of the game fills most of a small disk,
and the cleanup otherwise deletes the largest incremental caches, which are
those of the Ignite crates being changed. Without those caches, a pass of an
Ignite landing compiles the crates from scratch.

Looking for outputs to delete measures every build directory. When a cleanup
leaves nothing more to delete, the daemon remembers the free space, and no build
or check command of that container looks again until 1 GB more has been written.
Until then a build that still does not fit is refused at once, unless one of the
directories above can still be discarded.

A check command can fill the disk without any build, because some families
compile inside their own command and the build admission above never sees them.
On December 22 and 23, 2026, at least four cloud gates ran out of disk while two
such commands wrote about 13 GB of incremental caches side by side. So a
container also makes room before it starts each family's commands
(`checks/command_room.rs`). When less than 10 GB is free, it deletes replaced
outputs and then the largest incremental caches, as a build does. A family with
`compiles_in_adapter = true` also reserves 10 GB, and waits for another such
family to end when both do not fit. If less than 2 GB is free after that, the
family's commands do not start. While commands run, the daemon reads the free
space, and under 1 GB it ends all of them while it can still write. In both
cases the reply names the five largest directories. The checks that were ended
have no verdict, those that finished keep theirs, and the next pass runs only
the rest.

When a landing needs a second tree for a moment, to run the
`[land] recheck_on_overlap` checks or the build families of `recheck_builds` on
a replay onto a tip that moved, or to rerun a failing check at the tip, the
clean checkout is lent: it is detached at that commit and put back on its branch
afterward. Without that, on 2026-12-03 a finished cloud ticket was refused four
times with "no landing tree is free". Its hub sends everything to `/cloud/v1/`:
it claims, lands and releases its own ticket there. It also reads the fleet's
result cache (`POST /cloud/v1/results/lookup`) and check history
(`GET /cloud/v1/checks/stats` and `/checks/fix-outcomes`) there. A check the
fleet already ran on the same inputs is then not run again, and the gate scores
the rest by their record as a fleet machine's gate does. A family's record comes
in pages and must be whole within 30 seconds to count. When even the fastest
page so far says that the checks the family lists cannot arrive in time, the
gate stops after two pages and scores the family without its record, as it did
after the whole 30 seconds. Each family's ledger of confirmed deletions is read
once in ten minutes, not once in each pass. It writes neither: its own results
and verdicts stay in the container's local database, because the fleet does not
trust what an unwatched container reports. It does queue the record of each
command as the command ends and sends what has gathered every 5 seconds
(`POST /cloud/v1/records`), so that no command waits for the hub. It sends the
rest when it ends, which is when its last command has been answered. The hub
stores them under the session's machine, session and ticket whatever the body
says. Records only measure cost, and the hub's records show what each build and
check of a cloud landing took while the landing is still running. A landing
revokes the work token, so the daemon sends the landing's waits and whatever is
still queued just before the landing is reported. A result that the hub did not
have is not asked for again for a minute. A landing names the families the
change may affect that the cloud does not run on a `deferred` line, and tip
verification runs them on the machines that can. `land` pushes `staging` as any
landing does. `release` sends the ticket's saved work to the hub as a git
bundle, and the hub's machine pushes it to the ticket's saved-work ref, because
the container may push no ref but a branch and may delete none. A session that
never releases, because it stalled, crashed or was frozen, would lose its work
with its container, so after each `ignite check` and each `ignite land` that did
not land the session also sends the ticket's committed work (its `HEAD`, without
uncommitted edits) the same way. It skips the bundle when the hub already has
that `HEAD`, since every bundle counts against the session's quota of saved
work. Before it trades the code, `ignite start` fetches the release ref, which a
clone lacks, and builds the release branch's `ignite` and runs again with it
when the release branch has changed Ignite's source since the commit the
container's `ignite` was built from.

**Ticket commands.** In a cloud session the `ignite ticket` commands work on any
ticket and any field, as they do on a fleet machine: listing, showing, filing,
updating (labels, priority, allocation, parent and metadata included),
commenting, linking and unlinking, closing, reopening, deferring, attaching
files, and `ignite ticket batch` of any of these. `ignite plan check` works on
any epic. They reach the cloud listener with the work token, and the hub applies
them with the same code and the same refusals as a fleet machine's.
`ignite tell` runs on the hub with the session as its sender. An urgent
`ignite tell --now` marks the comment as a fleet machine's does but does not
wait to hear what the holder's daemon did.

Until December 24, 2026 a cloud session could update only a few fields of its
own ticket, and could link and list only within its own epic. That day a session
filed a ticket without its `tier:` label and could not add it, so the ticket ran
on the cheapest model.

What a cloud session still may not do:

- **Take another ticket, or end its own in a batch.** Its container has one
  checkout, and closing or reassigning its own ticket revokes its token before
  its work is saved. It ends its ticket with `ignite land`, `ignite release` or
  `ignite close`. The hub refuses a whole batch that holds such an operation
  (`ignite_hub::routes::cloud_work`).
- **Run the fleet's commands** in `HUB_COMMANDS`: the ledger, the fleet's
  settings, the queue, the machine's status and the flaky list. It also cannot
  run `ignite ticket export` or `ignite ticket wait`.
- **Publish** with `ignite artifact put`, or write the shared result cache.

**Every worker's ticket has a tier.** The hub refuses a ticket that a session
files while it holds one, on a fleet machine or in the cloud, when neither the
new ticket nor an ancestor has a `tier:` label. An epic needs none, and a ticket
filed by a program (`--automatic`) is not judged
(`ignite_hub::routes::tickets::tiers`).

**Returning a result bundle.** A cloud shard can return a gzipped report bundle
as a private attachment on its own ticket.

The attach, download and SHA-256 verification workflow between a cloud shard and
the ticket that merges the shards (the coordinator) is:

1. **Shard attaches its gzipped report bundle to its own ticket.** After writing
   `<bundle>.tar.gz`, the shard computes the local SHA-256
   (`sha256sum <bundle>.tar.gz` on Linux or `shasum -a 256 <bundle>.tar.gz` on
   macOS), uploads it with
   `ignite --json ticket attach <shard> <bundle>.tar.gz --no-comment`, checks
   that `attachments[0].sha256` in the JSON reply equals the local SHA-256, and
   posts the exact attachment filename and SHA-256 in its ticket comment.
2. **Coordinator downloads and verifies the attachment byte for byte.** Before
   merging or publishing via `ignite artifact put`, the coordinator reads the
   recorded checksum from `ignite --json ticket attachment list <shard>` (or
   `ignite --json ticket show <shard>`), downloads the file with
   `ignite ticket attachment get <shard> <name> -o <dest>`, and confirms that
   `sha256sum <dest>` (or `shasum -a 256 <dest>`) matches both the hub
   attachment metadata `sha256` and the SHA-256 the shard reported.

A cloud session ends its own ticket as a fleet worker does: `ignite land`,
`ignite release`, or `ignite close` for a ticket with nothing to land, such as
an audit that passed (`POST /cloud/v1/close`). The close goes through the
fleet's own close, so it is refused in the same cases as a fleet close, and it
frees the worker and revokes the work token.

A cloud session holding a ticket labelled `review` can file a follow-up and make
the review wait for it in the same request. Use
`ignite ticket create "<summary>" --parent <epic> --block-held-review --independent`.
In `ignite ticket batch`, put `"block_held_review": true` on each relevant
`create` operation and `"independent": true` beside `ops`. The review and the
new ticket must share an outermost epic. Without `independent`, the default
dependency on the filer's unlanded work can point back to the review. The hub
rejects the entire batch if any dependency forms a cycle. After the reviewer
releases the review, dispatch waits for its blocking follow-ups to close.

**Codex Cloud containers.** A Codex Cloud container runs as an unprivileged
user, so `tools/cloud/setup.sh` (which needs root) does not fit it.
`tools/cloud/setup_codex.sh [checkout]` is the entry point for the environment's
setup phase, the one with network access. It puts everything under
`VELLUM_CODEX_HOME` (default `$HOME/.vellum-codex`): the toolchain that
`rust-toolchain.toml` pins (`cargo/`, `rustup/`), `just`, `uv` and
`cargo-nextest` in `bin/`, the release `ignite` at
`ignite/bin/<release sha>/ignite` (the executable store's layout, so
`ignite start` can find the commit it was built from) with a link `bin/ignite`,
and the image's ALSA development files. Downloads are checked against SHA-256
values pinned in the script. For ALSA, the script finds the version of
`libasound2` the image has, downloads the matching `libasound2-dev` with
`apt-get download` (which verifies the signed APT metadata), extracts it without
root, and writes a relocated `alsa.pc`. If the image has no APT indexes, setup
refreshes signed indexes in the private state directory. Temporary files also
stay there so setup and the JVM can work when `/tmp` is read-only.
`PKG_CONFIG_PATH` gets that folder in front of whatever it held, so lookups of
other libraries are unchanged. Setup uses JDK 21 and Maven from the image when
available and installs pinned user-local copies otherwise. It downloads the same
pinned XMage and Forge archive as the Claude environment—trying the R2 mirror
(`fetch_mirrored`) first and resuming interrupted hub transfers from the partial
file—as well as `ignite-linux-<commit>.tar.zst` from the R2 mirror when
available and compatible with the image's dynamic libraries
(`ignite --version`). Setup selects the release after provisioning the count
runtime, so a release published during provisioning is available before Cargo
starts. The setup log reports elapsed times for toolchain installation, Cargo
fetching, the count preflight, binary lookup and any local compilation. Build
pack extraction uses `zstd` in `bin/`, which setup installs even when the oracle
archive is already unpacked. It also reports which way it got the oracles, as
the step `oracles-local` (already unpacked), `oracles-image` (copied from the
published environment), `oracles-archive` (unpacked from an archive an earlier
run downloaded) or `oracles-download`. A retry or failure during the transfer is
reported under `oracles-download`. Setup writes the container Cargo profile
settings (`debug = "line-tables-only"`) into `$CARGO_HOME/config.toml` and
checks the dependencies locked in the root `Cargo.lock` offline before fetching
over the network. It links `/workspace/scratch/ignite-cloud-cargo-home` to
`$CARGO_HOME` so Cargo reuses the pack's registry fingerprints even when `/tmp`
is read-only. The script is idempotent and reports failed steps by name.

A worker whose published checkout is read-only runs the script again in a
scratch folder. It copies or links what the published environment
(`VELLUM_CODEX_IGNITE_CACHE`) already holds at the pinned versions: `just`,
`uv`, `cargo-nextest`, the JDK, Maven, the unpacked XMage and Forge archive, and
`gungraun-runner`, whose build from source took about ten minutes. It also
copies the published Cargo index and dependency downloads into writable worker
state when the worker has no copy. Anything missing or at another version is
downloaded. An interrupted download keeps its partial file or its finished parts
under `work/`, and the next attempt or run asks only for the rest. A file is
used only after its SHA-256 or part sizes match, and each run makes at most
three attempts at a pinned download that is cut off and two at a mirrored one.

Codex shows a command's output only when the command ends, so the script reports
to the hub itself. The launcher replaces `{launch_code}` and `{listener}` in
`[pool.cloud.codex] worker_setup`, and the script sends each completed, retried
or failed step to `POST /cloud/v1/setup` with that code. `ignite fleet` shows
the latest one, such as `starting (setup failed at build-tools after 70 s)`, and
the ticket's history keeps each as `cloud_setup`. A report is not the worker's
first contact: it neither claims the ticket nor extends the code or the launch's
time limits. A report that cannot be sent never stops the setup.

The count gate builds its benchmarks as static musl binaries
(`x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl`) with Rust's
self-contained linking, so no host C library or C compiler takes part in the
count. The runtime probe records `guest`, `arch`, `valgrind`, `rustc`, and
`gungraun`, and a sharer profile pins only the `valgrind` package version. Codex
Cloud measures on its own host, using the `valgrind` package provisioned during
setup, and reports an incomplete verdict if the observed runtime does not match
a cloud sharer profile.

The launcher can set `VELLUM_CODEX_TOOLCHAIN_CACHE` to a saved image's Rust
store. Setup reuses it when it has the pinned compiler, Rustfmt, Clippy and the
requested targets. Rustup settings, Cargo downloads and build output stay in the
writable worker state.

It writes `$VELLUM_CODEX_HOME/env.sh`. The saved `vellum` environment runs the
publishable setup command
`VELLUM_CODEX_HOME=/workspace/.vellum-codex bash tools/cloud/setup_codex.sh`
during its setup phase. The launcher names that script in
`[pool.cloud.codex] worker_env` and tells the worker to source it before using
its code or running any Ignite command. The script gives the worker the same
`PATH`, `CARGO_HOME` (using `/workspace/scratch/ignite-cloud-cargo-home` linked
to the writable `$CARGO_HOME`, and failing if the alias cannot be linked),
`RUSTUP_HOME`, `IGNITE_HOME`, `IGNITE_CLOUD_DIR`, `VELLUM_CACHE`,
`UV_CACHE_DIR`, `UV_TOOL_DIR`, `JAVA_HOME` and `PKG_CONFIG_PATH`. It gives
Ignite a private writable session directory and makes dev and test profiles keep
line tables. At run time the session needs write access to all of those folders,
to the leased checkout and its `.git` directory, and to the folder holding the
checkout, because Ignite's command lock is a sibling file
`.<checkout name>.commands.lock` (`command_lock` in
`ignite/crates/ignite_daemon/src/trees/slots.rs`). A read-only file system at
any of these makes `ignite check` exit before running a check. At run time, the
environment also needs outbound HTTPS egress to GitHub (`github.com`, for
fetching `staging` and `release` refs), the Ignite hub
(`jarvis.tail4b0774.ts.net`, for `/cloud/v1` and fallback artifacts), the R2
mirror (`cache.playvellum.com`, for build packs, oracles, and release `ignite`
parts), and `media.wizards.com` (for Comprehensive Rules checks). The owner of
the managed environment saves and publishes its setup command. When a Codex turn
ends before claiming, Ignite frees that launch reservation and revokes its
credentials on the next launcher round. The Codex launcher's `worker_setup`
checks staging access from the worker's checkout with its runtime environment
loaded and Git's terminal prompts disabled. A refused fetch stops setup before
the worker can exchange its claim code. When the mounted checkout needs a
writable replacement, setup looks for a verified local Git source: first a
mounted repository under `/workspace` with a valid `HEAD`, an `origin` remote
and `tools/cloud/setup_codex.sh`, and when the mount is incomplete, the
self-contained bare mirror `source.git` that `setup_codex.sh` published inside
the environment directory (`VELLUM_CODEX_HOME`). It keeps managed files
read-only, clones into a private directory under `/workspace/scratch`, verifies
the prepared checkout and writable scratch before claiming, and reuses the
published toolchain cache when available. If no verified local source exists, it
reports the missing input and stops before exchanging the claim code. A shell
with scoped write permissions can grant access to scratch. A shell with only
per-command review must approve the commands that write there. The tests are
`tools/tests/test_cloud_setup_codex.py`.

### Allocating workers

Pool allocations divide concurrent workers across epics, the General pool and
separately weighted automated sources. For two epics, run
`ignite ticket update <id> --allocation 200` on the first and use
`--allocation 100` on the second.

- The hub offers the next free worker to the eligible pool whose claims and
  outstanding reservations, counting the worker it would be given, are fewest
  per unit of allocation, counted across the fleet (the D'Hondt method). A pool
  with an allocation of 1000 therefore holds five workers for each one held by a
  pool with 200, and a pool with nothing running does not go ahead of a much
  larger pool that has one running. If these are the only two eligible pools and
  both have enough ready work, the first six worker slots split four to two.
  When a worker in the 100-weight epic lands a ticket, the next free slot goes
  to that epic to restore the split.
- A positive allocation is a relative weight. If one pool runs out of ready
  work, other eligible pools can use the free slots. Use `--max-workers` for a
  hard cap on an epic's concurrent workers. The cap can leave slots idle when
  there is no other eligible work.
- A blank epic or milestone allocation lets work use the nearest ancestor with a
  worker weight. A top-level epic filed with no allocation gets the default
  weight; an epic filed under a parent stays blank. Ordinary work in an epic
  with no weight in its line stays parked. Standalone tickets use the General
  pool, whose default weight is 1. A plain ticket (not an epic, milestone or
  meta-ticket) forms a pool for its children only while it is open and has an
  allocation of its own. Otherwise its children use the pool they would have
  without it: the enclosing epic's, or the General pool. So follow-ups filed
  under a triage bug are offered as standalone work, and `ignite ledger` lists
  them with the standalone tickets. A blank source allocation lets its
  standalone tickets share the General pool. An explicit positive source weight
  gives them a separate pool.
- Allocation zero and `--max-workers` hold back an epic's new work, not its
  finished work. This includes a reverted landing, a saved branch that reached a
  landing gate, and work saved after an active freeze refused its landing. A
  saved landing still waits while the freeze blocks it. Once landing is allowed,
  dispatch offers it as finished work even if the freeze refused it before any
  checks ran.
- An **epic queue** is a named, ordered list of epics whose weights the hub
  works out from their places. The first place with an epic that is open and not
  parked gets the queue's `top` weight. Each later place gets `step` percent of
  the place before it, never below `floor`. When an epic closes, the later ones
  move up with no edit.
  - `ignite queue set <name> --top <weight> --step <percent> --floor <weight>`
    creates a queue or changes its numbers.
  - `ignite queue add <name> <epic>` puts an epic at the end. `--before <epic>`
    puts it directly before another, and `--beside <epic>` puts it in the same
    place, with the same weight. `--level-with-first` keeps it at place 1 with
    the queue's `top` weight whenever it is open, released and not parked,
    without taking a place in the order, so `--before` and `--beside` refuse to
    name it. Adding an epic that is already in the queue moves it.
  - `ignite queue remove <epic>` takes an epic out. It keeps the weight it had
    as its own allocation, so that its work goes on.
  - `ignite queue list` prints each epic's place and the weight in force.
  - The place replaces the epic's own allocation, and the hub refuses a positive
    one with a message that names the queue. Allocation zero still parks the
    epic, which then takes no place.
    `ignite ticket update <epic> --allocation none` releases it into its place.
  - Queues are part of the fleet settings, so their edits are in the settings
    log. The hub works the weights out for each dispatch and never writes them
    to a ticket.
- `ignite ticket update <id> --allocation <n> --until <time | ticket>` sets a
  temporary weight. Upkeep puts the earlier value back within a minute of the
  RFC 3339 time, or of the ticket being claimed or closed. A later edit of the
  allocation cancels that. A second temporary weight replaces the first and
  still ends at the value before it. In a queue, a temporary weight is allowed:
  it replaces the weight of the epic's place, and the epic keeps its place.
- `ignite ticket show <epic>` prints the weight in force and its source: the
  epic's own allocation, its place in a queue, or a temporary weight and when it
  ends. `ignite --json ticket show` has both under `weight`, and the dashboard's
  Epics page shows them too.
- A ticket's allocation orders it within its pool without changing the pool's
  share. A blank ticket allocation uses the default queue weight of 100. Clear
  an override in the dashboard, with `--allocation none`, or with a `null`
  `allocation` in a batch update.

### Light and heavy tickets

Tickets ask very different amounts of the machine. A fix to a Python script uses
almost no CPU, and a change to a core crate rebuilds half the workspace many
times. The hub admits tickets using the machine's reported capacity and the
expected cost of each ticket, so cheap tickets can run beside expensive ones.

- A ticket's **expected cores** is a figure from history: over the tickets
  landed in the last 30 days that named files in the same areas, the median of
  core-minutes used per minute worked. An area is a workspace package or a
  second-level directory.

- A ticket that names files in several areas takes the largest figure. A ticket
  that names no files takes the machine's median.

- A planner can state the figure directly with `--cores`.

- The hub keeps a total for the tickets in progress on a machine or reserved for
  it, counting each at its expectation. It cannot see what a ticket has used so
  far.

- A ticket is admitted when that total plus its own figure is within the
  machine's `admit_cores`: every core its scheduler hands out, which is its
  cores less its express reserve. On jarvis, with 18 cores and 3 express cores,
  that is 15. It is not a setting, because the scheduler already makes every
  heavy command wait for cores; admission only keeps the expected load of the
  tickets in progress within what the machine has.

- An **urgent** ticket is one whose own allocation is 1,000 or more. It does not
  wait for admitted cores or for the pause between build-ticket handoffs. Its
  allocation gives it priority when there is room under the machine's
  build-ticket limit. It still needs a free build slot, except as the next
  paragraph says, and still waits while the queue is backlogged. When a machine
  cannot start it, that machine's snapshot in `ignite status` says why after
  `Urgent:`, unless the ticket is already the one named as the next start.

- A request to verify a staging failure (a ticket with the metadata key
  `baseline_verification`) can start on a machine with no free build slot. At
  most one such ticket goes past the configured slots on each machine, and only
  while the machine's free disk is larger than its tree ceiling. The hub starts
  it and the daemon gives its tree the slot under the same two conditions, so
  its first build does not wait. While it runs, it leaves the configured slots
  to other tickets, including the slot kept while `master` is held back. Its
  other limits stay: the build-ticket limit, the queue wait, and the disk and
  memory checks before each build. A daemon that can give the slot reports
  `tree_ceiling_gb` with its build pressure, and the hub starts none without a
  free slot on a daemon that doesn't. On December 23, 2026, thirteen requests
  were claimed after a median of 6 minutes and at most 33, and by 4:30 PM
  Pacific four more had waited 16 to 33 minutes because no machine had a free
  slot.

- The `pool` line in `ignite status` and the Fleet page show the latest reason a
  machine received no ticket. It may have no ready work, no tree or worker room,
  or no free cores or build slots. A ready ticket may need another provider,
  check family or machine, reach its epic's cap, or be cheaper to build
  elsewhere.

- When a `land` or `agent` request has waited two minutes for cores and the host
  is at least 90% busy, the daemon asks the hub only for tickets that hold
  `master` back. Commands can wait while the host has CPU headroom because the
  scheduler initially counts all the cores a grant holds. On 2026-11-21 jarvis
  recorded a 325-second wait at 63% CPU. If the last CPU reading is missing or
  at least five seconds old, the daemon uses the wait alone. The `pool` line
  says
  `commands have waited 150 s for cores, so only tickets that hold master back start`.

The machine reports its total [build slots](#build-trees) and how many are
available to ordinary tickets, including slots it can reclaim from free trees.
The hub deducts one available slot for each reserved or claimed build ticket
whose tree does not hold a slot yet. A build ticket waits when that count is
zero. Light tickets can still start. An older daemon that omits the counts has
no free slots until it updates. The daemon can reclaim a slot from a free tree
when a build starts.

The machine can start up to three build tickets at once when slots and cores
permit. With three or more active, the newest must have been held for 90 seconds
before another can start. Once a ticket command has waited 30 seconds for cores,
new build tickets wait until the queue has stayed below that threshold for 90
seconds. The two-minute rule still applies to all ordinary handoffs.

A regression can use a free slot during a queue hold, and a justiciar can start
to free space. A lane successor follows the same pressure checks. If it needs to
wait, the landing closes and the successor stays ready. Workers that already
hold tickets can finish. `ignite status` names the condition holding up the next
handoff.

A repair ticket that the active release train waits for goes ahead of every
ordinary ticket from the moment it is filed. It may take the slot kept while
`master` is held back at once, and like a regression it needs only a free slot,
not room under the build-ticket limit. The slot is kept only while such a ticket
waits for a worker, so a machine whose slots were already full has none to give.
When the repair has waited 2 minutes for a slot, upkeep therefore orders one
machine to shed one build ticket, the newest whose worker is not landing,
releasing or closing it. It never takes back a P0 ticket, one that holds
`master` back, or one that a person's session holds. The order names the tickets
the machine may choose from, because a landing can start before the order
arrives. If the repair still waits 3 minutes after an order, upkeep orders
again. Other tickets that hold `master` back wait 15 minutes before a shed, and
like a repair they take back no P0 ticket. A justiciar, an incident and the
ticket of the emergency in force also wait 15 minutes, and may take one back. On
December 23, 2026, the repair of release train 34 waited 18.7 minutes of its
30-minute repair window, because build tickets held every slot open to tickets
on all three machines and upkeep waited 15 minutes to free one. The slot freed
on jarvis then went unused, because jarvis still held 6 build tickets against a
limit of 5.

The half-core figure also decides whether `ignite start` prebuilds the tree:
lighter tickets take an older tree.

### Chains and neighbours

Two rules replace Enact's lanes, because tickets queued behind one session
waited five times longer than the rest:

- A `lane:<name>` label is only for a true chain, where each ticket needs the
  previous one's result. The next ticket of a chain goes to the same session
  without clearing it.
- Ordinary tickets that touch the same area can end up on the same machine
  because [placement](#placement) accounts for build outputs it already has.

### Stalled workers

A worker can stop without finishing, and its ticket and tree must not stay
leased for nothing.

- Any `ignite` command from a tree renews its ticket's lease, and a command
  still running keeps it renewed however long it takes.
- After 30 minutes without a command starting or running, the daemon checks the
  CLI worker's process. The silence clock survives a restart because the daemon
  saves each held tree's last activity.
- A command stuck far past its time also counts as a stall, although it is
  running and keeps the lease renewed: a command the worker started, other than
  `wait`, that has run for 45 minutes, or whose current step has lasted 30
  minutes. The progress and deadline rules for `ignite run` above apply here.
  The daemon checks the CLI worker again every 30 minutes while the same command
  stays stuck. An idle session gets one message that names the command, its step
  and how long each has run, and says: if the ticket can still be done, continue
  it; if it waits on something outside the ticket, file that, make it a
  dependency and release; if it cannot be completed as written, run
  `ignite justiciar` with the evidence and release. A worker with a `land`,
  `release` or `close` running is never looked at for a stuck command, because a
  landing's long waits belong to the landing queue and tip verification.
- A session that is still running is left alone. An idle one is sent one message
  asking it to continue or release.
- The daemon releases the ticket only when the app confirms that the session is
  gone, or that it is idle and has stayed idle for 15 minutes after the message.
  Releasing keeps the work, as [Releasing work](#releasing-work) describes.
- A worker that ends its turn while holding a ticket gets the instructions in
  [Headless workers](#headless-workers) without waiting for the stall check.
- The hub releases the claims of a machine that has not reported for 2 hours,
  with a comment on each ticket. It releases the repair of the active release
  train after 15 minutes (`[train] repair_silent_minutes`) if the cloud or
  another machine that is reporting can take it, because the train waits for it
  (see [Repairs, deferral and reverts](#repairs-deferral-and-reverts)). When the
  machine reports again, a worker that still holds its tree for one of those
  tickets gets the ticket back, for the same session and tree, if nobody took,
  closed or changed it meanwhile. Otherwise the daemon saves the tree's work on
  the ticket's saved branch, ends the worker and says so on the ticket.
- The hub also releases a ticket that is in progress although no Ignite session
  or machine holds it, once it has not changed for 2 hours. Such a claim came
  from outside Ignite, such as a ticket imported in progress from the old
  tracker or a status set by hand, and nothing else would ever end it.

### Steering work in flight

A person sometimes needs to correct work that is already running: a session that
waits on something it should not, or an instruction in a ticket that turned out
to be wrong. Typing into the session in the desktop app always works, but it
corrects one session and leaves no trace. Ignite adds three things, so that a
correction is noticed, lasts, and can reach every worker.

Seeing that a worker is stuck:

- Each daemon reports, with every heartbeat, the `ignite` command each of its
  workers is running or last ran, and when that command started or ended.
- The dashboard's pool view shows it. A command that has run for over 10
  minutes, and a worker with no command for over 10 minutes, are both marked.
  The stall rules above apply even while the session sits in `ignite wait` on
  the command.
- Every running command records its current step: rebasing, listing a family,
  building a product, running a number of checks, or waiting for the lease,
  cores or another build. `ignite wait` prints the step and how long it has
  lasted whenever it returns still running, with the checks found failing so
  far, and `ignite check`, `ignite test`, `ignite land` and `ignite wait` print
  each step as it starts and each confirmed failure as it is found.
  `ignite status` lists the running commands with handle, verb, ticket, tree,
  class, age and step. It also lists what each background loop's round is doing
  or waiting for. `ignite doctor` names that, and advises a restart only for a
  round that names nothing.
- Builds run in the class of the work that asked for them and are charged to its
  ticket. A landing's builds are `land` work and tip verification's are `tip`
  work. The free tree the idle loop keeps built is `idle` work.

Stopping a command:

- `ignite stop <handle>` ends a command the session started. Its processes are
  ended, a wait for cores or for another build is withdrawn (the build it waited
  on runs on), and its cores, landing tree and lease are given back. The handle
  ends `stopped` with exit code 3. A verb process that agreed to stop and is
  still running after 60 seconds never looks at its stop where it is, as in a
  loop on the CPU. It is ended with its whole process group, as `--force` ends
  one, and the stop waits another 60 seconds for the daemon to see it finish.
- A landing whose push has begun refuses, because a cut-short push may or may
  not have reached the remote.
- A verb process that was asked to stop by any other path, such as
  `ignite close` or `ignite release` of its tree, and is still running 60
  seconds later is ended by a loop of the daemon (`ignite-overdue-stops`, every
  10 seconds). It reads the stops the daemon keeps in its local database, writes
  the handle as `stopped`, and ends the verb process with its process group, as
  `ignite stop` does. A handle that refused the stop, such as a landing whose
  push has begun, is left alone. This also ends a verb process an older release
  started.
- `ignite stop <handle> --force` is for an emergency. Only the operator (a
  request from a terminal, which names no session) or a session holding an
  `in_progress` ticket labelled `incident` or `justiciar` may give it. It stops
  a command of any session, or one with no session such as a tip round a daemon
  loop started. It asks the command to stop, and if the command refuses or has
  not finished within 10 seconds, it ends the command's verb process and the
  process's whole group with `SIGTERM`, then `SIGKILL` 5 seconds later. The
  daemon then ends the commands the process left and its handle.
- A landing tree stays leased while the verb process that holds it still holds
  its lock, even after the daemon ended its handle. When the daemon frees a
  landing tree whose command has finished, it first ends any process still
  running inside the tree.
- `ignite close` and `ignite release` first stop every command still running
  from the tree and wait for them. If one refuses or does not end, the tree
  stays leased and the command says why.
- If the ticket was already closed at the hub (for example with
  `ignite ticket close`), `ignite release` and `ignite close` still free the
  tree, after saving its work, and say "<ticket> was already closed; <tree>
  freed". The daemon's tick, about once a minute, frees the tree of any held
  ticket that is closed at the hub, so a session that never retries loses
  nothing.
- A person stops a session's command by telling the session.

Correcting a ticket so that it lasts:

- A comment on a ticket, or an edit to its text, is the durable correction. It
  stays with the ticket for whoever works it next.
- Every `ignite` command from a tree prints, as `changed` lines, the comments
  and edits made to its ticket since the session's previous command, leaving out
  the session's own. A worker therefore hears of a change on its next command,
  without anyone messaging it.

Correcting it now:

```sh
ignite tell TQ44S.9.48 "Do not wait for multivac. Land when the gate passes."
ignite tell --all "The oracle engines are down until noon. Skip oracle checks."
```

- `ignite tell <ticket>` records the text as a comment. If a CLI worker holds
  the ticket, its daemon delivers the comment to its next turn. If a cloud
  session holds it, the cloud launcher sends the comment to that session. Each
  delivers only comments made during that worker's claim, since older comments
  are already in the worker's brief.
- The delivered text asks the worker to reply at once with
  `ignite ticket comment`, saying that it saw the comment, by number, and what
  it will do next, so the sender can see on the ticket that the tell arrived.
- A worker in `ignite wait` receives a notice that the wait has ended and a
  message is queued. Its next turn receives the message text.
- A worker that ended its turn to wait for a command hears an ordinary tell when
  the command ends. `ignite tell --now` wakes it at once beside a detached
  `run`, `test` or `check`, which keeps running, but never during a `land`. A
  person working from a desktop session can read the comment with
  `ignite ticket show <ticket> --comments`.
- `ignite tell <session>` does the same for the ticket that session holds, and
  `--all` for every ticket in progress, on every machine.
- On the dashboard, the comment box of a ticket in progress has a "Tell the
  worker" checkbox, checked by default, and a "Now" checkbox. A comment sent
  with "Tell the worker" checked is an `ignite tell`, and with "Now" also
  checked an `ignite tell --now`. Unchecked, it is a plain comment, which the
  worker sees only as a `changed` line before its next `ignite` command's
  output.
- Another session can use it too. A worker that learns something the holder of
  another ticket needs says so with `ignite tell`.

`ignite prime` carries the rule that prevents the commonest case: a worker never
waits on another machine or on tip verification. When its ticket needs something
outside itself, it finishes what it can and lands, or releases the ticket with a
note.

### The justiciar

Ignite escalates faults and impossible tickets to a justiciar. A worker holding
the `justiciar` ticket has the authority in `ignite guide justiciar` to repair
the ticket graph, release or rewrite tickets, repair the machine, and fix Ignite
itself. If Ignite blocks its own landing, the justiciar can deploy the fix
through the release ref.

- The hub files justiciar tickets at P0 with the `justiciar` and `tier:high`
  labels and a root ID beginning with `J`. It matches reports by signature so a
  repeated sighting adds a comment and never a second ticket. They come from
  upkeep, when the oldest landing since the last verified tip has waited two
  hours, and from `POST /justiciar`, which daemons send for a crash record or a
  loop that keeps failing, and which `ignite justiciar "<reason>"` sends for a
  session that meets an emergency.
- A session's request has no signature that names its fault, because two
  sessions describe one fault in different words. While other justiciar tickets
  are open, `ignite justiciar` therefore files nothing and lists them (with
  `--here`, only those of this machine and those of no machine), and the session
  repeats the command with `--same <ticket>`, which adds its evidence to that
  ticket as a comment, or `--new`, which files a separate ticket. The hub makes
  the check in the transaction that files, so two requests sent at once cannot
  both pass it. A request that names a ticket which an open justiciar ticket
  also names joins that one without asking, and so does a second request from
  the same session. A request saved while the hub was down is filed without
  asking, since no session waits for the answer. On December 26, 2026 two
  workers filed two P0 tickets for one full disk 18 seconds apart, and each took
  a `tier:high` worker.
- A release train verifier reports at once when the hub refuses its evidence for
  any reason but a lost lease or a replaced pin, such as a body over the hub's
  limit or a check listed twice. Each refusal discards a round that took up to
  an hour, and the loop alarm would wait for 20 of them, so on 2026-12-15 three
  refusals in a row reached only jarvis's daemon log.
- Upkeep files nothing for a ticket held in progress too long. When the holding
  session's title starts with ⛔ or the daemon has reported it idle for 30
  minutes, or the ticket has been held for six hours while its session is not
  active, upkeep asks the holding daemon to stop the session, as
  `ignite pool stop` does: the daemon saves the tree's work on the remote and
  releases the ticket with a comment. If the claim names no machine, or is still
  held 30 minutes after the request, the hub releases it itself. It releases a
  cloud session's claim at once, since no request can reach that session. A
  session is active when the hub has seen a command through Ignite or a
  transcript line from it in the last 30 minutes. The transcript counts because
  a command run without Ignite leaves no record, and a worker waiting on a long
  one used to be stopped just before it landed. An active session is never
  stopped; after a day its ticket appears as one card in the dashboard's
  attention section until the claim ends. A session whose machine started or
  finished a batch of the ticket's nightly audit in the last 30 minutes, or
  started one in the last hour that is still open, also counts as active.
- With release trains enabled, upkeep checks for a missed cut or an overdue
  train as described in [Release train recovery](#release-train-recovery). With
  trains off, candidate verification with revert-first uses candidate incidents.
- In continuous verification, upkeep checks `master` after the oldest landing on
  `staging` that `master` does not yet hold has waited two hours. A tip round
  under load takes a few minutes, and a failing check already has a regression
  ticket, so a shorter wait filed tickets that workers closed as "no emergency".
  When no regression ticket is open, upkeep files a master-lag ticket, unless a
  worker closed one for that landing less than two hours ago: the worker either
  found nothing for Ignite to fix or landed a fix that has not yet moved
  `master`. A stall that outlasts that gets a new ticket.
- When regression tickets are open, upkeep judges each one instead of filing a
  master-lag ticket. A regression ticket whose work is progressing gets a
  comment, once per stuck landing, as `ignite tell` would write it, so the
  session working it gets the comment as a message. A regression ticket whose
  work has stalled gets its own justiciar ticket, one per regression, matched by
  signature so a repeated sighting adds a comment. A regression counts as
  stalled when the first of these holds, checked in this order:
  1. Two separate fixes have landed for the same check, and tip verification
     still failed that check after each one.
  2. The ticket has been open without a claim for 10 minutes.
  3. Its holder has recorded no activity on it for 50 minutes. Activity is a
     record, a comment or a change to the ticket by the holding session, and the
     claim itself counts.
  4. The ticket has been open longer than the 90th percentile of the lifetimes
     of the last 50 closed regression tickets that were worked by a session
     resumed from the culprit's transcript. With fewer than 20 such tickets, the
     limit is 20 hours.
- A regression ticket held by a session that resumed the culprit's transcript
  (see [Regression tickets](#regression-tickets)) is never stalled, whatever the
  four conditions say, because that session already has the failed change's
  context.
- A stalled-regression ticket clears by itself when the fault no longer holds:
  the holder resumed the culprit's transcript, or recorded activity that ends
  the inactivity, or a claim ended the unclaimed wait, or a tip that includes
  the regression has passed its checks. A passing tip clears it even while the
  regression ticket is still open. A reopened regression keeps its original
  lifetime and failed-fix count until a tip passes, and a regression that
  returns after a passing tip starts a new one.
- Open regression tickets, and regression fixes still waiting for a tip round to
  verify them, stand in for a master-lag ticket only while the stall is under
  four hours. On 2026-12-09 seven tips failed in a row, each with a new failing
  check, and some regression closed or had its check switched off at least every
  two hours. Each of those restarted the two-hour wait for a fix to be verified,
  so no master-lag ticket was filed until the landings freeze at six hours.
  After four hours, upkeep files the master-lag ticket with the chain of failed
  tips, however well each regression is being handled.
- A report about one machine, such as its daemon's crash, is pinned to that
  machine. It can go elsewhere after the pinned machine goes silent (see
  [Machine and provider pins](#machine-and-provider-pins)).
- Justiciar tickets are offered before every other ticket, whether or not an
  epic is active. So are all the other tickets the hub files by itself, which
  carry the label `hub`.
- The hub may reserve a ticket that holds `master` back at zero worker room
  while the machine is free of memory pressure.
- When the hub cannot be reached for 15 minutes, the daemon starts a local CLI
  justiciar without a ticket. The monitor can also start a local CLI justiciar
  when the daemon is down. See [Headless workers](#headless-workers).
- A worker also sends for a justiciar for one ticket it cannot complete as
  written, not only for a fleet-wide emergency. Hard work goes back to its
  worker, but an impossible ticket is the justiciar's: it relaxes the
  self-imposed constraint (rewrites the acceptance, removes an impossible edge
  or narrows the scope), records the old rule, the new rule and why on the
  ticket, and releases it to the pool.
- When relaxing a constraint cannot resolve it, because the work needs
  credentials, access or a decision only the person has, the justiciar does two
  things. It files a ticket for the person with `--needs person`, stating the
  exact need and what was tried. And it rewrites the blocked work to continue in
  the interim with fake data, a stub, a fixture or a local substitute, filing
  the step that swaps in the real thing as a ticket that depends on the person's
  ticket. Nothing in the pool waits on the person. The justiciar then closes its
  ticket, and titles itself ⛔ only when no interim path exists.
- Each mitigation recorded on the justiciar ticket has exactly one outcome. Link
  a filed root-cause ticket with evidence of why the normal handler failed, or
  write one sentence explaining why nothing needs fixing.

### The incident commander

The operator invokes `/ic` to appoint one session as incident commander for one
emergency. That session files or claims a root ticket labelled `incident` with
an ID beginning with `I`, records the operator's declaration, and pauses work
that threatens recovery. The commander follows `ignite guide incident` to stop
the harm, restore service, resume the fleet and verify the repair. The commander
or the operator ends the emergency. Each mitigation on the incident ticket has
the same root-cause requirement as a justiciar mitigation.

A release train verifies a pinned commit. Later landings on `staging` leave that
commit unchanged. If new landings threaten recovery, for example by repeatedly
displacing a repair, use `ignite emergency declare <ticket> --landings-only`.
After each mitigation, check `ignite train show` and `ignite status`. Run
`ignite emergency end` as soon as landings are safe for the active train, even
while it verifies. If worker hand-offs were paused, run
`ignite pool resume --all` as soon as workers can safely resume. Confirm both
with `ignite emergency` and `ignite pool list`. Keep monitoring the train after
reopening the fleet.

The target is to move `master` within 30 minutes of declaring the incident. If
slow checks on a secondary platform still hold promotion at that point,
[defer that platform](#tip-verification-and-machines-that-are-off) and record
the checks to rerun. If a known culprit still blocks promotion, revert it. Once
`master` advances, record the recovery and close the incident ticket. Reserve a
full pause for a broken build, hub or daemon fault, or resource exhaustion.

Every incident gets a postmortem. When a batch creates a ticket labelled
`incident`, the hub creates in the same batch a P1 postmortem ticket, labelled
`incident` and `tier:high`, that waits on it. Its worker accounts for each hour
of the incident from the incident ticket's record, names the root causes and
lands a guard for each. Reopening the incident, or repeating its create with the
same request key, files no second postmortem, and the postmortem has none of its
own. The commander checks that the postmortem exists and records on the incident
ticket the evidence it will need.

### The emergency pause

- `ignite emergency declare <ticket>`, run by the holder of an incident or
  justiciar ticket, sets an emergency flag at the hub naming the ticket and its
  holder. Each daemon hears the flag in its next heartbeat's reply (within 10
  seconds) and keeps it in its local database, so a restart or a hub outage does
  not lift it.
- A full pause refuses new heavy verbs (`start`, `test`, `check`, `land`, `run`,
  `rebuild` and `audit`) and stops worker hand-offs. With `--landings-only`,
  only `land` refuses and hand-offs continue. Refused verbs exit with code 6 and
  name the emergency. A landing checks again once it holds the staging lease,
  just before it pushes, by asking the hub (`GET /emergency`, or
  `GET /cloud/v1/emergency` from a cloud session, which hears no heartbeat). An
  emergency declared while its gate ran refuses the push with exit code 6; the
  gate's results stay in the result cache, so landing again after the emergency
  runs nothing the commits landed meanwhile do not touch. While the gate runs,
  the landing also asks once a minute, and ends the gate with exit code 6 as
  soon as an emergency refuses it: in the week to 2026-12-17, 40 gates that were
  refused at the push had run about 60 core-hours, mostly after the emergency
  began. The checks that finished stay in the result cache. Before this, the
  check ran only when `ignite land` started, and on 2026-12-04 four landings
  reached `staging` during a landings-only emergency that did not allow them.
  Landing by verdict makes both checks too; before it did, three cloud landings
  by verdict reached `staging` through a landings-only emergency on 2026-12-09.
  When the hub does not answer, a fleet daemon uses the emergency its heartbeats
  last brought. A machine that has never heard from the hub, which is every
  cloud session, refuses the push with exit code 4 instead, and the gate's
  results stay cached for the retry. A landing prints, and records in the work
  it sends the hub, which emergency (or none) the check before its push heard
  and whether the hub or the last heartbeat said so. Read-only verbs keep
  working. To end a command that is already running, use `ignite stop --force`.
  Use `--landings-only` once the hub and daemons support it. Older daemons
  enforce the landings-only scope as a full pause.
- A landings-only emergency lets through a landing whose every changed path is
  Ignite's own source: the change that `ignite land` sends down the express lane
  to `repository.release` (every path under `[express] paths`, in a repository
  with a release ref). That change deploys through the release ref and never
  waits for `master`, so holding it does nothing for a landings freeze, and it
  may be the fix for the freeze's own cause. A full emergency still refuses it.
  On 2026-12-17 a release train that ignored its `verify_minutes` budget froze
  landings at 2:12 AM Pacific; the fix for the train's check selection was ready
  by 3:08 AM, was refused by the freeze, and waited until the operator noticed
  it at 5:40 AM.
- Each landing an emergency refuses is posted once as a comment on the
  emergency's ticket, with the refused ticket's ID and title and the line "If
  this change bears on the emergency, allow it with
  `ignite emergency allow <ticket>`." The refusal the worker sees names the
  emergency's ticket and tells a worker whose change fixes the emergency's cause
  to `ignite tell <emergency ticket>` why, rather than only waiting.
- A full pause also keeps each daemon's own loops from starting new work: a
  round of tip verification, a historical landing attribution, an idle job or an
  idle prebuild. A round or search already running goes on. A landings-only
  pause leaves these loops alone, because verifying the tip is what lets a
  landings freeze end. Before this, on 2026-12-09 a daemon started two tip
  rounds and an attribution in the 15 minutes after a full emergency began.
- The session that declared the emergency, any session working the emergency
  ticket, and tickets allowed with `ignite emergency allow <ticket> [<verb>]`
  can still run those verbs. The declaring session or the session holding the
  emergency's ticket may allow tickets. Upkeep declares the landings freeze as
  `ignite-upkeep`, which no worker is, so the freeze's justiciar allows tickets
  without adopting the freeze first.
- `ignite wait emergency` returns when the flag clears and prints the all-clear.
- The flag lapses two hours after it was declared unless the holder renews it. A
  renewal sets the scope for the next two hours. `ignite status` and
  `ignite doctor` show the scope, age and declaring session.
- A commander or justiciar sends orders when the fault needs action beyond the
  pause, such as stopping a running command that is causing harm. For CLI
  workers, `ignite tell` delivers the message as
  `Message about <recipient ticket>:` and signs the comment `from <session>`.
  The order names the emergency ticket and the sender's session. Before acting,
  use `ignite ticket show <emergency ticket>` to confirm the `incident` or
  `justiciar` label and that the sender holds it.
- `ignite emergency end` ends the emergency on every machine. The hub refuses
  when the emergency was declared on a ticket the caller does not hold, because
  another session may have declared a newer one. The caller then runs
  `ignite emergency end <ticket>` to name it on purpose. An operator stuck
  behind a flag nobody can end can lift it on one machine with
  `ignite emergency clear --local`, which follows the same rule.
- The operator's hand-off pause (`ignite pool pause --all`) is a separate flag
  from the emergency, and hand-offs pause while either is set.
  `ignite pool resume --all` clears only the operator's flag and never ends an
  emergency. Before this was so, resuming hand-offs during upkeep's landings
  freeze also ended the freeze.
- `ignite emergency adopt <ticket>` moves the emergency in force onto an
  incident or justiciar ticket the caller holds. It keeps the scope, the
  allowances, the time it lapses and its end condition, so an adopted landings
  freeze still ends once `master` catches up and upkeep goes on renewing it. The
  ticket it leaves is allowed every heavy verb. Both tickets get a comment, and
  the one left also gets an `ignite tell`.
- When a declaration replaces another session's emergency, the earlier
  declarer's ticket gets a comment and an `ignite tell`.
- `ignite emergency history` lists the hub's latest changes to the emergency:
  each declaration, renewal, allowance, adoption and end, and each landings
  freeze that upkeep declared or ended, with its time and session.

### Rush

The operator sometimes needs one session's work done before the pool's: a fix
someone is waiting for, while up to 15 workers hold the machine's cores, trees
and worker room. Typing `/rush` in a desktop session runs the `rush` skill,
which runs `ignite rush`. The skill sets `disable-model-invocation`, so only the
operator can start it. The one other way is an incident commander appointed with
`/ic`, who rushes under the operator's standing approval once the incident
ticket is claimed, and renews the rush when it lapses after four hours. The `ic`
skill and `ignite guide incident`, which only such a commander reads, are the
only places besides the `rush` skill that name the verb; no other guide and no
prime text does, so pool workers and justiciars cannot rush. When two sessions
already rush on the machine, the commander carries on without one and records
that on the incident ticket: `ignite rush end` ends only the caller's own rush.

- `ignite rush` marks the calling session. It refuses a headless worker (a
  session named `cli-…`) and a request with no session. At most two sessions
  rush on one machine; a third is refused with the names of the two.
- Every `agent` or `land` command of the rushed session, or of its ticket, is
  urgent (see
  [Cores, memory and shared resources](#cores-memory-and-shared-resources)):
  only tip builds and emergencies come before it. The commands of two rushes are
  served in the usual order within a class.
- While a rushed session's command holds or waits for cores, the machine's
  worker ceiling is zero, so no new ordinary worker starts. Regression and
  justiciar tickets bypass the ceiling as they always do, and running workers go
  on with smaller grants.
- A rushed session's `ignite start` that must wait for a ticket tree goes ahead
  of every queued lease but an earlier rush's. Landing trees have no queue, so a
  rushed landing's gate is rushed only through its cores.
- The rush ends when its ticket's tree is given back (the ticket landed, was
  released or was closed), with `ignite rush end`, or four hours after
  `ignite rush` last ran. A session that rushes before `ignite start` gets its
  ticket attached once it leases a tree.
- An emergency pause refuses a rushed session's heavy verbs like any other's.
- The daemon keeps the rushes in its local database, so a restart keeps them.
  `ignite status` lists them in a `rush` section, and its `cores` section counts
  the rushed commands running and waiting.

### Release train recovery

When no train is active, a landing can wait nearly four hours for its cut. The
two-hour continuous verification alert does not run during collection. Upkeep
checks the oldest eligible unshipped receipt against the Pacific cut schedule
and the last boundary the hub handled. If the previous train was still busy at
that boundary, the next cut can start only after reconciliation. If no train
starts within 30 minutes of the cut becoming available, upkeep files a P0
justiciar ticket. The receipt and schedule survive a hub restart.

When the train starts late, upkeep stops offering that ticket to workers. If the
train is still active six hours after it starts, upkeep escalates on the same
ticket. If an automatic freeze or a repair ticket already owns recovery, upkeep
does not dispatch another worker for the stall. A repair ticket owns it only
once the hub accepts the repair. While `repair_after_verdicts` holds the repair
for the generation's verdicts, the ticket's worker cannot move the train, so the
escalation is filed. Release train 52's held repair hid the escalation due at
2:00 AM on December 27, 2026, and an operator found the stall at 6:00 AM. An
open staging adaptation does not suppress the alert. Before promotion the train
can verify and repair its own head, and after it the next train can inherit the
adaptation, so a stalled join needs investigation. Promotion alone leaves the
ticket open. Once the train reconciles, upkeep closes its unclaimed alert even
if newer receipts are waiting.

A train can also stop with nothing failing. Every platform it waits for has
passed every check it listed, yet the train never ships, because a listing stays
incomplete or the promote step refuses the seal. The six-hour escalation stays
quiet while a repair or a freeze owns the train, so upkeep watches for this
state separately. When the active train is verifying, repairing or promoting,
and every platform's evidence for the current generation has a pass for each
listed check and no failure, upkeep records the time. If that state holds for 30
minutes with the same counts, upkeep files a P0 justiciar ticket, "Release train
N passed every check but has not shipped". The ticket gives the phase, each
platform's counts and listing state, and the hub's blocked reason. A listing
that grows restarts the 30 minutes. The ticket closes by itself once the train
completes or moves to a new generation. On December 16, 2026, release train 2
stalled this way for nearly two hours. Its witnesses named checks that later
commits had renamed, so the listing never completed and nothing reported it.

The automatic landings freeze stays enabled independently. In train mode it
triggers on train lateness itself, after `[rules] freeze_after_hours` (24 hours
live). Either an unexcluded waiting receipt has waited that long without
shipping or being excluded by a promoted train, or an active train has run that
long without completing. A receipt that is old only because a promoted train
excluded it (for example when its owner ticket closed before promotion, so
confirmed exclusion left it pending) files a P0 justiciar ticket without
freezing landings. On December 19, 2026 one receipt stuck on a closed exclusion
owner reached the limit, then 12 hours, while release trains were still shipping
on schedule, and freezing landings refused unrelated work for nothing. The
freeze waits for the overdue unexcluded receipts in its original group (or the
overdue active train, when no unexcluded receipt was overdue) to finish and
reconcile. A later landing does not extend that group. Catching up never lifts a
manual stop.

### The landings freeze

> Superseded while `[train] enabled = true`: the freeze triggers on train
> lateness after `[rules] freeze_after_hours` (24 live) — an unexcluded waiting
> receipt or an active train reaching that threshold — never on a single receipt
> excluded by a promoted train (which files a P0 justiciar ticket without
> freezing). It ends when the overdue unexcluded receipts ship or have verified
> exclusions and the train reconciles (or when an overdue active train
> completes). See [Release trains](#release-trains).

The justiciar tickets filed after two hours did not end long stalls by
themselves. In November 2026 `master` fell more than six hours behind `staging`
five times in eight days, and three of those stalls lasted 15 to 27 hours,
overnight. While landings continue, every landing moves the tip, so tip rounds
are overtaken before they reach a verdict, culprit searches do not finish,
reverts have to be rebuilt on newer tips, and new breakages pile onto the ones
already failing. So upkeep stops landings by itself once `master` is six hours
behind, or 24 hours behind in the live configuration, where release trains are
on (the delay is `[rules] freeze_after_hours`, described below):

- When the oldest landing on `staging` that `master` lacks has waited six hours
  (`FREEZE_SECONDS` in the hub's `upkeep::freeze`; in train mode, when an
  unexcluded waiting receipt or an active train reaches `freeze_after_hours`,
  while an overdue excluded receipt from a promoted train files a P0 justiciar
  ticket without freezing), upkeep files a P0 justiciar ticket, the freeze's
  recovery ticket, and declares a landings-only emergency on it, as the session
  `ignite-upkeep`. Each declaration files a new recovery ticket under a
  `master-freeze` signature that includes the time it froze. On 2026-12-08 a
  freeze reopened the recovery ticket of a freeze three days earlier, because
  automatic filings reopen a ticket with the same signature for a week after it
  closes, and its worker began by syncing a repair that had already landed.
  Every daemon enforces it like any other emergency, so `ignite land` refuses
  with exit code 6. That ticket's worker is responsible for getting `master`
  moving, and a train back within its budget, by the fastest safe means: finding
  no stalled verifier and no unowned blocker does not end the job. Ignite acting
  against its own configuration, such as a train that defers no checks while
  `verify_minutes` is above zero, is a fault the worker fixes, or finds the
  existing fix for and lands. The worker searches open tickets for the symptom,
  reads the landings the freeze refused on its ticket, and holds the ticket to
  look again later only after recording, with numbers, why the delay is not an
  Ignite defect. It records each mitigation.
- Every six-hour stall also gets a P1 justiciar postmortem ticket under the
  signature `master-stall-postmortem`, which waits on the freeze's ticket. The
  postmortem of a declared freeze has a signature of its own that names the
  recovery ticket, so it is always created with its edge to that ticket. Its
  worker writes the stall's timeline, names the cause of each lost hour, and
  fixes the workflow or infrastructure that let `master` fall behind, with a
  test. A low-value test or check that held `master` back is deleted rather than
  repaired. Upkeep files it even when it does not freeze landings (see below).
  When the newest stall postmortem is closed and holds the landing `master`
  still lacks, it was closed while that stall went on, so upkeep files a new
  postmortem under a signature of its own that names the closed one. On
  2026-12-04 the previous day's postmortem took that day's stuck landing as a
  sighting and was then closed as a different cause, and since a closed ticket
  that holds a sighting stops every later report of it, nothing filed one. The
  freeze's ticket used to carry this work as a second task, so it depended on
  that worker choosing to do it after `master` moved; as its own ticket it
  always happens, and starts from the mitigation record.
- Each upkeep pass renews the emergency, so it does not lapse after two hours,
  and lists every open regression, justiciar and incident ticket as allowed to
  land, so the fixes get in. A tip round's reverts do not go through
  `ignite land` and are never refused. A change to Ignite from an ordinary
  ticket waits like any other landing; a justiciar ticket is the way to land an
  Ignite fix during a freeze.
- The freeze ends by itself once `master` holds every landing made before it.
  Upkeep then comments on the ticket, which can close once its mitigations are
  recorded. The worker holding the ticket can end the freeze sooner with
  `ignite emergency end`. An incident commander takes it over with
  `ignite emergency adopt <ticket>`, which keeps its allowances and its end.
- The recovery ticket stays open until an upkeep pass records that `master`
  caught up, or until the freeze is switched off. `ignite land` under it
  releases it instead of closing it, and `ignite close`, `ignite ticket close`
  and `ignite ticket update --status closed` refuse it, also after an incident
  commander adopts the freeze or a session ends it: those change who pauses
  landings, not whether `master` has caught up. Until 2026-12-08 the close
  routes refused only while the emergency was still declared on the recovery
  ticket, so adoption let the ticket close early. `ignite release` gives up only
  the worker's claim. When `master` catches up or the freeze is switched off,
  upkeep closes the ticket if no worker holds it, and otherwise its holder
  closes it. Before this, a freeze switched off on 2026-12-03 left its ticket
  open, and the next freeze on 2026-12-04 was declared on that two-day-old
  ticket, whose title and body described the earlier stall.
- `ignite release --await-tip` parks the recovery ticket while the selected tip
  is verifying or every failure holding `master` back has a progressing repair
  owner. A fallback round, which checks an earlier landing to move `master`
  while the failed tip after it waits for its repairs, also parks it, if a
  machine is advancing the round and every failure of the failed tip is owned or
  repaired. The ticket wakes if a later fallback picks another landing. A
  fallback that begins while the ticket is parked wakes it too, so its worker
  sees the new failure. Until 2026-12-12 no fallback round could park recovery.
  During that day's freeze, workers were offered the ticket at 7:10, 7:35 and
  7:37 PM Pacific while one fallback round ran and every failure had an owner.
- Upkeep does not freeze landings while another emergency is in force, or while
  a tip has waited an hour on a machine that is not off and has not reported
  since the tip arrived. Stopping landings does not bring that machine back, and
  its own ticket covers it (see [Tip verification](#tip-verification)). The
  postmortem ticket is filed anyway, with no ticket to wait on.
- Once a session ends or replaces the freeze, upkeep does not declare it again
  until `master` has caught up with the landings that were waiting when it
  froze.

`[rules] freeze_after_hours` in `ignite.toml` tunes how long `master` may lag
behind `staging` before upkeep freezes landings, from above zero up to a hard
ceiling of 24 hours. The default is 6 and the live `ignite.toml` sets 24. Config
parsing rejects zero, negative values, and values above 24. Switching the freeze
off altogether is an operator-only fleet setting (`ignite fleet freeze --off`,
on by default) that refuses `cli-*` worker sessions and records who changed it
in the fleet change log. With it off, a stall gets only its postmortem ticket,
with no ticket to wait on, and a freeze already in force is lifted at the next
upkeep pass. The freeze was off from 2026-12-03 to 2026-12-04, to save the
landing time the freezes cost: in the seven days before, eight freezes of 47 to
181 minutes overlapped 114 of the 385 hours that finished product tickets spent
between their first landing gate and landing. The reasoning was that tip rounds
no longer give way to newer landings, so landings no longer keep `master` from
moving. On 2026-12-04 `master` stalled for more than 16 hours anyway. Each new
landing brought a new regression before the previous fix was verified, so every
tip failed on a different check, and nothing stopped the landings. Releases are
cut from `master`, so it has to catch up. Tune the freeze, such as how long it
waits before it starts, rather than switching it off. Only the operator decides
to switch it off.

With candidate verification and revert-first recovery on,
`[rules] auto_freeze = false` lets the candidate incident stand in for the
freeze, but only while candidates still promote. Once the incident has counted
three rounds in a row that promoted nothing (the count at which it files its
repair ticket), the freeze applies at the usual delay. Until 2026-12-13 the
setting switched the freeze off whatever the candidates did. That day, from 2:51
AM Pacific, 14 candidate rounds promoted nothing, because each candidate needed
every macOS `client-interface` result before it could promote. No freeze or
postmortem was filed until the operator switched candidates off at 1:16 PM. The
two-hour master-lag ticket had a second gap: it was skipped whenever candidates
were on, and the incident files only one repair ticket per stuck landing. The
incident's ticket closed at 6:32 AM once its failing check was fixed, and
nothing was filed for the next seven hours. The master-lag ticket now defers to
the candidate incident only while the incident's ticket is open, or for the
first four hours of a stall before it files one.

### Planning

The `/ignite` skill is how a person starts work. It replaces `/enact` and
`/enact-plan`.

- Given a ticket or a small task, the session does it itself: `ignite start`,
  the work, `ignite land`.
- Given a plan or a large task, the session settles the design, files the epic
  and its tickets in one `ignite ticket batch`, runs `ignite plan check`, fixes
  what it reports, and stops. The daemon runs the pool's CLI workers. Use a
  [machine pin](#machine-and-provider-pins) only for a hard requirement, and
  never a provider pin. The [Fleet page](#fleet-settings) and `ignite fleet`
  show the machines and provider mix.
- Given `sweep`, the session triages the open tickets that nothing is working.
  For each it decides whether the work is done, obsolete, still wanted or in
  need of a person, with a line of evidence. It shows the table, closes the
  first two kinds and activates what is left.

`ignite plan check` reports the shape of an epic, since dependency chains are
56% of lead time. It also reports estimated effort left and lists work tickets
that need an estimate.

```text
$ ignite plan check TIG9A
tickets        41, ready at the start 17
longest chain  6: TIG9A.1 > .4 > .9 > .15 > .22 > .30
agent effort   31h estimated left · 6h unfiled
suspect edge   .12 depends on .7, and they name no file in common
no files       .19, .27 name no files to read
missing file   .21 names tools/old.py, which does not exist
lane           lane:replay holds .31 and .33, which do not depend on each other
```

A `claimed twice` line warns that two plans would each add the same entry. It
reads the design sections that live tickets name with `design:` labels, apart
from `common`, and reports a `Type::item` name that tickets of two top-level
epics share when the checkout's Rust files do not write it yet and neither side
depends on the other. It names one ticket on each side.

A ticket names a file in backquotes, or on a `Files:` line, where the backquotes
are optional. A short path such as `vellum_scene/src/lib.rs` stands for the one
tracked file whose path ends in it. A named file that does not exist is listed,
since it is either a typo or a file the ticket creates.

When a ticket changes a Rust crate and the exact files are still unknown, add
`Edit crates: game_hud, vellum_session` on its own line in the body or
acceptance criteria. Dispatch checks known files in each declared crate if its
name identifies one directory in the landing history. Include a
repository-relative edit file path when the crate is new or the name is shared
by several workspaces. `ignite plan check` points to the crate directories in
the checkout when a declaration has no named edit file. Ordinary crate mentions
and replay commands do not declare crates for edits.

To cite a file only as historical context, put it on a `Historical files:` line
(for example, `Historical files: tools/cloud/setup_codex.sh`). Dispatch ignores
paths on that line when computing file-based capabilities, unless another line
also names the file.

A blocking dependency outside the outermost epic fails `ignite plan check` with
exit code 2. A prerequisite must share the epic so the pool schedules it with
that plan. The hub rejects ticket creation, dependency edits, and moves that put
a blocking dependency outside the epic. It also refuses to release a pending
epic with an existing external blocker. Use a `related` link for outside
context. Other plan check findings remain advisory.

`ignite ticket dep add <id> <on> --external` (`"external": true` on a batch's
`dep_add`) makes the hub accept a blocking dependency outside the epic. Use it
only when the epic really cannot go ahead without that ticket and the ticket
cannot move into the epic. The epic's worker allocation does not reach the
prerequisite, so the epic stalls if nobody works it. The approval is stored with
the edge, so later moves and releases do not reject it, `ignite plan check` does
not report it, and `ticket show` prints it as `(blocks, external)`. Upkeep still
files a ticket for an epic whose open tickets are all blocked and none can move,
as it does for any stuck epic. A model trial's block tickets use it to wait on
the source and copy of each pair they file, which live outside the trial's epic.

Set `--estimate-minutes` when creating or updating a work ticket. Use
`--unfiled-minutes` for effort expected to become follow-up tickets. These
figures are agent effort. An in-progress ticket counts at its full estimate
until it closes. When the follow-ups are filed, replace the reserve with their
individual estimates in the same batch. A batch uses `estimate_minutes` and
`unfiled_minutes` in the ticket fields and `null` to clear either. A CLI update
uses `0` to clear either flag.

The dashboard divides the estimated effort on closed tickets by the whole
estimated scope, including unfiled work. Hover or focus the percentage for the
breakdown. Unsized tickets use the repository's average saved estimate, or 30
minutes before anyone has sized a ticket. A percentage that depends on those
defaults is approximate. The ticket's Work estimate field in the details panel
shows the saved estimate or the current default. An editor can enter their own
estimate in minutes or clear the field to use the default again. Plan check
lists tickets that still need their own estimates.

A review is a ticket like any other, with the label `review`, that depends on
the tickets it reviews. A planner files one where a change is large or risky.

The hub watches for an epic with open tickets of which none is ready or being
worked. It files a P1 ticket to repair that epic's graph, which replaces the
emergency role Enact used for deadlocks.

## The fleet

Every machine runs the same daemon and differs only in what it declares it can
do. The hub is the one shared point.

```toml
[machine.cygnus]
os = "linux"
families = ["rust", "doctests", "clippy", "rust-format", "ignite", "source"]
tip_build_cores = 6
```

`families` lists the check families the machine can run, here the Rust tests and
doctests, clippy, Rust formatting, Ignite's own tests and the source rules (the
full list is in `ignite.toml`). `tip_build_cores` sets how many cores the
machine keeps for tip rounds (see [Tip verification](#tip-verification)) in
place of the count derived from its physical cores. `landing_trees`, likewise,
sets how many landing trees the machine keeps for tip rounds, landings and
native sweeps; a host that runs many daily sweeps declares more than its cores
give. A machine with no `families` list can run every family supported on its
operating system. A machine with no configuration table uses its native
operating system and the same default family selection.

`tip_families`, when a machine has it, narrows what the machine does in tip
rounds to the families it names; the landing gate still runs every family in
`families`. A family left out is never listed or built there in a tip round: its
checks are keyed from the listing another machine kept at the hub, and other
machines' results pass it. Cygnus has no `tip_families`, so a candidate gives it
every portable family its `families` names. A release train gives the portable
families to macOS first instead (see [Release trains](#release-trains)), so a
train needs no Linux host while every Linux family defers Linux.

What is shared, and what is not:

- **Tickets, the result cache and records are shared** through the hub.
- **Build output is not shared.** Incremental builds belong to one path on one
  machine, and Linux output is useless to a Mac. The fleet grows by placing
  whole sessions, each with a build tree, on machines with cores.
- **A machine is known by an ID** the daemon creates and stores, not by its
  hostname, so renaming a machine does not split its history.

How the machines divide verification:

- A check with `platforms = "any"` needs one pass anywhere. Cygnus can verify
  engine logic and run the XMage and Forge oracle checks for the fleet.
- A check with a platform list needs a pass on each platform that lists it,
  except one in its `defer_platforms`, which tip verification does not wait for.
  A landing gate runs a family whenever the landing machine's system is listed,
  deferred or not, and that pass is all the gate needs; tip verification covers
  the other platforms. A family lists every system it can run on, and keeps work
  on one system only through the `dispatch_paths` that need its host (an Apple
  SDK, the iOS Simulator, a Windows-only tool). `ignite manifest lint` fails a
  family that lists macOS or Linux but not both and requires itself from its
  ordinary inputs, because dispatch would keep every ticket touching those
  inputs off the other system's machines.
- A check with `platforms = { any_of = [...] }` can be worked and gated on any
  listed system, but tip verification runs it only on the first one. A family
  that would otherwise be bound to cygnus can list `macos` second, so the Macs
  take its tickets while tip verification still runs it on cygnus, not on the
  slower Macs. The `counts` family checks the champion benchmark's instructions
  in Lima on macOS, and `client-frame-counts` counts frames in the same guest.
  The `ignite` and `ignite-integration` families cover Ignite's workspace on
  macOS and Linux. After a landing from a Linux cloud session, tip verification
  runs them on a Mac before `master` moves, and cygnus runs them after a landing
  from a Mac without holding `master` back. Until December 2026 one pass on any
  system was enough, so on December 23 a Linux session landed a test that failed
  on every Mac, and no Mac ran it until a later landing was refused. The
  `ignite-platform` family covers Ignite code that behaves differently across
  operating systems, on Linux and Windows, both deferred. The Macs verify native
  desktop startup, Android builds and iOS Simulator builds. Cygnus verifies the
  families that list Linux. No machine runs Windows since cygnus moved to Ubuntu
  in 2026-12, and every family that lists `windows` defers it. The
  `client-windows-build` family cross-builds the desktop client for Windows on
  Linux (`just windows-setup` installs the tools), so a Windows compile or link
  error is found, but nothing runs on Windows.
- A family is portable unless what it checks depends on the system it runs on,
  and each family that keeps a platform list says in its comment what differs on
  each system it lists. What keeps a list: the compile and clippy of
  `cfg(target_os)` code (`client-clippy`, `client-phone-clippy`,
  `ignite-clippy`), the tests of the client packages that open windows, GPUs,
  crash handlers and system folders (`client-platform-test`), Ignite's tests
  (`ignite`, and `ignite-platform` for its system code), the native desktop
  smoke and swap on the shipped desktop systems (`native-app`, `native-swap`),
  the Apple-only builds (`native-package`, `native-ios`), the Windows families
  that Linux runs under Wine in Windows's place, and the counts and frame
  families, whose limits are calibrated per verifier. The interface replays,
  autoplay, validation, the other client tests and `pyre` run on the CPU with
  nothing that differs by system, so they are portable: in the three days to
  2026-12-15, none of the 136 Linux results that failed had a macOS pass for the
  same check and inputs. Linux ships no desktop client, so a family lists it
  only where it stands in for a shipped target or covers the Linux machines' own
  builds.
- A daemon prefers the checks only it can run, then claims portable ones. Fleet
  policy controls which machines can take tickets and verify tips. See
  [Fleet settings](#fleet-settings).

On Linux, which cygnus and the cloud's containers use, `ignite_os` has Linux
halves for `clones`, `hostcpu`, `occupants`, `proc`, `service`, `system` and
`usage`, and the Unix code in `files`, `ipc`, `jobserver` and `terminate` is
shared with macOS. The login services are systemd user units in
`~/.config/systemd/user`: `ignite-daemon.service`, `ignite-hub.service`, and
`ignite-monitor.service`, which `ignite-monitor.timer` starts every two minutes.
Each unit sets `KillMode=process`, so systemd ends only the unit's own process
when it stops or restarts. Its default ends every process the unit started,
which would kill the supervisors and verb processes that outlive a daemon
restart. A machine installed before this setting has it once `ignite install`
runs again. `ignite install` also runs `loginctl enable-linger`, so the user's
manager and the daemon start at boot without a login. Where no systemd user
manager answers, as in a container, install registers nothing and the monitor is
unsupported. Notifications go through `notify-send`. Check manifests list
`linux` as a platform beside `macos` and `windows`, and
`defer_platforms = ["linux"]` leaves a family to tip verification on the
machines that can run it.

On Windows the daemon uses a named pipe for the client (a client that
disconnects ends its `ignite run`), job objects to end a tree's processes, and
CPU seconds for cost. The login service and the monitor are scheduled tasks
(`ignite.daemon` and `ignite.monitor`), and notifications are toasts posted
through PowerShell. The machine's name is `COMPUTERNAME` in lower case, its
memory and free disk space come from the system rather than `sysctl` and `df`,
and the user's home is `USERPROFILE` where `HOME` is unset, as it is outside Git
Bash. ReFS reports no per-file count of shared blocks, so on a block-cloning
volume each file counts as shared under an ID made from its name, length and
modification time, which a seeded copy keeps until a build replaces it. Windows
refuses a command line over 32,767 characters, so there a family's run whose
check names or test filter would pass that is split into several commands, one
after another, and their reports are joined. Linux refuses a single argument
over 128 KiB, so there a `nextest` family's filter is passed as several `-E`
arguments of one command, which runs about 8,000 tests.

A machine lists a family it does not run only to key the checks other machines
run. It keeps that listing, or its failure, for the family's current inputs, so
a family it cannot build is not tried again on every tip round.

### Qualifying cygnus's checks

Cygnus runs every family whose `platforms` are `"any"` or name `linux`: the
engine, client, Python, Ignite and oracle families, and the count gate, which it
runs natively against the calibration it made in WSL, as a sharer with the same
package versions, and the Android build. The native frame families run with
cygnus's own calibration in `data/client/frame-calibration.json`. To measure
frame instructions on Cygnus, run `just client gate --counts`. The iOS Simulator
build remains on macOS. The retired browser families `ui-test`, `ui-smoke`,
`shots`, `motion`, `ui-counts`, and `b3d-web-drift` stay excluded in case one
returns.

Install the packages and tools that README.md lists for Ubuntu with the account
that runs the daemon, then run `just oracle-setup` for XMage and Forge.
`ignite install` writes the daemon's and the monitor's systemd user units. Keep
`oracle` in cygnus's resource declaration.

Add any new family that runs on Linux to cygnus's `families` and declare the
resources it needs. The `test_ignite_inputs.py` pytest checks enrollment against
all current declarations. To qualify a revision, use a clean lease on cygnus and
record its commit and verifier ID. List the applicable finite checks with their
native adapters. Run them with `ignite test --rerun --json` and explicit
`family:*` selectors. Compare the listed check names with the switch-offs in
`ignite flaky list`. Generate and run a fixed sample from each exploration
family's `next` command. Keep the native listings and results with the ticket
evidence. A shared cache hit, switch-off, partial result, skip or nonpassing
verdict leaves that check unqualified.

`uv run --project tools python -m vellum_tools.ignite.cygnus_parity` compares
the evidence with the current manifest. Supply the JSON file, `--revision`, and
`--verifier`. The file's `listings` object maps each family to its independent
check names. Its `results` array contains one row per check with `check`,
`outcome`, `cached`, `machine`, `os`, and `revision` from the observed run. Use
`cached: false` only for locally executed checks. Keep run output out of Git.

## Dynamic scaling

Each daemon measures what its machine has available. It uses those measurements
to schedule
[cores, memory and shared resources](#cores-memory-and-shared-resources) and
size its [build trees](#build-trees). The hub uses the reports, fleet policy and
[ticket pins](#machine-and-provider-pins) to choose which machines and providers
take work. The daemon starts a [headless worker](#headless-workers) for each
reservation.

The [fleet](#the-fleet) shares tickets, check results and plan usage through the
hub. Build outputs stay on the machine that produced them. `ignite.toml`
declares each provider's executable, arguments and models, plus machines'
operating systems, check families and fixed resources. These definitions change
through a reviewed landing. Operators edit policy in Fleet.

### Fleet settings

The dashboard's Fleet page at `/fleet` shows registered machines and their
state, tree root, tree space and ceiling, recent work, build slots, and
capacity. Capacity includes worker count and room for more, admitted and free
cores, cores busy outside Ignite, memory, free disk space, the largest measured
build tree, and the longest wait for cores. The page shows the latest reason the
hub gave when it could offer no ticket. Reports older than 60 seconds are marked
stale with their sample age. The provider section shows enabled shares as
percentages, current worker counts, recent usage and reset times, holds and
eligible alternatives, and machine CLI probe results when reported.

On the private dashboard through Tailscale, the operator, incident commander or
justiciar can edit policy. The public dashboard shows the saved settings.
`ignite fleet` prints the fleet view, including the last 20 settings changes.
Its edit commands are:

- `ignite fleet machine <name> --state active|checks-only|off [--for-hours <n>|--indefinitely]`
  changes the machine's state. A `checks-only` or `off` state with an end time
  ends by itself: hub upkeep sets the machine back to `active` and records the
  change as `ignite upkeep: state ended`. A session that sets one of those
  states gets an end four hours later unless it passes `--for-hours` or
  `--indefinitely`. The operator's own edits, and the dashboard's, last until
  changed. The end exists because a temporary state otherwise outlives its
  reason: on 2026-11-26 a justiciar set cygnus to `checks-only`, and the ticket
  that was to set it back waited on Windows catching up, which could not happen
  while the machine was `checks-only`. Its cores took no tickets for eight hours
  while tickets waited for build slots on the Macs.
- `ignite fleet machine <name> --part-time on|off` sets whether the machine is
  expected to go offline without a planned shutdown. It defaults to `off`. A
  silent part-time machine has an amber dashboard warning. After 15 minutes the
  hub releases its claims to the queue. Ignite still files a ticket if the
  machine reports a stuck trees drive.
- `ignite fleet machine <name> --trees-root <path> --tree-space-gb <n|auto> --tree-ceiling-gb <n>`
  edits the tree settings. The root is an absolute path. Pass
  `--trees-root default` to use `repository.trees`. The sizes are decimal GB and
  the ceiling defaults to 60 GB. Use `auto` for the size of a dedicated volume,
  after the daemon reports it. Use a number when the volume is shared. The tree
  space divided by the ceiling gives the number of build slots, rounded down to
  a minimum of one.
- `ignite fleet machine <name> --speed <n|measured>` sets the machine's speed
  relative to the fastest machine (1.0) in place of the hub's measurement, or
  goes back to the measurement. Dispatch uses it to send work that holds
  `master` back to the fastest machine.
- `ignite fleet cloud [--on|--off] [--max-sessions <n>] [--codex-sessions <n>]`
  edits the cloud policy: whether Claude cloud sessions start, the most Claude
  sessions open at once (0 to 100), and how many Codex Cloud sessions dispatch
  keeps open (0 to 100, independent of `--on`/`--off` and `--max-sessions`).
  `ignite fleet` shows the policy, the open sessions, the latest refusal and the
  misroute rate.
- `ignite fleet pool [--general <n>]` sets the General pool's weight, from 0 to
  100,000, keeping the source weights, and with no flag prints the current
  weight. The settings log records the change as
  `general pool weight <old> -> <new>`.
- `ignite fleet provider <name> [--on|--off] [--share <n>] [--stop-percent <n>] [--five-hour-stop-percent <n>] [--pace on|off] [--fallback true|false]`
  edits provider policy. A share is a weight from 0 to 1,000. A share of zero
  keeps the provider out of the mix: it takes only tickets whose `provider:`
  label names it, which routes chosen tickets (a model trial's arm, say) to a
  provider without giving it other work. `--off` refuses every ticket. The hub
  holds new work for a provider when one of its plan windows reaches that
  window's stop percentage, from 1 to 100. `--stop-percent` sets it for the
  weekly windows and `--five-hour-stop-percent` for the 5-hour window, which
  uses the weekly percentage until it is set. Reaching the 5-hour limit costs a
  few hours at most and a weekly one can cost days, so the 5-hour percentage
  only needs to leave room for the work already running when the hold starts.
  `--pace on` also spreads each weekly window over its week, which starts seven
  days before the window resets. The pace line rises evenly from 0 at that start
  to the stop percentage at the reset, and the provider is held while its use is
  more than 3 points above the line (and always at the stop percentage). The
  hold says why and until when, such as
  `31% used, 28% allowed by now, opens at Fri Jan 1 4:30 PM Pacific`. The 5-hour
  and monthly windows are never paced, nor is a sample without a reset time
  still to come, and `--ignore-usage-threshold true` switches pacing off too.
  Sessions already running can carry an account past the line; the hold then
  lasts until the line catches up. `--fallback true` makes the provider take
  work only when no other provider can take the ticket on the asking machine,
  such as when every plan provider is on a usage hold (see
  [Usage and failover](#usage-and-failover)).

An **active** machine takes tickets and verifies tips. A **checks only** machine
verifies tips and can take one regression or justiciar ticket at a time when no
active machine heard from in the last 30 minutes matches its operating system
requirement, pins and provider eligibility. The hub checks probe state, tier and
model holds from fresh reports, or checks advertised provider names and holds
when it has no fresh report. A compatible active machine takes precedence even
while busy. An **off** machine starts no new tickets, tip checks or idle jobs.
Running workers and commands can finish. Its daemon still sends heartbeats and
updates itself.

`ignite pool pause` and `ignite pool resume` set the local machine to checks
only and active, respectively. The same commands with `--all` stop or resume
hand-offs across the fleet independently of machine state.
`ignite pool pause --all --except-holding-master` still hands off the tickets
that hold `master` back (regressions and justiciar tickets), one at a time per
machine, so a pause does not stop the work that would end it. Global resume
clears either pause and leaves an emergency in force (see
[The emergency pause](#the-emergency-pause)).

The hub's limit on build tickets, one per three shared cores, applies only at
hand-off, so a machine can still come to hold more: through a dispatch bug, a
limit lowered by hand, or lost cores. Each heartbeat reply with a sample says
how many build tickets the machine holds and its limit, and `ignite pool list`
and `ignite status` show it as `held N of limit M build tickets`. A machine that
has held more than twice its limit for 5 minutes sheds down to the limit by
itself. `ignite pool shed [--machine <name>] [--to <n>]`, for the operator,
incident commanders and justiciars, sheds at once: on this machine, or on the
named one at its next heartbeat. Shedding takes back the newest claims first and
keeps tickets that are landing or hold master back. A P1 ticket that its session
has held for an hour or more is also kept when the machine sheds by itself, and
when upkeep sheds for a waiting ticket below P0 that is not a justiciar, an
incident or the ticket of the emergency in force: taking it back would lose more
work and context than the slot is worth. `ignite pool shed` is a person's own
order, so it takes such a ticket like any other. Upkeep also orders a shed when
a ticket that holds `master` back, or a nightly audit that is running out of
time, finds no build slot (see
[Light and heavy tickets](#light-and-heavy-tickets)). That shed takes back no P0
ticket, unless the waiting ticket is a justiciar, an incident or the ticket of
the emergency in force, and never one that holds `master` back. A P0 ticket that
only ranks first in the epic with the highest weight may use the slot kept while
`master` is held back, but upkeep sheds nothing for it: it waits for a slot to
free. On December 24, 2026, a ticket that coordinated other tickets took back
both landing fixes being worked, both P0, after it had waited 16 minutes for a
slot. The daemon stops the work, saves the tree on the remote, and releases the
ticket with a comment that says who shed it and why. For a CLI worker, the
daemon ends its turn and frees its slot. A desktop session can keep working in
any other tree it holds. The worker never has to cooperate, and a shed release
does not count against the ticket. Each shed appears in the fleet's recent
changes.

`ignite pool stop <ticket | session> -m <reason> [--discard] [--park]` ends one
worker without its help. The same people may give it, and so may a person's
session, such as a desktop-app or terminal session the operator is talking to,
which gives it when the operator asks; a worker session (`cli-` or `cloud-`)
never may. Use it for a worker that started on the wrong model, for example, or
one whose provider is out of quota, where `ignite tell` would rely on the worker
to comply. It takes back one ticket as a shed would, and interrupts a CLI
worker's `ignite wait`. Pass a ticket ID when a desktop session holds several
tickets. When the tree is on another machine, the hub keeps the order for that
machine and its next heartbeat reply carries it. `--discard` releases the
selected tree without saving its work, and `--park` first sets the ticket's
allocation to zero so that the pool does not hand it straight back out. A stop
is refused while the worker is landing, releasing or closing its ticket, is not
counted against the ticket, and appears in the fleet's recent changes. A cloud
session sends no heartbeat, so the hub stores no order for it. It revokes the
session's tokens, so that its later calls to the hub fail and its landing is
refused, and releases the claim itself, naming the saved-work ref when the
session pushed work and the stop does not discard it. It closes the ticket
instead when the session's commit already reached `staging`.

The hub stores versioned settings and an audit log. Each change records the
actor, time, summary and resulting policy. A new database seeds the machines and
providers named in `ignite.toml` with the standard defaults: active machines
with the default tree settings, and providers with the switch on, zero share and
a 99% stop percentage. Zero share means a provider takes no unpinned work until
an operator gives it a share, so a provider added to `ignite.toml` never starts
workers by itself unless a ticket's `provider:` label names it. Missing entries
use the same defaults. Saved settings persist across upgrades.

`GET /fleet` under the project API returns the view also available through
`ignite fleet --json`. `PUT /fleet` requires a machine token with an actor or an
authenticated private dashboard request with the `X-Ignite-Dashboard` header.
The request carries the settings and the version the operator read. On HTTP 409,
the CLI reapplies its edit to the returned version and retries once. The
dashboard reloads with a notice instead. Each heartbeat reply carries the
settings version, the machine's state and cap, the platforms whose registered
machines are all off, and the provider holds. The daemon saves the notice across
restarts and hub outages.

### Planned shutdowns

Before `ignite shutdown`, rebooting a machine (cygnus into Windows, say) killed
every worker's turn and running command on it, and its tickets stayed held until
it came back. A planned shutdown hands the work over first. If a machine often
goes offline without a planned shutdown, set `--part-time on` in
[Fleet settings](#fleet-settings). Its claims return to the queue after 15
minutes of silence.

- `ignite shutdown --in 5m` plans the shutdown after a duration such as `90s`,
  `5m`, `2h` or `1h30m`. `ignite shutdown --at "monday 7pm"` plans it for a
  local time: `7pm`, `19:00`, `tomorrow 9:30am`, `2026-12-14 19:00` or an RFC
  3339 time. A time of day alone is the next time the clock shows it. `--cancel`
  withdraws the plan and gives the machine back the state it had.
  `--machine <name>` names another machine; the default is this one. With no
  flag, the command prints the plan in local time. A pool worker (a `cli-`
  session) is refused when it tries to change a plan, since only a person
  reboots a machine.
- The deadline is stored as `shutdown` in the machine's fleet setting, so every
  machine and the dashboard see it. 60 minutes before the deadline, hub upkeep
  sets the machine `off`, remembering its earlier state, so that it takes no new
  ticket, tip round or idle job. A deadline nearer than that drains the machine
  at once.
- 15 minutes before the deadline, the daemon sends an `ignite tell` to each
  session that holds a ticket on the machine, asking it to land the ticket or
  release it. It tells each ticket once, and keeps what it has done in its local
  database, so a daemon restart does not repeat it.
- At the deadline, the daemon stops each session still holding a ticket on the
  machine, as `ignite pool stop` does. That includes a person's own desktop
  sessions. The work is saved, and the ticket is open for other machines with
  the cause `stopped`, which the hub does not count against the ticket. A
  session that is landing, releasing or closing is left to finish. Once the
  machine holds no ticket, the daemon posts one "Ready to reboot" notification.
  Ignite never reboots the machine itself.
- Each heartbeat carries `booted_at`. The first heartbeat after a boot later
  than the start of the drain ends the shutdown and restores the state the
  machine had before it. Until then, the shutdown stays in effect unless
  withdrawn with `ignite shutdown --cancel`.
- While the machine is `off` and silent, as when it has booted into another
  operating system, it is not reported as silent, and tip verification defers
  its platforms, because its state is `off`.

### Derived capacity

The daemon derives these values at startup. `P` is the number of physical cores
and `L` the number of logical cores. Round to the nearest integer with halves
rounding up.

| Value                               | Formula                   | jarvis (18/18) | multivac (10/10) | cygnus (12/20) |
| ----------------------------------- | ------------------------- | -------------- | ---------------- | -------------- |
| Express reserve and landing trees   | round(P / 6), from 2 to 4 | 3              | 2                | 2              |
| Default cores reserved for tip work | round(P / 3), from 2 to 6 | 6              | 3                | 4              |
| `tip` class floor                   | 2                         | 2              | 2                | 2              |
| `batch` class floor                 | round(P / 3), at least 2  | 6              | 3                | 4              |
| Ordinary worker ceiling             | 2 × L                     | 36             | 20               | 40             |
| Scheduled cores                     | P + (L − P) / 2, down     | 18             | 10               | 16             |

The scheduler hands out the scheduled cores: a second hardware thread on a core
adds much less than a core of compiler throughput, so each thread beyond the
physical cores counts as half a core. The cores it shares among commands are the
scheduled cores less the express and tip reserves (8 on cygnus, whose
`ignite.toml` entry reserves 6 tip cores), and a machine holds one build ticket
for each 2.2 shared cores. Counting all 20 of cygnus's threads, it held 5 build
tickets, sat at 100% CPU and swapping, and its builds took 1.5 to 1.9 times as
long as jarvis's while both Macs had free build slots.

A shared resource configured with `per_core` multiplies the logical core count
by that value and rounds down, with a minimum of one. Ticket trees are created
on demand, up to the worker ceiling plus four. The daemon keeps the two most
recently used free trees and can retire the rest after 24 hours free. See
[Build trees](#build-trees) for build slots and reclamation.

For ordinary tickets, worker room is the smallest of three limits:

- Three starts per request cycle.
- The worker ceiling less running workers and pending starts.
- The number of whole worker footprints that fit in current free memory after
  reserving 1,024 MB, less pending starts. If the machine cannot report
  available memory, the other limits apply. A footprint is the median peak of
  the last 20 measured worker turns on the machine, with a 2,000 MB default.

The worker ceiling is zero while the volume that holds the Ignite home has less
than 5 GiB available, even when the build trees are on another volume with room,
because every command and landing writes its records there. `ignite doctor`
reports the shortage as `state disk`.

Worker room is zero under memory pressure. The daemon uses that condition when
free memory falls below 1,024 MB or swap grows by at least 256 MB within a
minute. A regression or justiciar ticket can bypass ordinary worker room while
memory pressure is clear. The daemon checks again before starting a reservation
and gives it back if pressure has developed. The hub also checks expected CPU
use, disk growth and queue pressure. See
[Light and heavy tickets](#light-and-heavy-tickets).

The `capacity` line in `ignite status` shows the core reserves and floors,
landing tree count, total and free build slots, and worker room and ceiling. The
`fleet` line shows the machine's last reported state. `ignite doctor` shows the
build slots and the tree ceiling and reports when the tree volume has too little
free space to start a build.

### The provider mix

A provider is a configured coding-agent CLI such as `claude` or `codex`. Each
provider offers the tiers in its `[pool.models.<provider>]` table. A ticket
without a tier uses the provider's `light` model, or its `sonnet` model in a
table without `light`, or the model used for its health probe.

The hub chooses a provider for each reservation. It considers providers that are
on with a positive share, have passed their CLI probe and are available on the
requesting machine, offer the ticket's model tier, and satisfy the ticket's
provider pin and current usage holds. It counts live reservations and claimed
tickets across the fleet.

1. Among eligible providers, choose the fewest tickets per unit of share. Break
   ties by larger share, then provider name.
2. If none are eligible, skip the ticket on this machine and report why.

A share edit applies to the next reservation. A reservation and its claim keep
the chosen provider, and a lane successor stays with the session that finished
the previous ticket if its provider remains eligible. Older daemons that offer
particular idle workers can still receive reservations when their providers are
on with a positive share and clear of applicable usage holds.

### Reserving a provider for a label

`ignite fleet provider <name> --reserve-for <label>` reserves a provider: it
then takes only tickets that have the label or inherit it from an ancestor.
`--reserve-for none` ends the reservation. `ignite fleet` and the Fleet page
show it, and an older client that writes the fleet settings leaves it in place.

A reservation excludes the provider from every other ticket, in the mix, in
cloud launches, including manual ones, as a fallback provider, and when the
ticket would go back to the session that held it. It does not stop work that the
provider already holds. It is stronger than a ticket's `provider:` label: such a
ticket waits, and `ignite ticket show` says, for example, "claude-b is reserved
for sprint:proven". The release train's bypass of inherited pins leaves it in
place.

A regression gets the reservation labels that its culprit has or inherits, both
when it is filed with a culprit and when a later search finds one, so that the
reserved provider can take the repair. Other providers can take it too.

### Usage and failover

Every machine uses one shared plan per provider. The hub keeps the newest sample
of each provider's plan windows. A window at or above the provider's stop
percentage holds new work until the window resets or a newer sample falls below
the threshold. A model-family window holds only that family's models. A turn
that ends at the plan limit records 100% usage for its provider. The daemon uses
a future reset from the turn or the last stored sample for that window. If
neither supplies one, it sets the reset one hour ahead. For providers that
report no utilization, a plan-limit end is the source of usage holds.

A hold can stop all the workers that would report an early reset, and a cloud
session reports no usage at all. So while a plan window holds a provider, or
while a Claude account has cloud sessions open, the cloud launcher's daemon
checks the shared plan. For `codex` it reads account usage every minute. For
`agy` it runs the CLI's `/usage` command every minute, which starts no turn, and
one reading covers every provider that shares the executable. Both are read even
when nothing holds them, unless the provider is off, and a reading of 100% is
left out so that it can't replace a recorded limit. For `claude`, and for each
provider of its dialect with an `env` of its own, it runs a one-word probe every
5 minutes on Haiku if configured, otherwise on the usual probe model. It
publishes the windows Claude reports even when the plan refuses the probe. The
quota check never starts a CLI hold or files a ticket. All three checks date
readings from the start of the request so a newer worker reading wins. A lower
reading can end the hold even if the reset time stays the same. These checks
skip monthly budgets and `claude-api`.

Other eligible providers divide the work while a provider is held. A provider
with zero share never takes unpinned work, even when every other provider is
held. When the hold ends, the provider returns to the mix at its configured
share.

A **fallback** provider takes work only when no provider without the flag can
take the ticket on the asking machine: every one is held, off, lacks the tier or
has no CLI there. Set the flag with
`ignite fleet provider <name> --fallback true` or the Fleet page's "Fallback"
checkbox. Fallback providers still need a positive share, which weighs them
against each other. A ticket pinned to a fallback provider goes to it as usual.
The flag suits a provider billed per token, such as a second `[pool.cli.<name>]`
entry whose program runs the Claude CLI with an API key: it covers the time
while the plans are held and stays idle while they have room. A lane successor
stays with its session's provider while that provider is eligible, so a fallback
session can finish its lane after the plans recover.

A provider billed per token can instead have a **monthly budget** in dollars
(`ignite fleet provider <name> --monthly-dollars 200`, or the Fleet page's
"Monthly budget" field; zero removes it). The hub adds up the `cost_usd` that
each of the provider's CLI turns reported since midnight UTC on the first of the
month, and shows the total as a "Monthly budget" usage window, such as 71% with
"$142.10 of $200". The window holds the provider's new work at 100% of the
budget, even when the provider continues past its usage threshold, and resets on
the first of the next month. Such a provider takes an ordinary share of the mix
while it has budget left, so credits that expire each month are spent through
the month instead of only while the plans are held. The cost is the CLI's own
estimate at list prices, not the bill, and turns already running when the hold
starts still finish, so the month can end a little past the budget.

### Check families in dispatch

The hub reads check manifests from the latest locally fetched staging commit. It
refreshes the dispatch declarations without restarting when manifest changes
land. Until staging has been fetched, it uses the locally fetched verified
branch. A read or parse failure leaves the previous declarations in use.

For ordinary work, a file named in the ticket body or acceptance makes a
regression check family required when it matches a path in the family's
`inputs`, `package_inputs` or `digest_inputs`. Cargo dependency patterns, build
product inputs and paths discovered while running checks are resolved by the
landing gate. A regression ticket requires the families of its recorded failing
checks. A ticket's explicit `needs_os` still constrains dispatch independently
and limits path-based requirements to families that run on that system. Dispatch
infers no `needs_os` from a ticket's files: a landing gate runs each family the
landing machine's system lists and needs no result from another system, so a
ticket that names a digest-gated file, such as a client profile, goes to any
machine that runs its families. A ticket with no `needs_os` that is pinned to a
machine (`machine:<name>`) is limited the same way by the pinned machine's
system, and tip verification runs the other families after it lands. Until
2026-12-04 such a ticket required them too, so cygnus, the Linux machine, sat
idle for hours while three tickets pinned to it waited: each named the frame
calibration or the desktop app's launcher, inputs of families that run only on
macOS and Windows, and no machine could take them. A pinned ticket other than a
regression also drops any family its machine does not report, because no other
machine may take it. Until 2026-12-04 it did not, and TZ4VD, which adds
multivac's calibration to the count gate, waited 196 hours: it names
`count-gate.toml`, an input of the `counts` family, which a machine reports only
once it is calibrated. A regression ticket keeps every family it requires,
because its fix must pass the checks that failed.

For each required family, the machine must support one of its declared platforms
and include the family in its latest reported list. An empty list means every
family supported on that machine's operating system. The hub applies the same
eligibility when comparing placement candidates, offering a lane successor and
deciding whether an active machine takes precedence over a checks-only machine
for a master blocker.

### Placement

Daemons pull work when they can start workers. Alongside their regular
heartbeats, they report capacity once a minute. The report includes scheduler
and memory state, disk space and budget, the build outputs each free or leased
ticket tree holds, and provider probes, tiers and models. Placement uses peer
reports at most 60 seconds old. The Fleet API uses the same window. When
available, the hub uses current scheduler and build information from the
requesting machine's request. The hub keeps machine snapshots for 14 days.

The hub estimates how soon each eligible active machine can finish the ticket's
work. The estimate is the wait for cores, plus 1,000 CPU-seconds per missing
output divided by the machine's free cores (a minimum divisor of one), plus 650
seconds for the ticket's own builds, tests and landing gate. The last two terms
are divided by the machine's measured speed (see "Work that holds master back
goes to the fastest machine"), so a machine with speed 0.16 counts about 4,060
seconds of work where the fastest counts 650. An output is present if a free or
leased tree can donate it. The 650 seconds is the median wall time that one
ticket spent in builds, tests and its landing gate on the fastest machine over
the seven days to 2026-11-28; the slowest machine took 5,923. Before speed was
counted, product tickets whose landing gate ran on that machine waited a median
of 109 minutes from the first gate to landing, against 16 to 19 minutes on the
others. The cold-build estimate comes from measurements of 947 to 1,390
CPU-seconds per output, compared with about 6 seconds after copying a donor.
Peers need compatible operating systems and check families, an eligible
provider, and no memory pressure. A peer that currently has no free worker room
or build handoff stays in the comparison as busy, adding another 650 seconds
divided by its speed to account for waiting for an active ticket to finish.
Equal-speed or near-equal peers therefore take work immediately instead of
waiting on a busy peer, while a machine less than half as fast still defers to a
busy faster peer rather than trapping cross-platform tickets in multi-hour
builds and landing loops.

The requesting machine can take the ticket when no peer can take it, or when the
best peer saves at most 30 seconds. For equal estimates, the machine with the
larger fraction of admitted cores free wins, then the first machine by name.
When placement defers a ticket, the hub tries the next one in order. After 60
seconds from the first deferral (or 30 minutes when the preferred peer is more
than twice as fast as the requesting machine), any eligible machine can take it.
The wait clears when the ticket is reserved, claimed or leaves the open queue.
Regressions, justiciar tickets, tickets with a machine pin, and lane
continuations to the same session skip this comparison (work that holds `master`
back uses the fastest-machine check instead, where a machine less than half as
fast also waits up to 10 minutes for a busy faster peer).

#### A landing on a much slower machine moves before its gate

Placement acts only when a ticket is handed out, so a ticket that reached a slow
machine anyway (claimed before a faster machine had room, after the 30-minute
patience, or released and claimed again there) kept its whole landing there. On
2026-12-01 three finished product tickets were in landing gates on cygnus, which
runs builds and checks at about 0.13 of jarvis's speed: one gate had run for
more than five hours, and one of its checks for two and a half, while jarvis and
multivac had workers free. Over the seven days before, 22 product tickets had
gated on cygnus, and for 21 of them a Mac had worker room and a free build slot
when the first gate started.

So before each pass that runs the gate (not an express pass), `ignite land` from
a pool worker (a `cli-` session) asks the hub, with `POST /landing/move`,
whether another machine can take the landing now. The hub names the fastest
machine that is at least twice as fast as the asker by measured speed, is
active, reported in the last minute without memory pressure, has worker room and
a free build slot, offers a provider for the ticket's tier, runs the operating
system the ticket needs, and runs every check family that the files the rebased
branch changes require. A ticket with a provider pin, a `lane:` ticket, and any
landing during a landings-only freeze stay where they are. A machine pin does
not keep a landing: the pin says where the ticket's work has to run, and a
worker that has reached its landing has finished that work.

When the hub names a machine, it records `landing_moved_from` in the ticket's
metadata and comments on the ticket. The landing stops before it builds or gates
anything, and its `moved` and `next` lines tell the worker to run
`ignite release`. A release from the machine the landing moved away from is not
counted against the ticket and leaves the saved branch marked as a landing
retry, which dispatch offers as finished work ahead of new work (see
[What the daemon hands off, and when](#what-the-daemon-hands-off-and-when)), so
the faster machine with room takes it at its next request. The faster machine
gates the change in full, as for any landing that starts there, so nothing is
excused. A hub that cannot be reached keeps the landing where it is, and a
session outside the pool is never moved.

When the landing stays, the reply says why, and `ignite land` prints it as a
`stays here` step and writes it to the verb's log. The reason is `stays` for a
landing that may not move at all, such as one pinned to its machine. Otherwise
it is `passed_over`, which names each other machine with the first condition it
failed, such as "has no free build slot". A failed ask is printed the same way.
On 2026-12-01 a landing gated for 25 minutes on a machine at 0.11 of jarvis's
speed while jarvis was idle, and the hub's empty reply left no way to tell why.

### Tip verification and machines that are off

A tip round defers outstanding checks that must pass separately on a platform
when each of its registered machines is off or has not been heard from for 30
minutes, or when it has an online checks-only machine and no online active
machine. A machine counts as online for this policy if the hub heard from it in
the last 30 minutes. A machine whose daemon or storage hangs stops sending
heartbeats without anyone turning it off, so after 30 minutes `master` stops
waiting for it, and its platform returns with its next heartbeat. Upkeep also
files a P0 ticket labelled `needs:person`, which the dashboard shows as an
attention card, for each machine that is not off and has been silent for 30
minutes. A machine silent for more than a day is taken to be retired and gets no
ticket. An online active machine on the same platform keeps its native checks in
the promotion gate. Checks-only machines can still run portable checks before
promotion.

A check family can defer just its results on named platforms, even while those
platforms have active verifiers. For example, with
`platforms = ["macos", "windows"]` and `defer_platforms = ["windows"]`, the
family participates in the macOS gate and verifies Windows after promotion.
Every entry in `defer_platforms` must appear in the family's `platforms` list.

After the other required checks pass, the hub records the gap before `master`
moves. `ignite status` and the dashboard's first line name the first tip with
deferred checks, even if more tips advance before the platform catches up.

An available verifier catches up at the promoted tip, including when `master`
already points to it. A failure files a regression whose culprit search starts
at the last commit before the first deferral, unless the check has a pass at
`master` on that platform, read through `master`'s kept listing: then the search
starts at `master`. A gap closes only when one round passes every check of the
platform, so it can stay open for a day while the platform verifies every tip,
and without this rule each failure then blamed hundreds of landings and could
never be reverted. Once the platform verifies the tip, the warning clears. The
hub skips filing wait tickets for off machines and closes existing tickets about
waiting for them.

## The fleet simulator

`ignite-sim` (the `ignite_sim` crate) replays a window of the hub's history
under other policies, to answer "what would have happened if" before a setting
changes. It reads a snapshot, a SQLite file that `ignite-sim extract` writes
from the hub database, and a scenario, a TOML file of knobs whose defaults are
today's policy (`ignite/sim/baseline.toml` writes them out with the
`ignite.toml` setting each mirrors). Each part of the model (machines and cores,
build trees, workers, gates, tip rounds, defects and upkeep) lists its
assumptions in its module's `//!` header.

- `ignite-sim run <scenario>...` runs each scenario for `[sim] seeds` seeds
  (`--seed N` runs one, `--seeds N` runs N) and prints each figure's spread and
  the paired differences from the first scenario. `--set key=value` overrides a
  knob, `--json` prints JSON, and `--explain builds` or `--explain defects`
  prints what those parts built from the snapshot.
- `ignite-sim sweep <sweep file>` runs every point of a grid of knob values.
- `ignite-sim ablate <scenario> --families` reruns the scenario with each check
  family deleted in turn, and `--checks <glob>` with each matching check: the
  rise in escaped defects is what that family or check is worth.
- `ignite-sim validate <scenario>` replays the window with the tickets that
  really arrived and prints each simulated figure beside the recorded one with
  its tolerance, and how often the simulated gates and tip rounds spent the
  recorded CPU. `ignite/sim/validation/held-out.toml` replays 2026-12-08 00:00
  to 2026-12-10 12:00 PT with the settings that changed during the snapshot's
  window (the freeze off and on again, shared tip builds), each from the first
  hub record made by a release that contained the change.
- `--fast`, accepted by `run`, `sweep`, `ablate` and `validate`, models each
  family's checks as at most eight cost buckets instead of one by one: the
  two-week snapshot to 2026-12-10 has 286,350 checks, which become 648 units.
  Use it for sweeps and quick looks:
  `validate ignite/sim/validation/held-out.toml --fast --seed 0` replays the
  whole window in about 12 seconds of wall time (release build, on jarvis,
  2026-12-12), where one seed without it takes about 20 minutes. Per-check mode
  stays the default, and `ablate --checks` refuses `--fast`. The module header
  of `ignite_sim::snapshot::buckets` lists what it simplifies.

Without `--snapshot`, a verb reads the newest file in `$IGNITE_HOME/sim/`.
`--jobs N` runs N simulations at once, one thread each. A run goes through the
batch class, because one seed without `--fast` takes about 20 minutes and one
with it about 12 seconds:
`ignite run --class batch -- cargo run --release -p ignite_sim -- <args>`. Runs
are deterministic: the same snapshot, scenario and seed give the same report,
whatever `--jobs` is.

### What the simulator is for, and its limits

The simulator is a tool for reasoning about how Ignite's policies trade off, not
a reproduction of history. A scenario's figures are worth trusting when they are
of the same order as the recorded ones and move the way the mechanism says when
a knob changes. Compare scenarios with each other on the same snapshot and
seeds, rather than reading one scenario's figures as a forecast.

- Under `--fast`, a check's selection, cache and failure are modelled per
  bucket, so per-check figures mean little in that mode.
- Nothing is calibrated against held-out days. The tolerances that `validate`
  prints were set when exact replay was the goal; read a figure within a factor
  of two of the recorded one as plausible.
- The per-landing gate comparison is weak: the snapshot holds each landing's
  total CPU but not which checks its gate ran. The tip-round comparison pairs
  rounds in order on each machine, so a machine that gets fewer simulated rounds
  than it really ran counts every missing round as a miss.
- Rebase conflicts replay as recorded: no scenario changes whether a rebase
  conflicts.
- Provider limits and commands that agents run outside Ignite are not modelled,
  except as the recorded load from outside Ignite on each machine.
- Starting a ticket before the tickets it depends on have landed is not a knob.
  Ignite hands out a ticket only when every ticket it depends on has closed.

## Records and metrics

Ignite improves the workflow from what it records, so the record of every
command is part of the design, not an afterthought.

The supervisor writes one **record** per command, and the daemon sends records
to the hub as they are made:

```json
{"machine": "m-7f3a", "ticket": "TQ44S.9.48", "session": "local_c8470108",
 "tree": "tree-07", "verb": "test", "class": "agent", "family": "b3d-test",
 "queued_s": 4.1, "wall_s": 58.2, "cpu_s": 301.0, "instructions": 1.21e12,
 "peak_mb": 2210, "outcome": "fail", "commit": "8c1f2ab", "ignite": "d97ed0e"}
```

- Check outcomes and per-crate compile costs are records too, keyed to the
  command that produced them.
- A check command of a landing that fails has the outcome `fail`, as one of a
  tip round does, and so does a landing's build that fails. A command that hung,
  was ended by a signal, or ended because the landing was stopped or the disk
  was full has no outcome.
- A landing that ends without landing leaves one more record, with the verb
  `land-refusal`, the class `land` and no outcome or time. Its family is the
  reason: `failed-checks`, `broken-base` (every failed check fails without the
  change too), `conflict`, `moved-tip`, `stopped`, `cut-off`, `emergency`,
  `unreachable` or `other`. Its `refusal` names up to ten failed checks
  (`checks`) and which of them also fail at the base (`fails_at_base`). A build
  that failed is listed by its product. That of a `conflict` names up to ten of
  the files the rebase conflicted in (`conflicts`). That of an `unreachable`
  landing says what it was doing when no answer came (`stage`), with the hub's
  route and the last error when a request to the hub failed. A landing whose
  process died is reported as `cut-off` by the ticket's next landing on the same
  machine, so one with no later landing there leaves no record.
- The hub's `metrics` table records gate timing under the source `gate-timing`.
  Each row's JSON `data` gives the ticket, verb (`check` or `land`), phase, end
  time (`at`) and duration (`wall_s`). Every completed main gate, including a
  retry, has an outcome and the phase `gate`. The stages of at least one second
  have their own phases, such as `listing` and `planning`. Comparison checks at
  the landing's base have the phase `baseline`. A landing by verdict's checks on
  its replayed commit have the phase `replay`, switched-off checks the ticket
  holds have `held`, and a check run alone before the gate has `recheck`. These
  intervals overlap child commands and waits, so use their interval union to
  measure coverage.
- The `verb-timing` source records when a ticket's `land`, `check`, `test`,
  `run` or `sync` handle started and finished, even when a stop leaves no gate
  summary. The JSON includes `handle`, `session`, `ticket`, `started`, `at`,
  `wall_s` and whether a stop was requested. To measure time between commands,
  take the union of these intervals with the gate and command intervals before
  subtracting them from elapsed landing time.
- The hub's `landing_recoveries` view gives one row per reported revert,
  including earlier reverts of a ticket that has since landed again. Measure the
  first arrival on `staging` using the first `landed_at` change in `history`.
  For recovery, measure from `reverted_at` to `claimed_at` for the wait for a
  worker, then from the first claim to `finished_at` for the rest of the
  recovery, including any releases and retries. When there is no first claim,
  the wait ends at `finished_at` or is still open. The `outcome` is `landed`,
  `closed` if the ticket closed without landing, `superseded` if a newer revert
  ended the recovery, or null while it is open. The view reads the ticket
  history, including records made before the view was added.
- The hub's `landing_freeze_retries` view measures the unclaimed interval after
  each release that saved a landing refused by a freeze. `finished_at` and
  `next_status` describe the first transition out of `open` and are empty while
  the ticket is still waiting. The interval includes the time dispatch takes to
  find a worker after a freeze lifts or an allowance takes effect.
- These records replace the run log, the log of CPU leases, Enact's lock log and
  the CPU sampler as sources for `just efficiency`.
- The model's tokens and dollars still come from each provider's session
  transcripts, which the efficiency dashboard reads. Each daemon runs that
  ingest for its own machine and posts the new rows to the hub, so the hub's
  store covers every machine with no manual export. The ingest and export run in
  the `batch` class, because the scheduler stops `idle` work whenever other work
  waits. The export goes in parts of about 4 MB, each with its own header,
  because a machine's first export holds its whole history (426 MB on jarvis),
  more than the hub reads in one request.
- Each round also runs the dashboard's `spend` command and posts what it writes
  under the source `spend`: one line per session window that worked a ticket,
  holding that window's time and dollar segments in order. The hub keeps the
  latest post of each window in `ticket_spend`, and a ticket's page draws them
  in its efficiency section, rolling an epic's subtree up into one band per
  ticket. A segment may name a command, which only the private listener shows.
- On the hub's own machine, each round also runs the dashboard's fleet report
  and posts it as one row under the source `fleet`. Only that machine runs it,
  because only its efficiency store imports every machine's rows. The
  dashboard's Efficiency page at `/efficiency` draws the latest report: a card
  for each fleet metric (the CPU and token price indexes, CPU and dollars per
  delivered landing, and repairs per 100 landings), and at
  `/efficiency/<metric>` a chart of that metric's daily trend. A report more
  than two days old is marked stale.

The measures under [What Ignite must achieve](#what-ignite-must-achieve) are
named series in that store, each by machine, provider and ticket label. Three
more exist to keep the gate honest:

- **Escapes**: regression tickets per 100 landings.
- **Cache hits**: the share of checks answered from the result cache, at the
  gate and at the tip.
- **Gate cost**: each landing's instructions and seconds, with its wait for a
  landing tree apart.

Ignite compares groups of tickets chosen by label, and the days before and after
a change, as the dashboard does. It assigns no ticket to a setting at random.
Settings, model tier included, change only by a commit that a person or a ticket
asked for.

## The ledger

`ignite ledger [--hours <n>]` prints the fleet's accounts over the last `n`
hours (24 by default), which the hub computes from its tickets and the spend
windows machines post (`GET /ledger`). It works on any machine, and `--json`
prints the hub's reply. It has five parts, in this order:

- **mix**: worker-hours, dollars, tickets landed and tickets closed with nothing
  landed, by class of ticket.
- **standalone**: every open ticket with no parent that nobody holds, oldest
  first, with whether it is ready, blocked, pending approval or needs a person,
  its allocation and its machine and provider pins.
- **filers**: for each kind of automatic ticket (its fault category and the
  start of its subject), how many were filed and how many closed with nothing
  landed.
- **costly**: the ten tickets that cost the most, with their worker-hours and
  how often each was released.
- **quality**: landings, repairs per 100 landings, reverts, and what repairs
  cost.

A ticket's class is the first that applies: a **round** when its parent is a
meta-ticket (a copy of a scheduled ticket); a **fault** when it is labelled
`justiciar`, `incident` or `hub`; a **repair** when it is labelled `regression`,
`flaky`, `test-only-regression` or `count-creep`; **epic work** when it has a
parent; otherwise **sustaining**. Epics and meta-tickets have no class. Dollars
and worker-hours count the spend windows that started in the period, as far as
machines have posted them; `just efficiency` has fuller figures.

Dollars also count what cloud sessions cost. A cloud session reports the tokens
of each model request, and the hub prices those made in the period from the file
`[hub] token_prices` names, which `just efficiency` also reads; cache writes are
at the 5-minute price. A session for which a machine has posted a spend window,
from its uploaded transcript, is counted from the window alone. A model with no
price, or a price file the hub cannot read, is named under **mix** and its
requests are left out of the dollars. Worker-hours leave cloud sessions out,
because a session reports only when each request was made. The hub deletes a
session's tokens about eight days after it ends, so a longer period misses the
older ones.

A part whose queries fail prints `unavailable:` and the error, and the others
still print.

`ignite ledger --cloud [--hours <n>]` prints two parts instead. The first,
**cloud**, lists each landing a cloud session made in the period
(`GET /ledger?part=cloud`), with the time it landed in Pacific time, the gate's
wall time, the minutes its builds, its check commands and their waits for cores
took (summed over commands that run side by side), the most disk and memory the
container used (disk counts what files can use, which `df` prints as used plus
available, and not the blocks the volume keeps in reserve), the build packs it
unpacked from the mirror, and the checks that failed in the container but passed
on a fleet machine at the same commit. It ends with the median gate. A cloud
session sends the gate's time, peaks and packs on the `disk-sample` record of
its `land` verb, so a landing from before it sent them prints `not recorded`. A
second part, **refusals**, covers the landings of every machine that ended
without landing in the period. It counts them by reason, then lists the ten
families whose checks refused the most landings and how many of those refusals
were only for checks that also fail at the base.

## Improvement tickets

Improvement tickets are how the workflow gets better without a separate role. A
rule over the records files each one with an estimate of what it would save, and
the hub guarantees them workers. A rule finds the waste that a query can name.
What takes judgement to find is the work of a [patrol](#patrols).

A **rule** is a query that finds a source of waste and names a subject, a cost
and a saving per week. The efficiency dashboard's findings are rules already.
Ignite adds its own:

- `slow-crate`: a crate whose rebuilds cost the most instructions per week,
  counting every rebuild agents actually ran. The ticket asks to split it or cut
  what depends on it.
- `never-caught`: check code that used cores for 30 days at the tip and caught
  nothing. The ticket asks to delete it or replace it with a cheaper test.
- `repeated-command`: a command that tickets of one kind run far more often than
  their cohort.
- `slow-verb`: an `ignite` verb whose own overhead, apart from the work it runs,
  is over a second at the median.
- `rejected-command`: a verb or flag that at least three sessions typed in the
  last week and the `ignite` executable refused, such as `ticket dep list`. The
  executable sends every command line it cannot parse to the hub, which lists
  them on the `finds` page. The cost is an estimated $0.25 a try, for the
  refused request and the workaround after it. The ticket asks to add the
  command or an alias for it.

```text
TM41Q  P2 task  improvement  rule:slow-crate
vellum_session costs 38.2 core-hours a week in rebuilds (2,100 rebuilds,
median 1,100 billion instructions). Estimated saving: 15.3 core-hours a
week if its replay and export code move to crates that fewer changes rebuild.
measure: rebuild count `session-body`, now 1,450 billion
```

Rules for filing:

- The hub evaluates the rules when new records arrive, at most once an hour. It
  files a ticket for a finding with no open ticket for the same rule and
  subject.
- Nothing is filed under a minimum saving. A finding must reach $25, 2
  agent-hours or 10 core-hours a week, in whichever unit its rule measures.
- A rule files nothing for a subject within 30 days of closing a ticket for it.
- When a rule stops producing a finding for a subject, the first evaluation
  without it starts a seven-day wait. If the finding returns, the wait starts
  over the next time it disappears. After seven days, a completed evaluation
  that still finds nothing closes the ticket and names the rule and subject in
  the close reason. Ignite leaves tickets in progress and tickets people have
  edited, commented on or claimed alone. Releasing a ticket from pending
  approval still lets Ignite close it. Only improvements that land get a
  follow-up measurement after seven days.
- A rule measures what the work costs now, never how much a number grew. Code
  that gets larger as features are added files nothing unless agents pay for it
  often enough to clear the minimum.
- A session that has measured a source of waste can file an improvement itself:
  `ignite ticket create --saving agent-hours:12 --labels improvement` files the
  ticket with the session's own estimate of the saving a week, in `dollars`,
  `agent-hours` or `core-hours`. The estimate is recorded under the rule
  `estimate`, and the ticket takes the share like any other improvement. The hub
  adds no comment seven days after it lands, because no rule found the waste and
  so none can measure it again.
- A rule can be listed as report-only. `tier-gap`, which compares model tiers,
  is report-only, because the choice of model stays with people. `efficiency`,
  which turns the efficiency dashboard's findings into tickets, is report-only
  because its findings are fleet-wide totals that a worker can rarely act on.
- `never-caught` never names a check on the protected list in `ignite.toml`: the
  native app startup, Clippy, Pyre, source rules and oracle families. They are
  cheap, and what they guard is too basic to give up for want of a recent
  failure.

Set **Efficiency improvements** on the Pool page to give standalone improvements
their own worker share. Zero parks that source. With the field blank, standalone
improvements share the General pool and remain eligible for the default
preference based on recent hand-offs. Setting a positive source allocation gives
that pool the same concurrent-worker balancing as any other.

The default preference follows these rules.

- Improvement tickets get at least 15% of the last 20 hand-offs to each machine,
  not counting hand-offs of regression tickets or hand-offs whose reservation
  lapsed unclaimed. The hub counts them when it answers a machine's request for
  a ticket.
- The share rises in a straight line to 30% as the backlog grows. The measure is
  the backlog's estimated saving as a fraction of last week's total, taken in
  each of the three units (dollars, agent-hours, core-hours), using the largest.
  At 5% or less the share is 15%, and at 20% or more it is 30%.
- Within the share, the largest saving goes first, taking the three units in
  turn.

```text
backlog  $310 of $8,305 a week (4%), 9 of 1,100 agent-hours (1%),
         200 of 1,800 core-hours (11%)
share    largest is 11%  ->  15% + 15% x (11 - 5) / 15 = 21% of hand-offs
```

Each improvement lands with an entry in `data/efficiency-changes.json`, as the
project already requires of changes made to save time or tokens. Seven days
later the hub comments on the ticket with the rule's measure for the subject
before and after. A ticket about compile cost also records a rebuild count
before and after, which does not depend on load.

## Patrols

A patrol is a scheduled ticket (see [Scheduled tickets](#scheduled-tickets))
whose copies, called rounds, study one kind of recurring workflow problem. The
scheduled ticket defines what each round does. The parent ticket's notes carry
evidence and results to the next round.

The **velocity patrol** fixes the issue with the biggest demonstrated cost to
feature delivery. Measure the time from a worker's first claim to a feature
commit landing on `staging`. Include tickets that directly deliver a feature
even if they are filed as tasks. Time spent on releases, handoffs and retries
after the first claim counts toward the duration. Report the cohort, median and
p90 from ticket history, and investigate long-running feature claims without a
landing.

CI failures and flaky tests can delay a feature directly or consume worker time
on separate repair tickets. Both costs count when choosing what to fix. Report
feature elapsed time and worker time spent on repairs separately so that a retry
and the delay it caused are visible without being counted twice.

Each round fixes one issue and files zero tickets. If a ready, unclaimed ticket
already covers the most urgent issue, record the choice, close the round, then
claim and execute the existing ticket. Leave work in progress with its current
owner and move on to the next actionable issue. If the selected issue has no
ticket, fix it in the round's leased tree and land it through the normal Ignite
workflow.

Use session records and the landing gate's execution and wait times to find the
cause. Preserve validation coverage and check that the change still detects
defects. Use later verification, regressions, reverts and rework to assess
quality after landing. Record the evidence, the fix and its validation in the
parent notes so the next round can check whether it helped.

## Rebuild counts

Rebuild counts are a measuring instrument for compile cost. They borrow the
method of the game's instruction-count benchmarks, a number that does not depend
on the machine's load, and deliberately not their use as a gate.

A **rebuild count** is the instructions the compiler executes to rebuild after
one fixed, scripted edit, in a tree that had built the state before the edit.

```toml
[[rebuild]]
name = "kernel-body"
edit = "append a no-op item to a module of vellum_kernel"
file = "rust/crates/vellum_kernel/src/counters.rs"
append = "\nconst _: () = ();\n"
products = ["clippy", "rust-tests"]

[[rebuild]]
name = "one-card"
edit = "append a no-op item to one card file"
file = "rust/cards/cards_1993/lea/animate_dead.rs"
append = "\nconst _: () = ();\n"
products = ["clippy", "rust-tests"]
```

What a count is for:

- **Proving an optimization.** A ticket that sets out to cut compile cost names
  a rebuild count as its measure. The agent runs `ignite rebuild` before and
  after, and the two numbers are comparable whatever else the machine was doing.
- **Showing the trend.** The daemon measures each count in the `idle` class, in
  a landing tree, when the verified commit has moved by 100 commits. The
  dashboard draws the series. A measurement that fails is tried again after the
  wait every failing idle job gets, whatever the commit, and is reported after
  three failures (see
  [Cores, memory and shared resources](#cores-memory-and-shared-resources)).

What a count is not for:

- A count blocks nothing and files nothing. Compile cost rises whenever cards
  and features are added, so a rule that reacted to a rising count would file a
  ticket for ordinary progress.
- The trigger for an optimization pass is the `slow-crate` rule under
  [Improvement tickets](#improvement-tickets), which ranks crates by what agents
  actually spent rebuilding them in a week. A crate that grows and is seldom
  rebuilt triggers nothing. A crate that many tickets rebuild triggers a ticket
  even if it has not grown.

A measurement records the total instructions and the crates recompiled, with
each crate's own count:

```text
$ ignite rebuild kernel-body
kernel-body  412 billion  14 crates
  vellum_cli            118 billion
  vellum_session         97 billion
  vellum_search          41 billion   (+11 more)
```

## Guidance for agents

Enact's role files, skills and design notes, with `docs/checks.md` and the
`cifix` skill, hold about 800 rules and lessons. Most were written after
something went wrong. Ignite keeps them in less text that is read less often: a
rule lives where it is needed.

- **`ignite prime`**, under 60 lines, is the only text every worker reads. It
  holds the rules that apply to every ticket.
- **A guide topic** holds the rules for one situation. `ignite guide <topic>`
  prints one in under 50 lines, and a command names the topic at the moment it
  applies, so a worker reads it only then.
- **The `/ignite` skill** holds the rules for planning, for sweeping stale
  tickets.
- **`AGENTS.md` and the project's skills** hold the rules that are about Vellum
  and not about Ignite.
- **Ignite itself** does what a rule used to ask of an agent, wherever a program
  can.

```text
$ ignite start TK3FC
ticket   TK3FC  Regression: family_corpora_never_change
tree     /Users/dthurn/vellum/.worktrees/tree-02  at staging 91d07be
guide    ignite guide regression   (read it before you change anything)
```

### What every worker reads

`ignite prime` holds these rules, each in a line or two:

- Nobody answers questions. Decide, act, and record the choice and its reason on
  the ticket.
- The ticket may be days old. Check it against the code as it is. Where they
  disagree, the code and the epic's intent win, and the difference goes on the
  ticket.
- Read the files the ticket names before searching for others, and send reads
  together.
- Make the smallest change that meets the acceptance criteria. Run the focused
  tests, exercise the change by hand, and read the whole diff as a reviewer
  before landing. A check that could not run is not a pass.
- Tests go through public behavior and never depend on the machine's speed.
- Run `ignite test` on the tests that cover the change and on the lint, format
  and source checks of the files it changed, in one call, then `ignite land`,
  which runs the landing gate itself. Do not run `ignite check` first: once
  `staging` moves, `land` runs its passes again. A change to Ignite's own source
  lands alone, and a change that mixes it with other files is split into two
  tickets.
- Ordinary difficulty is the job: failing tests, confusing code, conflicts.
  Never wait for a person, for another ticket, for another machine or for
  verification.
- Start `land`, `check`, `test` and `wait` in the background where the agent's
  tool can, and end the turn: the command's exit wakes the session. Never poll
  with `sleep` or a loop. Where the tool has no background mode, the verb runs
  in the foreground and answers within nine minutes with its result or a handle
  for `ignite wait`.
- Never end a turn on work that nothing will report. Never leave a ticket held
  when stopping for good: release it with its exact state.
- Never work in another session's tree, take over its ticket or change another
  ticket's scope.
- A `changed` line is an instruction about the ticket. Read it before going on.
- The landing note says what changed, what was decided and what a reviewer
  should look at.
- The title shows the state: working, done, stopped unfinished, or waiting on a
  person's answer.

### The guide topics

Each topic is printed by the command that makes it relevant.

- `follow-ups`, when a session creates a ticket while it holds one. File only
  what is essential. A gap in verifying your own ticket is never optional. No
  ticket's acceptance may need time to pass: measure what can be measured now,
  and defer an observation ticket to the day its data will exist. A ticket about
  something people use states its acceptance as what they see when they use the
  shipped build, not as the code to change, which a worker can satisfy exactly
  while the product stays broken.
- `release`, on `ignite release` or when a command fails for a reason outside
  the ticket. Waiting on another ticket, on another machine or on a person, and
  one fault that blocks several tickets.
- `blocked`, on a refused landing and on a landing that went past a
  `known-failing` check. The verdict says whose failure it is: a check that
  passes at the tip is the change's to fix, a `known-failing` check is nobody's
  in this ticket, and a tip that could not be asked is one rerun, then a release
  with a note. Never end a turn holding the ticket.
- `review`, on `ignite start` of a review ticket or one labeled `review:inline`.
  What a review looks for, when to rewrite, what is not a finding, and that the
  reviewer fixes what it finds.
- `reverted`, on `ignite start` of a ticket whose landing a tip round reverted,
  and named by `ignite prime` for a session told that a ticket its own depends
  on was reverted. The reopened ticket starts again, applies its work with the
  `git revert --no-edit <revert commit>` its brief gives, fixes the failing
  check and lands both together: a landing that does not bring the work back
  leaves the ticket open. A dependent ticket is released and handed out again
  when the reverted one lands.
- `regression`, on `ignite start` of a regression ticket. Reproduce it first and
  read the ticket that caused it. Fix forward. A fault of the product is fixed
  in the product, and a test that fails while the product is right is probably
  worthless.
- `checks`, on a ticket about a flaky, hung or never-catching check. The order
  of remedies: fix the product, fix the machine, replace the check with a
  cheaper deterministic one, delete it. Loosening a threshold, adding a retry
  and raising a limit are not remedies.
- `audit`, on `ignite start` of an audit ticket. What an audit of the
  architecture or of the process looks for, and what is worth filing.
- `docs`, on `ignite start` of a documentation ticket. Describe the shipped
  state, edit before adding, and retire the plan after moving what is durable.
- `machine`, when `ignite doctor` reports a fault. What counts as a fault of the
  machine, what an agent may repair, and what goes to a person.

### Lessons that became behavior

Where a program can do what a rule asked, Ignite does it:

- Released work is saved and travels. Enact added this after two tickets
  released on one machine were redone from nothing on another.
- A worker is released only when the app confirms that it is idle or gone. A
  dozen workers once sat idle for hours, and a healthy one was once taken for
  dead.
- A hand-off carries a code that only it can use, because a delayed hand-off
  once claimed a ticket that had moved on.
- A command past its hang limit is ended and not run again. A hung check once
  held every push on the machine.
- A tree's processes are ended at release. A fuzz run once kept a core busy for
  four hours after its ticket closed.
- One fault files one ticket, matched by signature. A day of failures usually
  has far fewer causes than tickets. The hub reads for a filing outside its
  write lock and refuses the write if the hub's history moved meanwhile. A busy
  fleet moves it all the time, so the eighth attempt reads and writes under the
  lock, which no other write can come between.
- A cloud session asks again when the hub answers 500 or 503 to its audit
  requests, five times in all, so one failed filing does not end a nightly
  exploration.
- An epic is worked only once a person activates it, and a paused pool stays
  paused until a person resumes it.

### Dropped on purpose

These go, because Ignite removes what each existed for:

- Roles as prompt files, and the Steward, Justiciar, Mason, Sage, Archivist and
  Marshal roles. Their rules are in the `regression`, `machine`, `audit` and
  `docs` topics. What a Justiciar did by hand, the daemon does or
  `ignite doctor` reports.
- Runs: registering, pruning and finishing them, orchestrator leases, and the
  `watch_ci` notice. A pool has no runs.
- The merge queue, delivery receipts and check trees. The landing gate, the
  landing record and landing trees replace them.
- Wall-clock budgets, the load-adjusted clock, tickets that cut checks to fit a
  budget, and deferring unfinished steps to a sweep. Costs in instructions and
  scores replace them.
- The sweeps, the nightly run and the hourly full run. Checks run when their
  inputs change, and the cache audit catches a wrong declaration.
- Choosing checks by coverage data. Ignite uses inputs and scores.
- Quarantining a test. The project's rule is to delete or replace it.
- Light runs. A planner files the reviews a plan needs, and nothing else is
  automatic.

## The switch from Enact

The following section records the original Enact cutover plan.

Ignite replaces Enact in one switch, with every other kind of work halted until
it happens. There is no period in which both run, and nothing stays for
compatibility.

Until the switch, Enact delivers Ignite's own code. Ignite's source is a Cargo
workspace of its own in the repository, so building it never rebuilds the game's
crates and its dependencies never enter the game's lock file. Today's checks
give that workspace a lane of its own, so a change to Ignite runs Ignite's
formatting, clippy and tests and none of the game's checks.

The change that deletes the old tools cannot go through Enact, whose check it
removes. It is prepared on a branch of its own and is the first commit that
Ignite lands.

The work is tracked in the epic `THRH4`, whose design field holds the code
contract: where each part lives and which ticket owns it.

What the switch imports:

- Every ticket, with its ID, aliases, edges, comments and history, from the
  current service's database.
- The run log and the verdicts on each check's failures, as each check's record
  of runs, costs and failures, so the gate has scores on the first day.
- The recorded per-crate compile timings, stored as compile units in the hub.

What the switch deletes, in the same change:

- `.enact.toml`, the `/enact`, `/enact-plan` and `/enact-sweep` skills, and
  every reference to `enact`, `tk` and Enact's roles (Vizier, Executor, Warden,
  Steward and the rest).
- The orchestration modules in `tools/` and their tests: the token pool, the
  lanes, test selection, the run log, verdicts, budgets, hang limits, flaky
  handling, bisection, slow CI, the sweeps, the nightly run, the build-cache
  copying and the incident writer.
- The `just check`, `just ci`, `just sweep` and `just nightly` recipes and the
  background agents that run the nightly, the sweeps, the CPU sampler and the
  ticket service. Every other `just` recipe stays, `just efficiency` among them.
- Every worktree and build cache under the old layout.

What the switch rewrites:

- The root `AGENTS.md` sections on Enact and on checks are rewritten for Ignite.
  Rules about how to use Enact go. Rules about the project's own checks stay: a
  UI bug fix adds its broken state as a fixture, the counts in an allowlist only
  go down, a phone screen is a shot at both sizes, and an agent runs only the
  browser checks its change needs.
- The `cifix` skill is rewritten as the project's guide to working a ticket
  about a check, keeping its order of remedies and dropping its orchestration.
- `docs/checks.md` is deleted once each lesson in it has a home. A lesson that
  explains a setting moves into a comment beside that setting in the family's
  declaration. This document holds the rest, and
  [Guidance for agents](#guidance-for-agents) lists what was dropped on purpose.
- Every epic that is open at the switch starts inactive. Nothing in the old
  backlog is worked until a person activates it.
- The efficiency dashboard's sources change as described under
  [Records and metrics](#records-and-metrics).

The switch happens when the checks under [Manual QA](#manual-qa) pass on both
machines in a rehearsal:

- Each machine has a second clone of the repository, with its own build trees.
- A rehearsal hub on jarvis serves a copy of the ticket database on its own
  port, and the rehearsal daemons use it.
- The rehearsal daemons run their own headless workers.

A switch that fails on the day, before other work resumes, can be undone from
what it leaves untouched. The import only reads the old ticket database, and the
commit before the switch still holds Enact's configuration and the old tools.
Restoring both and restarting the old ticket service returns the project to its
state before the switch. The deleted worktrees and build caches are rebuilt by
the old tools on first use.

## Alternatives considered

These are the choices that were weighed against measurements and set aside.

- **Buck2 or Bazel.** They cache whole-crate compiles and keep no incremental
  state, so every edit to a crate recompiles it and everything downstream from
  nothing: the 421 to 544 second case, against 18 with Cargo's incremental
  build. Their cache helps only for crates that are identical between trees, and
  each agent's tree differs exactly in the expensive crates downstream of its
  edit. Agents also know Cargo far better. Ignite takes their best idea, caching
  by declared inputs, at the level of checks.
- **A shared cache of compiled output between trees.** The same loss of
  incremental builds applies, and the measured waste is cold trees, which fixed
  build trees remove.
- **A wall-clock budget for the gate.** Today's 60 to 90 second target runs
  fewer checks when the machine is busy, which sends more defects to `staging`
  when the machine can least afford the repair.
- **Starting a ticket on its dependency's unlanded branch.** It would save only
  the dependency's check-and-land tail, a few minutes per link, at the cost of
  rebasing work onto commits that can still change. Chains are shortened by the
  plan's shape.
- **Checking every landing on the exact tip, made cheaper.** This is what Ignite
  did until landing by verdict: carrying results over between passes, holding
  the `staging` lease only for the push, keeping one landing tree per landing.
  Each fix handled one case, and the number of passes still grows exponentially
  with the rate of landings that invalidate each other (see
  [Why a landing checks once](#why-a-landing-checks-once)).
- **A merge queue that tests each change on top of the ones ahead of it**, as
  Bors, GitHub's merge queue and Uber's SubmitQueue do. It keeps `staging`
  always passing, but makes every landing wait for at least one full run of the
  gate at the tip, and builds the tip for every landing, sometimes on a
  combination thrown away when a change ahead fails. `master` is already a
  branch that always passes, so `staging` does not need to be one.
- **Reverting the landing behind any failing check.** A revert pulls code out
  from under tickets that build on it, and a failing test stops nobody from
  working. Automatic reverts are reserved for broken builds and required
  failures during prolonged stalls (see
  [A broken build is reverted](#a-broken-build-is-reverted)).
- **More cores.** A larger machine shortens every build and leaves the race and
  the repeated builds growing as before.
- **Randomized trials of workflow settings.** Set aside by decision. Ignite
  reports comparisons and leaves settings to people.
- **Replacing Enact in stages.** Two systems would share cores and worktrees
  without seeing each other, which is the problem Ignite exists to remove.
- **Pacing usage to a plan's reset.** A forecast can be wrong on a busy day, and
  pacing would make the effective shares diverge from the ones the operator set.
  With another provider available, the pool can keep doing work when a plan
  reaches its stop percentage.
- **Pushing tickets from the hub.** The hub would need to know that a machine is
  alive and has room at the instant it assigns a ticket. A request gives it the
  machine's current readings.
- **A weighted placement score.** Time to the first current build gives a single
  estimate a person can check against measurements and the hub can use to
  explain a deferral.

## Manual QA

This section records the original Ignite rehearsal checklist for
[the switch from Enact](#the-switch-from-enact). The current gate is
`ignite check`, with check families declared in `ignite/checks/`.

### The first check

Start with the one flow that crosses every part:

- **One real ticket, end to end.** In a desktop session on jarvis, run
  `ignite start` on a small rules fix. Edit a function in `vellum_rules`, add a
  test, run `ignite test` on it, commit and run `ignite land`. Expect: the tree
  is at the tip with its build already running before the first edit; the test
  build recompiles only `vellum_rules` and what the chosen tests need; the gate
  reports cached and run checks; the commit is on `staging`; the ticket is
  closed with the note; within minutes `master` moves to the commit; the
  dashboard shows each step.

### Caching and landing

These show that a result is reused wherever its inputs match, and that landings
stay correct when they race.

- **Result cache across trees.** Run `ignite check` in a tree. Check out the
  same commit in another tree and run it again. Expect every check from cache
  and no build started.
- **Result cache across machines.** Land a change to `vellum_kernel` on jarvis.
  Expect cygnus to claim and run the portable Rust checks for that tip, and
  jarvis to show them as cached with cygnus as the source.
- **A rebase that matters and one that does not.** Start two tickets from the
  same tip. Land one that edits `ui/`. Land the other, which edits
  `vellum_rules`. Expect its gate to be nearly all cache hits. Repeat with both
  editing `vellum_rules`, and expect the checks that read that crate to run
  again.
- **Two landings at once.** Run `ignite land` in two trees in the same second.
  Expect both to land, the second after one more pass, and no check to run twice
  on the same inputs.
- **A failed gate.** Break a test and run `ignite land`. Expect exit code 2, at
  most 40 lines naming the check, its file and line and its rerun command, and
  nothing on `staging`.

### Failures and repairs

These show that each kind of failure goes where the design sends it.

- **A regression and its culprit.** Land a change that breaks a check scored
  below the threshold. Expect a P0 regression ticket naming the commit and its
  ticket with nothing bisected when one commit touched the check's inputs;
  `master` held at the previous commit; other landings unaffected and the check
  shown as `known-failing` in their gates. Land the fix and expect `master` to
  move.
- **The culprit's transcript.** File a regression without a culprit, then report
  the same check with the culprit identified. Expect the hub to reserve it on
  the original machine and provider, and the worker to resume the earlier
  transcript. Another repair for the same landing can resume it after that
  worker finishes. If another worker claimed the regression before the search
  finished, expect it to receive the new attribution. If the original machine is
  silent for 30 minutes, expect a worker on another machine to start fresh.
- **A flaky check.** Add a check that fails every other run. Expect the first
  flake recorded and passed over, the second on a later commit to switch the
  check off on both machines, and one P3 ticket quoting both failures.
- **An exploration find.** Seed a generated oracle scenario that fails. Expect
  an ordinary P2 bug ticket with replay steps, no regression ticket, and
  `master` still moving.
- **A cache audit.** Add a check that reads a file it does not declare, pass it,
  change the file and force an audit with `ignite audit --now`. Expect caching
  switched off for that check and a P1 ticket naming both runs.

### Scheduling and workers

These show that cores, trees and workers go where the rules say.

- **Load.** Start 24 busy loops and land a change. Expect the same checks as on
  a quiet machine, a longer wall time, idle work stopped, and the record's
  instruction count within 1% of the quiet run's.
- **On-demand trees.** Lease every existing ticket tree below the machine's
  ceiling and run `ignite start` again. Expect a new tree. Repeat at the ceiling
  and expect the lease to wait until a tree becomes free.
- **CLI workers.** Configure two providers with passing probes and file four
  ready light tickets. With four free trees and worker room, expect
  `ignite pool list` to show the four workers. Run `ignite pool watch <ticket>`
  to see messages and tool calls. After landing each ticket, its worker drops
  off the list.
- **A CLI turn killed.** Kill a CLI worker's process mid-turn, then restart the
  daemon. Expect the turn to resume with the interruption message, the ticket
  still held, and no second turn on the transcript.
- **A CLI hold.** Make the app's program fail before its first line. Expect one
  notification and one justiciar report, no turn started for that app, a probe
  turn every 5 minutes, and every parked slot resumed after the first success.
- **A headless justiciar.** On a machine with a working provider, stop the
  daemon for 15 minutes with its kickstart failing. Expect the monitor to start
  a justiciar turn and no second one while it runs.
- **A stalled worker.** Stop a worker mid-ticket. Expect one message after 30
  minutes, then the ticket released, the tree reset and a comment on the ticket.
- **A waiting worker.** Have a worker run `ignite wait` on a landing that is
  held behind a lease. Expect the dashboard's pool view to show the command and
  to mark it once it has run for 10 minutes.
- **A correction on the ticket.** While a worker is mid-ticket, comment on its
  ticket from another session. Expect the worker's next `ignite` command to
  print the comment as a `changed` line, once, and never its own comments.
- **A correction now.** While that worker is inside `ignite wait`, run
  `ignite tell <ticket> "..."` from another session. Expect the wait to return
  at once with the text, the session to receive it as a message, and the text to
  be a comment on the ticket. Run `ignite tell --all` with two workers busy on
  two machines and expect both to receive it.
- **Closing without landing.** Start a ticket and run
  `ignite close -m "obsolete: ..."`. Expect the ticket closed with the reason,
  the tree free and nothing on `staging`.
- **Released work travels.** Start a ticket on jarvis, commit once, leave one
  file edited and uncommitted, and run `ignite release`. Start the same ticket
  on multivac. Expect the commit and the uncommitted edit there, and a brief
  that says what it resumed from.
- **A ticket that needs a person.** Release a ticket with `--needs person`.
  Expect it on the dashboard's first line, never handed off, and handed off
  again once the label is removed.
- **A parked epic.** File an epic with tickets and allocation zero. Expect no
  hand-off from it. Set `--allocation 100` and expect the next eligible ticket
  to be offered. A ticket with its own zero stays parked. A released ticket of
  the epic whose landing gate had run is still offered at allocation zero.
- **Checks only.** Run `ignite pool pause` on a machine with busy workers.
  Expect those workers to finish and verification to continue. Offer a
  regression with no compatible active machine and expect it to be eligible
  there. Run `ignite pool resume` and expect ordinary work to resume.
- **A worker that only looks stalled.** Leave a worker reading for 31 minutes
  with no `ignite` command. Expect the daemon to check it, find it running, and
  send nothing.
- **A hung command.** Add a check that never returns, with its hang limit set to
  one minute in the rehearsal. Expect it ended with its child processes, marked
  `incomplete` as hung, not run again, and a P1 ticket listing the processes.
- **A machine's own failure.** Make a portable check fail on multivac only, by
  breaking a tool there. Expect jarvis to run it again and pass, landings on
  jarvis not blocked, and a P1 ticket for multivac.
- **A late hand-off.** Give a hand-off's prompt to a session after its
  reservation has lapsed. Expect `ignite start` to exit with code 3 and claim
  nothing.
- **Improvement share.** With a blank Efficiency improvements allocation, file
  eligible improvement and product tickets. Expect the default preference to
  offer improvement tickets while they are under their share of recent
  hand-offs. Set the source to zero and expect its work to stay parked.
- **A batch job.** Start a tournament with `ignite run --class batch` on cygnus
  and then several landings. Expect the tournament to keep its floor of cores
  and the landings to take the rest.
- **Allocations between epics.** Give one epic allocation 200 and another 100,
  each with enough ready tickets for six workers. Expect four and two across
  claims and reservations. Land a claimed ticket in the 100-weight epic and
  expect the next hand-off to restore the split.
- **A light ticket on a busy machine.** Fill a machine with core-crate tickets
  until another build ticket would exceed expected cores, with the queue still
  below the two-minute hold. File a Python-only ticket whose expected cores fit.
  Expect it to take the free tree with the oldest build and skip the Rust
  prebuild.
- **A plan.** Give `/ignite` a plan document. Expect an epic filed in one batch
  at allocation zero and a `plan check` report. The pool starts the ready
  tickets once the operator sets a positive allocation for the epic.

### Fleet policy and placement

Use a rehearsal hub with two eligible machines and two providers with passing
probes. Use scripted plan samples and seeded capacity reports for the hold and
placement cases.

- **Fleet page.** On the private dashboard, set a machine's tree root, tree
  space and tree ceiling. Reload and expect those values in `ignite fleet` and
  changes with the editor in the audit log. On the public dashboard, expect the
  same saved values and no edit controls. Compare the total and free build
  slots, ceiling and largest measured tree on Fleet and Available. A capacity
  sample older than 60 seconds is marked stale on Fleet.
- **Share change.** Give one provider all the share and the other zero. Reserve
  a ticket that either can run, then swap the shares on Fleet. Expect the
  existing reservation to keep its provider and the next one to name the new
  provider with a positive share.
- **Failover.** Give both providers a positive share, then report usage at the
  first provider's stop percentage for an all-model window. Expect Fleet to show
  the hold and reset and the next reservation to go to the second provider.
  After the reset, expect the first provider to take the next reservation. Set
  the second provider's share to zero and repeat: expect no reservation while
  the first provider is held.
- **A machine off and on.** Use a fixture with a check that requires a pass on a
  platform served by one machine. Switch that machine off and let the heartbeat
  deliver its state. Expect no new ticket hand-offs, tip claims or idle jobs
  there. Advance the tip and expect `master` to move after the other required
  checks pass, with a warning naming the first deferred tip. Switch the machine
  to checks only and expect it to verify the current tip without a restart.
  After it passes, expect the warning to clear.
- **Placement and pins.** Give one machine a build output the next unpinned
  ticket needs and give the other a fresh cold report whose estimate is more
  than 30 seconds slower. Have the cold machine ask first. Expect a deferral
  naming the warm machine and expect the warm machine to take the ticket when it
  asks. Repeat with a fresh ticket pinned to the cold machine through the
  ticket's Machine dropdown, and expect it to take the ticket on its first
  request.

### Restarts under load

- **A restart loses no work.** Put jarvis under load: one `ignite land` whose
  gate builds `rust-tests` and runs the b3d interface family, one `ignite test`
  of a Rust family, `ignite run -- sleep 900`, a tip round and idle work. Every
  30 to 90 seconds for 20 minutes, run `ignite internal restart` from a shell
  outside every tree. It restarts the daemon into its own executable, as a
  release would, and prints how long after the request the new daemon answered.
  Then land a no-op change under `ignite/` so a real release deploys. Expect no
  "its tree is reset" or "again after the restart" lines in the daemon's log, no
  run in the window ended with exit `None` or 143 except those `ignite stop`
  ended, every handle `done`, one push of the landing, one new `results` row per
  check key, under 2 s from each start in `starts.jsonl` to the first accepted
  request, and ordinary replies from every client.
- **A rollback leaves verb processes running.** Write the running commit into
  `fault-start` in the Ignite home and restart the daemon. A build the file
  names exits with code 1 right after it records its start, and an empty file
  names every build. Expect the daemon to roll back to `bin/last-good` within
  three starts, and the verb processes started before it to finish. Delete the
  file afterwards. The rolled-back commit is recorded as rejected, so the next
  release is what moves the machine forward.
- **Grants that ignore the host's load.** Create `no-outside-load` in the Ignite
  home before the daemon starts. The scheduler then reads no load from processes
  outside Ignite, so it grants cores as on an idle machine. The restart test
  uses it, because it needs three commands running at once.

The end-to-end test `ignite_cli/tests/integration/restart.rs` runs the first
check in miniature on macOS and Windows.

### Operations and measurement

These show that the system survives its own failures and measures itself.

- **A daemon restart.** Restart the daemon during a long test run. Expect the
  run to finish and its result and cost to be recorded.
- **The hub offline.** Stop the hub. Expect `ignite test` to keep working on the
  other machines, `ignite land` to exit with code 4, and queued records to
  arrive when the hub returns.
- **Rebuild counts.** Run `ignite rebuild kernel-body` twice, once beside busy
  loops. Expect counts within 1% of each other. Add a dependency from a core
  crate to a large one, measure again, and expect a larger count that names the
  added crate and files no ticket.
- **Fleet metrics.** After tickets have run on both machines, expect
  `just efficiency coverage` on jarvis to list rows for each of them.
