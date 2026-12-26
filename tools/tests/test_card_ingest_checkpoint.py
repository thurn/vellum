"""Resume ingest in a small checkout with fake subprocesses and a real cache and Git index."""

from __future__ import annotations

import argparse
import json
import subprocess
import threading
from collections.abc import Callable
from contextlib import ExitStack
from itertools import groupby
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card, card_check, draft, paths, provisional, system
from vellum_tools.card_ingest import (
    checkpoint,
    checkpoint_files,
    checkpoint_inputs,
    driver,
    register,
)
from vellum_tools.card_ingest.report import Report, summary_path
from vellum_tools.card_ingest.steps import build, ui
from vellum_tools.card_ingest.steps.ui import baseline as ui_baseline
from vellum_tools.client import corpus

from .test_card_ingest import ALL, KEPT, WEAK, Commands, commands, lea, sources


def commit(root: Path) -> None:
    git = ["git", "-C", str(root)]
    subprocess.run([*git, "add", "."], check=True)
    subprocess.run(
        [
            *git,
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgSign=false",
            "commit",
            "-qm",
            "fixture",
        ],
        check=True,
    )


@pytest.fixture
def args(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, commands: Commands
) -> argparse.Namespace:
    monkeypatch.setattr(paths, "REPO", tmp_path)
    monkeypatch.setattr(checkpoint_inputs, "oracle_inputs", lambda: "pinned")
    monkeypatch.setattr(checkpoint_inputs, "toolchain", lambda: ["1"])
    commands.report = paths.cache_root() / "oracle.json"
    (tmp_path / ".gitignore").write_text("/target/\n")
    (tmp_path / "baseline.bin").write_bytes(b"clean")
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    commit(tmp_path)
    manifest = paths.cache_root() / "pilot.json"
    manifest.write_text(json.dumps(sorted([*ALL, "Written Bear", "Escalated Bear"])))
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    return parser.parse_args(
        ["ingest", "--manifest", str(manifest), "--checkpoint", "pilot"]
    )


def cache() -> Path:
    return paths.cache_root() / "phase/checkpoints/key-pilot"


def reports() -> set[Path]:
    return {
        p
        for p in (paths.cache_root() / "phase").glob("ingest-*.json")
        if not p.name.endswith(".summary.json")
    }


def run(args: argparse.Namespace, sources: card.Sources, expected: int = 0) -> Path:
    old = reports()
    assert driver.ingest(args, sources) == expected
    (report,) = reports() - old
    return report


def packet(path: Path) -> dict[str, object]:
    return cast(dict[str, object], json.loads(path.read_text()))


def decisions(path: Path) -> dict[str, object]:
    notes = cast(dict[str, object], packet(path)["notes"])
    return cast(dict[str, object], notes["checkpoint"])


def files(sources: card.Sources) -> dict[str, bytes]:
    return {p.name: p.read_bytes() for p in sources.cards.rglob("*.rs")}


STAGES: list[str] = [
    "draft",
    "build",
    "render",
    "agree",
    "unmutated",
    "generated",
    "oracles",
    "ui",
    "fuzz",
]


@pytest.fixture
def calls(monkeypatch: pytest.MonkeyPatch) -> list[tuple[str, list[str]]]:
    """Observe the work and card order independently of the checkpoint report."""
    seen: list[tuple[str, list[str]]] = []
    propose: Callable[[draft.Drafter, driver.Json], draft.Draft] = draft.Drafter.draft

    def drafting(self: draft.Drafter, record: driver.Json) -> draft.Draft:
        seen.append(("draft", [str(record["name"])]))
        return propose(self, record)

    monkeypatch.setattr(draft.Drafter, "draft", drafting)

    def observe(step: driver.Step) -> None:
        execute: Callable[
            [driver.Step, list[driver.Card], Report, bool], list[driver.Card]
        ] = type(step).run

        def run_step(
            self: driver.Step, cards: list[driver.Card], report: Report, measure: bool
        ) -> list[driver.Card]:
            seen.append((self.name, [c.name for c in cards]))
            return execute(self, cards, report, measure)

        monkeypatch.setattr(type(step), "run", run_step)

    for step in driver.STEPS:
        observe(step)
    return seen


def comparable(path: Path) -> dict[str, object]:
    report = packet(path)
    notes = cast(dict[str, object], report["notes"])
    notes.pop("seconds", None)
    notes.pop("baseline", None)
    notes.pop("build_attempts", None)
    notes.pop("checkpoint", None)
    costs = cast(dict[str, object], notes["ui"])
    costs.pop("cpu_seconds")
    costs.pop("stages")
    return report


