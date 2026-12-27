"""`vl cloud-pack`: prebuilt engine, client and Ignite builds for cloud workers.

A cloud container's first `rust-tests` build took 2,096 s from cold. Cygnus runs Ubuntu, the
same OS as a container, so it keeps one warm build of the newest `staging` tip
with the container's Cargo settings, packs `target`, `engine/target` and `client/target` as
`cloud-target-<commit>.tar.zst`, and uploads it to the hub (`ignite artifact put`), which
mirrors it to R2. A cloud lease unpacks it and builds only what changed.

Cargo decides freshness from file modification times and recorded absolute paths, so the pack
also holds `cloud-pack.json`: the checkout's root and `CARGO_HOME`, the `rustc -V` it was built
with, and the modification time of every tracked file and directory, which unpacking sets again.

`build` keeps its own clone at `$HOME/cloud-pack/vellum`. The systemd timer runs it one minute
after the last run ends. The service refreshes the clone before running this file.
An existing target pack for the tip or a pack whose build started in the last hour defers the
build.

The pack also holds the count gate's build (`count-gate/`), so that a container's landing runs
the `counts` checks without compiling the benchmarks, which took 7 minutes on cygnus on
2026-12-03. `cloud-pack.json` says where a container puts it (`$HOME/targets/count-gate`, where
`bench.count_script` builds) and which owner stamp to write, so that the gate's script does not
run `cargo clean` on it.

It also builds the release `ignite` of the `staging` tip and uploads it as
`ignite-linux-<commit>.tar.zst`, which `tools/cloud/setup.sh` downloads instead of building.
Every build runs as `ignite run --class batch`, so the daemon accounts for its cores.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from collections import deque
from collections.abc import Iterable, Mapping
from pathlib import Path
from typing import TYPE_CHECKING, Any, NamedTuple

# The service runs this file alone from the pack's clone, with `cloud_builds.py` beside it on
# `sys.path`; `vl cloud-pack` and the tests import both as modules of the package.
if not TYPE_CHECKING and not __package__:
    import oracle_pack  # pyre-ignore[21]
    from cloud_builds import PACKED, PackedProduct, declared_builds  # pyre-ignore[21]
    from cloud_builds import PARTS, unpacked_outputs
    from cloud_builds import ignite_name, pack_name, pack_started, recent_target_pack
else:
    from . import oracle_pack
    from .cloud_builds import PACKED, PackedProduct, declared_builds
    from .cloud_builds import PARTS, unpacked_outputs
    from .cloud_builds import ignite_name, pack_name, pack_started, recent_target_pack

REPO: Path = Path(__file__).resolve().parents[3]
# The files the service runs: this one and what it imports.
SCRIPTS: tuple[str, ...] = ("cloud_pack.py", "cloud_builds.py", "oracle_pack.py")


def scripts_hash(folder: Path) -> str:
    """The hash of the content of [`SCRIPTS`] in `folder`, a missing one counting as empty."""
    digest = hashlib.sha256()
    for name in SCRIPTS:
        path = folder / name
        digest.update(path.read_bytes() if path.exists() else b"")
        digest.update(b"\0")
    return digest.hexdigest()


# The hash of the scripts as Python loaded them. `build_once` checks out a new `staging` tip after
# the script starts, which can replace the files on disk, so the running code is remembered.
RUNNING_HASH: str = scripts_hash(Path(__file__).parent)
# Set to the commit a process was re-executed for, so it never re-executes twice for one commit.
REEXEC_VAR: str = "VELLUM_CLOUD_PACK_REEXEC"
CLONE: Path = Path.home() / "cloud-pack" / "vellum"
# The folders a container builds into, which `times` leaves out.
TARGETS: tuple[str, ...] = (*PACKED, "ignite/target")
# The build directory of the units of both sides' builds (`paths.BUILD_DIR`).
BUILD_DIR: str = "target"
# When the packed folders reach this many times their size after the last clean build, `build`
# empties them and builds from cold (Cargo never deletes old units). The limit applies to
# the combined size, including the shared units only once and the count gate outside the tree.
GROWTH_LIMIT: float = 1.5
# The pack's compressor. On 1.5 GB of `deps`, level 9 took 6.4 s (1.3 s for level 3) and made 12%
# less; level 15 took 28 s for 3% more.
ZSTD: str = "zstd -9 -T0"
CLEAN_SIZE: Path = CLONE.parent / "clean-bytes"
# The `rustc` and `cargo` that the packed folders were last emptied for (`toolchain`).
TOOLCHAIN: Path = CLONE.parent / "toolchain"
# When the build of the last uploaded pack started, by pack name (`recent_target_pack`).
STARTED: Path = CLONE.parent / "pack-started.json"
# The ticket a failed run files, or comments on while open, so a stale pack does not go unseen.
FAILURE_TITLE: str = "Cygnus cannot build or upload the cloud pack"
OUTPUT_LINES: int = 60
MANIFEST: str = "cloud-pack.json"
# Shared Cargo home under `/workspace/scratch` (writable in Codex Cloud when `/tmp` is not);
# `ensure_pack_cargo_home` falls back to `/tmp` when it is missing.
PACK_CARGO_HOME: Path = Path("/workspace/scratch/ignite-cloud-cargo-home")
FALLBACK_PACK_CARGO_HOME: Path = Path("/tmp/ignite-cloud-cargo-home")
VERSION: int = 1
# The profile settings `CARGO_SETTINGS` in tools/cloud/setup.sh writes to a container's Cargo
# config, as environment variables. Cargo hashes the resulting profile into every fingerprint,
# so a build with these variables gives the same fingerprints as one with that config file.
# tools/tests/test_cloud_pack.py parses setup.sh to keep the two the same.
CARGO_ENV: dict[str, str] = {
    "CARGO_PROFILE_DEV_DEBUG": "line-tables-only",
    "CARGO_PROFILE_TEST_DEBUG": "line-tables-only",
    "CARGO_PROFILE_TEST_BUILD_OVERRIDE_DEBUG": "line-tables-only",
}
UNITS: tuple[str, ...] = ("cloud-pack.service", "cloud-pack.timer")
# The count gate's build: its folder in the pack, and where it is built on cygnus. That is not
# `$HOME/targets/count-gate`, where cygnus's own count gate builds: the gate stamps that folder
# with the last checkout and runs `cargo clean` on it for any other, so the two would empty
# each other's build. The unpacking side rewrites this path to the container's.
GATE_PACKED: str = "count-gate"
GATE_TARGET: Path = CLONE.parent / GATE_PACKED
# Where a container's count gate builds (relative to home) and its owner stamp (`bench.VM_TARGETS`,
# `bench.GATE_NAME`, `bench.VM_OWNER`, and the musl target triple).
GATE_HOME: str = "targets/count-gate"
GATE_TRIPLE: str = "x86_64-unknown-linux-musl"
GATE_STAMP: str = f".vellum-checkout.{GATE_TRIPLE}.bench"
# Prints the count gate's build command (`count_gate.prebuild_command`) of the given checkout, in
# a separate process because this script runs with the standard library alone.
GATE_COMMAND: str = (
    "import json, sys; from pathlib import Path; "
    "from vellum_tools.count_gate import prebuild_command; "
    "print(json.dumps(prebuild_command(Path(sys.argv[1]))))"
)


def times(root: Path) -> list[tuple[str, int]]:
    """Every path `git ls-files` prints and every directory of the checkout outside `.git`
    and the target folders, each with its modification time in nanoseconds, relative to
    `root` and sorted by path. Paths use `/` on every system."""
    listed = subprocess.run(
        ["git", "ls-files", "-z"], cwd=root, capture_output=True, check=True
    ).stdout.decode()
    paths = {p for p in listed.split("\0") if p}
    skipped = {".git", *TARGETS}
    for dirpath, dirnames, _ in os.walk(root):
        relative = Path(dirpath).relative_to(root).as_posix()
        kept = []
        for d in dirnames:
            path = d if relative == "." else f"{relative}/{d}"
            if path not in skipped:
                kept.append(d)
                paths.add(path)
        dirnames[:] = kept
    out = []
    for path in sorted(paths):
        try:
            out.append((path, os.lstat(root / path).st_mtime_ns))
        except FileNotFoundError:
            continue  # Deleted in the work tree but still in the index.
    return out


def git(*args: str, cwd: Path = CLONE) -> str:
    return subprocess.run(
        ["git", *args], cwd=cwd, capture_output=True, text=True, check=True
    ).stdout.strip()


def repository_url(root: Path) -> str:
    """`[pool.cloud] repository` in `ignite.toml`: the public address cloud containers clone,
    which publishes the `staging` branch."""
    ignite = tomllib.loads((root / "ignite.toml").read_text())
    return ignite["pool"]["cloud"]["repository"]


def has_missing_alternates(clone: Path) -> bool:
    """True when the clone borrows objects from a folder that no longer exists. Git then
    fails every fetch with "unable to normalize alternate object path". A clone made with
    `--dissociate` has no alternates, but one that was made from a repository that itself
    borrowed from another checkout (since deleted) can keep a stale entry."""
    file = clone / ".git" / "objects" / "info" / "alternates"
    if not file.is_file():
        return False
    paths = [line for line in file.read_text().splitlines() if line.strip()]
    return any(not (clone / ".git" / "objects" / line).is_dir() for line in paths)


def staging_commit() -> str:
    """Makes the pack's clone if it is missing and fetches `staging` into it.

    The clone copies its first objects from this checkout's repository and then keeps its
    own (`--reference` with `--dissociate`), so garbage collection there cannot delete a
    commit it needs. It fetches from the public repository and never reads this checkout's
    branches: nothing here follows `master`. A clone whose alternates point at a deleted
    folder cannot fetch, so it is deleted and made again."""
    if (CLONE / ".git").exists() and has_missing_alternates(CLONE):
        shutil.rmtree(CLONE)
    if not (CLONE / ".git").exists():
        CLONE.parent.mkdir(parents=True, exist_ok=True)
        common = git(
            "rev-parse", "--path-format=absolute", "--git-common-dir", cwd=REPO
        )
        clone = ["git", "clone", "--quiet", "--reference", common, "--dissociate"]
        subprocess.run([*clone, "--no-checkout", common, str(CLONE)], check=True)
        git("remote", "set-url", "origin", repository_url(REPO))
    git("fetch", "--quiet", "origin", "refs/heads/staging")
    return git("rev-parse", "FETCH_HEAD")


def reexec_if_changed(commit: str) -> None:
    """Run the checked-out script if it or its imports changed. A manual build can start
    from another checkout, and `staging` can advance between the service's refresh and
    the build's fetch. Re-execute at most once per commit."""
    checked_out = CLONE / "tools/src/vellum_tools/cloud_pack.py"
    if os.environ.get(REEXEC_VAR) == commit or not checked_out.exists():
        return
    if scripts_hash(checked_out.parent) == RUNNING_HASH:
        return
    print(
        f"cloud-pack: {commit[:10]} changes this script; running the new one",
        flush=True,
    )
    os.environ[REEXEC_VAR] = commit
    sys.stdout.flush()
    os.execv(sys.executable, [sys.executable, str(checked_out), *sys.argv[1:]])


