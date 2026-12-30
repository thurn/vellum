"""Evict rebuildable cache entries by age and size, and make room before large builds."""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import stat
import time
from contextlib import ExitStack, suppress
from dataclasses import dataclass
from pathlib import Path

from . import paths, system

LIMIT_ENV = "VELLUM_CACHE_LIMIT_GB"
DEFAULT_LIMIT_GB = 40.0
# What the size limit always leaves for disposable entries, however much the rest of the cache
# holds. The limit covers the whole cache, but only disposable entries can go. In December 2026 the
# publish builds, Wine and the oracles alone passed 40 GB on one machine, so every hourly prune
# deleted every recordings pack, baseline snapshot and resume checkpoint, in use or not.
FLOOR_BYTES = 10_000_000_000
MAX_AGE_DAYS = 14
PRUNE_INTERVAL_S = 3600
STAMP = "prune.stamp"
# Directories under the cache root whose entries are expensive to rebuild: removed by age only.
# `oracles/` is never pruned here: its top-level directory mtimes (such as `oracles/m2`) stay
# old even while XMage and Forge read from them continuously, so evicting children by age
# leaves the oracle installation half-deleted.
AGE_ONLY = ("llvm",)
# Subdirectories of `b3d/` whose children are per-run disposable outputs (rendered pictures,
# frame traces, match comparisons, phone smoke runs, motion filmstrips).
DISPOSABLE_DIRS = ("out", "frames", "match", "phone", "motion-film")
# Entries of `b3d/` whose name is a content hash or a checkout-path hash.
HASHED: re.Pattern[str] = re.compile(
    r"^(ignite-cards-recordings-.+|ignite-completion-rows-.+|ignite-interface-names-.+|"
    r"recordings-.+|corpus-.+|web-timelines-.+|build-[0-9a-f]{16}(\.lock)?)$"
)
BUILD_DIR: re.Pattern[str] = re.compile(r"^build-[0-9a-f]{16}$")
BASELINE_KEY: re.Pattern[str] = re.compile(r"^[0-9a-f]{64}$")
BASELINE_ENTRY: re.Pattern[str] = re.compile(r"^entry-([0-9a-f]{64})\.(json|bin)$")
CDS_ARCHIVE: re.Pattern[str] = re.compile(r"^(forge|xmage)-([0-9a-f]{64})\.jsa$")
CDS_KEEP_PER_ENGINE = 4
PUBLISH_SHA: re.Pattern[str] = re.compile(r"[0-9a-f]{12}")
CARGO_TAG = "CACHEDIR.TAG"
CARGO_PROFILES = ("debug", "release", "search")
CARGO_LOCKS = (".cargo-build-lock", ".cargo-lock", ".cargo-artifact-lock")


@dataclass(frozen=True)
class Entry:
    path: Path
    modified: float
    size: int
    age_only: bool


def tree_size(path: Path) -> int:
    """Bytes on disk under `path` (the file's own size when it is a file). A file with several
    names under `path` counts once, as `du` counts it."""
    total = 0
    linked: set[tuple[int, int]] = set()
    stack = [path]
    while stack:
        current = stack.pop()
        try:
            info = current.lstat()
        except OSError:
            continue
        if info.st_nlink > 1 and not stat.S_ISDIR(info.st_mode):
            if (info.st_dev, info.st_ino) in linked:
                continue
            linked.add((info.st_dev, info.st_ino))
        total += getattr(info, "st_blocks", 0) * 512 or info.st_size
        if stat.S_ISDIR(info.st_mode):
            try:
                stack.extend(current.iterdir())
            except OSError:
                continue
    return total


def last_modified(path: Path) -> float:
    """The newest modification time of `path` and, for a build directory, its lock file."""
    times = []
    for candidate in (path, path.with_name(path.name + ".lock")):
        try:
            times.append(candidate.stat().st_mtime)
        except OSError:
            continue
    return max(times, default=0.0)


def lock_is_held(lock: Path) -> bool:
    """Whether another process holds `lock` right now."""
    try:
        with system.file_lock(lock, timeout=0):
            return False
    except system.LockHeld:
        return True
    except OSError:
        return False