@pytest.mark.parametrize("measure", [False, True])
@pytest.mark.parametrize("boundary", STAGES)
def test_resume_after_each_saved_stage(
    sources: card.Sources,
    commands: Commands,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
    measure: bool,
    boundary: str,
) -> None:
    args.measure = measure
    args.checkpoint = None
    original = files(sources)
    control = comparable(run(args, sources))
    kept = files(sources)
    for name in kept.keys() - original.keys():
        (commands.path(KEPT).parent / name).unlink()
    assert bool(kept.keys() - original.keys()) is not measure
    expected = calls.copy()
    assert [name for name, _ in expected] == ["draft"] * len(ALL) + STAGES[1:]
    calls.clear()
    args.checkpoint = "pilot"

    def stop_after_save(path: Path, data: dict[str, object]) -> None:
        checkpoint_files.save(path, data)
        if path.stem == boundary:
            raise KeyboardInterrupt

    with monkeypatch.context() as patch:
        patch.setattr(checkpoint, "save", stop_after_save)
        with pytest.raises(KeyboardInterrupt):
            driver.ingest(args, sources)
    assert files(sources) == original
    split = len(ALL) + STAGES.index(boundary)
    assert calls == expected[:split]
    calls.clear()
    result = run(args, sources)
    assert calls == expected[split:]
    notes = cast(dict[str, object], packet(result)["notes"])
    assert ("build_attempts" in notes) == (boundary == "draft")
    assert comparable(result) == control
    assert files(sources) == kept


@pytest.mark.parametrize("measure", [False, True])
@pytest.mark.parametrize("fault", ["baseline", "build", "sweep", "empty"])
def test_setup_failure_preserves_the_previous_checks(
    sources: card.Sources,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
    fault: str,
    measure: bool,
) -> None:
    args.measure = measure

    def broken(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        if fault == "empty":
            return ui.Layout(corpus.Sweep([], [], 0), 0)
        raise ValueError("missing inspector output")

    with monkeypatch.context() as patch:
        if fault in ("baseline", "build"):
            patch.setattr(ui, fault, lambda *_: "setup interrupted")
        else:
            patch.setattr(ui, "swept", broken)
        failed = packet(run(args, sources, 1))
    assert failed["completed"] is False and failed["complete"] is False
    assert lea(sources) == ["written_bear.rs"]
    calls.clear()
    result = run(args, sources)
    expected = STAGES[1:] if fault == "baseline" else ["ui", "fuzz"]
    assert [name for name, _ in calls] == expected
    assert decisions(result)["executed"] == expected
    assert packet(result)["complete"] is True


def test_reuse_ends_at_the_first_changed_input(
    args: argparse.Namespace,
    sources: card.Sources,
    commands: Commands,
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    calls: list[tuple[str, list[str]]],
) -> None:
    args.measure = True
    monkeypatch.delenv("VELLUM_FUZZ_SINGLES", raising=False)
    first = run(args, sources)
    expected = calls.copy()
    calls.clear()
    commands.ran.clear()
    assert decisions(run(args, sources))["executed"] == []
    assert not commands.ran and not calls
    corpus = tmp_path / "data/client/corpus.txt"
    corpus.parent.mkdir(parents=True)
    corpus.write_text("new recordings")
    commit(tmp_path)
    changed = run(args, sources)
    assert decisions(changed)["executed"] == ["ui", "fuzz"]
    assert calls == expected[-2:]
    reused = cast(dict[str, str], decisions(changed)["reused"])
    assert (
        reused["oracles"]
        == packet(first)["start_commit"]
        != packet(changed)["start_commit"]
    )
    calls.clear()
    monkeypatch.setenv("VELLUM_FUZZ_SINGLES", "1")
    assert decisions(run(args, sources))["executed"] == ["fuzz"]
    assert calls == expected[-1:]
    monkeypatch.setattr(checkpoint_inputs, "oracle_inputs", lambda: "repaired")
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]

    def missing() -> str:
        raise FileNotFoundError("missing dependency")

    monkeypatch.setattr(checkpoint_inputs, "oracle_inputs", missing)
    for _ in range(2):
        assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    for path in (
        commands.path("Written Bear"),
        tmp_path / "engine/crates/vellum_rules/src/lib.rs",
        tmp_path / "data/phase-data.json",
    ):
        calls.clear()
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("changed")
        commit(tmp_path)
        assert decisions(run(args, sources))["reused"] == {}
        assert calls == expected
    args.measure = False
    assert decisions(run(args, sources))["reused"] == {}