def artifacts() -> list[dict[str, Any]]:
    """List the hub artifacts with the same retries as [`upload`] when the hub is unreachable."""
    command = ["ignite", "artifact", "list", "--json"]
    for attempt in range(UPLOAD_ATTEMPTS):
        ls = subprocess.run(command, capture_output=True, text=True)
        if ls.returncode == 0 or attempt + 1 == UPLOAD_ATTEMPTS:
            break
        time.sleep(UPLOAD_PAUSE)
    if ls.returncode != 0:
        raise Failed(f"artifact list exited {ls.returncode}", ls.stderr.splitlines())
    return json.loads(ls.stdout)["artifacts"]


def size(_args: argparse.Namespace) -> int:
    """Report the compressed byte count of each published pack without starting a build."""
    try:
        packs = artifacts()
    except Failed as failed:
        print(f"cloud-pack: {failed.step}", file=sys.stderr)
        return 1
    for item in packs:
        if item["name"].startswith("cloud-target-"):
            print(f"{item['name']} {item['bytes']} bytes")
    return 0


def batch(command: list[str], env: Mapping[str, str] | None = None) -> list[str]:
    """`command` run through Ignite's scheduler as a batch-class run, which gives it the cores
    the daemon has free and sets its job count and priority, so a cold rebuild does not take
    cores that a worker's lease counts on.

    The daemon starts the command, so it does not inherit this process's environment: `env`
    goes into the command itself, through `env`. On 2026-12-03 the builds ran without
    `CARGO_ENV` this way, so the pack held full debug info (22 GB of `engine/target/debug`, a
    4,814 MiB pack) and fingerprints that no container's build matches."""
    settings = [f"{key}={value}" for key, value in (env or {}).items()]
    wrapped = ["env", *settings, *command] if settings else command
    return ["ignite", "run", "--class", "batch", "--", *wrapped]


