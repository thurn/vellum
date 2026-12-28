"""Check that the nightly interface listing rotates through a daily seventh of the matrix."""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest

from vellum_tools.client import pack
from vellum_tools.ignite import RESULTS_ENV, Listed, interface_matrix
from vellum_tools.ignite import client as adapter

FAMILY: str = adapter.NIGHTLY_INTERFACE
NAMES: list[str] = [
    f"story-{story}/{seat}/{window}{variant}"
    for story in range(60)
    for seat in ("p0", "p1")
    for window in ("1280x720", "390x844")
    for variant in ("", "/@150")
]
ROWS: list[Listed] = [Listed(f"{FAMILY}:{name}") for name in NAMES]


def recording(check: str) -> str:
    return adapter.recording_of(check.partition(":")[2])


def commit(repo: Path, when: str) -> int:
    env = {**os.environ, "GIT_COMMITTER_DATE": when, "GIT_AUTHOR_DATE": when}
    subprocess.run(
        ["git", "commit", "--allow-empty", "-qm", when], cwd=repo, env=env, check=True
    )
    return interface_matrix.commit_day(repo)


def test_commits_on_one_day_list_one_slice_and_a_week_lists_every_check(
    tmp_path: Path,
) -> None:
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    for key, value in (("user.name", "test"), ("user.email", "test@example.com")):
        subprocess.run(["git", "config", key, value], cwd=tmp_path, check=True)
    morning = commit(tmp_path, "2026-12-18T01:00:00Z")
    evening = commit(tmp_path, "2026-12-18T23:00:00Z")
    assert morning == evening
    assert interface_matrix.daily_slice(
        ROWS, morning, adapter.recording_of
    ) == interface_matrix.daily_slice(ROWS, evening, adapter.recording_of)

    slices = [
        {
            row.check
            for row in interface_matrix.daily_slice(
                ROWS, morning + d, adapter.recording_of
            )
        }
        for d in range(interface_matrix.SLICES)
    ]
    assert all(slices), "every day of the week should list some checks"
    for day, checks in enumerate(slices):
        assert not checks & slices[(day + 1) % len(slices)]
    assert set().union(*slices) == {row.check for row in ROWS}
    # A recording's seats, windows and variants share one slice.
    for name in {recording(row.check) for row in ROWS}:
        assert sum(any(recording(c) == name for c in checks) for checks in slices) == 1


