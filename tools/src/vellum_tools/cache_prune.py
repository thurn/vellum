"""Evict rebuildable cache entries by age and size, and make room before large builds."""

from __future__ import annotations

import argparse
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
    r"^(ignite-cards-recordings-.+|ignite-completion-rows-.+|recordings-.+|corpus-.+|web-timelines-.+|build-[0-9a-f]{16}(\.lock)?)$"
)
BUILD_DIR: re.Pattern[str] = re.compile(r"^build-[0-9a-f]{16}$")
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
    """Bytes on disk under `path` (the file's own size when it is a file)."""
    total = 0
    stack = [path]
    while stack:
        current = stack.pop()
        try:
            info = current.lstat()
        except OSError:
            continue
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
    """Whether a build or baseline cache entry at `path` holds an active lock."""
    if BUILD_DIR.match(path.name):
        locks = [path.with_name(path.name + ".lock"), *path.glob("*/build.lock")]
        return any(lock.exists() and lock_is_held(lock) for lock in locks)
    if path.parent.name == "baselines" and path.parent.parent.name == "phase":
        lock = path.with_suffix(".lock")
        return lock.exists() and lock_is_held(lock)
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


def entries(root: Path) -> list[Entry]:
    found = [
        Entry(
            child,
            last_modified(child),
            tree_size(child),
            child.is_relative_to(root / "publish"),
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
            if in_use(path):
                return False
            if not dry_run:
                remove(path)
            return dry_run or not path.exists()
    except (OSError, system.LockHeld):
        return False


def limit_bytes() -> int:
    return int(float(os.environ.get(LIMIT_ENV) or DEFAULT_LIMIT_GB) * 1e9)


def prune(
    root: Path, limit: int, now: float | None = None, dry_run: bool = False
) -> list[Entry]:
    """Removes entries older than `MAX_AGE_DAYS`, then the least recently modified hashed
    entries until `root` is within `limit` bytes. Returns what it removed."""
    now = time.time() if now is None else now
    cutoff = now - MAX_AGE_DAYS * 86400
    total = tree_size(root)
    removed = []
    for entry in sorted(entries(root), key=lambda e: e.modified):
        stale = entry.modified < cutoff
        if not stale and (entry.age_only or total <= limit):
            continue
        if not evict_cache_entry(root, entry.path, dry_run=dry_run):
            continue
        total -= entry.size
        removed.append(entry)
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
    return prune(root, limit_bytes(), now)


def local_cargo_target(root: Path) -> Path | None:
    """Only the main checkout's target directory can free space for this cache volume."""
    checkout = paths.main_checkout()
    if checkout is None:
        return None
    target = checkout / "target"
    try:
        if (
            not target.is_symlink()
            and target.is_dir()
            and target.stat().st_dev == root.stat().st_dev
        ):
            return target
    except OSError:
        pass
    return None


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


def evict_cargo_profile(profile: Path) -> None:
    """Clear unused outputs while holding both old and current Cargo's profile locks."""
    try:
        with ExitStack() as locks:
            for name in CARGO_LOCKS:
                lock = profile / name
                if lock.is_symlink():
                    return
                locks.enter_context(system.file_lock(lock, timeout=0))
            # Preserve the lock inodes. Cargo can already have one open while it waits for us.
            for child in profile.iterdir():
                if child.name not in (*CARGO_LOCKS, CARGO_TAG):
                    with suppress(OSError):
                        remove(child)
    except (OSError, system.LockHeld):
        pass


def recover_free_space(
    root: Path,
    minimum: int,
    protected: tuple[Path, ...] = (),
    *,
    locked_publish: Path | None = None,
) -> int:
    """Evict disposable cache entries, then unused Cargo outputs, oldest first in each group."""
    for path in sorted(disposable_paths(root), key=last_modified):
        evict_cache_entry(root, path, locked_publish=locked_publish)
        # Removing a cache entry can reclaim less space than the entry appears to occupy.
        free = shutil.disk_usage(root).free
        if free >= minimum:
            return free
    target = local_cargo_target(root)
    if target is not None:
        protected = tuple(path.resolve() for path in protected)
        for profile in sorted(cargo_profiles(target), key=last_modified):
            resolved = profile.resolve()
            if any(
                resolved.is_relative_to(path) or path.is_relative_to(resolved)
                for path in protected
            ):
                continue
            evict_cargo_profile(profile)
            free = shutil.disk_usage(root).free
            if free >= minimum:
                return free
    return shutil.disk_usage(root).free


def remaining_space_users(root: Path) -> str:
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
    target = local_cargo_target(root)
    if target is not None:
        candidates.extend(target.glob("*"))
    largest = sorted(((tree_size(path), path) for path in candidates), reverse=True)[:5]
    return "".join(f"\n  {size / 1e9:.2f} GB  {path}" for size, path in largest if size)


def require_free_space(
    root: Path | None = None,
    *,
    minimum_gb: float,
    protected: tuple[Path, ...] = (),
    locked_publish: Path | None = None,
) -> None:
    """Try to make room for a build, then refuse if the volume is still short."""
    root = root or paths.cache_root()
    root.mkdir(parents=True, exist_ok=True)
    minimum = int(minimum_gb * 1e9)
    free = shutil.disk_usage(root).free
    if free < minimum:
        free = recover_free_space(
            root, minimum, protected, locked_publish=locked_publish
        )
    if free < minimum:
        remaining = remaining_space_users(root)
        raise SystemExit(
            f"only {free / 1e9:.1f} GB free on the volume holding {root}; this build needs"
            f" {minimum_gb:g} GB."
            + (
                f"\nLargest cache and Cargo entries left after recovery{remaining}"
                if remaining
                else ""
            )
        )


def run(args: argparse.Namespace) -> int:
    root = paths.cache_root()
    removed = prune(root, limit_bytes(), dry_run=args.dry_run)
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
