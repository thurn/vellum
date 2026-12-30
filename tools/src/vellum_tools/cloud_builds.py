"""Select the builds `vl cloud-pack` runs and the target packs it can reuse.

`cloud_pack.py` runs from a clone as a script with the standard library alone, and imports this
file beside it, so this file imports nothing of the package's either.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import tomllib
from collections import deque
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any

REPO: Path = Path(__file__).resolve().parents[3]
# The folders the pack holds: each `[product.*]` whose outputs are all under one is built for it.
# `target` is the build directory of Cargo's units, which the engine's and the client's builds
# share, and each side's own folder holds its binaries.
# The Ignite and exhaustive test builds have their own targets so a normal card session
# downloads neither pack.
PACKED: tuple[str, ...] = ("target", "engine/target", "client/target")
IGNITE_PACKED: tuple[str, ...] = ("ignite/target",)
EXHAUST_PACKED: tuple[str, ...] = ("engine/exhaust/target",)
TARGETS: tuple[str, ...] = (*PACKED, *IGNITE_PACKED, *EXHAUST_PACKED)
IGNITE_PARTS: tuple[str, ...] = ("ignite/target/clippy",)
IGNITE_TIME_PREFIXES: tuple[str, ...] = (
    "ignite",
    ".cargo",
    "rust-toolchain.toml",
    "ignite.toml",
)
# The exploration families that run on idle cloud containers at night, whose test builds the pack
# also holds. Without them a nightly batch on a fresh container spent its whole CPU allowance
# (1,800 s) on a 2,200 s build of the `fuzz-tests` product and ended with no result. Other
# exploration families run on fleet machines or build products that the regression families
# already need.
NIGHTLY_FAMILIES: tuple[str, ...] = ("fuzz", "exhaust")
# Products a container can run whose builds stay out of the pack. The Windows cross-build grows to
# 8.5 GB in `client/target`, and a container that runs its checks first installs the cross-compiler
# with `tools/cloud/setup.sh windows`. On a 32 GB disk a pack holding it would leave no room for the
# rest of `client/target`, which every client landing uses.
NOT_PACKED: tuple[str, ...] = ("client-windows-build",)
# Folders inside `PACKED` that a container short of disk leaves out while it keeps the rest: the
# release profile, which only the nightly families build, and Clippy's own target directory. The
# manifest gives their sizes apart (`parts`). `target/release` was 8.8 GB of the 30 GB of `target`
# on 2026-12-27.
PARTS: tuple[str, ...] = (
    "target/release",
    "engine/target/release",
    "engine/target/clippy",
    # Leave out the standalone type check before dropping the client's debug programs.
    "client/target/boundary",
)
TARGET_PACK: re.Pattern[str] = re.compile(r"cloud-target-[0-9a-f]{40}\.tar\.zst")
TARGET_PACK_INTERVAL: int = 60 * 60


def pack_name(commit: str) -> str:
    return f"cloud-target-{commit}.tar.zst"


def ignite_name(commit: str) -> str:
    return f"ignite-linux-{commit}.tar.zst"


OUTPUT_LINES: int = 60
STILL_RUNNING: int = 5
INCOMPLETE_EXIT: int = 3
RESTART_MSG: re.Pattern[str] = re.compile("restarted while|daemon dropped")
MAX_RESTART_RETRIES: int = 3
WAIT_LINE: re.Pattern[str] = re.compile(r"ignite wait (\S+)")


class Failed(Exception):
    """A step of `build` failed: what failed, and the last lines it printed."""

    def __init__(self, step: str, output: list[str]) -> None:
        super().__init__(step)
        self.step = step
        self.output = output


def batch(command: list[str], env: Mapping[str, str] | None = None) -> list[str]:
    """`command` run through Ignite's scheduler as a batch-class run."""
    settings = [f"{key}={value}" for key, value in (env or {}).items()]
    wrapped = ["env", *settings, *command] if settings else command
    return ["ignite", "run", "--class", "batch", "--", *wrapped]