def in_use(path: Path) -> bool:
    """Whether a build, baseline, or oracle CDS cache entry at `path` holds an active lock."""
    if BUILD_DIR.match(path.name):
        locks = [path.with_name(path.name + ".lock"), *path.glob("*/build.lock")]
        return any(lock.exists() and lock_is_held(lock) for lock in locks)
    if path.parent.name == "baselines" and path.parent.parent.name == "phase":
        lock = path.with_suffix(".lock")
        return lock.exists() and lock_is_held(lock)
    if (
        path.parent.name == "cds"
        and path.parent.parent.name == "oracles"
        and CDS_ARCHIVE.fullmatch(path.name)
    ):
        lock = path.parent.parent / "oracles.lock"
        return not lock.is_symlink() and lock.exists() and lock_is_held(lock)
    return False


def old_publish_builds(platform: Path) -> list[Path]:
    """The old commit outputs for one platform, even if its newest build is stale."""
    out = platform / "out"
    if out.is_symlink():
        return []
    builds = [
        path
        for path in out.glob("*")
        if PUBLISH_SHA.fullmatch(path.name) and not path.is_symlink() and path.is_dir()
    ]
    return sorted(builds, key=lambda path: (last_modified(path), path.name))[:-1]


def disposable_paths(root: Path) -> list[Path]:
    b3d = root / "b3d"
    found = [
        child
        for child in sorted(b3d.glob("*"))
        if HASHED.match(child.name) and not child.name.endswith(".lock")
    ]
    for name in DISPOSABLE_DIRS:
        found.extend(sorted((b3d / name).glob("*")))
    baselines = root / "phase" / "baselines"
    if not baselines.is_symlink():
        found.extend(
            child
            for child in sorted(baselines.glob("entry-*"))
            if not child.name.endswith(".lock")
        )
    publish = root / "publish"
    if not publish.is_symlink():
        for platform in publish.glob("*"):
            if not platform.is_symlink():
                found.extend(old_publish_builds(platform))
    return found


def _baseline_key(root: Path, path: Path) -> str | None:
    """The 64-hex key when `path` is a Phase baseline metadata or payload file."""
    if path.parent != root / "phase" / "baselines":
        return None
    matched = BASELINE_ENTRY.fullmatch(path.name)
    return matched.group(1) if matched else None


def _verified_baseline_mtime(baselines: Path, key: str) -> float | None:
    """The newest mtime of a structurally intact baseline pair, or None if incomplete."""
    meta = baselines / f"entry-{key}.json"
    payload = baselines / f"entry-{key}.bin"
    try:
        if (
            meta.is_symlink()
            or not meta.is_file()
            or payload.is_symlink()
            or not payload.is_file()
        ):
            return None
        doc = json.loads(meta.read_text(encoding="utf-8"))
        data = doc.get("data") if isinstance(doc, dict) else None
        if not isinstance(data, dict):
            return None
        expected_size = data.get("snapshot_size")
        expected_sha = data.get("snapshot_sha256")
        if (
            data.get("key") != key
            or type(expected_size) is not int
            or expected_size <= 0
            or not isinstance(expected_sha, str)
            or not BASELINE_KEY.fullmatch(expected_sha)
        ):
            return None
        meta_stat = meta.stat()
        payload_stat = payload.stat()
        if payload_stat.st_size != expected_size:
            return None
        return max(meta_stat.st_mtime, payload_stat.st_mtime)
    except (OSError, ValueError, TypeError):
        return None


def _retained_baseline_keys(root: Path) -> set[str]:
    """Keep the single newest verified Phase baseline out of routine size-ceiling pruning
    so consecutive waves on a full cache do not rebuild it every hour. Age eviction and
    low-space pressure recovery still remove it."""
    baselines = root / "phase" / "baselines"
    if baselines.is_symlink() or not baselines.is_dir():
        return set()
    candidates: list[tuple[float, str]] = []
    try:
        for child in baselines.glob("entry-*.json"):
            matched = BASELINE_ENTRY.fullmatch(child.name)
            if not matched:
                continue
            key = matched.group(1)
            modified = _verified_baseline_mtime(baselines, key)
            if modified is not None:
                candidates.append((modified, key))
    except OSError:
        return set()
    if not candidates:
        return set()
    _, newest = max(candidates)
    return {newest}


