"""Play client checks using the shared binaries and recording pack."""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from collections.abc import Callable, Sequence
from pathlib import Path

from .. import card_files, card_store, paths, workspace
from ..client import gate, pack, purity
from ..client import paths as client_paths
from ..system import WINDOWS, exe, write_atomic_text
from . import Listed, Result, listed, report
from .client_build import build, nextest, recordings, recordings_selection, run_out
from .rust import asked, clippy_command, clippy_env, parse_packages, unformatted
from .rust import clippy_run as run_clippy

WORKSPACE: Path = client_paths.WORKSPACE
# The folder of the programs a check runs. The `test` profile builds into client/target/debug, as
# `dev` does, and Ignite gives a check a copy of that folder's programs that no build replaces
# while the check runs. Both client products copy `record`, so it finds the copy of either.
DEBUG: Path = paths.built_program(paths.REPO, "client/target/debug/record").parent

# The crates that build `record`, `client` and `gate`.
RECORDING_CRATES: tuple[str, ...] = ("vellum_inspect", "vellum_record")
CARDS: Path = paths.REPO / "engine" / "cards"
DECKS: Path = paths.REPO / "docs" / "sample-decks"
# The keys of `vellum_card_names::decks::TEST_DECKS`: each names the deck file
# `docs/sample-decks/<key>.txt`, and a fixture's `decks` may use it.
TEST_DECKS: tuple[str, ...] = (
    "dimir-hogaak",
    "legacy-omni-aluren",
    "legacy-jeskai-control",
    "legacy-deadguy-ale",
    "legacy-eldrazi-aggro",
    "legacy-lands",
    "legacy-badgermole-elves",
    "legacy-doomsday",
)

INTERFACE_FAMILY = "client-interface"
NIGHTLY_INTERFACE = "client-interface-nightly"
FRAME_LIMITS_FAMILY = "client-interface-frame-limits"
FRAME_LIMITS = f"{FRAME_LIMITS_FAMILY}:corpus"
BUDGET_SUITES: dict[str, str] = {
    FRAME_LIMITS_FAMILY: FRAME_LIMITS,
    "client-gate": "client-gate:boards",
}


# What a recording reads.


RECORDING_FAMILIES: tuple[str, ...] = (
    NIGHTLY_INTERFACE,
    INTERFACE_FAMILY,
    FRAME_LIMITS_FAMILY,
    "client-corpus",
    "client-corpus-coverage",
    "client-gate",
    "client-frame-counts",
    "client-frame-trend",
)


def recording_inputs(repo: Path) -> list[str]:
    """Check that replay families inherit the recorder and inspector's library inputs."""
    manifest = tomllib.loads((repo / "ignite/checks/client.toml").read_text())
    product_inputs = set(manifest["product"]["client-headless"]["inputs"])
    required = {f"crate-lib:{crate}" for crate in RECORDING_CRATES}
    found = [
        f"ignite/checks/client.toml: product.client-headless is missing {pattern}"
        for pattern in sorted(required - product_inputs)
    ]
    for name in RECORDING_FAMILIES:
        if "client-headless" not in manifest["family"][name].get("needs", []):
            found.append(
                f"ignite/checks/client.toml: {name} must need the client-headless product"
            )
    return found


def card_names() -> dict[str, str]:
    """Each card file by its card's name and by each face's name, from the card store."""
    files = [path.relative_to(paths.REPO) for path in card_files.files(CARDS)]
    with card_store.Store(card_store.STORE) as store:
        names = card_files.Inventory(store).names(files, whole=True)
    found: dict[str, str] = {}
    for path, name in zip(files, names, strict=True):
        if name is not None:
            for spelled in [name, *name.split(" // ")]:
                found[spelled] = path.as_posix()
    return found


def recording_cards(
    seen: dict[str, set[str]], names: dict[str, str], decks: dict[str, set[str]]
) -> dict[str, list[str]]:
    """The card files each recording plays, by recording: those whose card a message of it
    names, from either seat (`seen` holds the names each recording's messages spell, from
    [`pack.names_in`]), and those of the decks its fixture plays from (`decks`, from
    [`pack.fixture_decks`])."""
    found: dict[str, list[str]] = {}
    for recording, spelled in seen.items():
        cards = set(decks.get(recording, set()))
        cards |= {names[s] for s in spelled if s in names}
        found[recording] = sorted(cards)
    return found