def test_scenario_steps_run_the_binary_the_build_compiled(
    args: argparse.Namespace, sources: card.Sources, commands: Commands
) -> None:
    def ran() -> list[str]:
        """The builds and `vellum_scenario` runs, in order, each repeat once: a broken
        card repeats the build and a crashing one repeats `generated`."""
        found: list[str] = []
        for argv in commands.ran:
            assert argv[:2] != ["cargo", "run"]
            if argv == build.COMMAND:
                found.append("build")
            elif argv[0] == build.COMMAND_RUN[0]:
                found.append(argv[1])
        return [name for name, _ in groupby(found)]

    args.measure = True
    first = comparable(run(args, sources))
    assert ran() == ["build", "render", "generated"]
    # A resumed run has the build's saved result but maybe not its binary.
    commands.ran.clear()
    (cache() / "render.json").unlink()
    assert comparable(run(args, sources)) == first
    assert ran() == ["build", "render", "generated"]
    commands.ran.clear()
    (cache() / "oracles.json").unlink()
    assert comparable(run(args, sources)) == first
    assert ran() == []


@pytest.mark.parametrize(
    ("name", "initial", "resumed"),
    [
        (
            "CARGO_MAKEFLAGS",
            "-j --jobserver-auth=fifo:/tmp/first",
            "-j --jobserver-auth=fifo:/tmp/second",
        ),
        ("CARGO_BUILD_JOBS", "2", "4"),
        ("CARGO_TERM_COLOR", "always", "never"),
        ("RUST_TEST_THREADS", "4", "2"),
    ],
)
def test_resume_reuses_prefix_when_transient_env_changes(
    args: argparse.Namespace,
    sources: card.Sources,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
    name: str,
    initial: str,
    resumed: str,
) -> None:
    args.measure = True
    monkeypatch.setenv(name, initial)
    first = run(args, sources)
    expected_fuzz = calls[-1:]
    (cache() / "fuzz.json").unlink()

    calls.clear()
    monkeypatch.setenv(name, resumed)
    result = run(args, sources)

    assert decisions(result)["reused"] == dict.fromkeys(
        STAGES[:-1], packet(first)["start_commit"]
    )
    assert decisions(result)["executed"] == ["fuzz"]
    assert calls == expected_fuzz
    assert comparable(result) == comparable(first)


def test_corrupt_or_inconsistent_stage_never_skips_a_check(
    sources: card.Sources,
    args: argparse.Namespace,
    calls: list[tuple[str, list[str]]],
) -> None:
    args.measure = True
    run(args, sources)
    expected = calls.copy()
    calls.clear()
    (cache() / "ui.json").write_text("{")
    assert decisions(run(args, sources))["executed"] == ["ui", "fuzz"]
    assert calls == expected[-2:]
    calls.clear()
    path = cache() / "oracles.json"
    data = checkpoint_files.read(path)
    data["alive"] = []
    checkpoint_files.save(path, data)
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    assert calls == expected[-3:]
    calls.clear()
    data = checkpoint_files.read(path)
    data["report"] = {"failures": {}, "debts": {}, "notes": {}}
    checkpoint_files.save(path, data)
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    assert calls == expected[-3:]
    calls.clear()
    # A debt that is recorded as a failure, as every one was in the first version.
    data = checkpoint_files.read(path)
    found = cast(dict[str, dict[str, object]], data["report"])
    found["failures"][WEAK] = found["debts"].pop(WEAK)
    checkpoint_files.save(path, data)
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    calls.clear()
    # Nothing that the first version saved is reused.
    draft_file = cache() / "draft.json"
    old = json.loads(draft_file.read_text())
    draft_file.write_text(json.dumps({**old, "version": 1}))
    assert decisions(run(args, sources))["reused"] == {}
    assert calls == expected


def test_suffix_from_a_previous_attempt_requires_its_own_predecessor(
    sources: card.Sources,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
) -> None:
    args.measure = True
    clean = comparable(run(args, sources))
    expected = calls.copy()
    # Rebuild the same drafts, then stop before replacing any verification result.
    (cache() / "draft.json").unlink()
    with monkeypatch.context() as patch:
        patch.setattr(ui, "baseline", lambda *_: "setup failed")
        run(args, sources, 1)
    calls.clear()
    assert comparable(run(args, sources)) == clean
    assert calls == expected[len(ALL) :]