class Failed(Exception):
    """A step of `build` failed: what failed, and the last lines it printed."""

    def __init__(self, step: str, output: list[str]) -> None:
        super().__init__(step)
        self.step = step
        self.output = output


# `ignite`'s exit status for a command it has handed to the daemon that is still running; its
# last line names the handle, as `ignite wait <handle>`.
STILL_RUNNING: int = 5
# `ignite`'s exit status (`Exit::Conflict`) when `ignite run` or `ignite wait` could not finish
# because the daemon restarted, or dropped the connection before naming a handle (safe to rerun).
INCOMPLETE_EXIT: int = 3
RESTART_MSG: re.Pattern[str] = re.compile("restarted while|daemon dropped")
MAX_RESTART_RETRIES: int = 3
WAIT_LINE: re.Pattern[str] = re.compile(r"ignite wait (\S+)")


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
    """Runs `command` and, while it exits [`STILL_RUNNING`], waits on the handle it names
    with `ignite wait`, which also exits [`STILL_RUNNING`] when its own wait runs out. Retries
    up to [`MAX_RESTART_RETRIES`] times if the daemon restarts mid-run (`ignite` exits
    [`INCOMPLETE_EXIT`] with a [`RESTART_MSG`] line). Returns the final status."""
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
    """Runs `command` to its end, printing its output and keeping the last lines for a
    failure report. Raises [`Failed`] when it exits nonzero."""
    tail: deque[str] = deque(maxlen=OUTPUT_LINES)
    code = run_waiting(command, cwd, env, tail)
    if code != 0:
        raise Failed(f"{step} exited with status {code}", list(tail))