def pack_path(*groups: str) -> Path:
    """The present recordings pack, whose path `record` prints last: the full one, or with
    `groups` one that holds at least those."""
    return recordings(DEBUG, *groups)


def pack_name() -> str:
    """The recordings pack's file name."""
    return pack_path().name


def fixture_deck_cards(names: dict[str, str]) -> dict[str, set[str]]:
    defined = json.loads(
        (paths.REPO / client_paths.FIXTURE_DEFINITIONS).read_text(encoding="utf-8")
    )["fixtures"]
    decks = {d.name: d.read_text(encoding="utf-8") for d in sorted(DECKS.glob("*.txt"))}
    for key in TEST_DECKS:
        decks[key] = (DECKS / f"{key}.txt").read_text(encoding="utf-8")
    return pack.fixture_decks(defined, decks, sorted(set(names.values())))


def cards_by_recording(*groups: str) -> dict[str, list[str]]:
    """[`recording_cards`] for every recording in the pack [`pack_path`] gives. The pack's name is a hash
    of everything a recording reads, so the result is kept beside it in The client's cache, as
    `ignite-cards-<pack>.json`. The pack is read here rather than through `client export`, which
    wrote 450 MB of files and took 8 CPU-seconds, run on few threads while the machine is busy.
    The screens and stress boards that `client` makes itself are not in the pack, so they read no
    card file: `vellum_inspect` links no card crate."""
    return cards_for_pack(pack_path(*groups), keep_seen=not groups)


def cards_for_pack(
    path: Path, moments: set[str] | None = None, *, keep_seen: bool = True
) -> dict[str, list[str]]:
    """Resolve card inputs for the whole pack or for named moments across all their seats."""
    if moments is not None and not moments:
        return {}
    kept = client_paths.cache() / f"ignite-cards-{path.name}.json"
    if kept.exists():
        cached: dict[str, list[str]] = json.loads(kept.read_text())
        if moments is not None:
            return {name: cached[name] for name in moments if name in cached}
        return cached
    names = card_names()
    by_deck = fixture_deck_cards(names)
    select = None if moments is None else lambda name, _seat: name in moments
    try:
        entries = pack.read_file(path, select)
    except ValueError as error:
        raise SystemExit(f"{path}: {error}") from error
    found = recording_cards(
        pack.names_seen(entries, names, keep=keep_seen and moments is None),
        names,
        by_deck,
    )
    if moments is not None:
        return found
    try:
        write_atomic_text(kept, json.dumps(found))
    except PermissionError:
        if not (WINDOWS and kept.is_file()):
            raise
    return found


def client_text(arguments: list[str]) -> str:
    done = run_out([str(exe(DEBUG / "client")), *arguments])
    if done.returncode != 0:
        raise SystemExit(
            done.stderr.strip() or f"client {arguments[0]}: exit {done.returncode}"
        )
    return done.stdout


# The interface tests.


INTERFACE_VARIANTS: dict[str, tuple[str, ...]] = {
    "doubled": ("--locale", "doubled"),
    "japanese": ("--locale", "japanese"),
    "@150": ("--font-scale", "150"),
}


def test_names(*groups: str) -> list[str]:
    """List variants together so they share the inspector's recording seat counts."""
    command = ["test", "--list", "--variants", ",".join(INTERFACE_VARIANTS)]
    if groups:
        command += [pack.GROUPS, ",".join(groups)]
    output = client_text(command)
    return [name.removeprefix("client:") for name in output.split()]


def split_variant(test: str) -> tuple[str, tuple[str, ...]]:
    """The test's name without any variant suffix, and the CLI flags for that variant."""
    base, _, suffix = test.rpartition("/")
    flags = INTERFACE_VARIANTS.get(suffix)
    return (base, flags) if flags else (test, ())


def recording_of(test: str) -> str:
    """The recording an interface test plays: its name without the seat, window and any
    variant suffix."""
    return split_variant(test)[0].rsplit("/", 2)[0]


def load_test_faults(root: Path | None = None) -> dict[str, object]:
    """Every listed interface-test fault allowance across `data/client/test-faults/*.json`."""
    faults_dir = (paths.REPO if root is None else root) / "data/client/test-faults"
    merged: dict[str, object] = {}
    if not faults_dir.is_dir():
        return merged
    for file in sorted(faults_dir.glob("*.json")):
        part = json.loads(file.read_text())["tests"]
        if isinstance(part, dict):
            merged.update(part)
    return merged


