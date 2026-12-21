"""Bounded single-writer cache for the clean Phase client corpus baseline snapshot.

Reuses the exact clean corpus signatures snapshot across matching manifest attempts on one
host without sharing worktree build outputs. Reuse is restricted to proven clean Git
checkouts whose checkout identity, external client data, build settings, Cargo config,
toolchain, and applicable environment all match. Any doubt, missing or corrupt entry, or
eviction falls back to the existing clean build-and-snapshot path.
"""

from __future__ import annotations

import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable, Iterator
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass, field
from pathlib import Path

from .. import paths, system
from ..client import cli as client_cli
from . import checkpoint_files
from . import checkpoint_inputs as inputs

VERSION = 1
MAX_ENTRIES = 8
KEY_RE: re.Pattern[str] = re.compile(r"[0-9a-f]{64}")
COMMIT_RE: re.Pattern[str] = re.compile(r"[0-9a-f]{40}|[0-9a-f]{64}")

# Environment variables that only affect scheduling, progress display, or cache location.
IGNORED_ENV: frozenset[str] = frozenset(
    {
        "CARGO_MAKEFLAGS",
        "CARGO_BUILD_JOBS",
        "CARGO_TERM_COLOR",
        "CARGO_TERM_PROGRESS_WHEN",
        "CARGO_TERM_PROGRESS_WIDTH",
        "RAYON_NUM_THREADS",
        "RUST_TEST_THREADS",
        "VELLUM_CACHE",
        "VELLUM_CACHE_LIMIT_GB",
        "VELLUM_FUZZ_JOBS",
        "VELLUM_LOW_PRIORITY",
    }
)
ENV_PREFIXES: tuple[str, ...] = ("CARGO_", "RUST", "VELLUM_")
ENV_NAMES: frozenset[str] = frozenset(
    {
        "PATH",
        "LANG",
        "LC_ALL",
        "CC",
        "CXX",
        "CFLAGS",
        "CXXFLAGS",
        "LDFLAGS",
        "SDKROOT",
        "MACOSX_DEPLOYMENT_TARGET",
        "PKG_CONFIG_PATH",
        "PKG_CONFIG_SYSROOT_DIR",
    }
)
UNSAFE_GIT_ENV: tuple[str, ...] = (
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
)


@dataclass
class Diagnostics:
    """Record only fixed stage names and durations. The cache inputs can be private."""

    cache: str = "bypass"
    seconds: dict[str, float] = field(default_factory=dict)

    @contextmanager
    def measure(self, stage: str) -> Iterator[None]:
        start = time.monotonic()
        try:
            yield
        finally:
            # A prune during the copy can make the corpus retry the same stage.
            elapsed = time.monotonic() - start
            self.seconds[stage] = round(self.seconds.get(stage, 0.0) + elapsed, 6)

    def packet(self) -> dict[str, object]:
        # Counts add across manifest shards, even if some hit and others miss.
        return {"cache": {self.cache: 1}, "seconds": self.seconds}


@dataclass(frozen=True)
class Identity:
    key: str
    commit: str
    tree: str


def _normalize_path(raw: str, repo: Path) -> str:
    """Normalizes PATH entries inside the checkout so separate worktrees on one host share
    the same key while preserving all external PATH entries and relative ordering."""
    resolved_repo = repo.resolve()
    parts: list[str] = []
    for item in raw.split(os.pathsep):
        if not item:
            parts.append(item)
            continue
        try:
            rel = Path(item).resolve().relative_to(resolved_repo).as_posix()
            parts.append(f"<repo>/{rel}" if rel != "." else "<repo>")
        except (OSError, ValueError):
            parts.append(item)
    return os.pathsep.join(parts)


def _cargo_user_config() -> dict[str, str | None]:
    home = Path(os.environ.get("CARGO_HOME") or (Path.home() / ".cargo"))
    result: dict[str, str | None] = {}
    for name in ("config.toml", "config"):
        path = home / name
        if path.is_file():
            result[name] = inputs.contents(path)
        elif path.exists():
            raise ValueError(f"unexpected cargo config entry: {path}")
        else:
            result[name] = None
    return result


