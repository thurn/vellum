"""`cache_prune` evicts hashed cache entries oldest first down to a ceiling, and leaves alone
the phone build directories that a running build holds, and entries that cost much to rebuild.
"""

import os
from pathlib import Path

import pytest

from vellum_tools import cache_prune, system

DAY = 86400
NOW = 1_800_000_000.0


def make(path: Path, size: int, age_days: float) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.suffix or not path.name.startswith("build-"):
        path.write_bytes(b"x" * size)
    else:
        path.mkdir()
        (path / "data").write_bytes(b"x" * size)
    stamp = NOW - age_days * DAY
    os.utime(path, (stamp, stamp))
    return path


def test_evicts_oldest_hashed_entries_down_to_the_ceiling(tmp_path: Path) -> None:
    b3d = tmp_path / "b3d"
    old = make(b3d / "recordings-aaa.bin", 400_000, 3)
    mid = make(b3d / "ignite-cards-recordings-bbb.bin.json", 400_000, 2)
    new = make(b3d / "corpus-ccc.json", 400_000, 1)
    other = make(tmp_path / "scryfall" / "bulk.json", 400_000, 30)
    removed = cache_prune.prune(tmp_path, 1_300_000, now=NOW)
    assert [e.path for e in removed] == [old]
    assert not old.exists() and mid.exists() and new.exists() and other.exists()


def test_removes_entries_untouched_for_two_weeks_even_under_the_ceiling(
    tmp_path: Path,
) -> None:
    stale = make(tmp_path / "b3d" / "recordings-old.bin", 10, 15)
    fresh = make(tmp_path / "b3d" / "recordings-new.bin", 10, 13)
    cache_prune.prune(tmp_path, 10**9, now=NOW)
    assert not stale.exists() and fresh.exists()


def test_keeps_a_build_directory_whose_lock_is_held(tmp_path: Path) -> None:
    b3d = tmp_path / "b3d"
    held = make(b3d / "build-0123456789abcdef", 1000, 20)
    free = make(b3d / "build-fedcba9876543210", 1000, 19)
    lock = b3d / "build-0123456789abcdef.lock"
    with system.file_lock(lock):
        cache_prune.prune(tmp_path, 0, now=NOW)
    assert held.exists() and not free.exists()


def test_expensive_trees_go_by_age_only(tmp_path: Path) -> None:
    young = make(tmp_path / "oracles" / "forge", 1000, 5)
    stale = make(tmp_path / "llvm" / "old.tar", 1000, 15)
    cache_prune.prune(tmp_path, 0, now=NOW)
    assert young.exists() and not stale.exists()


def test_hourly_guard_runs_once_an_hour(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    assert cache_prune.prune_hourly(tmp_path, now=NOW) == []
    assert cache_prune.prune_hourly(tmp_path, now=NOW + 3599) is None
    assert cache_prune.prune_hourly(tmp_path, now=NOW + 3601) == []


def test_refuses_a_phone_build_when_the_volume_is_nearly_full(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    class Usage:
        free = 5 * 10**9

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", lambda _: Usage)
    with pytest.raises(SystemExit, match="just disk-usage"):
        cache_prune.require_free_space(tmp_path)