def interface_list(
    stage: str = "legacy",
    family: str = INTERFACE_FAMILY,
    groups: Sequence[str] = (),
    *,
    inventory: list[str] | None = None,
) -> list[Listed]:
    """List each scene, or each one in `groups`, with its card inputs and a digest of its
    allowance and layout."""
    from .client_profile_digests import ProfileDigests
    from .interface_matrix import Replay, select, static_cards_by_recording

    faults = load_test_faults()
    profiles = ProfileDigests(paths.REPO / "data/client/profiles")
    rows: list[Listed] = []
    names = test_names(*groups) if inventory is None else inventory
    if not groups and (inventory is not None or os.environ.get(pack.MANIFEST_ENV)):
        all_cards = card_names()
        cards = static_cards_by_recording(
            {recording_of(name) for name in names},
            all_cards,
            fixture_deck_cards(all_cards),
        )
    else:
        cards = cards_by_recording(*groups)
    chosen = select(names, stage, paths.REPO, split_variant, cards)
    for name, required, sampled in chosen:
        recording, _, window = split_variant(name)[0].rsplit("/", 2)
        rows.append(
            Replay(
                f"{family}:{name}",
                cards.get(recording, []),
                digest=profiles.digest(window, faults.get(f"client:{name}")),
                candidate_required=required,
                rule_sample=sampled,
            )
        )
    return rows


def frame_limits_list() -> list[Listed]:
    """The corpus-wide check reads the union of the ordinary checks' card files."""
    cards = cards_by_recording()
    every = sorted({c for t in test_names() for c in cards.get(recording_of(t), [])})
    return [Listed(FRAME_LIMITS, every)]


def interface_results(
    output: dict[str, object], wanted: list[str], family: str = INTERFACE_FAMILY
) -> list[Result]:
    """Each wanted check's result from `b3d test --json`'s output: a test passes or fails by its
    entry in `results`, which counts a fault over the list of allowed faults. A test the run
    did not play is left out, so incomplete.
    """

    def rows(key: str) -> list[object]:
        found = output.get(key)
        return found if isinstance(found, list) else []

    outcomes: dict[str, str] = {}
    for row in rows("results"):
        if isinstance(row, dict):
            outcomes[str(row["test"]).removeprefix("client:")] = str(row["outcome"])
    messages: dict[str, list[str]] = {}
    for why in rows("over_listed"):
        for test in outcomes:
            if test in str(why):
                messages.setdefault(test, []).append(str(why))
    for fault in rows("faults"):
        if isinstance(fault, dict) and "test" in fault:
            test = str(fault["test"]).removeprefix("client:")
            messages.setdefault(test, []).append(json.dumps(fault))
    results: list[Result] = []
    for name in wanted:
        check = f"{family}:{name}"
        if name in outcomes:
            text = "\n".join(messages.get(name, []))
            if outcomes[name] == "fail" and not text:
                text = f"just client test {name}"
            results.append(Result(check, outcomes[name], text))
    return results


def interface_run(
    checks: list[str], family: str = INTERFACE_FAMILY, group: bool = False
) -> list[Result]:
    wanted = asked(family, checks)
    if not wanted:
        return []
    # Consecutive widths for the same seat share a decoded recording in the inspector.
    order = (
        sorted(wanted, key=lambda name: split_variant(name)[0].rsplit("/", 1)[0])
        if group
        else wanted
    )
    output = replay_output(["--tests-file", "-"], "\n".join(order))
    return interface_results(output, wanted, family) if output is not None else []


def replay_output(
    arguments: list[str], input: str | None = None
) -> dict[str, object] | None:
    command = [str(exe(DEBUG / "client")), "test", *arguments, "--json"]
    # stderr goes straight to ours, so progress lines reach Ignite's log while the command runs.
    done = run_out(command, input=input, stderr=None)
    try:
        output = json.loads(done.stdout)
    except json.JSONDecodeError:
        print(done.stdout, file=sys.stderr)
        return None
    return output if isinstance(output, dict) else None


