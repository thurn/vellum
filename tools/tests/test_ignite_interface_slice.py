"""Check that the nightly interface listing rotates through a daily seventh of the matrix."""

from __future__ import annotations

import json
import os
import subprocess
from pathlib import Path

import pytest

from vellum_tools.client import pack
from vellum_tools.ignite import Listed, interface_matrix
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
    monkeypatch.setattr(
        adapter, "interface_list", lambda _stage, _family, _groups: ROWS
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
