"""Keep `$VELLUM_CACHE` under a size ceiling by evicting entries that can be rebuilt.

Nothing used to delete from the cache, so it grew to 88 GB and filled the volume it shares with
the hub's database. `prune` removes, oldest first, the cache entries whose name carries a content
hash (each is rebuilt on demand) and the per-run client outputs under `b3d/` (`out/`, `frames/`,
`match/`, `phone/`, `motion-film/`) until the cache is under the ceiling, and always removes
those untouched for `MAX_AGE_DAYS`. The expensive trees (`publish/`, `oracles/`, `llvm/`) are
never evicted for size, only when an entry in them has gone untouched for `MAX_AGE_DAYS`. A phone
build directory whose lock is held by a running build is never removed.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import time
from dataclasses import dataclass
from pathlib import Path

from . import paths, system

LIMIT_ENV = "VELLUM_CACHE_LIMIT_GB"
DEFAULT_LIMIT_GB = 40.0
MAX_AGE_DAYS = 14
MIN_FREE_GB = 20.0
PRUNE_INTERVAL_S = 3600
STAMP = "prune.stamp"
# Directories under the cache root whose entries are expensive to rebuild: removed by age only.
AGE_ONLY = ("publish", "oracles", "llvm")
# Subdirectories of `b3d/` whose children are per-run disposable outputs (rendered pictures,
# frame traces, match comparisons, phone smoke runs, motion filmstrips).
DISPOSABLE_DIRS = ("out", "frames", "match", "phone", "motion-film")
# Entries of `b3d/` whose name is a content hash or a checkout-path hash.
HASHED: re.Pattern[str] = re.compile(
    r"^(ignite-cards-recordings-.+|recordings-.+|corpus-.+|web-timelines-.+|build-[0-9a-f]{16}(\.lock)?)$"
)
BUILD_DIR: re.Pattern[str] = re.compile(r"^build-[0-9a-f]{16}$")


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
            stat = current.lstat()
        except OSError:
            continue
        total += getattr(stat, "st_blocks", 0) * 512 or stat.st_size
        if current.is_dir() and not current.is_symlink():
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
    """Whether a build is running in the phone build directory `path`: the checkout's cargo lock
    beside it, or the lock inside it that one phone build holds, is held."""
    if not BUILD_DIR.match(path.name):
        return False
    locks = [path.with_name(path.name + ".lock"), *path.glob("*/build.lock")]
    return any(lock.exists() and lock_is_held(lock) for lock in locks)


def disposable_paths(root: Path) -> list[Path]:
    b3d = root / "b3d"
    found = [
        child
        for child in sorted(b3d.glob("*"))
        if HASHED.match(child.name) and not child.name.endswith(".lock")
    ]
    for name in DISPOSABLE_DIRS:
        found.extend(sorted((b3d / name).glob("*")))
    return found


def entries(root: Path) -> list[Entry]:
    found = [
        Entry(child, last_modified(child), tree_size(child), False)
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
        if in_use(entry.path):
            continue
        if not dry_run:
            remove(entry.path)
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


def recover_free_space(root: Path, minimum: int) -> int:
    """Evicts disposable entries oldest first in one pass and returns the volume's free bytes."""
    for path in sorted(disposable_paths(root), key=last_modified):
        if in_use(path):
            continue
        try:
            remove(path)
        except OSError:
            pass
        # Removing a cache entry can reclaim less space than the entry appears to occupy.
        free = shutil.disk_usage(root).free
        if free >= minimum:
            return free
    return shutil.disk_usage(root).free


def require_free_space(root: Path | None = None) -> None:
    """Tries to make room for a phone build, then refuses if the volume is still short."""
    root = root or paths.cache_root()
    minimum = int(MIN_FREE_GB * 1e9)
    free = shutil.disk_usage(root).free
    if free < minimum:
        free = recover_free_space(root, minimum)
    if free < minimum:
        raise SystemExit(
            f"only {free / 1e9:.1f} GB free on the volume holding {root}; a phone build needs"
            f" {MIN_FREE_GB:g} GB. Run `just disk-usage` to see what uses it, and"
            " `vl cache prune` to evict old cache entries."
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