def frame_limits_run(checks: list[str]) -> list[Result]:
    output = replay_output(["--frame-limits"]) if FRAME_LIMITS in checks else None
    if output is None:
        return []
    tests, over = output.get("tests"), output.get("over_limits")
    if not isinstance(tests, int) or tests <= 0 or not isinstance(over, list):
        return []
    return [Result(FRAME_LIMITS, "fail" if over else "pass", "\n".join(map(str, over)))]


# The native frame gate.


def gate_boards() -> list[str]:
    done = run_out([str(exe(DEBUG / "gate")), "--list"])
    if done.returncode != 0:
        raise SystemExit(done.stderr.strip())
    return done.stdout.split()


def gate_list() -> list[Listed]:
    """One check per gated board, each reading the card files of its recording, if it has one
    (the stress boards are made by `vellum_inspect` and have none)."""
    from .. import calibration
    from ..client import frame_profiles

    cards = cards_by_recording()
    digest = ""
    try:
        digest = frame_profiles.native().digest
    except calibration.SetupError as error:
        print(f"client-gate setup: {error}", file=sys.stderr)
    return [
        Listed(f"client-gate:{b}", cards.get(b, []), digest=digest)
        for b in gate_boards()
    ]


def gate_results(output: str, wanted: list[str], budgets: gate.Budgets) -> list[Result]:
    """Each wanted board's result from the `gate` program's output and its budgets."""
    boards = {b.name: b for b in gate.parse(output)}
    enhanced = {t.name: t for t in gate.parse_enhanced(output)}
    particles = budgets["enhanced"].get("particles")
    results: list[Result] = []
    for name in wanted:
        board = boards.get(name)
        if board is None:
            continue
        tiered = enhanced.get(name)
        lines = gate.failures([board], budgets["boards"])
        if tiered is not None:
            lines += gate.enhanced_failures(
                [board], [tiered], particles["max"] if particles else None
            )
        if lines:
            results.append(Result(f"client-gate:{name}", "fail", "\n".join(lines)))
        elif tiered is not None:
            results.append(Result(f"client-gate:{name}", "pass"))
    return results


def gate_run(checks: list[str]) -> list[Result]:
    from .. import calibration
    from ..client import frame_profiles

    wanted = asked("client-gate", checks)
    if not wanted:
        return []
    try:
        budgets = gate.profile_budgets(gate.read_budgets(), frame_profiles.native())
    except calibration.SetupError as error:
        return [
            Result(f"client-gate:{name}", "incomplete", str(error)) for name in wanted
        ]
    command = [str(exe(DEBUG / "gate"))]
    for name in wanted:
        command += ["--board", name]
    done = run_out(command)
    status = f"gate exited with status {done.returncode}"
    results: list[Result] = []
    missing = f"{status} without a complete Baseline and Enhanced board result"
    if done.returncode == 0:
        try:
            results = gate_results(done.stdout, wanted, budgets)
        except (KeyError, TypeError, ValueError) as error:
            missing = f"{status} with invalid board output: {error}"
    reported = {result.check for result in results}
    for check in checks:
        if check.startswith("client-gate:") and check not in reported:
            results.append(Result(check, "incomplete", missing))
    if (
        any(result.outcome == "incomplete" for result in results)
        and done.stdout.strip()
    ):
        print(done.stdout.rstrip()[-4000:], file=sys.stderr)
    if done.stderr.strip():
        print(done.stderr.rstrip(), file=sys.stderr)
    for result in results:
        if result.message:
            print(f"{result.check}: {result.message}", file=sys.stderr)
    return results


def frame_counts_list() -> list[Listed]:
    from . import client_frame_counts

    return client_frame_counts.list_checks()


def frame_counts_run(checks: list[str]) -> list[Result]:
    from . import client_frame_counts

    return client_frame_counts.run(checks)


# Formatting, clippy and the source rules.


def packages() -> list[str]:
    done = run_out(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"]
    )
    if done.returncode != 0:
        raise SystemExit(done.stderr.strip())
    return [p.name for p in parse_packages(done.stdout, paths.REPO, "client")]


def package_dirs() -> dict[str, str]:
    done = run_out(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"]
    )
    if done.returncode != 0:
        raise SystemExit(done.stderr.strip())
    return {p.name: p.dir for p in parse_packages(done.stdout, paths.REPO, "client")}