def is_daemon_restart(code: int, lines: Iterable[str]) -> bool:
    """Whether `code` and `lines` are `ignite`'s reply when the daemon restarted mid-run."""
    return code == INCOMPLETE_EXIT and any(RESTART_MSG.search(l) for l in lines)


def waiting_handle(lines: Iterable[str]) -> str | None:
    """The handle the last `ignite wait <handle>` line among `lines` names, if any."""
    found = None
    for line in lines:
        match = WAIT_LINE.search(line)
        if match:
            found = match.group(1)
    return found


def stream(
    command: list[str], cwd: Path, env: dict[str, str] | None, tail: deque[str]
) -> int:
    """Runs `command`, printing its output and appending it to `tail`. Returns its status."""
    with subprocess.Popen(
        command,
        cwd=cwd,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
    ) as process:
        output = process.stdout
        assert output is not None
        for line in output:
            print(line, end="", flush=True)
            tail.append(line.rstrip("\n"))
    return process.returncode


def run_waiting(
    command: list[str], cwd: Path, env: dict[str, str] | None, tail: deque[str]
) -> int:
    """Runs `command` and waits on `ignite wait` handles, retrying daemon restarts."""
    code = 0
    for attempt in range(MAX_RESTART_RETRIES + 1):
        attempt_tail: deque[str] = deque(maxlen=OUTPUT_LINES)
        code = stream(command, cwd, env, attempt_tail)
        while code == STILL_RUNNING:
            handle = waiting_handle(attempt_tail)
            if handle is None:
                break
            code = stream(["ignite", "wait", handle], cwd, env, attempt_tail)
        tail.extend(attempt_tail)
        if not is_daemon_restart(code, attempt_tail) or attempt == MAX_RESTART_RETRIES:
            return code
        print("cloud-pack: daemon restarted mid-run; retrying", flush=True)
    return code


def run(
    step: str, command: list[str], cwd: Path, env: dict[str, str] | None = None
) -> None:
    """Runs `command` to its end, printing its output and raising [`Failed`] if nonzero."""
    tail: deque[str] = deque(maxlen=OUTPUT_LINES)
    code = run_waiting(command, cwd, env, tail)
    if code != 0:
        raise Failed(f"{step} exited with status {code}", list(tail))


def is_link_failure(failed: Failed) -> bool:
    """Whether the last lines a failed build printed show the linker failing."""
    return any(
        "error: linking with" in line
        or "rust-lld: error" in line
        or "ld: error" in line
        for line in failed.output
    )


def build_retrying_link(
    step: str, command: list[str], cwd: Path, env: dict[str, str] | None, target: Path
) -> None:
    """Runs a build, clearing `target`'s `incremental/` folders first and once on link failure."""
    clear_incremental(target)
    try:
        run(step, command, cwd, env)
    except Failed as failed:
        if not is_link_failure(failed):
            raise
        print(f"cloud-pack: {step}: link failed; clearing incremental/ and retrying")
        clear_incremental(target)
        run(step, command, cwd, env)


def repository_url(root: Path) -> str:
    """`[pool.cloud] repository` in `ignite.toml`: the public address cloud containers clone."""
    ignite = tomllib.loads((root / "ignite.toml").read_text())
    return ignite["pool"]["cloud"]["repository"]


def has_missing_alternates(clone: Path) -> bool:
    """True when the clone borrows objects from a folder that no longer exists."""
    file = clone / ".git" / "objects" / "info" / "alternates"
    if not file.is_file():
        return False
    paths = [line for line in file.read_text().splitlines() if line.strip()]
    return any(not (clone / ".git" / "objects" / line).is_dir() for line in paths)


def times(
    root: Path,
    prefixes: tuple[str, ...] | None = None,
    targets: tuple[str, ...] = TARGETS,
) -> list[tuple[str, int]]:
    """Every path `git ls-files` prints and every directory outside `.git` and `targets`."""
    listed = subprocess.run(
        ["git", "ls-files", "-z"], cwd=root, capture_output=True, check=True
    ).stdout.decode()
    paths = {p for p in listed.split("\0") if p}
    skipped = {".git", *targets}
    for dirpath, dirnames, _ in os.walk(root):
        relative = Path(dirpath).relative_to(root).as_posix()
        kept = []
        for d in dirnames:
            path = d if relative == "." else f"{relative}/{d}"
            if path not in skipped:
                kept.append(d)
                paths.add(path)
        dirnames[:] = kept
    if prefixes is not None:
        paths = {
            p
            for p in paths
            if any(p == pref or p.startswith(pref + "/") for pref in prefixes)
        }
    out = []
    for path in sorted(paths):
        try:
            out.append((path, os.lstat(root / path).st_mtime_ns))
        except FileNotFoundError:
            continue
    return out