def entries(root: Path) -> list[Entry]:
    retained_baselines = _retained_baseline_keys(root)
    found = [
        Entry(
            child,
            last_modified(child),
            tree_size(child),
            child.is_relative_to(root / "publish")
            or (_baseline_key(root, child) in retained_baselines),
        )
        for child in disposable_paths(root)
    ]
    for name in AGE_ONLY:
        for child in sorted((root / name).glob("*")):
            found.append(Entry(child, last_modified(child), tree_size(child), True))
    return found


def remove(path: Path) -> None:
    if path.is_dir() and not path.is_symlink():
        shutil.rmtree(path, ignore_errors=True)
    else:
        path.unlink(missing_ok=True)
    if BUILD_DIR.match(path.name):
        path.with_name(path.name + ".lock").unlink(missing_ok=True)


def evict_cache_entry(
    root: Path, path: Path, *, dry_run: bool = False, locked_publish: Path | None = None
) -> bool:
    """Check the build's lock before eviction. A publisher can reuse the lock it holds."""
    try:
        with ExitStack() as locks:
            platform = path.parent.parent
            if platform.parent == root / "publish":
                if platform != locked_publish:
                    lock = platform / "publish.lock"
                    if dry_run:
                        if lock.exists() and lock_is_held(lock):
                            return False
                    else:
                        locks.enter_context(system.file_lock(lock, timeout=0))
                # A publish may have finished between listing the builds and acquiring its lock.
                if path not in old_publish_builds(platform):
                    return False
            if _baseline_key(root, path) is not None:
                lock = path.with_suffix(".lock")
                if dry_run:
                    if lock.exists() and lock_is_held(lock):
                        return False
                    return path.exists()
                locks.enter_context(system.file_lock(lock, timeout=0))
                if not path.exists():
                    return False
                for suffix in (".json", ".bin"):
                    remove(path.with_suffix(suffix))
                return not path.exists()
            if in_use(path):
                return False
            if not dry_run:
                remove(path)
            return dry_run or not path.exists()
    except (OSError, system.LockHeld):
        return False


def limit_bytes() -> int:
    return int(float(os.environ.get(LIMIT_ENV) or DEFAULT_LIMIT_GB) * 1e9)


def _oracle_cds_candidates(cds_dir: Path) -> dict[str, list[Entry]]:
    """Matching regular archive files directly under `oracles/cds`, grouped by engine."""
    grouped: dict[str, list[Entry]] = {}
    try:
        children = list(cds_dir.iterdir())
    except OSError:
        return {}
    for child in children:
        matched = CDS_ARCHIVE.fullmatch(child.name)
        if not matched:
            continue
        try:
            info = child.lstat()
        except OSError:
            continue
        if not stat.S_ISREG(info.st_mode):
            continue
        size = getattr(info, "st_blocks", 0) * 512 or info.st_size
        grouped.setdefault(matched.group(1), []).append(
            Entry(child, info.st_mtime, size, False)
        )
    return grouped


def prune_oracle_cds(
    root: Path,
    *,
    keep: int = CDS_KEEP_PER_ENGINE,
    dry_run: bool = False,
) -> list[Entry]:
    """Remove old generated Forge and XMage class-data sharing archives directly under
    `oracles/cds`, keeping the `keep` newest per engine. Coordinated with oracle runs via
    `oracles/oracles.lock`, skipping immediately if busy, and never following symlinks.
    """
    oracles_dir = root / "oracles"
    cds_dir = oracles_dir / "cds"
    lock = oracles_dir / "oracles.lock"
    if (
        oracles_dir.is_symlink()
        or not oracles_dir.is_dir()
        or cds_dir.is_symlink()
        or not cds_dir.is_dir()
        or lock.is_symlink()
    ):
        return []
    initial = _oracle_cds_candidates(cds_dir)
    if not any(len(group) > keep for group in initial.values()):
        return []
    try:
        with ExitStack() as locks:
            if dry_run:
                if lock.exists() and lock_is_held(lock):
                    return []
            else:
                locks.enter_context(system.file_lock(lock, timeout=0))
            if (
                oracles_dir.is_symlink()
                or not oracles_dir.is_dir()
                or cds_dir.is_symlink()
                or not cds_dir.is_dir()
            ):
                return []
            grouped = _oracle_cds_candidates(cds_dir)
            removed: list[Entry] = []
            for group in grouped.values():
                ordered = sorted(
                    group, key=lambda entry: (entry.modified, entry.path.name)
                )
                for entry in ordered[:-keep] if keep > 0 else ordered:
                    if dry_run:
                        removed.append(entry)
                        continue
                    try:
                        info = entry.path.lstat()
                        if not stat.S_ISREG(info.st_mode):
                            continue
                        entry.path.unlink()
                    except OSError:
                        continue
                    removed.append(entry)
            return removed
    except (OSError, system.LockHeld):
        return []