def format_results(
    returncode: int, output: str, dirs: dict[str, str], wanted: list[str]
) -> list[Result]:
    """Each wanted package's result from `cargo fmt --check`: it fails when a file in its
    directory has a diff."""
    bad = unformatted(output)
    results: list[Result] = []
    for name in wanted:
        if name not in dirs:
            continue
        root = (paths.REPO / dirs[name]).resolve()
        mine = {f: line for f, line in bad.items() if f.resolve().is_relative_to(root)}
        check = f"client-format:{name}"
        if not mine:
            results.append(Result(check, "pass" if returncode == 0 or bad else "fail"))
            continue
        first, line = next(iter(mine.items()))
        listing = "\n".join(
            f.resolve().relative_to(paths.REPO).as_posix() for f in mine
        )
        where = first.resolve().relative_to(paths.REPO).as_posix()
        message = f"not formatted (run `just fmt`):\n{listing}"
        results.append(Result(check, "fail", message, f"{where}:{line}"))
    return results


def format_run(checks: list[str]) -> list[Result]:
    wanted = asked("client-format", checks)
    dirs = package_dirs()
    chosen = [w for w in wanted if w in dirs]
    if not chosen:
        return []
    done = run_out(["cargo", "fmt", "--check", *[a for n in chosen for a in ("-p", n)]])
    return format_results(done.returncode, done.stdout, dirs, chosen)


# Where this family built before it shared the engine's directory. No product declares it now, so
# Ignite's cleanup never frees its 10 GB. Remove this once every tree has built past December 2026.
RETIRED_CLIPPY_TARGET: Path = WORKSPACE / "target" / "clippy"


def clippy_build(scope: Sequence[str] = ()) -> int:
    shutil.rmtree(RETIRED_CLIPPY_TARGET, ignore_errors=True)
    return subprocess.run(
        clippy_command(scope, client=True),
        cwd=paths.ENGINE,
        env=clippy_env(client=True),
        check=False,
    ).returncode


def clippy_run(checks: list[str]) -> list[Result]:
    return run_clippy(checks, workspace=WORKSPACE, family="client-clippy", client=True)


def source_run(checks: list[str]) -> list[Result]:
    results: list[Result] = []
    for name in asked("client-source", checks):
        rule = SOURCE_RULES.get(name)
        if rule is None:
            continue
        found = rule(paths.REPO)
        results.append(
            Result(
                f"client-source:{name}", "fail" if found else "pass", "\n".join(found)
            )
        )
    return results


# A manual listing or an older daemon may list before building its product.
LIST_NEEDS_BUILD: frozenset[str] = frozenset(
    {
        INTERFACE_FAMILY,
        NIGHTLY_INTERFACE,
        FRAME_LIMITS_FAMILY,
        "client-gate",
        "client-frame-counts",
    }
)


def frame_trend_run(checks: list[str]) -> list[Result]:
    from . import client_frame_trend

    return client_frame_trend.run(checks)


def budget_sample_name(family: str) -> str:
    """Offer one sample per verified commit without building the client to list it."""
    from ..client.trend import current_commit

    return f"{BUDGET_SUITES[family]}/{current_commit()}"


def budget_sample_run(family: str, check: str) -> Result:
    current = budget_sample_name(family)
    if check != current:
        # A saved idle run can start again after the verified checkout moves.
        return Result(check, "incomplete", f"Checkout now offers {current}.")
    if family == FRAME_LIMITS_FAMILY:
        results = frame_limits_run([FRAME_LIMITS])
    else:
        results = gate_run([f"client-gate:{board}" for board in gate_boards()])
    if not results:
        return Result(check, "incomplete", "The native runner did not report a sample.")
    problems = [row for row in results if row.outcome != "pass"]
    if not problems:
        return Result(check, "pass")
    message = "\n".join(f"{row.check}: {row.message}" for row in problems)
    outcome = "fail" if any(row.outcome == "fail" for row in problems) else "incomplete"
    return Result(check, outcome, message)


def _validation():  # type: ignore[no-untyped-def]
    from . import client_validation

    return client_validation


def _corpus_references(repo: Path) -> list[str]:
    from . import recording_references

    return recording_references.static_problems(repo)


def _windows():  # type: ignore[no-untyped-def]
    from . import client_windows

    return client_windows


