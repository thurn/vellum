# Vellum's commands; `just` lists them. Most wrap `vl` (tools/), and extra arguments pass
# straight through: `just smoke --seconds 30`.

set positional-arguments

# Recipes are POSIX shell; on Windows, Git for Windows' (PowerShell has no `sh` on its PATH).

set windows-shell := ["C:/Program Files/Git/bin/sh.exe", "-cu"]

# Python reads and writes text as UTF-8, as it does off Windows.

export PYTHONUTF8 := "1"
# --exact makes each run remove packages the project no longer declares, such as
# the editable `beryl_efficiency` left in a long-lived venv by the rename.
vl := "uv run --quiet --exact --project tools vl"

# The CPU the `search` profile builds for: a Cargo profile cannot set it (architecture §18).
# Off Apple silicon, this machine's own.

search_cpu := if os() == "macos" { if arch() == "aarch64" { "-C target-cpu=apple-m4" } else { "-C target-cpu=native" } } else { "-C target-cpu=native" }
campaign_cpu := "-C target-cpu=" + env_var_or_default("VELLUM_SEARCH_CPU", "native")

# Low priority for long compute: utility QoS, under which macOS gives interactive work and
# checks the CPU first. `nice` does not: beside nice'd work a check ran as slowly as beside
# work at full priority. Windows has neither: `vl low` starts the work at idle priority.

vl_anywhere := "uv run --quiet --exact --project " + quote(justfile_directory() / "tools") + " vl"

low := if os() == "windows" { vl_anywhere + " low --" } else if os() == "macos" { "env VELLUM_LOW_PRIORITY=1 taskpolicy -c utility" } else { "env VELLUM_LOW_PRIORITY=1 nice -n 10" }

# Ignite already schedules these measurements. An idle-priority process can be starved
# even when Ignite has reserved cores for it.
measure_priority := if env_var_or_default("IGNITE_CORES", "") == "" { low } else { "" }

# Low priority, kept awake, for a blunder hunt that runs for hours.

awake := if os() == "windows" { vl_anywhere + " low --awake --" } else if os() == "macos" { "caffeinate -i env VELLUM_LOW_PRIORITY=1 taskpolicy -c utility nice -n 10" } else { "env VELLUM_LOW_PRIORITY=1 nice -n 10" }
campaign_awake := if os() == "windows" { awake } else if os() == "macos" { "caffeinate -i" } else { "" }

default:
    @just --list --unsorted

# Launch the native desktop app (agents use `smoke`)
[group('app')]
dev *args:
    {{ vl }} dev "$@"

# Build the native app and check its headless start screen (--no-build)
[group('app')]
smoke *args:
    {{ vl }} smoke "$@"

# Crash the release app on purpose and check the event reaches Sentry (--no-build)
[group('app')]
crash-check *args:
    {{ vl }} crash-check "$@"

# The client's commands (docs/vellum-3d.md): `just client` lists them, `just client <command> --help` explains one
[group('app')]
client *args:
    @{{ vl }} client "$@"

# Install the native phone build toolchains
[group('app')]
mobile-setup *args:
    {{ vl }} mobile-setup "$@"

# Install the Windows cross-build tools and, on Linux, Wine for the Windows tests
[group('app')]
windows-setup:
    {{ vl }} windows-setup

# Install cargo-zigbuild and zig for the glibc 2.31 Linux release build
[group('app')]
linux-setup:
    {{ vl }} linux-setup

# Build the debug iOS app, boot the Vellum iPhone simulator and launch it there (--no-build)
[group('app')]
ios *args:
    {{ vl }} ios "$@"

# Replay a recording headlessly in the native iOS Simulator app
[group('app')]
ios-smoke *args:
    {{ vl }} ios-smoke "$@"

# Build the release iOS app and install it on the paired iPhone or iPad when asked (--iphone, --ipad)
[group('app')]
ios-device *args:
    {{ vl }} ios-device "$@"

# Build the debug Android app, start the Vellum emulator and launch it there (--no-build)
[group('app')]
android *args:
    {{ vl }} android "$@"

# Replay a recording headlessly in the native Android emulator app
[group('app')]
android-smoke *args:
    {{ vl }} android-smoke "$@"

# Pull bug reports from a booted simulator and running emulator (--device for paired iPhone; or ZIP path)
[group('app')]
mobile-bugs *args:
    {{ vl }} mobile-bugs "$@"