def prune(
    root: Path,
    limit: int,
    now: float | None = None,
    dry_run: bool = False,
    floor: int = 0,
) -> list[Entry]:
    """Removes entries older than `MAX_AGE_DAYS`, then the least recently modified hashed
    entries until `root` is within `limit` bytes or those entries are within `floor` bytes.
    Also keeps only the newest generated oracle CDS archives per engine.
    Returns what it removed."""
    now = time.time() if now is None else now
    cutoff = now - MAX_AGE_DAYS * 86400
    total = tree_size(root)
    found = sorted(entries(root), key=lambda e: e.modified)
    disposable = sum(entry.size for entry in found if not entry.age_only)
    removed = []
    for entry in found:
        stale = entry.modified < cutoff
        if not stale and (entry.age_only or total <= limit or disposable <= floor):
            continue
        if not evict_cache_entry(root, entry.path, dry_run=dry_run):
            continue
        total -= entry.size
        if not entry.age_only:
            disposable -= entry.size
        removed.append(entry)
    removed.extend(prune_oracle_cds(root, dry_run=dry_run))
    return removed


def prune_hourly(
    root: Path | None = None, now: float | None = None
) -> list[Entry] | None:
    """Runs `prune` unless one ran in the last hour (recorded in a stamp file in the cache).
    Returns what was removed, or None when it was skipped."""
    root = root or paths.cache_root()
    now = time.time() if now is None else now
    stamp = root / STAMP
    try:
        if now - stamp.stat().st_mtime < PRUNE_INTERVAL_S:
            return None
    except OSError:
        pass
    stamp.touch()
    os.utime(stamp, (now, now))
    return prune(root, limit_bytes(), now, floor=FLOOR_BYTES)


def local_cargo_targets(root: Path, targets: tuple[Path, ...] | None) -> list[Path]:
    """Use only Cargo directories on the volume where the build needs to make room."""
    if targets is None:
        checkout = paths.main_checkout()
        targets = (checkout / "target",) if checkout is not None else ()
    try:
        device = root.stat().st_dev
    except OSError:
        return []
    found: list[Path] = []
    for target in dict.fromkeys(targets):
        with suppress(OSError):
            if (
                not target.is_symlink()
                and target.is_dir()
                and target.stat().st_dev == device
            ):
                found.append(target)
    return found


def is_cargo_profile(path: Path) -> bool:
    return path.name in CARGO_PROFILES or any(
        (path / lock).is_file() for lock in CARGO_LOCKS
    )


def cargo_profiles(target: Path) -> list[Path]:
    profiles = []
    for path in target.glob("*"):
        if path.is_symlink() or not path.is_dir():
            continue
        if is_cargo_profile(path):
            profiles.append(path)
        elif (path / CARGO_TAG).is_file():
            children = list(path.glob("*"))
            nested = [
                p
                for p in children
                if not p.is_symlink() and p.is_dir() and is_cargo_profile(p)
            ]
            # A target triple owns one lock per profile. Leave its parent intact so a build
            # can safely create a new profile while recovery clears an existing one.
            if nested:
                profiles.extend(nested)
            elif any(child.name != CARGO_TAG for child in children):
                profiles.append(path)
    return profiles


def evict_cargo_profile(profile: Path) -> bool:
    """Clear unused outputs under Cargo's profile locks and report any deletion attempt."""
    attempted = False
    try:
        with ExitStack() as locks:
            for name in CARGO_LOCKS:
                lock = profile / name
                if lock.is_symlink():
                    return False
                locks.enter_context(system.file_lock(lock, timeout=0))
            # Preserve the lock inodes. Cargo can already have one open while it waits for us.
            for child in profile.iterdir():
                if child.name not in (*CARGO_LOCKS, CARGO_TAG):
                    with suppress(OSError):
                        remove(child)
                        attempted = True
    except (OSError, system.LockHeld):
        pass
    return attempted