def clean_identity() -> Identity | None:
    """Returns the conservative clean-input identity, or `None` when cleanliness or any
    input cannot be proven."""
    if any(os.environ.get(name) for name in UNSAFE_GIT_ENV):
        return None
    try:
        commit = os.fsdecode(inputs.git("rev-parse", "HEAD")).strip()
        tree = os.fsdecode(inputs.git("rev-parse", "HEAD^{tree}")).strip()
        if not COMMIT_RE.fullmatch(commit) or not COMMIT_RE.fullmatch(tree):
            return None
        if inputs.git("status", "--porcelain=v1", "-z", "-uall"):
            return None
        override = os.environ.get("VELLUM_CLIENT_DATA")
        external_data = inputs.files(Path(override)) if override else None
        tc = inputs.toolchain()
        cargo_cfg = _cargo_user_config()
        env: dict[str, str] = {}
        for key, value in os.environ.items():
            if key in IGNORED_ENV:
                continue
            if key.startswith(ENV_PREFIXES) or key in ENV_NAMES:
                env[key] = (
                    _normalize_path(value, paths.REPO) if key == "PATH" else value
                )
        fingerprint = {
            "version": VERSION,
            "commit": commit,
            "tree": tree,
            "platform": [platform.system(), platform.machine(), sys.platform],
            "build_args": client_cli.scoped_build_args("client"),
            "toolchain": tc,
            "cargo_config": cargo_cfg,
            "external_data": external_data,
            "env": env,
        }
        return Identity(inputs.digest(fingerprint), commit, tree)
    except (OSError, ValueError, subprocess.CalledProcessError):
        return None


def cache_dir() -> Path:
    root = checkpoint_files.safe(paths.cache_root() / "phase" / "baselines")
    root.mkdir(parents=True, exist_ok=True)
    return checkpoint_files.safe(root)


def _entry_paths(root: Path, key: str) -> tuple[Path, Path, Path]:
    if not KEY_RE.fullmatch(key):
        raise ValueError(f"invalid baseline cache key: {key}")
    return (
        checkpoint_files.safe(root / f"entry-{key}.lock"),
        checkpoint_files.safe(root / f"entry-{key}.json"),
        checkpoint_files.safe(root / f"entry-{key}.bin"),
    )


def _atomic_copy(source: Path, destination: Path) -> None:
    checkpoint_files.safe(destination)
    fd, name = tempfile.mkstemp(prefix=f".{destination.name}.", dir=destination.parent)
    temp = Path(name)
    try:
        with os.fdopen(fd, "wb") as dst, source.open("rb") as src:
            shutil.copyfileobj(src, dst)
            dst.flush()
            os.fsync(dst.fileno())
        os.replace(temp, destination)
    finally:
        temp.unlink(missing_ok=True)


def _copy_validated(
    meta_path: Path, bin_path: Path, identity: Identity, destination: Path
) -> Path | None:
    try:
        if (
            checkpoint_files.safe(meta_path).is_symlink()
            or not meta_path.is_file()
            or checkpoint_files.safe(bin_path).is_symlink()
            or not bin_path.is_file()
        ):
            raise ValueError("unsafe or missing baseline cache entry")
        data = checkpoint_files.read(meta_path)
        expected_sha = data.get("snapshot_sha256")
        expected_size = data.get("snapshot_size")
        if (
            data.get("key") != identity.key
            or data.get("commit") != identity.commit
            or data.get("tree") != identity.tree
            or not isinstance(expected_sha, str)
            or not KEY_RE.fullmatch(expected_sha)
            or type(expected_size) is not int
            or expected_size <= 0
        ):
            raise ValueError("invalid baseline cache metadata")
        shutil.copyfile(bin_path, destination)
        if (
            destination.stat().st_size != expected_size
            or inputs.contents(destination) != expected_sha
        ):
            raise ValueError("baseline snapshot checksum mismatch")
        return destination
    except (OSError, ValueError, TypeError, RecursionError, json.JSONDecodeError):
        destination.unlink(missing_ok=True)
        for path in (meta_path, bin_path):
            try:
                path.unlink(missing_ok=True)
            except OSError:
                pass
        return None