# The hub once dropped an upload ("Broken pipe") and the run gave up; it is back within a minute.
UPLOAD_ATTEMPTS: int = 4
UPLOAD_PAUSE: float = 60.0


def upload(name: str, file: Path, cwd: Path) -> None:
    """Uploads `file` as `name`, trying up to [`UPLOAD_ATTEMPTS`] times, [`UPLOAD_PAUSE`] s apart."""
    command = ["ignite", "artifact", "put", str(file), "--name", name]
    for attempt in range(UPLOAD_ATTEMPTS):
        try:
            return run("ignite artifact put", command, cwd)
        except Failed:
            if attempt + 1 == UPLOAD_ATTEMPTS:
                raise
            time.sleep(UPLOAD_PAUSE)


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
    """Deletes every `incremental/` directory under `path`. The pack leaves them out and
    [`tree_bytes`] does not count them, so nothing else bounds their growth: on 2026-12-04
    one reached 19 GB, and a build cut off by a restart left one that made the next build
    fail to link with `undefined hidden symbol`. Building with `CARGO_INCREMENTAL=0` instead
    would change every fingerprint (checked with a one-crate package: the container's
    incremental build and a build without it each recompile the other's crate), so a
    container would not find the packed crates fresh."""
    for dirpath, dirnames, _ in os.walk(path):
        for name in [d for d in dirnames if d == "incremental"]:
            shutil.rmtree(os.path.join(dirpath, name), ignore_errors=True)
        dirnames[:] = [d for d in dirnames if d != "incremental"]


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
    """Runs a build, clearing `target`'s `incremental/` folders first. A build that fails
    in the linker is run once more after clearing them again, then reported."""
    clear_incremental(target)
    try:
        run(step, command, cwd, env)
    except Failed as failed:
        if not is_link_failure(failed):
            raise
        print(f"cloud-pack: {step}: link failed; clearing incremental/ and retrying")
        clear_incremental(target)
        run(step, command, cwd, env)


def needs_clean(size: int, clean: int | None) -> bool:
    """Whether a packed folder of `size` bytes has grown past [`GROWTH_LIMIT`] times its size
    after its last clean build. With no record, it has not."""
    return clean is not None and size > clean * GROWTH_LIMIT


