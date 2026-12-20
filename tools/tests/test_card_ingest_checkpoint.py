"""Resume ingest in a small checkout with fake subprocesses and a real cache and Git index."""

from __future__ import annotations

import argparse
import json
import subprocess
from collections.abc import Callable
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card, paths, system
from vellum_tools.card_ingest import (
    checkpoint_files,
    checkpoint_inputs,
    driver,
    register,
)
from vellum_tools.card_ingest.steps import ui

from .test_card_ingest import ALL, KEPT, Commands, commands, lea, sources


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


@pytest.mark.parametrize("measure", [False, True])
def test_interrupted_after_oracles_resumes_at_ui(
    sources: card.Sources,
    commands: Commands,
    args: argparse.Namespace,
    monkeypatch: pytest.MonkeyPatch,
    measure: bool,
) -> None:
    args.measure = measure
    args.checkpoint = "control"
    control = packet(run(args, sources))
    kept = files(sources)
    commands.path(KEPT).unlink(missing_ok=True)
    args.checkpoint = "pilot"
    with monkeypatch.context() as patch:
        patch.setattr(ui, "build", lambda: "build interrupted")
        failed = packet(run(args, sources, 1))
    assert failed["completed"] is False and failed["complete"] is False
    assert lea(sources) == ["written_bear.rs"]
    assert (cache() / "oracles.json").exists()
    assert not (cache() / "ui.json").exists()
    commands.ran.clear()
    commands.fuzzed.clear()
    result = run(args, sources)
    assert decisions(result)["executed"] == ["ui", "fuzz"]
    assert all("batch::" in cmd for cmd in commands.ran)
    assert commands.fuzzed == [[KEPT]]
    resumed = packet(result)
    for key in (
        "cards",
        "counts",
        "buckets",
        "old_rule",
        "selection",
        "complete",
        "raw_alone",
    ):
        assert resumed.get(key) == control.get(key)
    assert files(sources) == kept
    for stage in ("oracles", "ui", "fuzz"):
        expected = checkpoint_files.read(
            cache().with_name("key-control") / f"{stage}.json"
        )
        actual = checkpoint_files.read(cache() / f"{stage}.json")
        for key in ("alive", "present"):
            assert actual[key] == expected[key]


def test_reuse_ends_at_the_first_changed_input(
    args: argparse.Namespace,
    sources: card.Sources,
    commands: Commands,
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    args.measure = True
    first = run(args, sources)
    commands.ran.clear()
    assert decisions(run(args, sources))["executed"] == []
    assert not commands.ran
    corpus = tmp_path / "data/client/corpus.txt"
    corpus.parent.mkdir(parents=True)
    corpus.write_text("new recordings")
    commit(tmp_path)
    changed = run(args, sources)
    assert decisions(changed)["executed"] == ["ui", "fuzz"]
    reused = cast(dict[str, str], decisions(changed)["reused"])
    assert (
        reused["oracles"]
        == packet(first)["start_commit"]
        != packet(changed)["start_commit"]
    )
    monkeypatch.setenv("VELLUM_FUZZ_SEED", "42")
    assert decisions(run(args, sources))["executed"] == ["fuzz"]
    monkeypatch.setattr(checkpoint_inputs, "oracle_inputs", lambda: "repaired")
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]

    def missing() -> str:
        raise FileNotFoundError("missing dependency")

    monkeypatch.setattr(checkpoint_inputs, "oracle_inputs", missing)
    for _ in range(2):
        assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    for path in (
        commands.path("Written Bear"),
        tmp_path / "rules.rs",
        tmp_path / "data/phase-data.json",
    ):
        path.write_text("changed")
        commit(tmp_path)
        assert decisions(run(args, sources))["reused"] == {}
    args.measure = False
    assert decisions(run(args, sources))["reused"] == {}


def test_corrupt_or_inconsistent_stage_never_skips_a_check(
    sources: card.Sources,
    args: argparse.Namespace,
) -> None:
    args.measure = True
    run(args, sources)
    (cache() / "ui.json").write_text("{")
    assert decisions(run(args, sources))["executed"] == ["ui", "fuzz"]
    path = cache() / "oracles.json"
    data = checkpoint_files.read(path)
    data["alive"] = []
    checkpoint_files.save(path, data)
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    data = checkpoint_files.read(path)
    data["report"] = {"failures": {}, "notes": {}}
    checkpoint_files.save(path, data)
    assert decisions(run(args, sources))["executed"] == ["oracles", "ui", "fuzz"]
    (cache() / "draft.json").write_text('{"version": 0}')
    assert decisions(run(args, sources))["reused"] == {}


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

        def baseline() -> Path:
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
    assert lea(sources) == ["kept_bear.rs", "written_bear.rs"]


def test_explicit_report_is_never_overwritten(
    sources: card.Sources,
    args: argparse.Namespace,
) -> None:
    args.measure = True
    args.report = "ingest-explicit.json"
    first = run(args, sources)
    previous = first.read_bytes()
    second = run(args, sources)
    assert first.name == args.report and second != first
    assert first.read_bytes() == previous
    args.report = str(cache() / "oracles.json")
    assert driver.ingest(args, sources) == 1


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