def _publish(
    meta_path: Path, bin_path: Path, identity: Identity, produced: Path
) -> None:
    try:
        if produced.is_symlink() or not produced.is_file():
            return
        size = produced.stat().st_size
        if size <= 0:
            return
        snapshot_sha = inputs.contents(produced)
        _atomic_copy(produced, bin_path)
        checkpoint_files.save(
            meta_path,
            {
                "key": identity.key,
                "commit": identity.commit,
                "tree": identity.tree,
                "snapshot_sha256": snapshot_sha,
                "snapshot_size": size,
            },
        )
    except (OSError, ValueError):
        pass


def _touch(*paths_to_touch: Path) -> None:
    for path in paths_to_touch:
        try:
            os.utime(path, None)
        except OSError:
            pass


def _prune(root: Path, *, keep: str, max_entries: int = MAX_ENTRIES) -> None:
    try:
        metas: list[tuple[float, str]] = []
        bins: set[str] = set()
        for child in root.iterdir():
            if child.is_symlink() or not child.is_file():
                continue
            name = child.name
            if name.startswith("entry-") and name.endswith(".json"):
                key = name[len("entry-") : -len(".json")]
                if KEY_RE.fullmatch(key):
                    metas.append((child.stat().st_mtime, key))
            elif name.startswith("entry-") and name.endswith(".bin"):
                key = name[len("entry-") : -len(".bin")]
                if KEY_RE.fullmatch(key):
                    bins.add(key)
        metas.sort(reverse=True)
        kept = {keep}
        evict: list[str] = []
        for _, key in metas:
            if key in kept:
                continue
            if len(kept) < max_entries:
                kept.add(key)
            else:
                evict.append(key)
        for key in bins:
            if key not in kept and key not in evict:
                evict.append(key)
        for key in evict:
            lock_path = root / f"entry-{key}.lock"
            try:
                with system.file_lock(lock_path, timeout=0):
                    (root / f"entry-{key}.json").unlink(missing_ok=True)
                    (root / f"entry-{key}.bin").unlink(missing_ok=True)
            except (OSError, system.LockHeld):
                continue
    except OSError:
        pass


def get_or_create(
    temp: Path, produce: Callable[[Path], Path | str], diagnostics: Diagnostics
) -> Path | str:
    """Returns a private per-attempt baseline snapshot under `temp`, reusing a proven
    clean cached snapshot when inputs match, or running `produce(temp)` on any doubt,
    miss, corruption, or eviction."""
    with diagnostics.measure("identity"):
        identity = clean_identity()
    if identity is None:
        diagnostics.cache = "bypass_inputs"
        return produce(temp)
    diagnostics.cache = "bypass_storage"
    try:
        root = cache_dir()
        lock_path, meta_path, bin_path = _entry_paths(root, identity.key)
        if lock_path.exists() and (
            not lock_path.is_file() or lock_path.stat().st_nlink != 1
        ):
            raise ValueError("unsafe baseline cache lock")
    except (OSError, ValueError):
        return produce(temp)

    with ExitStack() as locks:
        with diagnostics.measure("lock_wait"):
            locks.enter_context(system.file_lock(lock_path))
        diagnostics.cache = "miss"
        if meta_path.exists():
            with diagnostics.measure("copy"):
                cached = _copy_validated(
                    meta_path, bin_path, identity, temp / "signatures.bin"
                )
            if cached is not None:
                diagnostics.cache = "hit"
                _touch(meta_path, bin_path)
                return cached
            diagnostics.cache = "invalid"
        produced = produce(temp)
        if isinstance(produced, str):
            return produced
        with diagnostics.measure("publish"):
            _publish(meta_path, bin_path, identity, produced)
            _prune(root, keep=identity.key)
        return produced