def toolchain(root: Path) -> str:
    """The versions of `rustc` and `cargo` that build the checkout at `root`."""
    out = subprocess.check_output
    return "".join(out([t, "-V"], cwd=root, text=True) for t in ("rustc", "cargo"))


def packed_bytes(root: Path) -> int:
    """The bytes of the packed folders, as [`tree_bytes`] counts them."""
    folders = [root / p for p in PACKED] + [GATE_TARGET]
    return sum(tree_bytes(p) for p in folders if p.exists())


def gate_command(root: Path) -> list[str]:
    """The count gate's build command for the checkout at `root`, from its own code, without
    the JSON message format the gate reads, which would fill the log."""
    printed = subprocess.run(
        [sys.executable, "-c", GATE_COMMAND, str(root)],
        env={**os.environ, "PYTHONPATH": str(root / "tools/src")},
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return [w for w in json.loads(printed) if not w.startswith("--message-format")]


def ensure_pack_cargo_home(
    link: Path = PACK_CARGO_HOME,
    fallback: Path | None = FALLBACK_PACK_CARGO_HOME,
) -> Path:
    """Give packed builds a portable Cargo source path without moving the registry."""
    home = Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo").resolve()
    if link == home:
        return link
    if link.exists() and not link.is_symlink():
        raise FileExistsError(f"Cargo home alias is not a symlink: {link}")
    try:
        link.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=link.parent, prefix=f".{link.name}.") as d:
            replacement = Path(d) / "link"
            replacement.symlink_to(home, target_is_directory=True)
            os.replace(replacement, link)
    except OSError as error:
        if fallback is None or fallback == link:
            raise
        msg = f"cloud-pack: cannot link {link} ({error}); falling back to {fallback}."
        print(
            f"{msg} Create {link.parent} writable to align with Codex Cloud.",
            file=sys.stderr,
            flush=True,
        )
        return ensure_pack_cargo_home(fallback, fallback=None)
    return link


def build_gate(root: Path, cargo_home: Path) -> None:
    """Builds the count gate's benchmarks into [`GATE_TARGET`] as a container's gate would,
    and stamps the folder with this checkout, as `bench.count_script` does."""
    command = gate_command(root)
    env = {
        **CARGO_ENV,
        "CARGO_HOME": str(cargo_home),
        "CARGO_TARGET_DIR": str(GATE_TARGET),
        # Without it, `build-dir` in `engine/.cargo/config.toml` would put the gate's units in
        # the packed build directory instead of the gate's own folder.
        "CARGO_BUILD_BUILD_DIR": str(GATE_TARGET),
    }
    started = time.monotonic()
    print(f"cloud-pack: count gate: {shlex.join(command)}", flush=True)
    build_retrying_link(
        "count gate", batch(command, env), root / "engine", None, GATE_TARGET
    )
    GATE_TARGET.mkdir(parents=True, exist_ok=True)
    (GATE_TARGET / GATE_STAMP).write_text(f"{root}\n")
    print(
        f"cloud-pack: count gate built in {time.monotonic() - started:.0f} s",
        flush=True,
    )


class Built(NamedTuple):
    """What [`run_builds`] made: the target folders to pack and each product's result."""

    folders: tuple[str, ...]
    products: tuple[PackedProduct, ...]