def tree_bytes(path: Path) -> int:
    """The bytes of the files under `path`, without `incremental/` directories, which the
    pack leaves out."""
    total = 0
    for dirpath, dirnames, filenames in os.walk(path):
        dirnames[:] = [d for d in dirnames if d != "incremental"]
        for name in filenames:
            try:
                total += os.lstat(os.path.join(dirpath, name)).st_size
            except FileNotFoundError:
                continue
    return total


def clear_incremental(path: Path) -> None:
    """Deletes every `incremental/` directory under `path`."""
    for dirpath, dirnames, _ in os.walk(path):
        for name in [d for d in dirnames if d == "incremental"]:
            shutil.rmtree(os.path.join(dirpath, name), ignore_errors=True)
        dirnames[:] = [d for d in dirnames if d != "incremental"]


def pack_started(record: Path) -> dict[str, float]:
    """When the build of the last uploaded pack started, by pack name, from the file `record`, or
    nothing when it is missing or unreadable."""
    try:
        return {name: float(at) for name, at in json.loads(record.read_text()).items()}
    except (OSError, ValueError, TypeError, AttributeError):
        return {}


def recent_target_pack(
    artifacts: Iterable[Mapping[str, Any]],
    now: float,
    started: Mapping[str, float],
    pattern: re.Pattern[str] = TARGET_PACK,
) -> str | None:
    """Find a completed target pack whose build started within the last hour.

    `started` gives the start of each build this machine recorded, by pack name. A pack holds the
    `staging` tip of that moment, so its age counts from there. Counting from the upload added the
    whole build to the hour: on 2026-12-22 a build that took 2 hours 15 minutes was followed by an
    hour's wait, and the next pack's commit was 3 hours newer. A pack with no record counts from
    its upload."""
    for artifact in artifacts:
        name = artifact["name"]
        if not pattern.fullmatch(name) or not artifact.get("bytes"):
            continue
        begun = started.get(name)
        # The hub's `modified` timestamp records the upload, independent of mirror refreshes.
        modified = artifact.get("modified")
        if begun is None and modified:
            begun = datetime.fromisoformat(modified).timestamp()
        if begun is not None and now - begun < TARGET_PACK_INTERVAL:
            return name
    return None


@dataclass(frozen=True)
class Build:
    """One product's build: its name, the directory it runs in relative to the checkout, and
    its command with `{packages}` filled in."""

    product: str
    dir: str
    command: list[str]
    outputs: tuple[str, ...]


@dataclass(frozen=True)
class PackedProduct:
    """What a pack holds of one product, as its manifest records it."""

    name: str
    outputs: tuple[str, ...]
    # Why the pack lacks the product's finished build; empty when the build succeeded.
    failure: str = ""

    def entry(self, folders: Iterable[str]) -> dict[str, Any]:
        """The manifest's entry in a pack of `folders`. `state` is `built` when the pack holds all
        the product's outputs, `partial` when a folder of some of them was left out, and
        `omitted` when its build failed or none of its outputs is packed."""
        kept = tuple(folders)
        missing = [
            o
            for o in self.outputs
            if not any(o == f or o.startswith(f + "/") for f in kept)
        ]
        if self.failure:
            state, reason = "omitted", self.failure
        elif missing:
            state = "omitted" if len(missing) == len(self.outputs) else "partial"
            reason = f"the pack was uploaded without {', '.join(missing)}"
        else:
            state, reason = "built", ""
        return {"name": self.name, "state": state, "reason": reason}