def test_unsafe_keys_collisions_and_dirty_tree_refused(
    sources: card.Sources,
    commands: Commands,
    args: argparse.Namespace,
    tmp_path: Path,
) -> None:
    args.measure = True
    for key in ("", "..", "../escape", "/absolute", "a/b", "a\\b"):
        args.checkpoint = key
        assert driver.ingest(args, sources) == 1
    args.checkpoint = "pilot"
    run(args, sources)
    commands.ran.clear()
    with system.file_lock(cache() / "writer.lock"):
        assert driver.ingest(args, sources) == 1
    extra = tmp_path / "mine"
    extra.write_text("uncommitted")
    assert driver.ingest(args, sources) == 1
    extra.unlink()
    Path(args.manifest).write_text(json.dumps([KEPT]))
    assert driver.ingest(args, sources) == 1
    assert not commands.ran
    assert lea(sources) == ["written_bear.rs"]


@pytest.mark.parametrize("edit", ["hidden", "edited", "replaced", "tracked"])
def test_recover_interrupted_cleanup_without_deleting_user_files(
    sources: card.Sources,
    commands: Commands,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
    edit: str,
) -> None:
    def interrupted(self: checkpoint_files.Files, keep: set[Path]) -> None:
        raise KeyboardInterrupt

    with monkeypatch.context() as patch:
        patch.setattr(checkpoint_files.Files, "finish", interrupted)
        with pytest.raises(KeyboardInterrupt):
            driver.ingest(args, sources)
    kept = commands.path(KEPT)
    expected = kept.read_bytes()
    if edit == "hidden":
        kept.rename(checkpoint_files.hidden(kept))

        def baseline(_: ExitStack[None], stats: object) -> Path:
            assert lea(sources) == ["written_bear.rs"]
            return paths.REPO / "baseline.bin"

        monkeypatch.setattr(ui, "baseline", baseline)
        assert decisions(run(args, sources))["executed"] == []
        assert kept.read_bytes() == expected
        assert not list(cache().glob("active-*"))
    else:
        if edit == "tracked":
            commit(paths.REPO)
        elif edit == "replaced":
            kept.unlink()
            kept.write_bytes(expected)
        else:
            kept.write_bytes(b"user edit")
        mine = kept.read_bytes()
        assert driver.ingest(args, sources) == 1
        assert kept.read_bytes() == mine