def recover_free_space(
    root: Path,
    minimum: int,
    protected: tuple[Path, ...] = (),
    *,
    locked_publish: Path | None = None,
    cargo_targets: tuple[Path, ...] | None = None,
) -> int:
    """Evict disposable cache entries, then unused Cargo outputs, oldest first in each group."""
    for path in sorted(disposable_paths(root), key=last_modified):
        evict_cache_entry(root, path, locked_publish=locked_publish)
        # Removing a cache entry can reclaim less space than the entry appears to occupy.
        free = shutil.disk_usage(root).free
        if free >= minimum:
            return free
    targets = local_cargo_targets(root, cargo_targets)
    if targets:
        protected = tuple(path.resolve() for path in protected)
        profiles = {profile for target in targets for profile in cargo_profiles(target)}
        for profile in sorted(
            profiles, key=lambda profile: (last_modified(profile), profile)
        ):
            resolved = profile.resolve()
            if any(
                resolved.is_relative_to(path) or path.is_relative_to(resolved)
                for path in protected
            ):
                continue
            if not evict_cargo_profile(profile):
                continue
            free = shutil.disk_usage(root).free
            if free >= minimum:
                return free
    return shutil.disk_usage(root).free


def remaining_space_users(
    root: Path, cargo_targets: tuple[Path, ...] | None = None
) -> str:
    """List the largest cache and Cargo directories left after recovery."""
    publish = root / "publish"
    candidates = [path for path in root.glob("*") if path != publish]
    if not publish.is_symlink():
        for platform in publish.glob("*"):
            if not platform.is_symlink():
                out = platform / "out"
                candidates.extend(path for path in platform.glob("*") if path != out)
                if not out.is_symlink():
                    candidates.extend(out.glob("*"))
    for target in local_cargo_targets(root, cargo_targets):
        candidates.extend(target.glob("*"))
    largest = sorted(((tree_size(path), path) for path in candidates), reverse=True)[:5]
    return "".join(f"\n  {size / 1e9:.2f} GB  {path}" for size, path in largest if size)


def require_free_space(
    root: Path | None = None,
    *,
    minimum_gb: float,
    protected: tuple[Path, ...] = (),
    locked_publish: Path | None = None,
    cargo_targets: tuple[Path, ...] | None = None,
    shortage_hint: str | None = None,
) -> None:
    """Try to make room for a build, then refuse if the volume is still short."""
    root = root or paths.cache_root()
    root.mkdir(parents=True, exist_ok=True)
    minimum = int(minimum_gb * 1e9)
    free = shutil.disk_usage(root).free
    if free < minimum:
        free = recover_free_space(
            root,
            minimum,
            protected,
            locked_publish=locked_publish,
            cargo_targets=cargo_targets,
        )
    if free < minimum:
        shortage = (
            f"only {free / 1e9:.1f} GB free on the volume holding {root}. This build needs"
            f" {minimum_gb:g} GB."
        )
        if shortage_hint is not None:
            # A cloud handoff needs the free-space reading. Sizing its retained trees can
            # walk the entire unpacked build pack before printing the same next step.
            raise SystemExit(f"{shortage}\n{shortage_hint}")
        remaining = remaining_space_users(root, cargo_targets)
        raise SystemExit(
            shortage
            + (
                f"\nLargest cache and Cargo entries left after recovery{remaining}"
                if remaining
                else ""
            )
            + "\nFree space on this volume and retry, or build on a machine with more space."
        )


def run(args: argparse.Namespace) -> int:
    root = paths.cache_root()
    removed = prune(root, limit_bytes(), dry_run=args.dry_run, floor=FLOOR_BYTES)
    verb = "would remove" if args.dry_run else "removed"
    for entry in removed:
        print(f"{verb} {entry.path} ({entry.size / 1e9:.2f} GB)")
    print(f"{verb} {len(removed)} entries, {sum(e.size for e in removed) / 1e9:.1f} GB")
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    cache = sub.add_parser("cache", help="manage $VELLUM_CACHE")
    inner = cache.add_subparsers(dest="cache_command", required=True)
    parser = inner.add_parser(
        "prune", help=f"evict old entries until $VELLUM_CACHE is under {LIMIT_ENV}"
    )
    parser.add_argument("--dry-run", action="store_true", help="list, don't delete")
    parser.set_defaults(func=run)