def run_builds(root: Path, cargo_home: Path) -> Built:
    """Builds every declared product and returns what to include in the archive.

    A failed engine build fails the run. A failed client build is only recorded, and every other
    product is still built and packed. Cargo rebuilds what the failed one left unfinished. From
    December 24 to 27, 2026, `client-boundary` failed in every round and the producer then skipped
    `client-clippy` and `client-tests` and left out `client/target`. Containers built Clippy from
    cold, the disk cleanup that made room for it deleted `target/debug`, and the landing gate
    compiled all 455 units of `client-headless` again."""
    # Left by a producer from before these products were kept out of the pack.
    for output in unpacked_outputs(root):
        shutil.rmtree(root / output, ignore_errors=True)
    try:
        clean: int | None = int(CLEAN_SIZE.read_text())
    except (OSError, ValueError):
        clean = None
    # Before the workspace merge, both sides kept intermediate units beside their binaries.
    # A producer with only those directories would ship two stale copies plus the shared one.
    # Another toolchain reuses none of the old one's units and deletes none of them. On 2026-12-27
    # the first pack after the move from Rust 1.98.1 to 1.101 held both sets: 16.5 GB of its 50 GB
    # was output that no build could use, and it fitted no Codex container. The growth limit
    # had not caught it, because it compares sizes only.
    tools = toolchain(root)
    changed = not TOOLCHAIN.is_file() or TOOLCHAIN.read_text() != tools
    cold = (
        changed
        or not (root / BUILD_DIR).is_dir()
        or not (root / "engine/target").is_dir()
        or needs_clean(packed_bytes(root), clean)
    )
    if cold:
        print("cloud-pack: building the packed folders from cold", flush=True)
        for folder in PACKED:
            shutil.rmtree(root / folder, ignore_errors=True)
        if GATE_TARGET.exists():
            shutil.rmtree(GATE_TARGET)
        # Written before the builds, so that a round which fails does not start the next one from
        # cold again.
        TOOLCHAIN.write_text(tools)
    products: list[PackedProduct] = []
    for build in declared_builds(root):
        started = time.monotonic()
        print(f"cloud-pack: {build.product}: {shlex.join(build.command)}", flush=True)
        try:
            build_retrying_link(
                build.product,
                batch(build.command, {**CARGO_ENV, "CARGO_HOME": str(cargo_home)}),
                root / build.dir,
                None,
                # The first output holds Cargo's units. Clippy has its own build directory.
                root / build.outputs[0],
            )
        except Failed as failed:
            if build.dir != "client":
                raise
            print(
                f"cloud-pack: {failed.step}; the pack omits {build.product}", flush=True
            )
            products.append(PackedProduct(build.product, build.outputs, failed.step))
            continue
        products.append(PackedProduct(build.product, build.outputs))
        elapsed = time.monotonic() - started
        print(f"cloud-pack: {build.product} built in {elapsed:.0f} s", flush=True)
    build_gate(root, cargo_home)
    if cold or clean is None:
        CLEAN_SIZE.write_text(str(packed_bytes(root)))
    outputs = [
        o for product in products if not product.failure for o in product.outputs
    ]
    folders = tuple(
        f for f in PACKED if any(o == f or o.startswith(f + "/") for o in outputs)
    )
    return Built(folders, tuple(products))


def upload_ignite(root: Path, commit: str) -> int:
    """Builds the release `ignite` of `commit` apart from the pack, packs it as
    `ignite-linux-<commit>.tar.zst` and uploads it for `tools/cloud/setup.sh`. Returns 0
    on success."""
    target = CLONE.parent / "ignite-release-target"
    build = ["cargo", "build", "--release", "-p", "ignite_cli"]
    build += ["--target-dir", str(target)]
    code = run_waiting(batch(build), root / "ignite", None, deque(maxlen=OUTPUT_LINES))
    if code != 0:
        print(f"cloud-pack: the ignite build failed ({code})", file=sys.stderr)
        return code
    name = ignite_name(commit)
    out = CLONE.parent / f".{name}.part"
    tar = ["tar", "--use-compress-program", "zstd -3 -T0", "-cf", str(out)]
    try:
        tar += ["-C", str(target / "release"), "ignite"]
        code = subprocess.run(tar).returncode
        if code == 0:
            print(f"cloud-pack: {name}: {out.stat().st_size / 2**20:.0f} MiB")
            upload(name, out, CLONE)
        return code
    except Failed:
        return 1
    finally:
        out.unlink(missing_ok=True)


def outside() -> dict[str, Any]:
    """The manifest's entry for the count gate's folder, which a container keeps outside its
    checkout: the folder in the pack, where it goes relative to the home directory, the path
    it was built at (which the unpacking side rewrites as it does the checkout's), and the
    stamps whose content it replaces with the container's checkout."""
    return {
        "dir": GATE_PACKED,
        "home": GATE_HOME,
        "built_at": str(GATE_TARGET),
        "stamps": [GATE_STAMP],
    }