def test_interruption_during_publication_uses_the_saved_draft(
    sources: card.Sources,
    commands: Commands,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    linked: list[Path] = []
    link: Callable[[Path, Path], None] = Path.hardlink_to

    def interrupt(path: Path, anchor: Path) -> None:
        link(path, anchor)
        linked.append(path)
        raise KeyboardInterrupt

    def stop_cleanup(self: checkpoint_files.Files, keep: set[Path]) -> None:
        raise KeyboardInterrupt

    with monkeypatch.context() as patch:
        patch.setattr(Path, "hardlink_to", interrupt)
        patch.setattr(checkpoint_files.Files, "finish", stop_cleanup)
        with pytest.raises(KeyboardInterrupt):
            driver.ingest(args, sources)
    assert len(linked) == 1 and linked[0].is_file()
    commands.ran.clear()
    result = run(args, sources)
    assert list(cast(dict[str, str], decisions(result)["reused"])) == ["draft"]
    assert all("rustfmt" not in command for command in commands.ran)
    assert provisional.PROOF in provisional.read(commands.path(WEAK))


def test_explicit_report_is_never_overwritten(
    sources: card.Sources,
    args: argparse.Namespace,
    capsys: pytest.CaptureFixture[str],
) -> None:
    args.measure = True
    args.report = "ingest-explicit.json"
    first = run(args, sources)
    previous = first.read_bytes()
    previous_summary = summary_path(first).read_bytes()
    second = run(args, sources)
    assert first.name == args.report and second != first
    assert first.read_bytes() == previous
    assert summary_path(first).read_bytes() == previous_summary
    assert f"already exists for {first}" in capsys.readouterr().out
    args.report = str(cache() / "oracles.json")
    assert driver.ingest(args, sources) == 1


def test_symlinked_report_parent_is_rejected_before_checkpoint_setup(
    sources: card.Sources,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    root = paths.cache_root()
    real = root / "temporary"
    real.mkdir()
    alias = root / "tmp"
    alias.symlink_to(real, target_is_directory=True)
    requested = alias / "pilot.json"
    args.report = str(requested)
    args.measure = True

    def unexpected(*_: object) -> None:
        pytest.fail("ingest started checkpoint setup before rejecting the report path")

    with monkeypatch.context() as patch:
        patch.setattr(driver, "load_manifest", unexpected)
        patch.setattr(checkpoint_inputs, "snapshot", unexpected)
        assert driver.ingest(args, sources) == 1
    output = capsys.readouterr().out
    assert f"unsafe checkpoint path: {requested}" in output
    assert "Rerun without --report" in output
    assert "--report ingest-pilot.json" in output
    assert not cache().exists()

    args.report = None
    first = run(args, sources)
    assert f"wrote {first} and {summary_path(first)}" in capsys.readouterr().out
    second = run(args, sources)
    assert f"wrote {second} and {summary_path(second)}" in capsys.readouterr().out
    assert first.name.startswith("ingest-pilot-")
    assert all(packet(summary_path(p))["complete"] is True for p in (first, second))
    assert not list(real.iterdir())


def test_change_during_verification_does_not_poison_the_cache(
    sources: card.Sources,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def change_during_ui() -> str:
        sources.escalations.write_text("{}")
        return ""

    original = sources.escalations.read_bytes()
    with monkeypatch.context() as patch:
        patch.setattr(ui, "build", change_during_ui)
        assert driver.ingest(args, sources) == 1
    assert lea(sources) == ["written_bear.rs"]
    assert sources.escalations.read_text() == "{}"
    assert not (cache() / "ui.json").exists()
    sources.escalations.write_bytes(original)
    assert decisions(run(args, sources))["executed"] == ["ui", "fuzz"]


def test_build_cannot_hide_a_draft_over_an_existing_file(
    sources: card.Sources,
    args: argparse.Namespace,
    commands: Commands,
) -> None:
    hidden = checkpoint_files.hidden(commands.path(KEPT))
    hidden.write_bytes(b"mine")
    commit(paths.REPO)
    assert driver.ingest(args, sources) == 1
    assert hidden.read_bytes() == b"mine"
    assert not commands.path(KEPT).exists()


@pytest.mark.parametrize(
    "command,stage,exit_code",
    [
        ("render", "render", 0),
        ("render", "render", 1),
        ("same", "agree", 0),
        ("same", "agree", 1),
        ("generated", "unmutated", 1),
    ],
)
def test_incomplete_verification_is_never_cached(
    args: argparse.Namespace,
    sources: card.Sources,
    commands: Commands,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
    command: str,
    stage: str,
    exit_code: int,
) -> None:
    args.measure = True
    Path(args.manifest).write_text(json.dumps([KEPT]))
    audit = draft.Audit(0, "Written Bear", "when this creature enters, draw a card.")
    monkeypatch.setattr(
        draft.Drafter,
        "draft",
        lambda self, record: draft.Draft("Printed::Bear.card()", audits=(audit,)),
    )

    def answer(
        argv: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        if "same" in argv:
            line = json.dumps({"card": KEPT, "ability": 0, "same": True})
            result = subprocess.CompletedProcess[str](argv, 0, line, "")
        else:
            result = commands(argv, cwd, env)
        if broken and command in argv:
            # A generator can die after printing the last card's result.
            out = result.stdout if command == "generated" else ""
            return subprocess.CompletedProcess[str](argv, exit_code, out, "interrupted")
        return result

    monkeypatch.setattr(card_check, "command", answer)
    broken: bool = True
    failed = packet(run(args, sources, 1))
    assert failed["completed"] is False
    assert cast(dict[str, str], failed["infrastructure_failure"])["step"] == stage
    assert lea(sources) == ["written_bear.rs"]
    broken = False
    calls.clear()
    assert packet(run(args, sources))["counts"] == {"passed": 1}
    assert [name for name, _ in calls] == STAGES[STAGES.index(stage) :]


def test_reported_unplayable_scenario_is_a_reusable_card_rejection(
    args: argparse.Namespace,
    sources: card.Sources,
    commands: Commands,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
) -> None:
    Path(args.manifest).write_text(json.dumps([KEPT]))

    def answer(
        argv: list[str],
        cwd: Path = paths.ENGINE,
        env: dict[str, str] | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        if "generated" in argv:
            out = json.dumps({"card": KEPT, "failures": ["no legal action"]})
            return subprocess.CompletedProcess[str](argv, 1, out, "")
        return commands(argv, cwd, env)

    monkeypatch.setattr(card_check, "command", answer)
    for _ in range(2):
        calls.clear()
        result = packet(run(args, sources))
        assert result["complete"] is True
        assert result["counts"] == {"generated": 1}
    assert not calls


def test_cached_clean_baseline_preserves_checkpoint_reuse_and_invalidation(
    args: argparse.Namespace,
    sources: card.Sources,
    commands: Commands,
    own_cache: Path,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
) -> None:
    Path(args.manifest).write_text(json.dumps([KEPT]))
    args.measure = True
    snapshot_bytes: bytes = b"clean-baseline-v1"
    builds: int = 0

    def fake_build(_name: str) -> int:
        nonlocal builds
        builds += 1
        return 0

    def fake_corpus_baseline(
        _inspector: Path,
        _recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        assert keep_local is True
        out = temp / "signatures.bin"
        out.write_bytes(snapshot_bytes)
        return out

    monkeypatch.delenv("VELLUM_CLIENT_DATA", raising=False)
    monkeypatch.setattr(ui, "baseline", ui_baseline)
    monkeypatch.setattr(ui.client_cli, "scoped_build", fake_build)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: own_cache / name)
    monkeypatch.setattr(corpus, "baseline", fake_corpus_baseline)

    first_path = run(args, sources)
    first = packet(first_path)
    assert first["counts"] == {"passed": 1}
    assert builds == 1
    cold = packet(summary_path(first_path))["baseline"]
    assert isinstance(cold, dict) and cold["cache"] == {"miss": 1}
    assert {"compile", "lock_wait", "publish"} <= cold["seconds"].keys()
    first_seconds = cast(
        dict[str, object], cast(dict[str, object], first["notes"])["seconds"]
    )
    assert "baseline" in first_seconds

    # Second run reuses both the cached clean baseline and every checkpointed stage.
    calls.clear()
    second_path = run(args, sources)
    second = packet(second_path)
    assert second["counts"] == {"passed": 1}
    assert builds == 1
    warm = packet(summary_path(second_path))["baseline"]
    assert isinstance(warm, dict) and warm["cache"] == {"hit": 1}
    assert set(warm["seconds"]) == {"identity", "lock_wait", "copy"}
    assert warm == cast(dict[str, object], second["notes"])["baseline"]
    assert not calls
    second_seconds = cast(
        dict[str, object], cast(dict[str, object], second["notes"])["seconds"]
    )
    assert "baseline" in second_seconds

    # Changing external client data produces a new baseline snapshot and invalidates `ui`.
    ext = own_cache / "client-data"
    ext.mkdir()
    (ext / "badges.json").write_text('{"v": 2}')
    monkeypatch.setenv("VELLUM_CLIENT_DATA", str(ext))
    snapshot_bytes = b"clean-baseline-v2"
    calls.clear()
    third = packet(run(args, sources))
    assert third["counts"] == {"passed": 1}
    assert builds == 2
    assert [name for name, _ in calls] == ["ui", "fuzz"]


def test_formatting_overlaps_snapshot_but_no_files_appear_on_failure(
    args: argparse.Namespace,
    sources: card.Sources,
    monkeypatch: pytest.MonkeyPatch,
    calls: list[tuple[str, list[str]]],
) -> None:
    Path(args.manifest).write_text(json.dumps([KEPT]))
    args.measure = True
    formatting: threading.Event = threading.Event()
    snapshotting: threading.Event = threading.Event()
    original: Callable[..., list[str]] = driver.texts

    def format_cards(
        items: list[tuple[driver.Json, draft.Draft]],
    ) -> list[str]:
        formatting.set()
        assert snapshotting.wait(timeout=30)
        return original(items)

    def fail_snapshot(_: ExitStack[None], stats: object) -> str:
        snapshotting.set()
        assert formatting.wait(timeout=30)
        assert lea(sources) == ["written_bear.rs"]
        return "snapshot failed"

    monkeypatch.setattr(driver, "texts", format_cards)
    monkeypatch.setattr(ui, "baseline", fail_snapshot)
    failed = run(args, sources, 1)
    assert decisions(failed)["executed"] == ["draft"]
    assert [name for name, _ in calls] == ["draft"]
    assert lea(sources) == ["written_bear.rs"]