# Arena recordings indexed into ~/arena as a UI reference: list, index, find, film, cards or card
video *args:
    {{ vl }} video "$@"

# The app's bug reports: list, import a ZIP, file tickets, or mark done
[group('app')]
bugs *args:
    {{ vl }} bugs "$@"

# File what players send as tickets: reports (new bug reports), crashes (new Sentry issues)
[group('app')]
intake *args:
    {{ vl }} intake "$@"

# PostHog events and games: query HOGQL, events, installs, games, game ID|last (--out DIR)
[group('app')]
analytics *args:
    {{ vl }} analytics "$@"

# Deploy a Worker to Cloudflare: deploy [intake|join] [--dry-run], status
[group('app')]
worker *args:
    {{ vl }} worker "$@"

# Publish the app from staging: push (updates), installer (macOS .dmg, iOS .ipa, Linux .deb, Windows .exe), status, page
[group('app')]
publish *args:
    {{ vl }} publish "$@"

# Create or update the PostHog dashboard and insights: sync [--dry-run], check
[group('app')]
dashboards *args:
    {{ vl }} dashboards "$@"

# Package the native release app for macOS or Windows (--target windows cross-builds on Linux or macOS)
[group('app')]
bundle *args:
    {{ vl }} bundle "$@"

# Time benchmarks under the search profile (cargo bench flags; --force). Use --counts for instruction counts.
[group('bench')]
bench *args:
    {{ vl }} bench "$@"

# The scale rehearsal: build cloned cards in the set crates and time the compiler (--assert)
[group('bench')]
scale *args:
    {{ vl }} scale "$@"

# Only an explicit `ingest` runs at low priority: a caller waits on a query, and on a
# loaded machine macOS gives a lowered process about a tenth of a core. Ignite grants fleet
# metrics a batch slot, whose priority `ingest` keeps.
efficiency_priority := if env_var_or_default("IGNITE_CORES", "") == "" { low } else { "" }

# Where agent time, CPU and tokens go, per ticket (ingest [--rebuild], sql '<query>', coverage; --json, --no-ingest)
[group('bench')]
efficiency *args:
    @{{ if args =~ '^ingest( |$)' { efficiency_priority } else { "" } }} uv run --quiet --exact --no-dev --project efficiency vellum-efficiency "$@"

# Model trials: compare two models on copies of real tickets (new, candidates, pair, grade, review, report; see the model-trial skill)
[group('bench')]
model-trial *args:
    {{ vl }} model-trial "$@"

# Gungraun instruction counts in the Lima VM (cargo bench flags; default -p vellum_bench --bench '*_counts')
[group('bench')]
bench-count *args:
    {{ vl }} bench-count "$@"

# Fail when the champion benchmark's instruction count rises past its bar (count-gate.toml)
[group('bench')]
count-gate *args:
    {{ vl }} count-gate "$@"

# The tools a card is written with: brief <name> prints the packet it is written from, new <name> starts its
# file, check <name> [--no-oracles] builds it, plays its scenarios in Vellum, XMage and Forge and diffs its
# rendered text, pairs <name>...|--every <n> plays scenarios with alike tokens in one slot and in a slot
# each and prints where they differ and which cards were tested, render <name>...|--all diffs rendered text against Oracle text, prune-text removes the
# card-text allowlist entries no card needs, path <name> its file,
# header <name>|--all rewrites its file's generated header from the card store, diverge <name> <scenario>
# <xmage|forge> --cr <rule> --reason <text> records an oracle's own fault when the other oracle agrees,
# rulings <name> [--add] shows rulings and their ledger entries and can add drafts, ingest --crate <crate>
# writes the cards Phase drafts completely and keeps those the landing rule lets in
[group('data')]
card command *args:
    {{ vl }} card "$@"

# Author, check or adopt a module
[group('data')]
module command *args:
    {{ vl }} module "$@"

# A set's cards: list <code>..., plan <code> sorts the unwritten ones into tiers, check [<name>...] [--fast]
# [--mark] [--moments] tests the card files this change touches in one batch, seen <name>... [--corpus] records
# that someone looked at a card's moments, read <name>... records that someone compared an ingested card with its
# Oracle text and rulings, debt <code> (or --all, for a count over every card) says what is left to settle, and debt --write-unproven
# adds every card that owes `proof` to data/unproven-cards.txt
[group('data')]
set command *args:
    {{ vl }} set "$@"