def upload_options(root: Path, folders: tuple[str, ...]) -> list[tuple[str, ...]]:
    """Keep the shared Cargo units on every retry. The client binaries in debug are
    mostly hard links to those units, so dropping the independent boundary build saves
    most of the space without losing the binaries. Keep the last resort for older layouts
    and packs that still exceed the upload limit."""
    options = [folders]
    if "client/target" in folders:
        other = tuple(f for f in folders if f != "client/target")
        debug = "client/target/debug"
        if (root / debug).is_dir() and (root / "client/target/boundary").is_dir():
            options.append((*other, debug))
        options.append(other)
    return options


def under_packed(output: str, packed: tuple[str, ...] = PACKED) -> bool:
    return any(output == p or output.startswith(p + "/") for p in packed)


def side_scope(root: Path, directory: str, exclude: Iterable[str] = ()) -> list[str]:
    """Cargo's arguments that select the packages of the workspace at `root` under
    `directory`, less `exclude`, as Ignite fills in `{packages}` for a product whose `dir` is a
    part of a workspace (`workspace.side_scope`; this script imports nothing of the package's).
    For a standalone workspace under `directory` (such as `ignite/`), returns `--workspace` less
    `exclude` without excluding members of the root workspace.
    """
    excluded: list[str] = list(exclude)
    local_manifest = root / directory / "Cargo.toml"
    if (
        directory != "."
        and local_manifest.is_file()
        and "workspace" in tomllib.loads(local_manifest.read_text())
    ):
        return [
            "--workspace",
            *(arg for name in excluded for arg in ("--exclude", name)),
        ]
    path = root / "Cargo.toml"
    manifest = tomllib.loads(path.read_text()) if path.is_file() else {}
    for pattern in manifest.get("workspace", {}).get("members", []):
        if pattern.startswith(f"{directory}/"):
            continue
        if pattern == "engine/cards/*":
            lock_path = root / "Cargo.lock"
            if lock_path.is_file():
                lock = tomllib.loads(lock_path.read_text())
                excluded.extend(
                    sorted(
                        p["name"]
                        for p in lock["package"]
                        if "source" not in p and p["name"].startswith("cards_")
                    )
                )
            continue
        for member in sorted(root.glob(pattern)):
            cargo = member / "Cargo.toml"
            if not cargo.is_file() or member.is_relative_to(root / directory):
                continue
            if member.is_relative_to(root / "modules"):
                # Every module has the same role directory names.
                excluded.append(tomllib.loads(cargo.read_text())["package"]["name"])
            else:
                excluded.append(member.name)
    return ["--workspace", *(arg for name in excluded for arg in ("--exclude", name))]


IGNITE_CLIPPY_BUILD: Build = Build(
    "ignite-clippy",
    "ignite",
    [
        "cargo",
        "clippy",
        "--locked",
        "--all-targets",
        "--target-dir",
        "target/clippy",
        "--",
        "-D",
        "warnings",
    ],
    ("ignite/target/clippy",),
)


def builds(
    products: dict[str, dict[str, Any]],
    families: dict[str, dict[str, Any]],
    skips: Mapping[str, object],
    root: Path = REPO,
    packed: tuple[str, ...] = PACKED,
) -> list[Build]:
    """The builds a container would run, from the `[product.*]` and `[family.*]` tables of
    `ignite/checks/*.toml` and `[pool.cloud] skips` of `ignite.toml`: every product whose
    outputs are all under a packed folder (`packed`) and that an unskipped Linux regression
    family or nightly exploration family (`NIGHTLY_FAMILIES`) needs. Exploration families run on
    idle cores, outside the landing gate, so only those named there get a build in the pack.
    The products in `NOT_PACKED` get none.

    `{packages}` stands for the packages under the product's `dir`, less its `exclude` list, as
    Ignite fills it in when a caller names no packages, so that the features Cargo resolves (and so
    the fingerprints) are the ones a container's build of the whole workspace gets."""
    needed: set[str] = set()
    for name, family in families.items():
        platforms = family.get("platforms", "any")
        linux = platforms == "any" or "linux" in platforms
        kind = family.get("kind")
        wanted = kind == "regression" or (
            kind == "exploration" and name in NIGHTLY_FAMILIES
        )
        if linux and wanted and name not in skips:
            needed.update(family.get("needs", []))
    out = []
    for name in sorted(needed):
        product = products.get(name)
        if product is None or not product.get("outputs"):
            continue
        if name in NOT_PACKED or not all(
            under_packed(o, packed) for o in product["outputs"]
        ):
            continue
        packages = side_scope(root, product.get("dir", "."), product.get("exclude", []))
        command = []
        # Match Ignite's `cargo::command`, which splits on whitespace so TOML quotes in `--config`
        # arguments (such as `build.build-dir='target/boundary'`) reach Cargo unchanged.
        for word in product["build"].split():
            command += packages if word == "{packages}" else [word]
        out.append(
            Build(name, product.get("dir", "."), command, tuple(product["outputs"]))
        )
    return out