def corpus_cards(repo: Path) -> list[str]:
    from ..client import corpus

    return corpus.unnamed_cards(
        (repo / "data/client/corpus.txt").read_text(encoding="utf-8"),
        json.loads((repo / corpus.UNRECORDED).read_text(encoding="utf-8"))["cards"],
    )


SOURCE_RULES: dict[str, Callable[[Path], list[str]]] = {
    **purity.SOURCE_RULES,
    "recording-inputs": recording_inputs,
    "corpus-references": _corpus_references,
    "corpus-cards": corpus_cards,
    "lockfile": lambda repo: _validation().lockfile_problems(repo),
}

SOURCE_INPUTS: dict[str, list[str]] = {
    **purity.SOURCE_INPUTS,
    "lockfile": [
        "Cargo.lock",
        "Cargo.toml",
        "client/.cargo/config.toml",
        "client/crates/*/Cargo.toml",
        "engine/crates/*/Cargo.toml",
        "engine/cards/*/Cargo.toml",
        ".cargo/config.toml",
        "rust-toolchain.toml",
    ],
    "recording-inputs": ["ignite/checks/client.toml"],
    "corpus-cards": [
        "engine/cards/*/*/*.rs",
        "data/client/corpus.txt",
        "data/unrecorded-cards.json",
        "tools/src/vellum_tools/card_files.py",
        "tools/src/vellum_tools/client/corpus.py",
        "tools/src/vellum_tools/ignite/script.py",
        "tools/src/vellum_tools/provisional.py",
    ],
    "corpus-references": [
        "engine/cards/*/*/*.rs",
        "data/client/corpus.txt",
        "data/client/fixtures.json",
        "tools/src/vellum_tools/ignite/recording_references.py",
        "tools/src/vellum_tools/ignite/script.py",
    ],
}

LISTS: dict[str, Callable[[], list[Listed]]] = {
    "client-format": lambda: [
        Listed(f"client-format:{n}", [f"{d}/**"]) for n, d in package_dirs().items()
    ],
    "client-clippy": lambda: [
        Listed(f"client-clippy:{n}", [f"crate:{n}"], n) for n in packages()
    ],
    "client-windows-build": lambda: [Listed(_windows().CHECK)],
    "client-windows-test": lambda: _windows().test_checks(),
    "client-source": lambda: [
        Listed(f"client-source:{name}", SOURCE_INPUTS[name]) for name in SOURCE_RULES
    ],
    "client-validation": lambda: _validation().checks(),
    "client-boundary": lambda: [Listed("client-boundary:typecheck")],
    INTERFACE_FAMILY: interface_list,
    FRAME_LIMITS_FAMILY: frame_limits_list,
    "client-gate": gate_list,
    "client-frame-counts": frame_counts_list,
    # An exploration family's checks come from `next`.
    "client-frame-trend": lambda: [],
}

RUNS: dict[str, Callable[[list[str]], list[Result]]] = {
    "client-format": format_run,
    "client-clippy": clippy_run,
    "client-windows-build": lambda c: _windows().run(WORKSPACE, c),
    "client-windows-test": lambda c: _windows().run_tests(WORKSPACE, c),
    "client-source": source_run,
    "client-validation": lambda c: _validation().run(DEBUG, c),
    # A failed Cargo check fails the required product before this adapter runs.
    "client-boundary": lambda checks: [
        Result(name, "pass") for name in checks if name == "client-boundary:typecheck"
    ],
    INTERFACE_FAMILY: interface_run,
    FRAME_LIMITS_FAMILY: frame_limits_run,
    "client-gate": gate_run,
    "client-frame-counts": frame_counts_run,
    "client-frame-trend": frame_trend_run,
}


def main(args: list[str]) -> int:
    recordings.cache_clear()
    recordings_selection.cache_clear()
    try:
        return dispatch(args)
    finally:
        recordings.cache_clear()
        recordings_selection.cache_clear()


