# Working in `tools/`

This adds to the root `AGENTS.md`, whose rules all apply here.

Ignite's daemon schedules the machine's CPU: it gives each command it runs a
number of cores in `IGNITE_CORES`, and a program that spreads its work over
threads sizes them to that (or to `os.cpu_count()` when run by hand). Long
background work that Ignite does not run, such as a tournament, runs at low
priority (`system.utility`) instead.

The public app commands in `src/vellum_tools/cli.py` reuse the native command
parsers and runners in `src/vellum_tools/client/`. Look in `app.py` for desktop
build, packaging and smoke, `phone_launch.py` for phone build and launch, and
`phone.py` and `ios_smoke.py` for headless replays.

- `src/vellum_tools/publish/` builds, signs and publishes the desktop releases.
- `src/vellum_tools/phase_draft/` turns Phase's parse of a card into a draft
  `vellum_card` definition. Every dispatch on a Phase tag looks the tag up in a
  registry of `registry.py`, and each module of `bridge/` registers its readers
  when imported, so a new reader is a new module and edits no other. A field of
  an ability that changes one instruction has its reader in `ABILITY_FIELDS`.
  `just card phase-coverage` (`phase_coverage.py`) reports how far the
  translator gets on every card, by blocker and tier, `--cards <kind>` lists the
  cards one blocker alone stops, and `--compare` diffs two reports.
- `tools/worker/intake/` receives telemetry replays and bug reports for R2.
  `src/vellum_tools/intake/` files reports and Sentry crashes in Ignite.

The adapters in `src/vellum_tools/ignite/` list each check family's checks and
report their results to Ignite (`ignite/checks/*.toml` names the adapter of each
family). An adapter imports only domain modules, never a command's own
scheduling or reporting, so that its input hashes cover what it runs.
`tools/tests/test_ignite_inputs.py` holds each family's declared inputs to the
modules its adapter imports.

On Windows, Ignite lists and runs pytest in the native Python environment. Pyre
uses the default WSL distribution, which needs Linux `uv` on its path or in
`~/.local/bin` and access to the drive holding the leased worktrees. The adapter
installs the locked dependencies in a separate Linux environment and runs Pyre
from each project's directory in the lease.

A pytest check's inputs are its test file, the modules that importing it loads,
and what `data/pytest-reads.json` lists for them: the files and modules a test
file's tests read or load while they run (an `import` inside a function counts
only here), and the files a module reads while it is imported. When a test opens
a tracked file or loads a module that is not among its inputs, the results of
its file's tests are not saved for reuse, and the file's check
`pytest:<test file>::pytest-reads` fails with the entry to add. `ignite test`
and `ignite check` add the entry to your tree themselves: commit it with your
change. To record a file by hand, run
`uv run --project tools python -m vellum_tools.ignite.python reads <test file>`.
Add by hand what a program that a test starts reads, which nothing checks.

Don't read a file when a module is imported (`TABLE = load(PATH)`). The file is
then an input of every test that reaches the module, and each change to it
reruns them all. Read it in a function instead.

`src/vellum_tools/model_trial/` is `just model-trial`, which runs model trials.
In a trial, the pool works real tickets on one model (the source arm, which
lands as usual), and a worker on another model works a copy of each from a
frozen commit (the copy arm, which ends on a branch `trial/<copy id>` and never
lands). A spec may name several copy arms, each compared with the source as a
pair of its own. The tool then grades and compares the arms. A trial is its
epic. The epic's notes hold the trial spec (the arms, the block size, the budget
and the ordered ticket list), and every command takes `--trial <epic>`. The
records are JSON lines in `$VELLUM_CACHE/model-trial/<epic>/` (`pairs.jsonl`,
`grades.jsonl`, and each pair's downloaded images), and are never committed.
`io.py` holds every call to `ignite`, git and the efficiency store, so the rest
of the package is pure and its tests pass made-up ticket JSON. `grade` reads
each arm's commands from the efficiency store's `tool_calls` table, which keeps
only each command's first 300 characters and no output. It reads output and the
model's messages from the session's Claude or Antigravity (`agy`) transcript,
whose path the store's `sources` table records, when the transcript is on the
grading machine. An arm whose transcript is not on it gets `minutes_partial`,
and the report leaves it out of the minute medians. Dollars and tokens come from
the store's `requests` rows tagged with the ticket during the arm's claim, from
every machine. An arm whose machine has a gap of over 30 minutes in those rows,
or no row at all, gets `cost_partial` and is left out of the dollar medians. A
landed source passed the landing gate; a copy passed when the Ignite daemon's
`verdicts` table (in `daemon.db`, passes only, kept 30 days) holds the tree hash
of its branch head, or when every failure of its last `ignite check` (the
daemon's `handles` replies) failed the same way at its start commit, as recorded
in `baselines.jsonl` by `model-trial baseline`. Grade a trial within 30 days of
its copies closing. `lane_runs` keeps no commit or tree hash for a run, so it
cannot give a verdict.

`review` runs a headless `claude -p` reviewer on each graded pair that is not
void, twice with A and B swapped, and appends its answers to `reviews.jsonl`.
`blind.py` decides what the reviewer and the user's page see: the ticket text,
each side's diff, a snapshot of its files made with `git archive` (so that no
commit message or ref names a ticket), its closing note, comments, filed tickets
and images. It scrubs model names, session IDs, the pair's ticket IDs, costs and
times from that text, and a test checks it. The prompt is `reviewer_prompt.txt`,
and its hash is the rubric version that each review row records, so editing the
prompt starts a new rubric. `report` prints the table (`--comment <ticket>` also
posts it, and two `--trial`s compare trials), `list` prints every trial in the
cache, and `judge` serves the user's blind page on 127.0.0.1 and appends the
user's picks to `verdicts.jsonl`.

To run another trial, follow the `model-trial` skill: it asks the user for the
arms, budget and tickets, and `just model-trial new --title <t> --spec <file>`
then files the trial epic, its block tickets and the report ticket from the
templates in `model_trial/templates/`. Tests: `tools/tests/test_model_trial.py`,
`test_model_trial_report.py` and `test_model_trial_new.py`.

`cloud/setup.sh` bootstraps the Claude cloud container as root, and
`cloud/setup_codex.sh` does the same for an unprivileged Codex Cloud container
(see "Codex Cloud containers" in `docs/ignite.md`). Both must stay idempotent.
Test the Codex one with `tools/tests/test_cloud_setup_codex.py`, which serves
downloads from a local folder (`CODEX_MIRROR`, `CODEX_CHECKSUMS`).

`analytics.py` is `just analytics`: `query "<HogQL>"`, `events`, `installs`,
`games` and `game <id | last>` read the PostHog events that installs send and
the replays they upload to the reports bucket, using the `posthog_*` and
`r2_reports_*` secrets (a missing one prints `not configured: <keys>` and exits
1). `game` prints a game's events and its transcript, from the same
`just review` that reads a replay file; `--out DIR` keeps the replay and
transcript. Use it before writing HogQL by hand.