def ignite_builds(
    products: dict[str, dict[str, Any]],
    families: dict[str, dict[str, Any]],
    skips: Mapping[str, object],
    root: Path = REPO,
) -> list[Build]:
    """The Ignite workspace builds for the on-demand `cloud-ignite` pack: every unskipped Linux
    regression product under `ignite/target`, plus `ignite-clippy` when its family is enabled.
    """
    out = builds(products, families, skips, root, packed=IGNITE_PACKED)
    clippy = families.get("ignite-clippy")
    if clippy is not None and "ignite-clippy" not in skips:
        platforms = clippy.get("platforms", "any")
        if platforms == "any" or "linux" in platforms:
            out.append(IGNITE_CLIPPY_BUILD)
    return out


def declared(root: Path, table: str) -> dict[str, dict[str, Any]]:
    """Every `[<table>.*]` of the check files of the checkout at `root`, by name."""
    found: dict[str, dict[str, Any]] = {}
    for path in sorted((root / "ignite/checks").glob("*.toml")):
        found.update(tomllib.loads(path.read_text()).get(table, {}))
    return found


def unpacked_outputs(root: Path) -> list[str]:
    """The outputs of the products in `NOT_PACKED`, relative to `root`."""
    products = declared(root, "product")
    return [o for name in NOT_PACKED for o in products.get(name, {}).get("outputs", [])]


def declared_builds(root: Path, packed: tuple[str, ...] = PACKED) -> list[Build]:
    """[`builds`] from the check files and `ignite.toml` of the checkout at `root`."""
    config = root / "ignite.toml"
    if not config.is_file():
        return []
    ignite = tomllib.loads(config.read_text())
    skips = ignite.get("pool", {}).get("cloud", {}).get("skips", {})
    return builds(
        declared(root, "product"), declared(root, "family"), skips, root, packed
    )


def declared_ignite_builds(root: Path) -> list[Build]:
    """[`ignite_builds`] from the check files and `ignite.toml` of the checkout at `root`."""
    config = root / "ignite.toml"
    if not config.is_file():
        return []
    ignite = tomllib.loads(config.read_text())
    skips = ignite.get("pool", {}).get("cloud", {}).get("skips", {})
    return ignite_builds(
        declared(root, "product"), declared(root, "family"), skips, root
    )


@dataclass(frozen=True)
class ExtraPack:
    """One independent Cargo target that a cloud worker restores on demand."""

    kind: str
    target: str
    parts: tuple[str, ...]
    time_prefixes: tuple[str, ...]
    products: Callable[[Path], list[Build]]

    def name(self, commit: str) -> str:
        return f"cloud-{self.kind}-{commit}.tar.zst"

    def pattern(self) -> re.Pattern[str]:
        return re.compile(rf"cloud-{self.kind}-[0-9a-f]{{40}}\.tar\.zst")


IGNITE = ExtraPack(
    "ignite",
    IGNITE_PACKED[0],
    IGNITE_PARTS,
    IGNITE_TIME_PREFIXES,
    declared_ignite_builds,
)
EXHAUST = ExtraPack(
    "exhaust",
    EXHAUST_PACKED[0],
    (),
    (
        "engine",
        "data",
        "docs/sample-decks",
        ".cargo",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
    ),
    lambda root: declared_builds(root, EXHAUST_PACKED),
)