def write_manifest(
    root: Path,
    commit: str,
    cargo_home: Path,
    *folders: str,
    products: Iterable[PackedProduct] = (),
) -> None:
    """Writes the pack's manifest. Its `products` say what the pack holds of each product and why
    it lacks one, so that a cold build in a container can be traced to the pack or ruled out.
    """
    paths = {f: root / f for f in folders} | {GATE_PACKED: GATE_TARGET}
    rustc = subprocess.run(
        ["rustc", "-V"], cwd=root / "engine", capture_output=True, text=True, check=True
    ).stdout.strip()
    contents = [product.entry(folders) for product in products]
    manifest = {
        "version": VERSION,
        "commit": commit,
        "root": str(root),
        "cargo_home": str(cargo_home),
        "rustc": rustc,
        "times": times(root),
        "outside": [outside()],
        "sizes": [[f, tree_bytes(p)] for f, p in paths.items()],
        "parts": [
            [part, tree_bytes(root / part)]
            for part in PARTS
            if (root / part).is_dir() and any(part.startswith(f + "/") for f in folders)
        ],
        "products": contents,
    }
    for entry in contents:
        why = f" ({entry['reason']})" if entry["reason"] else ""
        print(
            f"cloud-pack: contents: {entry['name']} {entry['state']}{why}", flush=True
        )
    (root / MANIFEST).write_text(json.dumps(manifest))


def pack(root: Path, out: Path, folders: tuple[str, ...]) -> None:
    """Packs the manifest first, whose `sizes` let a container short of disk leave the
    largest folders out, then the folders, without `incremental/` directories."""
    command = ["tar", "--use-compress-program", ZSTD, "-cf", str(out)]
    command += ["--exclude=incremental", "-C", str(root), MANIFEST, *folders]
    command += ["-C", str(GATE_TARGET.parent), GATE_PACKED]
    run("packing", command, root)


def build_once() -> str | None:
    """Publish missing cloud artifacts and return the name of any newly uploaded target pack."""
    began = time.time()
    try:
        commit = staging_commit()
        name = pack_name(commit)
        stored = artifacts()
        names = {artifact["name"] for artifact in stored}
        existing_pack = (
            name
            if name in names
            else recent_target_pack(stored, began, pack_started(STARTED))
        )
        have_ignite = ignite_name(commit) in names
        if (
            not (existing_pack and have_ignite and (CLONE / "ignite.toml").is_file())
            or git("rev-parse", "HEAD") != commit
        ):
            git("checkout", "--quiet", "--force", "--detach", commit)
        reexec_if_changed(commit)
    except (subprocess.CalledProcessError, OSError, ValueError, KeyError) as e:
        output = getattr(e, "stderr", None) or ""
        raise Failed(f"fetching the `staging` tip: {e}", str(output).splitlines())
    # The oracles' archive for cloud workers, when a pin change has left the hub without it.
    oracle_pack.publish_missing(
        CLONE,
        names.__contains__,
        lambda cmd: run_waiting(batch(cmd), CLONE, None, deque(maxlen=OUTPUT_LINES)),
        lambda name, file: upload(name, file, CLONE),
    )
    if existing_pack:
        print(f"cloud-pack: the hub has {existing_pack}")
        if not have_ignite:
            upload_ignite(CLONE, commit)
        return None
    if not have_ignite:
        # Before the pack, whose build can take over an hour: on 2026-12-23 no `ignite` was
        # published for five hours because each round built it last, and cloud containers spent
        # their setup budget compiling it. A failed build must not fail the run, so its result is
        # not checked.
        upload_ignite(CLONE, commit)
    started = time.monotonic()
    cargo_home = ensure_pack_cargo_home()
    folders, products = run_builds(CLONE, cargo_home)
    seconds = time.monotonic() - started
    out = CLONE.parent / f".{name}.part"
    try:
        # Keep all the units in the shared build directory when omitting the client binaries.
        without_client_bins = tuple(f for f in folders if f != "client/target")
        for packed in (
            (folders, without_client_bins) if "client/target" in folders else (folders,)
        ):
            write_manifest(CLONE, commit, cargo_home, *packed, products=products)
            pack(CLONE, out, packed)
            size = out.stat().st_size / 2**20
            print(
                f"cloud-pack: {name}: built in {seconds:.0f} s, {size:.0f} MiB",
                flush=True,
            )
            try:
                upload(name, out, CLONE)
                break
            except Failed:
                if "client/target" not in packed:
                    raise
                print(
                    "cloud-pack: upload failed; retrying without client/target",
                    flush=True,
                )
    finally:
        out.unlink(missing_ok=True)
        (CLONE / MANIFEST).unlink(missing_ok=True)
    # Written only once the hub has the pack, so a round that fails or is cut off defers nothing.
    STARTED.write_text(json.dumps({name: began}))
    return name


