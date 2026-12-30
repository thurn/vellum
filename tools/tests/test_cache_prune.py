"""`cache_prune` evicts hashed cache entries oldest first down to a ceiling, and leaves alone
the phone build directories that a running build holds, and entries that cost much to rebuild.
"""

import json
import os
from collections.abc import Callable
from pathlib import Path
from types import SimpleNamespace

import pytest

from vellum_tools import cache_prune, oracle_runner, paths, system
from vellum_tools.client import cargo, phone_build, spec

DAY = 86400
NOW = 1_800_000_000.0


@pytest.fixture(autouse=True)
def fake_checkout(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    checkout = tmp_path / "checkout"
    monkeypatch.setattr(paths, "main_checkout", lambda: checkout)
    return checkout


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
    rows = make(b3d / "ignite-completion-rows-ddd-eee.json", 400_000, 1.5)
    new = make(b3d / "corpus-ccc.json", 400_000, 1)
    other = make(tmp_path / "scryfall" / "bulk.json", 400_000, 30)
    removed = cache_prune.prune(tmp_path, 1_700_000, now=NOW)
    assert [e.path for e in removed] == [old]
    assert (
        not old.exists()
        and mid.exists()
        and rows.exists()
        and new.exists()
        and other.exists()
    )


def test_keeps_recent_entries_when_the_rest_of_the_cache_is_over_the_ceiling(
    tmp_path: Path,
) -> None:
    make(tmp_path / "wine" / "prefix.bin", 2_000_000, 1)
    old = make(tmp_path / "b3d" / "recordings-old.bin", 400_000, 2)
    new = make(tmp_path / "b3d" / "recordings-new.bin", 400_000, 1)
    cache_prune.prune(tmp_path, 1_000_000, now=NOW, floor=500_000)
    assert not old.exists() and new.exists()


def test_a_file_with_two_names_counts_once(tmp_path: Path) -> None:
    first = make(tmp_path / "publish" / "a.bin", 400_000, 1)
    os.link(first, first.with_name("b.bin"))
    assert 400_000 <= cache_prune.tree_size(tmp_path) < 800_000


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
    oracle_m2 = make(tmp_path / "oracles" / "m2", 1000, 30)
    young = make(tmp_path / "llvm" / "fresh.tar", 1000, 5)
    stale = make(tmp_path / "llvm" / "old.tar", 1000, 15)
    cache_prune.prune(tmp_path, 0, now=NOW)
    assert oracle_m2.exists() and young.exists() and not stale.exists()


def publish_build(platform: Path, sha: str, age_days: float) -> Path:
    build = platform / "out" / sha
    make(build / "library", 10, age_days)
    stamp = NOW - age_days * DAY
    os.utime(build, (stamp, stamp))
    return build


def test_hourly_prune_keeps_the_newest_publish_build_and_skips_an_active_platform(
    tmp_path: Path,
) -> None:
    mac = tmp_path / "publish" / "macos-arm64"
    linux = tmp_path / "publish" / "linux-x64"
    old = publish_build(mac, "a" * 12, 20)
    newest = publish_build(mac, "b" * 12, 19)
    locked = publish_build(linux, "c" * 12, 20)
    publish_build(linux, "d" * 12, 1)
    package = make(mac / "out" / "package" / "installer", 10, 30)
    with system.file_lock(linux / "publish.lock"):
        assert cache_prune.prune_hourly(tmp_path, now=NOW) is not None
    assert not old.exists()
    assert newest.exists() and locked.exists() and package.exists()


def test_build_pressure_evicts_old_publish_builds_in_order(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    platform = tmp_path / "publish" / "macos-arm64"
    oldest: Path = publish_build(platform, "a" * 12, 3)
    middle: Path = publish_build(platform, "b" * 12, 2)
    newest = publish_build(platform, "c" * 12, 1)
    protected = [
        make(platform / name / "file", 10, 30)
        for name in ("tree", "target", "bases", "canary-host")
    ]
    observed: list[tuple[bool, bool]] = []

    def disk_usage(_: Path) -> SimpleNamespace:
        remaining = (oldest.exists(), middle.exists())
        observed.append(remaining)
        return SimpleNamespace(free=(20 - sum(remaining)) * 10**9)

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    cache_prune.require_free_space(tmp_path, minimum_gb=20)
    assert observed == [(True, True), (False, True), (False, False)]
    assert newest.exists() and all(path.exists() for path in protected)


@pytest.mark.parametrize("lock_name", [".cargo-lock", ".cargo-build-lock"])
def test_build_pressure_falls_back_to_unlocked_cargo_outputs(
    tmp_path: Path, fake_checkout: Path, monkeypatch: pytest.MonkeyPatch, lock_name: str
) -> None:
    target = fake_checkout / "target"
    disposable: Path = make(tmp_path / "b3d" / "recordings-old.bin", 10, 20)
    debug: Path = make(target / "debug" / "intermediate", 10, 10)
    locked = make(target / "search" / "intermediate", 10, 10)
    triple = target / "aarch64-apple-ios"
    make(triple / "CACHEDIR.TAG", 10, 10)
    protected = make(triple / "debug" / "intermediate", 10, 10)
    untouched = make(target / "user-files" / "file", 10, 10)
    other_triple = target / "x86_64-apple-darwin"
    make(other_triple / "CACHEDIR.TAG", 10, 10)
    obsolete: Path = make(other_triple / "release" / "intermediate", 10, 10)
    tagged = target / "custom-build-output"
    make(tagged / "CACHEDIR.TAG", 10, 10)
    custom: Path = make(tagged / "intermediate", 10, 10)

    def disk_usage(_: Path) -> SimpleNamespace:
        remaining = sum(path.exists() for path in (disposable, debug, obsolete, custom))
        assert debug.exists() or not disposable.exists()
        return SimpleNamespace(free=(20 - remaining) * 10**9)

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    with system.file_lock(locked.parent / lock_name):
        cache_prune.require_free_space(tmp_path, minimum_gb=20, protected=(triple,))
    assert all(path.exists() for path in (locked, protected, untouched))
    assert all(not path.exists() for path in (disposable, debug, obsolete, custom))
    assert (debug.parent / ".cargo-build-lock").exists()


def test_ios_build_reclaims_space_before_cargo_and_keeps_its_active_profiles(
    tmp_path: Path, fake_checkout: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    target = fake_checkout / "target"
    disposable: Path = make(target / "debug" / "intermediate", 10, 20)
    host: Path = make(target / "release" / "intermediate", 10, 20)
    triple: Path = target / "aarch64-apple-ios"
    make(triple / "CACHEDIR.TAG", 10, 20)
    device: Path = make(triple / "release" / "intermediate", 10, 20)
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(target))
    monkeypatch.setattr(
        cache_prune.shutil,
        "disk_usage",
        lambda _: SimpleNamespace(free=(19 if disposable.exists() else 20) * 10**9),
    )

    def build_library(target: str, *_: object, **__: object) -> Path:
        assert target == triple.name and host.exists() and device.exists()
        assert not disposable.exists()
        return device

    monkeypatch.setattr(phone_build, "library", build_library)
    monkeypatch.setattr(phone_build, "ios_project", lambda root, _: root)
    monkeypatch.setattr(phone_build, "ios_bundle", lambda *_, **__: device)
    monkeypatch.setattr(
        phone_build.subprocess, "run", lambda *_, **__: SimpleNamespace(returncode=0)
    )
    assert phone_build.ios_app("iphoneos", release=True, sign=False) == device


@pytest.mark.parametrize("recoverable", [True, False], ids=["idle", "protected-only"])
def test_cloud_spec_checks_disk_before_preparing_recordings(
    tmp_path: Path,
    fake_checkout: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    recoverable: bool,
) -> None:
    workspace = fake_checkout / "client"
    cache: Path = tmp_path / "cache"
    shared = fake_checkout / "target"
    artifacts = workspace / "target"
    session = tmp_path / "session"
    session.mkdir()
    (session / "session.json").write_text('{"tokens": {"session": "test"}}')
    monkeypatch.setenv("IGNITE_CLOUD_DIR", str(session))
    monkeypatch.setenv("VELLUM_CACHE", str(cache))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(shared))
    monkeypatch.setenv("CARGO_TARGET_DIR", "target")
    monkeypatch.setattr(cargo.paths, "WORKSPACE", workspace)

    active = make(artifacts / "search" / "in-use-object", 10, 30)
    kept = [
        make(shared / "debug" / "intermediate", 10, 30),
        make(artifacts / "debug" / "client", 10, 30),
        make(fake_checkout / "engine" / "target" / "debug" / "engine-test", 10, 30),
        make(workspace / "src" / "saved-work.rs", 10, 30),
        make(cache / "oracles" / "forge.jar", 10, 30),
        active,
    ]
    recording: Path = cache / "b3d" / "recordings-old.bin"
    idle: Path = artifacts / "release" / "old-client"
    if recoverable:
        make(recording, 10, 30)
        make(idle, 10, 30)

    work: list[str] = []

    def disk_usage(volume: Path) -> SimpleNamespace:
        assert volume == cache
        work.append("disk probe")
        free = 20 - int(recording.exists()) - int(idle.exists()) if recoverable else 18
        return SimpleNamespace(free=free * 10**9)

    tree_size: Callable[[Path], int] = cache_prune.tree_size

    def size(path: Path) -> int:
        work.append("tree walk")
        return tree_size(path)

    def resolve(cards: list[str]) -> list[str]:
        work.append("resolve cards")
        return cards

    def describe(arguments: list[str]) -> tuple[int, str]:
        assert arguments[0] == "describe"
        work.append("start describe")
        try:
            cargo.build(["build"], cloud_profile_dir="debug")
        except SystemExit as error:
            return 1, str(error)
        return 0, json.dumps(
            {
                "moments": [
                    {
                        "card": "island",
                        "recording": "island/play",
                        "seat": "you",
                        "layout": None,
                        "info": {"code": 0, "text": "play"},
                        "trees": [],
                        "check": {"code": 0, "text": "1 test, 0 faults"},
                    }
                ]
            }
        )

    def build(*_: object) -> int:
        assert not recording.exists() and not idle.exists()
        work.append("run Cargo")
        return 0

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    monkeypatch.setattr(cache_prune, "tree_size", size)
    monkeypatch.setattr(spec.specs, "resolve", resolve)
    monkeypatch.setattr(spec, "run_client", describe)
    monkeypatch.setattr(cargo, "run", build)
    with system.file_lock(active.parent / ".cargo-build-lock"):
        code = spec.main_for(["island"])

    assert all(path.exists() for path in kept)
    counts = {step: work.count(step) for step in sorted(set(work))}
    if recoverable:
        assert code == 0, counts
        assert "## island/play" in capsys.readouterr().out
        assert work == [
            "disk probe",
            "disk probe",
            "disk probe",
            "resolve cards",
            "start describe",
            "disk probe",
            "run Cargo",
        ], counts
    else:
        assert code == 2
        assert work == ["disk probe"] * 2, counts
        error = capsys.readouterr().err
        assert "only 18.0 GB free" in error and "needs 20 GB" in error
        assert "ignite release --needs fleet" in error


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
    cache_prune.require_free_space(tmp_path, minimum_gb=20)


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
    cache_prune.require_free_space(tmp_path, minimum_gb=20)
    assert measured == [(True, True, True), (False, True, True), (False, False, True)]
    assert new.exists()


def test_phone_build_reports_remaining_shortage_and_keeps_protected_cache_entries(
    tmp_path: Path, fake_checkout: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = tmp_path / "cache"
    b3d = root / "b3d"
    cargo = make(b3d / "build-0123456789abcdef", 10, 40)
    phone = make(b3d / "build-fedcba9876543210", 10, 40)
    ios = phone / "ios"
    ios.mkdir()
    disposable: Path = make(b3d / "recordings-old.bin", 10, 20)
    expensive = [make(root / name / "old.tar", 10, 30) for name in cache_prune.AGE_ONLY]
    other = make(root / "scryfall" / "bulk.json", 10, 30)
    largest = make(
        fake_checkout / "target" / "release" / "intermediate", 19_000_000, 1
    ).parent

    def disk_usage(volume: Path) -> SimpleNamespace:
        assert volume == root
        return SimpleNamespace(free=(18 if disposable.exists() else 19) * 10**9)

    monkeypatch.setattr(cache_prune.shutil, "disk_usage", disk_usage)
    cargo_lock = cargo.with_suffix(".lock")
    phone_lock = ios / "build.lock"
    with system.file_lock(cargo_lock), system.file_lock(phone_lock):
        with pytest.raises(
            SystemExit, match=r"only 19\.0 GB free.*needs 20 GB"
        ) as refused:
            cache_prune.require_free_space(root, minimum_gb=20, protected=(largest,))
        assert all(path.exists() for path in (cargo, cargo_lock, phone, phone_lock))
    assert str(refused.value).splitlines()[2].strip() == f"0.02 GB  {largest}"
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
    cache_prune.require_free_space(tmp_path, minimum_gb=20)
    assert not old_png.exists() and not old_frame.exists()
    assert old_timeline.exists() and new_png.exists()

    removed = cache_prune.prune(tmp_path, 500_000, now=NOW)
    assert [e.path for e in removed] == [old_timeline]
    assert not old_timeline.exists() and new_png.exists()


def _make_baseline(
    root: Path, key: str, size: int, age_days: float, *, valid: bool = True
) -> tuple[Path, Path]:
    baselines = root / "phase" / "baselines"
    baselines.mkdir(parents=True, exist_ok=True)
    payload = baselines / f"entry-{key}.bin"
    meta = baselines / f"entry-{key}.json"
    payload.write_bytes(b"b" * size)
    if valid:
        meta.write_text(
            json.dumps(
                {
                    "version": 1,
                    "sha256": "0" * 64,
                    "data": {
                        "key": key,
                        "commit": "a" * 40,
                        "tree": "b" * 40,
                        "snapshot_sha256": "c" * 64,
                        "snapshot_size": size,
                    },
                }
            )
        )
    stamp = NOW - age_days * DAY
    os.utime(payload, (stamp, stamp))
    if meta.exists():
        os.utime(meta, (stamp, stamp))
    return meta, payload


def test_prune_retains_newest_verified_phase_baseline_until_age_or_pressure(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    old_meta, old_bin = _make_baseline(tmp_path, "1" * 64, 1000, 2)
    new_meta, new_bin = _make_baseline(tmp_path, "2" * 64, 1000, 1)
    _, orphan_bin = _make_baseline(tmp_path, "3" * 64, 1000, 0.5, valid=False)

    # Routine size-ceiling pruning evicts older and incomplete entries while keeping
    # the newest verified baseline snapshot for the next wave.
    cache_prune.prune(tmp_path, 0, now=NOW)
    assert not old_meta.exists() and not old_bin.exists()
    assert not orphan_bin.exists()
    assert new_meta.exists() and new_bin.exists()

    # Age eviction still removes the retained baseline once it passes MAX_AGE_DAYS.
    cache_prune.prune(tmp_path, 10**9, now=NOW + (cache_prune.MAX_AGE_DAYS + 2) * DAY)
    assert not new_meta.exists() and not new_bin.exists()

    # Disk-pressure recovery still evicts the newest baseline unless its lock is held.
    locked_meta, locked_bin = _make_baseline(tmp_path, "4" * 64, 1000, 1)
    monkeypatch.setattr(
        cache_prune.shutil,
        "disk_usage",
        lambda _: SimpleNamespace(free=(19 if locked_bin.exists() else 20) * 10**9),
    )
    with system.file_lock(locked_bin.with_suffix(".lock")):
        with pytest.raises(SystemExit):
            cache_prune.require_free_space(tmp_path, minimum_gb=20)
    assert locked_meta.exists() and locked_bin.exists()

    cache_prune.require_free_space(tmp_path, minimum_gb=20)
    assert not locked_meta.exists() and not locked_bin.exists()


def _make_cds(cds_dir: Path, engine: str, digit: str, age_days: float) -> Path:
    path = cds_dir / f"{engine}-{digit * 64}.jsa"
    return make(path, 1000, age_days)


def test_hourly_prune_limits_oracle_cds_archives_per_engine_and_leaves_unrelated_files(
    tmp_path: Path,
) -> None:
    oracles_dir = tmp_path / "oracles"
    cds_dir = oracles_dir / "cds"
    forge = [_make_cds(cds_dir, "forge", f"{i:x}", i + 1) for i in range(6)]
    xmage = [_make_cds(cds_dir, "xmage", f"{i:x}", i + 10) for i in range(6)]
    oracle_m2 = make(oracles_dir / "m2" / "artifact.jar", 1000, 30)
    unrelated = [
        make(cds_dir / f"other-{'a' * 64}.jsa", 1000, 30),
        make(cds_dir / "forge-abc.jsa", 1000, 30),
        make(cds_dir / f"forge-{'A' * 64}.jsa", 1000, 30),
        make(cds_dir / f"forge-{'b' * 64}.jsa.tmp", 1000, 30),
        make(cds_dir / "nested" / f"forge-{'c' * 64}.jsa", 1000, 30),
    ]
    dir_entry = cds_dir / f"forge-{'d' * 64}.jsa"
    dir_entry.mkdir()

    dry = cache_prune.prune(tmp_path, 10**9, now=NOW, dry_run=True)
    assert {e.path for e in dry} == {forge[4], forge[5], xmage[4], xmage[5]}
    assert all(path.exists() for path in forge + xmage)

    removed = cache_prune.prune_hourly(tmp_path, now=NOW)
    assert removed is not None
    assert {e.path for e in removed} == {forge[4], forge[5], xmage[4], xmage[5]}
    assert all(path.exists() for path in forge[:4] + xmage[:4])
    assert all(not path.exists() for path in (forge[4], forge[5], xmage[4], xmage[5]))
    assert oracle_m2.exists() and dir_entry.is_dir()
    assert all(path.exists() for path in unrelated)

    # A removed archive can be recreated through the runner's CDS flags.
    regenerated = oracle_runner.cds_archive(oracles_dir, "forge", "4" * 64)
    assert regenerated == forge[4] and not regenerated.exists()
    assert oracle_runner.cds_flags(regenerated) == (
        "-XX:+AutoCreateSharedArchive",
        f"-XX:SharedArchiveFile={regenerated}",
    )
    assert regenerated.parent.is_dir()


def test_oracle_cds_prune_never_follows_symlinks(tmp_path: Path) -> None:
    target_dir = tmp_path / "outside"
    target_file = make(target_dir / "keep.jsa", 1000, 30)

    oracles_dir = tmp_path / "oracles"
    cds_dir = oracles_dir / "cds"
    archives = [_make_cds(cds_dir, "forge", f"{i:x}", i + 1) for i in range(5)]
    link_file = cds_dir / f"forge-{'f' * 64}.jsa"
    link_file.symlink_to(target_file)

    removed = cache_prune.prune_oracle_cds(tmp_path)
    assert [e.path for e in removed] == [archives[4]]
    assert link_file.is_symlink() and target_file.exists()

    # A symlinked `cds` directory is skipped without touching its target.
    linked_root = tmp_path / "linked-cds"
    (linked_root / "oracles").mkdir(parents=True)
    real_cds = linked_root / "real-cds"
    real_archives = [_make_cds(real_cds, "xmage", f"{i:x}", i + 1) for i in range(6)]
    (linked_root / "oracles" / "cds").symlink_to(real_cds, target_is_directory=True)
    assert cache_prune.prune_oracle_cds(linked_root) == []
    assert all(path.exists() for path in real_archives)

    # A symlinked `oracles.lock` is skipped without following it.
    lock_root = tmp_path / "linked-lock"
    lock_cds = lock_root / "oracles" / "cds"
    lock_archives = [_make_cds(lock_cds, "forge", f"{i:x}", i + 1) for i in range(6)]
    real_lock = make(target_dir / "real.lock", 0, 1)
    (lock_root / "oracles" / "oracles.lock").symlink_to(real_lock)
    assert cache_prune.prune_oracle_cds(lock_root) == []
    assert all(path.exists() for path in lock_archives)


def test_oracle_cds_prune_skips_when_oracle_lock_is_held(tmp_path: Path) -> None:
    oracles_dir = tmp_path / "oracles"
    cds_dir = oracles_dir / "cds"
    archives = [_make_cds(cds_dir, "forge", f"{i:x}", i + 1) for i in range(6)]
    lock = oracles_dir / "oracles.lock"

    with system.file_lock(lock):
        assert cache_prune.in_use(archives[5])
        assert cache_prune.prune_oracle_cds(tmp_path, dry_run=True) == []
        assert cache_prune.prune_hourly(tmp_path, now=NOW) == []
        assert all(path.exists() for path in archives)

    assert not cache_prune.in_use(archives[5])
    removed = cache_prune.prune_oracle_cds(tmp_path)
    assert {e.path for e in removed} == {archives[4], archives[5]}
    assert all(path.exists() for path in archives[:4])
    assert all(not path.exists() for path in archives[4:])