def test_the_scheduled_listing_is_a_slice_and_all_lists_the_matrix(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    # An ungrouped listing reads the manifest and builds the headless binaries first.
    monkeypatch.setattr(pack, "manifest", lambda *_, **__: "story-0/p0/0\t0\t2\n")
    monkeypatch.setattr(adapter, "build", lambda *_, **__: 0)
    monkeypatch.setattr(adapter, "test_names", lambda: NAMES)
    monkeypatch.setattr(
        adapter, "interface_list", lambda _stage, _family, _groups, **_: ROWS
    )
    monkeypatch.setattr(interface_matrix, "commit_day", lambda _root: 20_440)

    def listing(*flags: str) -> set[str]:
        assert adapter.dispatch([FAMILY, "list", "--stage", "nightly", *flags]) == 0
        lines = capsys.readouterr().out.splitlines()
        return {json.loads(line)["check"] for line in lines}

    expected = {
        row.check
        for row in interface_matrix.daily_slice(ROWS, 20_440, adapter.recording_of)
    }
    assert listing() == expected
    assert listing("--all") == {row.check for row in ROWS}


@pytest.mark.parametrize(
    "args",
    [
        ["client-interface", "list", "--stage", "gate"],
        ["client-interface", "list", "--stage", "author"],
        ["client-interface", "list", "--stage", "candidate"],
        ["client-interface", "list", "--stage", "legacy"],
        ["client-interface-nightly", "list", "--stage", "nightly"],
        ["client-interface-nightly", "list", "--stage", "nightly", "--all"],
    ],
)
def test_ungrouped_listing_uses_manifest_without_building_the_full_pack(
    args: list[str],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    import os

    recorded: list[tuple[str, ...]] = []
    manifests: list[tuple[Path, bool]] = []
    seen_env: list[str | None] = []

    def fail_record(_: Path, *selection: str) -> Path:
        recorded.append(selection)
        raise AssertionError("ungrouped listing must not build the full pack")

    def fake_manifest(binary: Path, *, verify: bool = False) -> str:
        manifests.append((binary, verify))
        return "lightning-bolt/cast\t0\t2\n"

    def fake_names(*groups: str) -> list[str]:
        seen_env.append(os.environ.get(pack.MANIFEST_ENV))
        return ["lightning-bolt/cast/you/375x647", "lightning-bolt/cast/you/1600x900@2"]

    history = tmp_path / "history.json"
    history.write_text(
        json.dumps(
            {
                "failed_30d": [],
                "changed_paths": ["engine/crates/vellum_rules/src/lib.rs"],
            }
        )
    )
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    monkeypatch.setattr(pack, "record", fail_record)
    monkeypatch.setattr(pack, "manifest", fake_manifest)
    monkeypatch.setattr(adapter, "build", lambda *_, **__: 0)
    monkeypatch.setattr(adapter, "test_names", fake_names)
    monkeypatch.setattr(
        adapter,
        "card_names",
        lambda: {"Lightning Bolt": "engine/cards/cards_1993/lea/lightning_bolt.rs"},
    )
    monkeypatch.setattr(adapter, "fixture_deck_cards", lambda _: {})
    monkeypatch.setattr(interface_matrix, "commit_day", lambda _root: 20_440)

    assert adapter.main(args) == 0
    rows = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert recorded == []
    binary = adapter.exe(adapter.DEBUG / "record")
    assert manifests == [(binary, False), (binary, True)]
    assert seen_env[0] is not None
    assert pack.MANIFEST_ENV not in os.environ
    assert rows or args[0] == "client-interface-nightly"
    assert all(
        row["inputs"] == ["engine/cards/cards_1993/lea/lightning_bolt.rs"]
        for row in rows
    )


def test_grouped_listing_does_not_use_manifest() -> None:
    assert not interface_matrix.uses_manifest(
        ["client-interface", "list", "--stage", "author", "lightning-bolt"]
    )
    assert not interface_matrix.uses_manifest(
        ["client-interface", "list", "--stage", "gate", "spec"]
    )


@pytest.mark.parametrize(
    "changed_input",
    [
        "data/client/fixtures.json",
        "data/client/input.json",
        "data/client/profiles/phone.json",
        "client/crates/game_probe/stories/example.story",
        "inspector",
        "recorder",
    ],
)
def test_a_moved_tip_reuses_names_and_reselects_checks(
    changed_input: str,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    original = adapter.paths.REPO
    for name in [
        "ignite/checks/client.toml",
        *(f"data/client/profiles/{p}.json" for p in ("phone", "desktop", "landscape")),
    ]:
        target = tmp_path / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(original / name, target)
    fixture = tmp_path / "data/client/fixtures.json"
    fixture.write_text("old", encoding="utf-8")
    history = tmp_path / "history.json"
    history.write_text('{"changed_paths": [], "failed_30d": []}')
    cache = tmp_path / "cache"
    cache.mkdir()
    binaries = tmp_path / "binaries"
    binaries.mkdir()
    for binary in ("record", "client"):
        adapter.exe(binaries / binary).write_text(binary)
    monkeypatch.setattr(adapter.paths, "REPO", tmp_path)
    monkeypatch.setattr(adapter, "DEBUG", binaries)
    monkeypatch.setattr(adapter, "card_names", lambda: {})
    monkeypatch.setattr(adapter, "fixture_deck_cards", lambda _: {})
    monkeypatch.setattr(adapter.client_paths, "cache", lambda: cache)
    monkeypatch.setenv("IGNITE_PROGRAMS", str(binaries))
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    monkeypatch.delenv("VELLUM_CLIENT_DATA", raising=False)
    monkeypatch.delenv(pack.PACK_ENV, raising=False)
    monkeypatch.delenv(RESULTS_ENV, raising=False)
    operations: list[str] = []
    old: str = "fixture/you/375x647"
    extra: str = "fixture/you/5120x1440"
    new: str = "spec/generated-1-new/you/375x647"
    programs = {"inspector": "client", "recorder": "record"}
    relevant: Path = (
        adapter.exe(binaries / programs[changed_input])
        if changed_input in programs
        else tmp_path / changed_input
    )
    before: str = relevant.read_text() if relevant.exists() else ""

    def manifest(_: Path, *, verify: bool = False) -> str:
        if verify:
            operations.append("record --manifest --verify")
            if relevant.read_text() != before:
                return f"{adapter.recording_of(new)}\t0\t2\n"
            return ""
        operations.append("record --manifest")
        return "fixture\t0\t2\n"

    def list_names() -> list[str]:
        operations.append("client test --list")
        entries = pack.manifest_entries(Path(os.environ[pack.MANIFEST_ENV]).read_text())
        assert ("fixture", 0) in entries
        if (adapter.recording_of(new), 0) in entries:
            return [old, extra, new]
        return [old, extra]

    # Create the binding or story baseline in this small checkout.
    relevant.parent.mkdir(parents=True, exist_ok=True)
    relevant.write_text(before)

    def cannot_sample(*_: object) -> None:
        pytest.fail("a gate with no rule changes must not scan the rule sample")

    monkeypatch.setattr(pack, "manifest", manifest)
    monkeypatch.setattr(adapter, "test_names", list_names)
    monkeypatch.setattr(interface_matrix, "rule_sample", cannot_sample)
    command: list[str] = [adapter.INTERFACE_FAMILY, "list", "--stage", "gate"]

    def listing() -> list[dict[str, object]]:
        assert adapter.main(command) == 0
        return [json.loads(line) for line in capsys.readouterr().out.splitlines()]

    assert [row["check"] for row in listing()] == [f"client-interface:{old}"]
    # A documentation-only move does not regenerate the names. A new regression witness
    # still goes through selection on the next pass.
    (tmp_path / "README.md").write_text("new base")
    history.write_text(
        json.dumps(
            {"changed_paths": ["README.md"], "required": [f"client-interface:{extra}"]}
        )
    )
    reused = listing()
    assert [row["check"] for row in reused] == [
        f"client-interface:{name}" for name in (old, extra)
    ]
    setup = ["record --manifest", "record --manifest --verify", "client test --list"]
    assert operations == setup

    # A relevant edit invalidates the cache. The next listing and replay see the
    # same new failing case as a cold run.
    relevant.write_text(before + "\n")
    refreshed = listing()
    assert [row["check"] for row in refreshed] == [
        f"client-interface:{name}" for name in (old, extra, new)
    ]
    assert operations == setup * 2
    monkeypatch.delenv("IGNITE_PROGRAMS")
    assert listing() == refreshed

    played: list[str] = []

    def replay(_args: list[str], names: str) -> dict[str, object]:
        played.extend(names.splitlines())
        return {
            "results": [
                {"test": name, "outcome": "fail" if name == new else "pass"}
                for name in played
            ]
        }

    monkeypatch.setattr(pack, "record", lambda *_: tmp_path / "pack")
    monkeypatch.setattr(adapter, "replay_output", replay)
    checks = [str(row["check"]) for row in refreshed]
    assert (
        adapter.main([adapter.INTERFACE_FAMILY, "run", "--stage", "gate", *checks]) == 1
    )
    results = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert played == [old, extra, new]
    assert results[-1] == {
        "check": checks[-1],
        "outcome": "fail",
        "message": f"just client test {new}",
    }