def open_failure() -> str | None:
    """The open ticket a failed run filed, if any."""
    listed = subprocess.run(
        ["ignite", "ticket", "list", "--json", "--status", "open"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    found = [t["id"] for t in json.loads(listed) if t.get("title") == FAILURE_TITLE]
    return found[0] if found else None


def report(text: str, file_if_none: bool) -> None:
    """Comments `text` on the open failure ticket, or files one with it when there is none
    and `file_if_none`. A report that cannot reach the hub is only printed."""
    try:
        ticket = open_failure()
        if ticket is not None:
            subprocess.run(["ignite", "ticket", "comment", ticket, text], check=True)
        elif file_if_none:
            body = CLONE.parent / ".failure.md"
            body.write_text(text)
            cmd = ["ignite", "ticket", "create", FAILURE_TITLE, "--type", "bug"]
            cmd += ["--priority", "P1", "--automatic", "--labels", "tier:light"]
            subprocess.run([*cmd, "--body-file", str(body)], check=True)
            body.unlink(missing_ok=True)
    except (subprocess.CalledProcessError, OSError, ValueError) as e:
        print(f"cloud-pack: could not report to the hub: {e}", file=sys.stderr)
        if isinstance(e, subprocess.CalledProcessError):
            for output in (e.stdout, e.stderr):
                if output:
                    print(output.rstrip(), file=sys.stderr)


def failure_text(failed: Failed) -> str:
    lines = "\n".join(failed.output) or "(no output)"
    return (
        f"`vl cloud-pack build` on cygnus failed: {failed.step}. Until a run succeeds, cloud\n"
        "workers unpack an older pack or build from cold. The service is\n"
        "`tools/cloud/cloud-pack.service` and the code `tools/src/vellum_tools/cloud_pack.py`;\n"
        "`journalctl --user -u cloud-pack.service` on cygnus has the whole run.\n\n"
        f"Last lines:\n\n```\n{lines}\n```\n"
    )


def build(_args: argparse.Namespace) -> int:
    try:
        name = build_once()
    except Failed as failed:
        print(f"cloud-pack: {failed.step}", file=sys.stderr)
        report(failure_text(failed), file_if_none=True)
        return 1
    if name is not None:
        report(f"A later run built and uploaded `{name}`.", file_if_none=False)
    return 0


def install(_args: argparse.Namespace) -> int:
    """Prepare the pack's clone if needed and install and enable the systemd timer."""
    # An existing service may be building from this clone. Its next run will refresh it.
    if not (CLONE / ".git").is_dir() or has_missing_alternates(CLONE):
        git("checkout", "--quiet", "--force", "--detach", staging_commit())
    units = Path.home() / ".config/systemd/user"
    units.mkdir(parents=True, exist_ok=True)
    for unit in UNITS:
        shutil.copyfile(REPO / "tools/cloud" / unit, units / unit)
    systemctl = shutil.which("systemctl") or "systemctl"
    subprocess.run([systemctl, "--user", "daemon-reload"], check=True)
    return subprocess.run(
        [systemctl, "--user", "enable", "--now", "cloud-pack.timer"]
    ).returncode


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "cloud-pack",
        help="build, upload and measure the engine and client builds for cloud workers",
    )
    verbs = p.add_subparsers(dest="verb", required=True)
    verbs.add_parser(
        "build", help="build the `staging` tip and upload its pack"
    ).set_defaults(func=build)
    verbs.add_parser(
        "size", help="list the compressed sizes of published cloud packs"
    ).set_defaults(func=size)
    verbs.add_parser(
        "install", help="install and enable the systemd timer that runs build"
    ).set_defaults(func=install)


if __name__ == "__main__":
    # The systemd service runs this file directly from the pack's clone, with the standard
    # library alone, so it needs no Python environment of any checkout.
    if sys.argv[1:] == ["build"]:
        sys.exit(build(argparse.Namespace()))
    if sys.argv[1:] == ["size"]:
        sys.exit(size(argparse.Namespace()))
    sys.exit("usage: cloud_pack.py build|size")