# Build the card store from Scryfall's bulk data (--refresh)
[group('data')]
cards *args:
    {{ vl }} cards "$@"

# The Proven Sprint: days prints each day, its mechanics and its cards
[group('data')]
sprint *args:
    {{ vl }} sprint "$@"

# Count the mechanics in Forge's scripts that the vocabulary lacks, by pool cards blocked (--top N)
[group('data')]
census *args:
    {{ vl }} census "$@"

# Hold every Comprehensive Rules link and quotation in the tree to the rules page (network; --refresh)
[group('data')]
citations *args:
    {{ vl }} citations "$@"

# Derive Arena's values and write docs/ui-conventions.md from data/ (--check)
[group('data')]
conventions *args:
    {{ vl }} conventions "$@"

# Transcode the client's music and sounds from the staged CC0 packs into data/audio/assets (--check)
[group('data')]
audio *args:
    {{ vl }} audio "$@"

# Download an optional script font group into $VELLUM_CACHE/fonts and data/fonts/ (e.g. ja)
[group('data')]
fonts *args:
    {{ vl }} fonts "$@"

# Install Maven and JDK 21, fetch XMage and Forge at their pins and build them, in the cache
[group('oracles')]
oracle-setup:
    {{ vl }} oracle-setup

# Check every card scenario against the oracles, with a JSON summary (card names for just those)
[group('oracles')]
oracle *cards:
    {{ vl }} oracle "$@"

# Reduce an exploration disagreement and print its remaining setup and actions
[group('oracles')]
oracle-shrink check:
    {{ vl }} oracle-shrink "$1"

# Run one XMage test class and one Forge sim game (xmage or forge for just one)
[group('oracles')]
oracle-smoke *args:
    {{ vl }} oracle-smoke "$@"

# The engine's tests under cargo-nextest (-p vellum_app, a name filter, other nextest flags); `ignite test` runs them as the gate does
[group('test')]
test-rust *args:
    case " $* " in \
      *" -p "*|*" --package"*|*" --workspace "*) scope="" ;; \
      *) scope=$(uv run --quiet --project tools python -c 'from vellum_tools import workspace; print(" ".join(workspace.BUILD_SCOPE))') ;; \
    esac; \
    cd engine && cargo nextest run $scope "$@"

# Lint all targets of engine packages using the Clippy gate's prepared dependencies
[group('test')]
clippy +packages:
    uv run --quiet --project tools python -m vellum_tools.ignite.clippy_iteration "$@"

# Write vellum_workspace_hack's manifest, so a build of any one Rust package gives its dependencies the whole workspace's features
[group('test')]
workspace-hack:
    {{ vl }} workspace-hack

# Random-game fuzzing at length (run via `ignite run --class batch --hang-limit 2h -- just fuzz` so it does not starve builds): N engine games (and N/4 per keystone family), per-player and with one shared deck, N generated scenario seeds for the outcome comparisons, then N session games with every script checked, optimized but with debug assertions on (with the fuzz tests no check runs, which are ignored)
[group('test')]
fuzz games="10000":
    run_with_progress() { \
        phase=$1; shift; \
        if [ -z "${IGNITE_PROGRESS_FILE:-}" ]; then "$@"; return $?; fi; \
        printf 'starting %s\n' "$*" > "$IGNITE_PROGRESS_FILE"; \
        status_file=$(mktemp); \
        { rc=0; "$@" 2>&1 || rc=$?; printf '%s' "$rc" > "$status_file"; } | while IFS= read -r line; do \
            printf '%s\n' "$line"; \
            case "$phase:$line" in \
                search:*[![:space:]]*|session:*"session fuzz "*) printf '%s\n' "$line" > "$IGNITE_PROGRESS_FILE" ;; \
            esac; \
        done; \
        status=$(cat "$status_file"); rm -f "$status_file"; return "$status"; \
    }; \
    cd engine && export VELLUM_FUZZ_GAMES="$1" CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true && \
    run_with_progress search cargo test --release -p vellum_search --test all -- games:: shrink:: families:: commander:: relations:: pairs:: --nocapture --include-ignored && \
    run_with_progress session cargo test --release --locked -p vellum_session_tests --test session fuzz:: -- --nocapture --include-ignored

