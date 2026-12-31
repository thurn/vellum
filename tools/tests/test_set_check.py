"""`just set check`, `seen` and `debt` on a small fake store and card tree, with the build, the
scenario binary, the oracles and the interface sweep replaced: nothing is built or played.
"""

from __future__ import annotations

import argparse
import json
import shlex
import os
import signal
import subprocess
from collections.abc import Callable, Iterator
from dataclasses import replace
from pathlib import Path
from unittest.mock import Mock

import pytest

from vellum_tools import (
    card,
    card_check,
    card_header,
    card_store,
    card_text,
    citations,
    count_relative,
    draft,
    draft_scope,
    file_length,
    git_changes,
    nearest,
    paths,
    provisional,
    rule_ownership,
    rulings,
    set_check,
    set_debt,
    set_plan,
)
from vellum_tools.card_ingest import driver, marker
from vellum_tools.card_ingest.report import Report
from vellum_tools.card_ingest.steps import build, render, ui

from .test_card_ingest import (
    BROKEN,
    FAILING,
    KEPT,
    OLD,
    TEXT,
    WEAK,
    WORDY,
    Commands,
    commands,
    sources,
)

__all__ = ["commands", "sources"]  # fixtures

# Its definition is one no other step finds wrong, and its scenario fails.
LOSING = "Loose Bear"
# Neither oracle plays any of its scenarios.
LONELY = "Bare Bear"
# A card file's own scenario that names a card it may not.
STRAY = "pub mod scenarios {}\n"
NAMES: list[str] = [KEPT, *BROKEN, WORDY, WEAK, FAILING, OLD, LOSING, LONELY]


