"""`cache_prune` evicts hashed cache entries oldest first down to a ceiling, and leaves alone
the phone build directories that a running build holds, and entries that cost much to rebuild.
"""

import os
from pathlib import Path
from types import SimpleNamespace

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


def test_phone_build_skips_cache_scan_at_the_free_space_threshold(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        cache_prune.shutil, "disk_usage", lambda _: SimpleNamespace(free=20 * 10**9)
    )
    monkeypatch.setattr(
        cache_prune,
        "disposable_paths",
        lambda _: pytest.fail("scanned a healthy cache"),
    )
    cache_prune.require_free_space(tmp_path)


def test_phone_build_recovers_space_oldest_first_until_the_volume_has_enough(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    b3d = tmp_path / "b3d"
    old: Path = make(b3d / "recordings-old.bin", 10, 15)
    mid: Path = make(b3d / "build-0123456789abcdef", 10, 2)
    new: Path = make(b3d / "corpus-new.json", 10, 1)
    measured: list[tuple[bool, bool, bool]] = []

    def disk_usage(root: Path) -> SimpleNamespace:
        assert root == tmp_path
        measured.append((old.exists(), mid.exists(), new.exists()))
        return SimpleNamespace(free=(19 if mid.exists() else 20) * 10**9)

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    cache_prune.require_free_space(tmp_path)
    assert measured == [(True, True, True), (False, True, True), (False, False, True)]
    assert new.exists()


def test_phone_build_reports_remaining_shortage_and_keeps_protected_cache_entries(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    b3d = tmp_path / "b3d"
    cargo = make(b3d / "build-0123456789abcdef", 10, 40)
    phone = make(b3d / "build-fedcba9876543210", 10, 40)
    ios = phone / "ios"
    ios.mkdir()
    disposable: Path = make(b3d / "recordings-old.bin", 10, 20)
    expensive = [
        make(tmp_path / name / "old.tar", 10, 30) for name in cache_prune.AGE_ONLY
    ]
    other = make(tmp_path / "scryfall" / "bulk.json", 10, 30)

    def disk_usage(root: Path) -> SimpleNamespace:
        assert root == tmp_path
        return SimpleNamespace(free=(18 if disposable.exists() else 19) * 10**9)

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    cargo_lock = cargo.with_suffix(".lock")
    phone_lock = ios / "build.lock"
    with system.file_lock(cargo_lock), system.file_lock(phone_lock):
        with pytest.raises(SystemExit, match=r"only 19\.0 GB free.*needs 20 GB"):
            cache_prune.require_free_space(tmp_path)
        assert all(path.exists() for path in (cargo, cargo_lock, phone, phone_lock))
    assert not disposable.exists()
    assert all(path.exists() for path in (*expensive, other))


def test_evicts_disposable_b3d_output_subdirs_and_web_timelines(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    b3d = tmp_path / "b3d"
    old_png: Path = make(b3d / "out" / "shot-old.png", 400_000, 15)
    old_frame: Path = make(b3d / "frames" / "trace.jsonl", 400_000, 10)
    old_timeline: Path = make(b3d / "web-timelines-abc123.jsonl", 400_000, 5)
    new_png: Path = make(b3d / "out" / "shot-new.png", 400_000, 1)

    def disk_usage(root: Path) -> SimpleNamespace:
        assert root == tmp_path
        reclaimed = sum(
            1 for path in (old_png, old_frame, old_timeline) if not path.exists()
        )
        return SimpleNamespace(free=(18 + reclaimed) * 10**9)

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    cache_prune.require_free_space(tmp_path)
    assert not old_png.exists() and not old_frame.exists()
    assert old_timeline.exists() and new_png.exists()

    removed = cache_prune.prune(tmp_path, 500_000, now=NOW)
    assert [e.path for e in removed] == [old_timeline]
    assert not old_timeline.exists() and new_png.exists()