# Every decision sequence from the scenarios' end positions, deeper than the fast check: one card's or all (--depth N, --nodes N per scenario), or from positions of keystone pool games (--pool [FIRST+GAMES], 16 games from seed 0 by default)
[group('test')]
exhaust *args:
    card=""; depth=6; nodes=20000; pool=""; \
    while [ $# -gt 0 ]; do case "$1" in \
        --depth) depth="$2"; shift 2 ;; \
        --nodes) nodes="$2"; shift 2 ;; \
        --pool) case "${2:-}" in *+*) pool="$2"; shift 2 ;; *) pool="0+16"; shift ;; esac ;; \
        *) card="$1"; shift ;; \
    esac; done; \
    if [ -n "$pool" ]; then test="exhaust::pool_positions -- --include-ignored"; else test="exhaust::every_scenario --"; fi; \
    cd engine && VELLUM_EXHAUST_CARD="$card" VELLUM_EXHAUST_POOL="$pool" VELLUM_EXHAUST_DEPTH="$depth" VELLUM_EXHAUST_NODES="$nodes" CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true cargo test --release -p vellum_cards --test cards $test --nocapture

# Freeze seeded games (--games N, --seed N), or one replay (--replay FILE)
[group('test')]
[no-cd]
freeze-saves *args:
    cargo run --quiet --release --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main -- freeze-saves {{ quote(justfile_directory() / "engine" / "crates" / "vellum_session_tests" / "tests" / "saves") }} "$@"

# Freeze a whole data folder from this build: settings, decks, games, and ledger (client/crates/vellum_client/tests/folders)
[group('test')]
[no-cd]
freeze-install *args:
    cd {{ quote(justfile_directory() / "client") }} && cargo run --quiet --profile test -p vellum_app --features tools --bin vellum -- --freeze-install {{ quote(justfile_directory() / "client" / "crates" / "vellum_client" / "tests" / "folders") }} "$@"

# A windowless host app and guest app play one whole game over iroh on loopback, and it prints the winner (--seed N, --commander, --dandan)
[group('test')]
[no-cd]
mp-pair *args:
    cd {{ quote(justfile_directory() / "client") }} && cargo run --quiet --profile test -p vellum_client --example mp_pair -- "$@"

# A seeded game between two agents on the test deck pairing of its seed, at low priority, as a transcript (--seed N, --deck KEY, --out FILE)
[group('agents')]
[no-cd]
play *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- play "$@"

# An app game's transcript from the shared test-profile build; `--agent recorded` (or NAME) adds its searches from a search build at low priority (REPLAY.json, --turn N, --out FILE)
[group('agents')]
[no-cd]
review *args:
    @manifest={{ quote(justfile_directory() / "Cargo.toml") }}; \
    case " $* " in \
      *" --agent greedy "*) search=false ;; \
      *" --agent "*) search=true ;; \
      *) search=false ;; \
    esac; \
    if $search; then \
      RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path "$manifest" -p vellum_cli_main --features frozen-opponent -- review "$@"; \
    else \
      target="${CARGO_TARGET_DIR:-${manifest%/*}/engine/target}"; \
      build="${CARGO_TARGET_DIR:-${manifest%/*}/target}"; \
      CARGO_BUILD_BUILD_DIR="$build" cargo build --locked --quiet --manifest-path "$manifest" --target-dir "$target" --profile test -p vellum_cli_main -p vellum_cards -p vellum_workspace_hack -p vellum_card_build --lib --bin vellum_cli; \
      binary="$target/debug/vellum_cli"; \
      if [ -f "$binary.exe" ]; then binary="$binary.exe"; fi; \
      exec "$binary" review "$@"; \
    fi

# A round robin between agents, games in parallel at low priority (--games N, --seed N, --json FILE, --check)
[group('agents')]
[no-cd]
tournament *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- tournament "$@"

