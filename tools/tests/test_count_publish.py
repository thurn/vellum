"""A base commit's count, published by the verifier that owns the calibration, is downloaded
by a sharer of it instead of being counted again."""

from __future__ import annotations

import json
import shutil
import subprocess
from pathlib import Path
from typing import Any, Callable

import pytest

from vellum_tools import (
    bench,
    calibration,
    cloud_pack,
    count_gate,
    count_publish,
    oracle_pack,
)

BENCHMARK = "lucca_counts::decide::*"
OUTPUT: str = (
    json.dumps(
        {
            "module_path": "lucca_counts::decide::one",
            "id": "deck",
            "profiles": [
                {
                    "tool": "Callgrind",
                    "data": {
                        "total": {"metrics": {"Ir": {"values": {"new": 1000}}}},
                    },
                }
            ],
        }
    )
    + "\n"
)
OWNER_RUNTIME: dict[str, str] = {"rustc": "rustc 1", "dpkg:valgrind": "owner's"}
SHARER_RUNTIME: dict[str, str] = {"rustc": "rustc 1", "dpkg:valgrind": "pinned"}


def git(repo: Path, *args: str) -> str:
    identity = ["-c", "user.name=t", "-c", "user.email=t@t"]
    return subprocess.run(
        ["git", "-C", str(repo), *identity, *args],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()


def commit(repo: Path, source: str) -> str:
    (repo / "engine").mkdir(exist_ok=True)
    (repo / "engine/lib.rs").write_text(source)
    git(repo, "add", ".")
    git(repo, "commit", "-qm", "change")
    return git(repo, "rev-parse", "HEAD")


def gate(
    runtime: dict[str, str], sharer: str | None, bar: int = 1000
) -> count_gate.CalibratedGate:
    profile = calibration.Profile(
        "owner", "revision", "fixture", {}, {"instructions": bar}, sharer
    )
    return count_gate.CalibratedGate(
        profile, count_gate.Gate(BENCHMARK, bar, 1.0), runtime
    )


class Machines:
    """One repository, the hub's artifacts and the counts that ran."""

    def __init__(self, tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
        self.tmp: Path = tmp_path
        self.monkeypatch = monkeypatch
        self.repo: Path = tmp_path / "repo"
        self.hub: Path = tmp_path / "hub"
        self.hub.mkdir()
        self.repo.mkdir()
        git(self.repo, "init", "-q")
        self.counted: list[str] = []
        real: Callable[..., Any] = subprocess.run

        def run(command: list[str], **kwargs: Any) -> Any:
            if command[0] == "ignite":
                shutil.copyfile(command[3], self.hub / command[5])
                return subprocess.CompletedProcess(command, 0)
            if command[0] == "curl":
                stored = self.hub / command[-1].rsplit("/", 1)[1]
                if not stored.is_file():
                    return subprocess.CompletedProcess(command, 22)
                shutil.copyfile(stored, command[command.index("-o") + 1])
                return subprocess.CompletedProcess(command, 0)
            return real(command, **kwargs)

        def run_count(*args: Any, **kwargs: Any) -> tuple[int, str]:
            self.counted.append(kwargs["key"])
            return 0, OUTPUT

        monkeypatch.setattr(subprocess, "run", run)
        monkeypatch.setattr(bench, "run_count", run_count)
        monkeypatch.setattr(bench, "read_stored", lambda _: None)
        monkeypatch.setattr(count_gate, "read_local_count", lambda _: None)
        monkeypatch.setattr(count_gate, "measured_commit", lambda _: None)
        monkeypatch.setattr(count_gate.paths, "REPO", self.repo)
        monkeypatch.setattr(oracle_pack, "artifacts_url", lambda _: "https://hub")
        monkeypatch.setattr(count_publish.vm_host, "NATIVE", True)

    def measure(self, setup: count_gate.CalibratedGate, sha: str) -> int:
        """Counts the base `sha` on a machine with no stored count of its own, and returns
        how many counts that machine ran."""
        cache = self.tmp / f"cache-{len(list(self.tmp.glob('cache-*')))}"
        cache.mkdir()
        self.monkeypatch.setattr(count_gate.paths, "cache_root", lambda: cache)
        before = len(self.counted)
        assert count_gate.measure(setup, sha, base=True) == (0, OUTPUT, True)
        return len(self.counted) - before


def test_a_sharer_reuses_the_owners_count_only_for_the_same_inputs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    machines = Machines(tmp_path, monkeypatch)
    base = commit(machines.repo, "one")
    sharer = gate(SHARER_RUNTIME, "cloud")
    assert machines.measure(sharer, base) == 1, "nothing is published yet"
    assert not list(machines.hub.iterdir()), "a sharer publishes nothing"

    assert machines.measure(gate(OWNER_RUNTIME, None), base) == 1
    assert machines.measure(sharer, base) == 0

    newer_compiler = gate({**SHARER_RUNTIME, "rustc": "rustc 2"}, "cloud")
    assert machines.measure(newer_compiler, base) == 1
    assert machines.measure(gate(SHARER_RUNTIME, "cloud", bar=900), base) == 1
    assert machines.measure(sharer, commit(machines.repo, "two")) == 1


def test_the_pack_builder_counts_each_tip_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    clone = tmp_path / "clone"
    module = clone / "tools/src/vellum_tools/count_publish.py"
    module.parent.mkdir(parents=True)
    module.touch()
    # `ignite run` exits 2 both for a count that failed and for one over the bar. The
    # gate writes its count file only for the second.
    runs: list[tuple[int, bool]] = [(2, False), (2, True), (0, True)]
    ran: list[int] = []

    def run_waiting(command: list[str], *_: Any) -> int:
        code, measured = runs.pop(0)
        if measured:
            Path(command[-1]).write_text("{}")
        ran.append(code)
        return code

    monkeypatch.setattr(cloud_pack, "CLONE", clone)
    monkeypatch.setattr(cloud_pack, "run_waiting", run_waiting)
    for tip in ("a", "a", "a", "b"):
        cloud_pack.publish_count(tip)
    # The failed count of `a` runs again; the one over the bar does not.
    assert ran == [2, 2, 0]
