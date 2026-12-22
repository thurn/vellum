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
        "CARGO_TERM_QUIET",
        "CARGO_TERM_VERBOSE",
        "RAYON_NUM_THREADS",
        "RUST_TEST_THREADS",
        "VELLUM_CACHE",
        "VELLUM_CACHE_LIMIT_GB",
        "VELLUM_FUZZ_JOBS",
        "VELLUM_LOW_PRIORITY",
    }
)
ENV_PREFIXES: tuple[str, ...] = ("CARGO_", "RUST", "VELLUM_")
REPO_PATH_ENV: frozenset[str] = frozenset({"CARGO_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"})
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
    """Record only fixed stage names, safe reason codes, and durations. Cache inputs can
    be private."""

    cache: str = "bypass"
    reason: str = ""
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
        out: dict[str, object] = {"cache": {self.cache: 1}, "seconds": self.seconds}
        if self.reason:
            out["reason"] = {self.reason: 1}
        return out


@dataclass(frozen=True)
class Identity:
    key: str
    commit: str
    tree: str


def _normalize_single_path(raw: str, repo: Path) -> str:
    """Rewrites a path inside `repo` to `<repo>/...` so separate worktrees on one host
    share the same key while keeping all external paths verbatim."""
    if not raw:
        return raw
    try:
        rel = Path(raw).resolve().relative_to(repo.resolve()).as_posix()
        return f"<repo>/{rel}" if rel != "." else "<repo>"
    except (OSError, ValueError):
        return raw


def _normalize_path(raw: str, repo: Path) -> str:
    """Normalizes PATH entries inside the checkout so separate worktrees on one host share
    the same key while preserving all external PATH entries and relative ordering."""
    return os.pathsep.join(
        _normalize_single_path(item, repo) for item in raw.split(os.pathsep)
    )


def _normalized_cargo_home() -> str | None:
    """Resolves `CARGO_HOME` aliases (such as a cloud-pack symlink to `~/.cargo`) so
    worktrees using the same underlying Cargo home share one key, while a genuinely
    different Cargo home still invalidates reuse."""
    raw = os.environ.get("CARGO_HOME")
    if not raw:
        return None
    resolved = Path(raw).resolve()
    default = (Path.home() / ".cargo").resolve()
    return None if resolved == default else str(resolved)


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


def _clean_identity_with_reason() -> tuple[Identity | None, str]:
    """Returns `(identity, "")`, or `(None, reason)` with a fixed safe reason code when
    cleanliness or any input cannot be proven."""
    if any(os.environ.get(name) for name in UNSAFE_GIT_ENV):
        return None, "unsafe_git_env"
    try:
        commit = os.fsdecode(inputs.git("rev-parse", "HEAD")).strip()
        tree = os.fsdecode(inputs.git("rev-parse", "HEAD^{tree}")).strip()
        if not COMMIT_RE.fullmatch(commit) or not COMMIT_RE.fullmatch(tree):
            return None, "git_revision"
        if inputs.git("status", "--porcelain=v1", "-z", "-uall"):
            return None, "dirty_worktree"
    except (OSError, ValueError, subprocess.CalledProcessError):
        return None, "git_revision"
    try:
        override = os.environ.get("VELLUM_CLIENT_DATA")
        external_data = inputs.files(Path(override)) if override else None
    except (OSError, ValueError):
        return None, "external_data"
    try:
        tc = inputs.toolchain()
    except (OSError, ValueError, subprocess.CalledProcessError):
        return None, "toolchain"
    try:
        cargo_cfg = _cargo_user_config()
    except (OSError, ValueError):
        return None, "cargo_config"
    try:
        env: dict[str, str] = {}
        for key, value in os.environ.items():
            if key in IGNORED_ENV or key == "CARGO_HOME":
                continue
            if key == "PATH":
                env[key] = _normalize_path(value, paths.REPO)
            elif key in REPO_PATH_ENV:
                env[key] = _normalize_single_path(value, paths.REPO)
            elif key.startswith(ENV_PREFIXES) or key in ENV_NAMES:
                env[key] = value
        cargo_home = _normalized_cargo_home()
        if cargo_home is not None:
            env["CARGO_HOME"] = cargo_home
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
        return Identity(inputs.digest(fingerprint), commit, tree), ""
    except (OSError, ValueError):
        return None, "env_error"