# A paired match against the champion (--vs NAME, --work 3M, --bar stronger|plausible|audit, --cap N, --seed N, --out DIR)
[group('agents')]
[no-cd]
ladder *args:
    RUSTFLAGS="{{ search_cpu }}" {{ measure_priority }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- ladder "$@"

# How agents play one deck over the same seeds: --deck KEY --against KEY|goldfish [--opponent AGENT] --agents A,B,... [--games N] [--seed N] [--work 3M] [--positions DIR] --out DIR
[group('agents')]
[no-cd]
deckbench *args:
    RUSTFLAGS="{{ search_cpu }}" {{ measure_priority }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- deckbench "$@"

# Play a campaign plan's stages unattended and write one report (<plan.json> [--hours N] [--smoke] [--accept-commit])
[group('agents')]
[no-cd]
campaign *args:
    commit=$(git -C {{ quote(justfile_directory()) }} rev-parse HEAD); \
    RUSTFLAGS="{{ campaign_cpu }}" {{ campaign_awake }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- campaign --commit "$commit" "$@"

# Fit the board evaluation on games between the frozen expert and greedy (--games N, --seed N)
[group('agents')]
[no-cd]
eval-fit *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- eval-fit "$@"

# Fit rollout values to accepted paired overrides from ladder match directories
[group('agents')]
[no-cd]
fit *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main -- fit "$@"

# Score a small value model against the search's own estimate on ladder match directories
[group('agents')]
[no-cd]
value-test *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main -- value-test "$@"

# The ladder's start positions, cut from champion games at low priority: build [--games N] [--seed N] [--work 3M] [--deck KEY] [--out DIR] [--resume], or sample [--count N] DIR
[group('agents')]
[no-cd]
positions *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main -- positions "$@"

# A challenger's differing moves over the champion's last match, re-searched (<challenger> <match-dir> --vs NAME, --recheck N, --work 3M, --games N)
[group('agents')]
[no-cd]
screen *args:
    RUSTFLAGS="{{ search_cpu }}" {{ measure_priority }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- screen "$@"

# The blunder suite against an agent, the champion by default, at low priority ([agent] --work 3M,30M, --seeds 5, --only NAME,..., --json FILE)
[group('agents')]
[no-cd]
blunders *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- blunders "$@"

# Compare paired rollouts and search branches at a blunder-suite position ([--family FAMILY] [--tree --work 3M --seed 0])
[group('agents')]
[no-cd]
why *args:
    RUSTFLAGS="{{ search_cpu }}" {{ low }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main -- why "$@"

# Report both blunder suites and their totals without a verdict (<challenger> --claims NAME,...|none [--vs NAME] [--out DIR] [--seeds 10] [--work 3M,30M])
[group('agents')]
[no-cd]
gate *args:
    RUSTFLAGS="{{ search_cpu }}" {{ measure_priority }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- gate "$@"

# Discover candidate blunders for later LLM review; six hours by default (--hours 6, --out DIR, --seed N, --inspect CASE.json)
[group('agents')]
[no-cd]
blunder-hunt *args:
    RUSTFLAGS="{{ search_cpu }}" {{ awake }} cargo run --quiet --profile search --manifest-path {{ quote(justfile_directory() / "Cargo.toml") }} -p vellum_cli_main --features frozen-opponent -- blunder-hunt "$@"

# Physical disk usage on macOS, counting APFS clones once (--details for individual paths)
[group('checks')]
disk-usage *args:
    @{{ vl }} disk-usage "$@"

# The tools' tests
[group('test')]
test-py *args:
    cd tools && uv run --quiet pytest "$@"

# The file-event daemon's memory footprint, and whether the watchdog that restarts it is installed
[group('checks')]
fseventsd:
    {{ vl }} fseventsd

# Read Rust by symbol (`outline <file>`, `show <symbol>...`, `uses <symbol>`; --in <path>, --full)
[group('checks')]
[no-cd]
[no-exit-message]
code *args:
    @{{ vl_anywhere }} code "$@"

# Edit one file in an Ignite build tree, run formatters, and land it (`just edit <path>`)
[group('checks')]
[no-cd]
edit *args:
    @{{ vl_anywhere }} edit "$@"

# Format everything: black, rustfmt, mdformat (80 columns), the oracle lists, the justfile
[group('checks')]
fmt:
    uv run --quiet --project tools black --quiet tools efficiency
    cd engine && uv run --quiet --project ../tools python -m vellum_tools.card_rustfmt
    {{ vl }} client fmt
    python3 tools/src/vellum_tools/oracle_lists.py data/oracle-divergences.json data/oracle-unconfirmed.json
    just --fmt --unstable
    git ls-files -co --exclude-standard '*.md' | grep -v -e '^.agents/' | xargs uv run --quiet --project tools mdformat