def dispatch(args: list[str]) -> int:
    # A trend listing only reads the current revision and calibration.
    # Corpus sweeps select their own packs.
    lists_recordings = args[1:2] == ["list"] and args[0] in LIST_NEEDS_BUILD
    runs_recordings = (
        args[1:2] == ["run"]
        and args[0] in RECORDING_FAMILIES
        and args[0] not in ("client-corpus", "client-corpus-coverage")
    )
    if lists_recordings or runs_recordings:
        if lists_recordings and not exe(DEBUG / "record").is_file():
            built = build(to_stderr=True, headless=True)
            if built != 0:
                return built
        interface = args[0] in (INTERFACE_FAMILY, NIGHTLY_INTERFACE)
        selection: tuple[str, ...] = ()
        if interface:
            from .interface_matrix import (
                manifest_names,
                requested_groups,
                requested_recordings,
                uses_manifest,
            )

            if uses_manifest(args):
                try:
                    names = manifest_names(
                        paths.REPO,
                        exe(DEBUG / "record"),
                        exe(DEBUG / "client"),
                        INTERFACE_VARIANTS,
                        test_names,
                    )
                except (OSError, subprocess.CalledProcessError) as error:
                    print(f"Cannot list recordings: {error}", file=sys.stderr)
                    return 1
                return command(args, inventory=names)
            if runs_recordings:
                recs = requested_recordings(args, recording_of)
                if recs == ():
                    return command(args)
                if recs is not None:
                    selection = (pack.RECORDINGS, *recs)
            elif groups := requested_groups(args):
                selection = (pack.GROUPS, *groups)
        try:
            selected = recordings_selection(DEBUG, *selection)
        except (OSError, subprocess.CalledProcessError, IndexError) as error:
            print(f"Cannot prepare recordings: {error}", file=sys.stderr)
            return 1
        if interface:
            # The recorder has already hashed the sources. Give the inspector the path
            # even for a full pack so it need not hash every card and engine file again.
            with pack.using(selected):
                return command(args)
    return command(args)


def command(args: list[str], *, inventory: list[str] | None = None) -> int:
    match args:
        case ["client-interface", "groups"]:
            from .interface_matrix import interface_groups

            print(json.dumps(interface_groups(paths.REPO)))
            return 0
        case ["headless"]:
            return build(headless=True)
        case ["tests", "cargo", "nextest", "run", *rest]:
            return nextest(DEBUG, ["cargo", "nextest", "run", *rest])
        case ["build"]:
            return build()
        case ["client-clippy", "build", *scope]:
            return clippy_build(scope)
        case ["client-windows-build", "build"]:
            return _windows().build(WORKSPACE)
        case ["client-frame-trend", "list" | "next"]:
            from . import client_frame_trend

            for entry in client_frame_trend.next_checks():
                print(json.dumps(entry), flush=True)
            return 0
        case ["client-corpus-coverage", *rest]:
            from .client_corpus import coverage_main

            return coverage_main(rest, DEBUG)
        case ["client-corpus", *rest]:
            from .client_corpus import main as corpus_main

            return corpus_main(rest, DEBUG)
        case [family, "next"] if family in BUDGET_SUITES:
            listed([Listed(budget_sample_name(family))])
            return 0
        case [family, "run", check] if family in BUDGET_SUITES and check.startswith(
            f"{BUDGET_SUITES[family]}/"
        ):
            result = budget_sample_run(family, check)
            report([result])
            return int(result.outcome == "fail")
        case [family, verb, "--stage", stage, *names] if family in (
            INTERFACE_FAMILY,
            NIGHTLY_INTERFACE,
        ):
            from .interface_matrix import requested_groups

            groups = requested_groups(args) if verb == "list" else ()
            if (
                stage == "legacy"
                and family == INTERFACE_FAMILY
                and not groups
                and inventory is None
            ):
                return command([family, verb, *names])
            if verb == "list":
                from .interface_matrix import commit_day, daily_slice, emit

                rows = interface_list(stage, family, groups, inventory=inventory)
                if family == NIGHTLY_INTERFACE and names != ["--all"]:
                    rows = daily_slice(rows, commit_day(paths.REPO), recording_of)
                emit(rows)
                return 0
            if verb != "run":
                return 1
            results = interface_run(names, family, group=True)
            report(results)
            return int(any(r.outcome == "fail" for r in results))
        case [family, "list"] if family in LISTS:
            listed(LISTS[family]())
            return 0
        case [family, "run", *checks] if family in RUNS:
            results = RUNS[family](checks)
            report(results)
            return int(any(r.outcome == "fail" for r in results))
        case _:
            families = ", ".join(LISTS)
            print(
                f"usage: vellum3d.py <family> list | <family> run <check>... | <exploration family> next | build\n"
                f"families: {families}",
                file=sys.stderr,
            )
            return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