class HandCommands(Commands):
    def __call__(
        self,
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        if args[:2] != [*build.COMMAND_RUN, "check"]:
            return super().__call__(args, cwd, env)
        self.ran.append(args)
        names = [args[i + 1] for i, a in enumerate(args) if a == "--card"]
        out = "".join(
            json.dumps(
                {
                    "card": n,
                    "outcome": "fail",
                    "failures": (["life 18, not 20"] if n == LOSING else [])
                    + ([f"{n} names Old Bear"] if self.strays(n) else []),
                    "unproven": ["a mutant survives"] if n == WEAK else [],
                }
            )
            + "\n"
            for n in names
        )
        return subprocess.CompletedProcess[str](args, 1, out, "")

    def strays(self, name: str) -> bool:
        """Whether the card's file has a scenario that names a card it may not."""
        path = self.path(name)
        return path.is_file() and STRAY in path.read_text()

    @staticmethod
    def played(name: str, engine: str) -> list[card_store.Json]:
        if name == LONELY:
            why = {"status": "unsupported", "reason": "no exporter"}
            return [{"card": name, "name": "generated a", **why}]
        # `Commands` fails a scenario of the weak card, which here only shows too little.
        asked = KEPT if name == WEAK else name
        return [{**s, "card": name} for s in Commands.played(asked, engine)]


def written(name: str, line: str = "") -> str:
    return f"//! {name}\n{card_header.END}\n{line}pub static CARD: CardDef = x;\n"


@pytest.fixture
def tree(
    sources: card.Sources,
    commands: Commands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> HandCommands:
    """Every card of `NAMES` that builds with a new file, and git and the rulings replaced."""
    fake = HandCommands(sources.cards, tmp_path / "oracle.json")
    monkeypatch.setattr(card_check, "command", fake)
    monkeypatch.setattr(paths, "REPO", tmp_path)
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path / "cache")
    monkeypatch.setattr(count_relative, "started_from", lambda: "base")

    def missing_blobs(root: Path, *args: str, stdin: str | None = None) -> bytes:
        return "".join(
            f"{spec} missing\n" for spec in (stdin or "").splitlines()
        ).encode()

    monkeypatch.setattr(git_changes, "git", missing_blobs)
    bulk = tmp_path / "rulings.jsonl"
    ruling = {"oracle_id": OLD, "published_at": "2020-01-01", "comment": "It draws."}
    bulk.write_text(json.dumps(ruling) + "\n")
    monkeypatch.setattr(card, "ruling_bulk", lambda: bulk)
    monkeypatch.setattr(rulings, "GROUPS", tmp_path / "groups.json")
    monkeypatch.setattr(card_text, "ALLOWLIST", tmp_path / "allowlist.json")
    for name in NAMES:
        if name not in BROKEN:
            fake.path(name).write_text(written(name))
    return fake


def check(sources: card.Sources, *names: str, **flags: bool) -> int:
    chosen = {"fast": False, "mark": False, "moments": False, **flags}
    made_up = replace(sources, ledger=sources.cards.parent / "ledger.json")
    return set_check.run(argparse.Namespace(names=list(names), **chosen), made_up)


def test_one_run_says_what_is_wrong_with_each_card_and_marks_the_others(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    for name in BROKEN:
        tree.path(name).write_text(written(name))
    before = {name: tree.path(name).read_text() for name in NAMES}
    assert check(sources, *NAMES, mark=True) == 1
    printed = capsys.readouterr().out
    for name in (*BROKEN, WORDY, FAILING, LOSING):
        assert f"FAIL  {name}" in printed
        assert tree.path(name).read_text() == before[name], "back, and not marked"
    assert "life 18, not 20" in printed
    words = {n: provisional.read(tree.path(n)) for n in (KEPT, WEAK, OLD, LONELY)}
    assert words == {
        KEPT: ("ui",),
        WEAK: ("proof", "ui"),
        OLD: ("oracle-gap", "rulings", "ui"),
        LONELY: ("no-oracle", "ui"),
    }
    assert f"Neither oracle confirmed anything about: {LONELY}." in printed
    # Each step ran once for the whole batch, and the oracles had only the cards that had not
    # failed yet.
    [oracle] = [args for args in tree.ran if "oracle" in args]
    assert {FAILING, KEPT} <= set(oracle)
    assert not {*BROKEN, WORDY, LOSING} & set(oracle)
    assert not list(sources.cards.glob("*/*/*.hidden"))


def test_mark_removes_the_entries_that_the_checked_cards_no_longer_need(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    pin = {"reason": "wording", "note": "n", "diff": []}
    other = {"Another Card": pin}
    card_text.ALLOWLIST.write_text(json.dumps({KEPT: pin, **other}), encoding="utf-8")
    assert check(sources, KEPT) == 0
    assert f"{KEPT} now matches its Oracle text" in capsys.readouterr().out
    assert KEPT in card_text.load(card_text.ALLOWLIST)
    assert check(sources, KEPT, mark=True) == 0
    assert f"removed the entry of {KEPT}" in capsys.readouterr().out
    assert card_text.load(card_text.ALLOWLIST) == other


@pytest.mark.parametrize("detect_changes", [False, True])
def test_preparation_is_shared_without_sharing_card_verdicts(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    detect_changes: bool,
) -> None:
    chosen = (KEPT, LOSING, WEAK)
    if detect_changes:
        root = paths.REPO / "engine" / "cards"
        root.parent.mkdir()
        sources.cards.rename(root)
        sources = replace(sources, cards=root)
        tree.cards = root
        changed = [tree.path(n).relative_to(paths.REPO).as_posix() for n in chosen]
        monkeypatch.setattr(set_check, "changed", lambda base: changed)
        names: list[str] = []
    else:
        names = [*(nearest.slug(n) for n in chosen), KEPT, nearest.slug(KEPT)]

    original_names: Callable[[card_store.Store, card_store.Kind], list[str]] = (
        card_store.Store.names
    )
    original_lookup: Callable[[card_store.Store, str], card_store.Json | None] = (
        card_store.Store.card
    )
    original_glob: Callable[[Path, str], Iterator[Path]] = Path.glob
    scans: list[Path] = []
    recovery_scans: list[Path] = []
    lookups: list[str] = []
    batches: list[list[str]] = []

    def names_in(store: card_store.Store, kind: card_store.Kind) -> list[str]:
        scans.append(store.path)
        return original_names(store, kind)

    def lookup(store: card_store.Store, name: str) -> card_store.Json | None:
        lookups.append(name)
        return original_lookup(store, name)

    def glob(path: Path, pattern: str) -> Iterator[Path]:
        if path == sources.cards and pattern.endswith(build.HIDDEN):
            recovery_scans.append(path)
        return original_glob(path, pattern)

    # Fake Git has a prior provisional card and two files new to the branch.
    prior = written(WEAK, "// Provisional (proof): x\n").encode()
    blob: bytes = f"object blob {len(prior)}\n".encode() + prior + b"\n"

    def read_base(root: Path, *args: str, stdin: str | None = None) -> bytes:
        if args[0] in ("diff", "ls-files"):
            return b""  # No Rust source differs, for the source checks.
        assert args == ("cat-file", "--batch")
        specs = (stdin or "").splitlines()
        batches.append(specs)
        return b"".join(
            (blob if spec.endswith("/weak_bear.rs") else f"{spec} missing\n".encode())
            for spec in specs
        )

    monkeypatch.setattr(card_store.Store, "names", names_in)
    monkeypatch.setattr(card_store.Store, "card", lookup)
    monkeypatch.setattr(git_changes, "git", read_base)
    monkeypatch.setattr(Path, "glob", glob)
    assert check(sources, *names, mark=True) == 1
    assert scans == [sources.store]
    assert recovery_scans == [sources.cards]
    if detect_changes:
        assert sorted(lookups) == sorted(chosen)
    assert batches == [
        sorted(
            f"base:{tree.path(n).relative_to(paths.REPO).as_posix()}" for n in chosen
        )
    ]
    printed = capsys.readouterr().out
    assert "2 of 3 cards pass" in printed
    assert f"FAIL  {LOSING}" in printed and "life 18, not 20" in printed
    assert provisional.read(tree.path(LOSING)) == ()
    assert provisional.read(tree.path(KEPT)) == ("ui",)
    assert provisional.read(tree.path(WEAK)) == ("proof",)

    scans.clear()
    tree.path(KEPT).write_text(written(KEPT) + STRAY)
    assert check(sources, *names, mark=True) == 1
    assert scans == [sources.store]
    printed = capsys.readouterr().out
    assert f"FAIL  {KEPT}" in printed and f"{KEPT} names Old Bear" in printed
    assert f"pass  {WEAK}" in printed
    assert provisional.read(tree.path(WEAK)) == ("proof",)


def test_a_card_that_fails_play_skips_the_oracles_and_the_interface(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    assert check(sources, LOSING) == 1
    printed = capsys.readouterr().out
    assert f"FAIL  {LOSING}" in printed and "life 18, not 20" in printed
    assert f"having failed first: {LOSING}." in printed
    assert f"just set check --fast {shlex.quote(LOSING)}" in printed
    assert [args for args in tree.ran if args[:2] == ["cargo", "build"]] == [
        build.COMMAND
    ]
    assert not any("oracle" in args for args in tree.ran)

    tree.ran.clear()
    assert check(sources, KEPT, LOSING) == 1
    [oracle] = [args for args in tree.ran if "oracle" in args]
    assert KEPT in oracle and LOSING not in oracle
    assert build.COMMAND in tree.ran


def test_mark_names_the_source_failures_of_changed_files_only(
    sources: card.Sources,
    tree: HandCommands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    changed = "engine/crates/x/src/changed.rs"
    untouched = "engine/crates/x/src/untouched.rs"
    cited = "/// [CR 999.9]: https://yawgatog.com/resources/magic-rules/#R9999\n"
    for rel in (changed, untouched):
        (tmp_path / rel).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / rel).write_text(cited + "//\n" * file_length.REFUSED)
    allowlist = tmp_path / "data" / "file-length-allowlist.json"
    allowlist.parent.mkdir(exist_ok=True)
    allowlist.write_text("{}")
    monkeypatch.setattr(file_length, "ALLOWLIST", allowlist)
    version = citations.Version("today", "url")
    monkeypatch.setattr(citations, "pinned", lambda root: version)
    monkeypatch.setattr(citations, "step_rules", lambda v, fetch: ({}, ""))
    long_python = "tools/src/vellum_tools/changed.py"
    old_python = "tools/src/vellum_tools/untouched.py"
    exempt_test = "tools/tests/test_long.py"
    for rel in (long_python, old_python, exempt_test):
        (tmp_path / rel).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / rel).write_text("#\n" * (file_length.REFUSED + 2))
    paths_changed: dict[str, str | None] = {}
    monkeypatch.setattr(git_changes, "changed_paths", lambda r, b: paths_changed)

    def run() -> tuple[int, str, tuple[str, ...]]:
        tree.path(KEPT).write_text(written(KEPT))
        code = check(sources, KEPT, mark=True)
        return code, capsys.readouterr().out, provisional.read(tree.path(KEPT))

    code, printed, words = run()
    assert (code, words) == (0, ("ui",))
    assert "untouched.rs" not in printed and "source:" not in printed
    paths_changed[changed] = None
    code, printed, words = run()
    assert (code, words) == (1, ("ui",))
    assert f"pass  {KEPT}" in printed
    assert f"{changed}: {file_length.REFUSED + 1} lines" in printed
    assert "lines out to end under" in printed
    assert f"{changed}:1: CR 999.9: no such rule" in printed
    assert "untouched.rs" not in printed

    paths_changed.update({long_python: None, exempt_test: None})
    code, printed, words = run()
    finding = f"{long_python}: {file_length.REFUSED + 2} lines"
    built = printed.index(f"pass  {KEPT}")
    assert code == 1
    assert finding in printed[:built] and finding in printed[built:]
    assert "untouched.py" not in printed and "test_long.py" not in printed


def test_mark_checks_rule_ownership_only_when_an_input_changes(
    sources: card.Sources,
    tree: HandCommands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    card_path = "engine/cards/test/card.rs"
    module = "engine/crates/vellum_rules/src/combat"
    shared = f"{module}/shared.rs"
    for rel, contents in {
        card_path: "// A card.\n",
        f"{module}/mod.rs": "//! Implements: CR 601.2\n",
        shared: "// CR 601.2\n",
        rule_ownership.ALLOWLIST: "[]",
        "data/file-length-allowlist.json": "{}",
    }.items():
        path = tmp_path / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
    monkeypatch.setattr(
        file_length, "ALLOWLIST", tmp_path / "data/file-length-allowlist.json"
    )
    citations.pin(tmp_path, citations.Version("today", "url"))
    release = citations.parse_rules(
        "601.2. Casting a spell.\n602.1. Activate an ability.\n"
    )
    load = Mock(return_value=(release, ""))
    monkeypatch.setattr(citations, "step_rules", load)
    audit = Mock(wraps=rule_ownership.check)
    monkeypatch.setattr(rule_ownership, "check", audit)
    changes = {card_path: None}
    monkeypatch.setattr(git_changes, "changed_paths", lambda r, b: changes)

    assert check(sources, KEPT, mark=True) == 0
    audit.assert_not_called()
    capsys.readouterr()

    load.reset_mock()
    changes[shared] = None
    assert check(sources, KEPT, mark=True) == 0
    load.assert_called_once()
    audit.assert_called_once_with(tmp_path, release)
    capsys.readouterr()

    (tmp_path / shared).write_text("// CR 601.2\n// CR 602.1\n")
    assert check(sources, KEPT, mark=True) == 1
    printed = capsys.readouterr().out
    assert "`source:rule-ownership` will refuse the landing" in printed
    assert (
        f"{shared}:2: CR 602.1 is outside the module's Implements declaration; "
        "use 'see' for a cross-reference" in printed
    )
    assert "source:citations" not in printed
    assert provisional.read(tree.path(KEPT)) == ("ui",)

    (tmp_path / shared).unlink()
    assert check(sources, KEPT, mark=True) == 1
    assert (
        f"{module}/mod.rs:1: declares CR 601.2 without an implementation citation"
        in (capsys.readouterr().out)
    )


@pytest.mark.parametrize(
    ("broken", "fast", "builds"),
    [
        (False, False, [build.COMMAND]),
        (False, True, [build.SCENARIO_COMMAND]),
        # A card that does not compile is hidden, and the others are built again.
        (True, False, [build.COMMAND, build.COMMAND]),
        (True, True, [build.SCENARIO_COMMAND, build.SCENARIO_COMMAND]),
    ],
)
def test_a_batch_builds_its_programs_once_for_each_set_of_files(
    sources: card.Sources,
    tree: HandCommands,
    broken: bool,
    fast: bool,
    builds: list[list[str]],
) -> None:
    chosen = [KEPT, OLD]
    if broken:
        name = next(iter(BROKEN))
        tree.path(name).write_text(written(name))
        chosen.append(name)
    assert check(sources, *chosen, fast=fast) == int(broken)
    assert [args for args in tree.ran if args[:2] == ["cargo", "build"]] == builds
    assert any("oracle" in args for args in tree.ran) != fast


def test_fast_stops_before_the_oracles(
    sources: card.Sources, tree: HandCommands
) -> None:
    assert check(sources, KEPT, fast=True) == 0
    [render] = [args for args in tree.ran if "render" in args]
    assert render == [*build.COMMAND_RUN, "render", "--json", KEPT]
    assert not any("oracle" in args for args in tree.ran)
    assert check(sources, KEPT, fast=True, mark=True) == 2


@pytest.mark.parametrize("fast_retry", [False, True])
def test_retry_builds_the_required_programs_and_checks_fresh_inputs(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    fast_retry: bool,
) -> None:
    shared: Path = sources.cards / "shared.txt"
    shared.write_text("before")
    path: Path = tree.path(LOSING)
    original: str = path.read_text()
    batches: list[list[str]] = []

    def command(
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        if args[:2] != [*build.COMMAND_RUN, "check"]:
            return tree(args, cwd, env)
        names = args[3::2]
        batches.append(names)
        if LOSING in names and path.read_text() == original:
            completed = tree([*build.COMMAND_RUN, "check", "--card", KEPT])
            done = completed.stdout if KEPT in names else ""
            return subprocess.CompletedProcess(
                args, 1, done + "{", "panicked at failing card"
            )
        result = tree(args, cwd, env)
        verdicts = [json.loads(line) for line in result.stdout.splitlines()]
        for verdict in verdicts:
            if verdict["card"] == LOSING:
                verdict["failures"] = []
            if verdict["card"] == KEPT:
                # The corrected card changes what a scenario on the unedited card proves.
                if shared.read_text() == "before":
                    verdict["unproven"] = ["a mutant survives with the corrected card"]
                else:
                    verdict["failures"] = ["shared failure"]
        result.stdout = "".join(json.dumps(v) + "\n" for v in verdicts)
        return result

    monkeypatch.setattr(card_check, "command", command)
    assert check(sources, KEPT, LOSING) == 1
    assert "play:crashed" in capsys.readouterr().out
    assert batches == [[KEPT, LOSING], [LOSING]]
    calls = tree.ran.copy()
    assert sum(args == build.COMMAND for args in calls) == 1
    oracle_calls = [args for args in calls if "oracle" in args]
    assert len(oracle_calls) == 1
    assert "--scenario-built" in oracle_calls[0]

    path.write_text(original + "// Correction\n")
    assert check(sources, KEPT, LOSING, fast=fast_retry) == 0
    printed = capsys.readouterr().out
    assert "play:crashed" not in printed
    assert f"pass  {KEPT}  (owes proof)" in printed
    shared.write_text("after")
    assert check(sources, KEPT, LOSING, fast=fast_retry) == 1
    printed = capsys.readouterr().out
    assert f"FAIL  {KEPT}\n" in printed and "shared failure" in printed
    assert batches == [[KEPT, LOSING], [LOSING], [KEPT, LOSING], [KEPT, LOSING]]
    retried = build.SCENARIO_COMMAND if fast_retry else build.COMMAND
    assert [args for args in tree.ran if args[:2] == ["cargo", "build"]] == [
        build.COMMAND,
        retried,
        retried,
    ]
    assert sum("oracle" in args for args in tree.ran) == (1 if fast_retry else 3)


def test_a_card_that_was_settled_may_not_become_unproven(
    sources: card.Sources, tree: HandCommands, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        set_check, "at_base", lambda paths, base: dict.fromkeys(paths, ())
    )
    assert check(sources, WEAK, mark=True) == 1
    assert provisional.read(tree.path(WEAK)) == ()
    # One that was provisional may still owe it, and nobody need look at it again.
    monkeypatch.setattr(
        set_check, "at_base", lambda paths, base: dict.fromkeys(paths, ("proof",))
    )
    assert check(sources, WEAK, mark=True) == 0
    assert provisional.read(tree.path(WEAK)) == ("proof",)


def test_a_card_may_land_with_a_fault_in_its_look_but_not_an_unreachable_prompt(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    faults: dict[str, list[str]] = {
        KEPT: ["step-shown"],
        WEAK: ["step-shown", "reachable"],
    }

    def look(cards: list[driver.Card], found: set_check.Verdicts, *_: object) -> None:
        for one in cards:
            for rule in faults.get(one.name, []):
                found.report.reject(one, "ui", f"{rule} fault", f"layout:{rule}")

    monkeypatch.setattr(set_check, "look", look)
    assert check(sources, KEPT, WEAK, mark=True) == 1
    printed = capsys.readouterr().out
    assert f"pass  {KEPT}  (owes ui)" in printed
    assert "layout:step-shown: step-shown fault" in printed
    assert provisional.read(tree.path(KEPT)) == ("ui",)
    assert f"FAIL  {WEAK}" in printed
    assert provisional.read(tree.path(WEAK)) == ()
    # A card that had passed the whole check may not gain such a fault.
    monkeypatch.setattr(
        set_check, "at_base", lambda paths, base: dict.fromkeys(paths, ())
    )
    tree.path(KEPT).write_text(written(KEPT))
    assert check(sources, KEPT, mark=True) == 1
    # One whose moments were seen owes `ui` again.
    line = "// Provisional (proof): x\n"
    monkeypatch.setattr(
        set_check, "at_base", lambda paths, base: dict.fromkeys(paths, ("proof",))
    )
    tree.path(KEPT).write_text(written(KEPT, line))
    assert check(sources, KEPT, mark=True) == 0
    assert provisional.read(tree.path(KEPT)) == ("ui",)


def test_an_unread_card_is_measured_again_and_fails_once_edited(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    path = tree.path(KEPT)
    path.write_text(marker.stamp(path.read_text(), ["proof", "oracle-gap"]))
    digits = marker.digits(path)
    assert check(sources, KEPT, mark=True) == 0
    # It owes no proof, no gap and no ruling any more, and still nobody has read it.
    assert provisional.read(path) == ("unread", "ui")
    assert marker.digits(path) == digits and marker.untouched(path)
    weak = tree.path(WEAK)
    weak.write_text(marker.stamp(weak.read_text()))
    assert check(sources, WEAK, mark=True) == 0
    assert provisional.read(weak) == ("unread", "proof", "ui")
    before = path.read_text() + "// edited\n"
    path.write_text(before)
    assert check(sources, KEPT, mark=True) == 1
    assert f"`just set read '{KEPT}'`" in capsys.readouterr().out
    assert path.read_text() == before
    named = argparse.Namespace(names=[KEPT], corpus=False)
    assert set_debt.run_read(named, sources) == 0
    assert provisional.read(path) == ("ui",) and marker.digits(path) is None
    assert check(sources, KEPT, mark=True) == 0


def test_seen_and_read_settle_a_card_in_either_order(
    sources: card.Sources, tree: HandCommands
) -> None:
    path = tree.path(KEPT)
    bare = path.read_text()
    named = argparse.Namespace(names=[KEPT], corpus=False)
    path.write_text(marker.stamp(bare))
    assert set_debt.run_seen(named, sources) == 0
    assert provisional.read(path) == ("unread", "rulings", "sampled")
    assert marker.untouched(path), "nobody has read it yet"
    assert set_debt.run_read(named, sources) == 0
    after = path.read_text()
    assert provisional.words(after) == ("rulings", "sampled")
    path.write_text(marker.stamp(bare))
    assert set_debt.run_read(named, sources) == 0
    assert set_debt.run_seen(named, sources) == 0
    assert path.read_text() == after


def test_the_digits_of_an_unread_file_outlive_an_edit() -> None:
    bare = written(KEPT)
    digits = provisional.hashed(bare.partition(card_header.END + "\n")[2])
    now = provisional.stamp(bare, ["unread", "ui"])
    # The digits outlive an edit, which they then show.
    edited = provisional.stamp(now + "// edited\n", ["unread", "proof"])
    assert provisional.split(edited).digits == digits
    # Without its digits the word still says that nobody has read the file.
    cut = now.replace(f"unread {digits}", "unread")
    assert marker.split(cut)[1] == ""


def test_each_card_is_played_once_a_run_and_an_edit_is_checked_again(
    sources: card.Sources, tree: HandCommands, capsys: pytest.CaptureFixture[str]
) -> None:
    repeated, changed = tree.path(KEPT), tree.path(OLD)
    repeated.write_text(repeated.read_text() + "pub mod scenarios {}\n")

    def playing() -> list[list[str]]:
        """The commands that played the cards' scenarios, apart from the oracles."""
        verbs = ([*build.COMMAND_RUN, "check"], [*build.COMMAND_RUN, "run"])
        found = [args for args in tree.ran if args[:2] in verbs]
        tree.ran.clear()
        return found

    once = [[*build.COMMAND_RUN, "check", "--card", KEPT, "--card", OLD]]
    assert check(sources, KEPT, OLD) == 1
    assert playing() == once, "a card with its own scenarios is not played again"
    printed = capsys.readouterr().out
    assert f"FAIL  {KEPT}" in printed and f"{KEPT} names Old Bear" in printed
    assert f"pass  {OLD}" in printed

    changed.write_text(changed.read_text() + STRAY)
    assert check(sources, KEPT, OLD) == 1
    assert playing() == once
    assert f"FAIL  {OLD}" in capsys.readouterr().out


def test_a_stopped_run_puts_every_file_back(
    sources: card.Sources, tree: HandCommands
) -> None:
    path = tree.path(KEPT)
    cards = set_check.named([KEPT], sources)
    with pytest.raises(SystemExit), set_check.hiding(cards):
        cards[0].remove()
        os.kill(os.getpid(), signal.SIGTERM)
    assert path.is_file()
    # A run that was killed outright left one hidden: the next one puts it back first.
    path.rename(path.with_name(path.name + ".hidden"))
    assert check(sources, KEPT, fast=True) == 0


def test_seen_settles_the_ui_and_debt_lists_what_is_left(
    sources: card.Sources,
    tree: HandCommands,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    assert check(sources, KEPT, WEAK, mark=True) == 0
    named = argparse.Namespace(names=[KEPT, WEAK], corpus=False)
    assert set_debt.run_seen(named, sources) == 0
    assert provisional.read(tree.path(KEPT)) == ("sampled",)
    assert check(sources, KEPT, WEAK, mark=True) == 0
    assert provisional.read(tree.path(WEAK)) == ("proof", "sampled"), "still seen"
    named.corpus = True
    assert set_debt.run_seen(named, sources) == 0
    assert "Provisional" not in tree.path(KEPT).read_text()

    with card_store.Store(sources.store) as store:
        records = store.cards([KEPT, WEAK, "Flip Bear"])
    monkeypatch.setattr(set_plan, "members", lambda code, store: records)
    capsys.readouterr()
    asked = argparse.Namespace(code="LEA", all=False, json=True)
    assert set_debt.run_debt(asked, sources) == 0
    assert json.loads(capsys.readouterr().out) == {
        KEPT: [],
        WEAK: ["proof"],
        "Flip Bear": ["unwritten"],
    }

    tree.path(OLD).write_text(marker.stamp(tree.path(OLD).read_text(), ["oracle-gap"]))
    asked.all = True
    assert set_debt.run_debt(asked, sources) == 2, "a set's code or --all, not both"
    asked.code = None
    capsys.readouterr()
    assert set_debt.run_debt(asked, sources) == 0
    owed = json.loads(capsys.readouterr().out)
    assert owed == {
        "unread": [OLD],
        "proof": [WEAK],
        "oracle-gap": [OLD],
        "no-oracle": [],
        "rulings": [OLD],
        "ui": [OLD],
    }
    asked.json = False
    assert set_debt.run_debt(asked, sources) == 0
    assert "unread          1  " in capsys.readouterr().out

    # The list takes every card that owes `proof` and loses no name.
    listed = tmp_path / provisional.UNPROVEN_LIST
    listed.parent.mkdir(exist_ok=True)
    listed.write_text("zz/gone/card\n", encoding="utf-8")
    write = argparse.Namespace(code=None, all=False, write_unproven=True)
    assert set_debt.run_debt(write, sources, tmp_path) == 0
    weak = tree.path(WEAK).relative_to(sources.cards).with_suffix("").as_posix()
    assert listed.read_text(encoding="utf-8") == f"{weak}\nzz/gone/card\n"


def test_the_line_goes_below_the_header_and_leaves_with_its_last_debt() -> None:
    assert provisional.HEADER_END == card_header.END
    text = written(KEPT)
    marked = provisional.stamp(text, ["ui", "proof"])
    assert provisional.words(marked) == ("proof", "ui")
    assert marked.index("// Provisional") > marked.index(card_header.END)
    assert provisional.words(provisional.stamp(marked, ["ui"])) == ("ui",)
    assert provisional.stamp(marked, []) == text
    with pytest.raises(ValueError):
        provisional.stamp(text, ["later"])


def test_the_moments_to_look_at_are_one_of_each_kind() -> None:
    names = [
        "a/cast",
        "b/generated-1-cast",
        "b/generated-12-cast",
        "b/generated-2-draw",
    ]
    assert set_check.kinds(names) == [
        ("a/cast", 1),
        ("b/generated-1-cast", 2),
        ("b/generated-2-draw", 1),
    ]


def test_missing_rulings_bulk_warns_and_does_not_fail_set_check(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    def unavailable() -> Path:
        raise ValueError(
            "Scryfall's rulings file is not cached and could not be fetched (offline)"
        )

    monkeypatch.setattr(card, "ruling_bulk", unavailable)
    assert check(sources, KEPT) == 0
    captured = capsys.readouterr()
    assert "skipping rulings check" in captured.err
    assert f"pass  {KEPT}" in captured.out


def test_look_reuses_the_cli_that_build_just_compiled(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    from contextlib import ExitStack
    from vellum_tools.card_ingest import driver
    from vellum_tools.card_ingest.report import Report
    from vellum_tools.card_ingest.steps import ui

    seen: list[bool] = []

    class FakeUi(ui.Ui):
        def __init__(
            self, baseline: Path | None = None, *, cli_built: bool = False
        ) -> None:
            super().__init__(baseline, cli_built=cli_built)
            seen.append(cli_built)

        def run(
            self, cards: list[driver.Card], report: Report, measure: bool
        ) -> list[driver.Card]:
            return cards

    monkeypatch.setattr(ui, "Ui", FakeUi)
    cards: list[driver.Card] = list(set_check.named([KEPT], sources))
    report = Report([KEPT])
    with ExitStack() as resources:
        set_check.look(cards, set_check.Verdicts(report), False, resources)
    assert seen == [True]


def test_a_card_file_that_names_its_card_wrongly_is_the_only_one_rejected(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A double-faced card's file that uses the constant of both faces builds a card whose name
    is not the one it is checked by. The renderer stops at it, and the others still render.
    """

    def record(name: str) -> dict[str, object]:
        return {"name": name, "faces": [{"name": name, "oracle_text": "Flying"}]}

    def renderer(
        args: list[str], *_: object, **__: object
    ) -> subprocess.CompletedProcess[str]:
        if LOSING in args:
            said = f'vellum_scenario: no card named "{LOSING}"'
            return subprocess.CompletedProcess(args, 2, "", said)
        faces = {"name": KEPT, "faces": [{"name": KEPT, "text": "Flying"}]}
        return subprocess.CompletedProcess(args, 0, json.dumps(faces) + "\n", "")

    monkeypatch.setattr(card_check, "command", renderer)
    cards = [
        driver.Card(name, Path(name), "cards", draft.Draft(""), record(name))
        for name in (LOSING, KEPT)
    ]
    report = Report(["cards"])
    passed = render.Render(scenario=["vellum_scenario"]).run(cards, report, True)
    assert [c.name for c in passed] == [KEPT]
    assert [f["bucket"] for f in report.failures[LOSING]] == ["render:name"]


def test_another_phrasing_passes_unless_no_oracle_confirmed_the_card(
    sources: card.Sources,
    tree: HandCommands,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    def reworded(
        args: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        done = tree(args, cwd, env)
        if "render" not in args:
            return done
        out = done.stdout.replace(TEXT, "Draw a card when this creature enters.")
        return subprocess.CompletedProcess[str](args, done.returncode, out, "")

    original_listed: Callable[[list[str]], list[str]] = ui.listed
    ui_cards: list[str] = []

    def listed(slugs: list[str]) -> list[str]:
        ui_cards.extend(slugs)
        return original_listed(slugs)

    monkeypatch.setattr(card_check, "command", reworded)
    monkeypatch.setattr(ui, "listed", listed)
    monkeypatch.setattr(card_text, "ALLOWLIST", tree.path(KEPT).parent / "none.json")
    assert check(sources, KEPT, LONELY, mark=True) == 1
    printed = capsys.readouterr().out
    assert f"pass  {KEPT}" in printed
    assert "Check who does what to whom" in printed
    assert f"FAIL  {LONELY}" in printed
    assert (
        "neither oracle confirmed the card, so its entry must pin the exact text"
        in printed
    )
    assert (ui_cards, printed.split("After fixing them: ")[-1].strip()) == (
        [nearest.slug(KEPT)],
        f"just set check --mark '{LONELY}'",
    )
    assert provisional.read(tree.path(LONELY)) == ()