def clean_identity() -> Identity | None:
    """Returns the conservative clean-input identity, or `None` when cleanliness or any
    input cannot be proven."""
    identity, _ = _clean_identity_with_reason()
    return identity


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
) -> tuple[Path | None, str]:
    reason = "io_error"
    try:
        if (
            checkpoint_files.safe(meta_path).is_symlink()
            or checkpoint_files.safe(bin_path).is_symlink()
        ):
            reason = "unsafe_entry"
            raise ValueError(reason)
        if not meta_path.exists():
            reason = "missing_meta"
            raise ValueError(reason)
        if not bin_path.exists():
            reason = "missing_payload"
            raise ValueError(reason)
        if not meta_path.is_file() or not bin_path.is_file():
            reason = "unsafe_entry"
            raise ValueError(reason)
        reason = "bad_metadata"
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
            raise ValueError(reason)
        reason = "io_error"
        shutil.copyfile(bin_path, destination)
        if (
            destination.stat().st_size != expected_size
            or inputs.contents(destination) != expected_sha
        ):
            reason = "checksum_mismatch"
            raise ValueError(reason)
        return destination, ""
    except (OSError, ValueError, TypeError, RecursionError, json.JSONDecodeError):
        destination.unlink(missing_ok=True)
        for path in (meta_path, bin_path):
            try:
                path.unlink(missing_ok=True)
            except OSError:
                pass
        return None, reason


def _miss_reason(root: Path, identity: Identity) -> str:
    """Distinguishes an absent revision from a different-inputs miss on the same commit
    without inspecting or logging any environment value."""
    try:
        for child in root.glob("entry-*.json"):
            if child.is_symlink() or not child.is_file():
                continue
            try:
                data = checkpoint_files.read(child)
            except (
                OSError,
                ValueError,
                TypeError,
                RecursionError,
                json.JSONDecodeError,
            ):
                continue
            if (
                data.get("commit") == identity.commit
                and data.get("tree") == identity.tree
            ):
                return "input_mismatch"
    except OSError:
        pass
    return "absent"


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
        identity, reason = _clean_identity_with_reason()
    if identity is None:
        diagnostics.cache = "bypass_inputs"
        diagnostics.reason = reason
        return produce(temp)
    diagnostics.cache = "bypass_storage"
    try:
        root = cache_dir()
        lock_path, meta_path, bin_path = _entry_paths(root, identity.key)
        if lock_path.is_symlink() or (
            lock_path.exists()
            and (not lock_path.is_file() or lock_path.stat().st_nlink != 1)
        ):
            diagnostics.reason = "unsafe_lock"
            return produce(temp)
    except (OSError, ValueError):
        diagnostics.reason = "storage_error"
        return produce(temp)

    with ExitStack() as locks:
        with diagnostics.measure("lock_wait"):
            locks.enter_context(system.file_lock(lock_path))
        if (
            meta_path.exists()
            or bin_path.exists()
            or meta_path.is_symlink()
            or bin_path.is_symlink()
        ):
            with diagnostics.measure("copy"):
                cached, invalid_reason = _copy_validated(
                    meta_path, bin_path, identity, temp / "signatures.bin"
                )
            if cached is not None:
                diagnostics.cache = "hit"
                diagnostics.reason = ""
                _touch(meta_path, bin_path)
                return cached
            diagnostics.cache = "invalid"
            diagnostics.reason = invalid_reason
        else:
            diagnostics.cache = "miss"
            diagnostics.reason = _miss_reason(root, identity)
        produced = produce(temp)
        if isinstance(produced, str):
            return produced
        with diagnostics.measure("publish"):
            _publish(meta_path, bin_path, identity, produced)
            _prune(root, keep=identity.key)
        return produced
