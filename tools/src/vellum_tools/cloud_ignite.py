"""`vl cloud-ignite`: a Mac publishes the Linux `ignite` of the release when cygnus does not.

A cloud landing compiles Ignite before its gate unless the hub has a Linux binary with the
release's inputs. Cygnus publishes one for each `staging` tip (`cloud_pack.py`), but not while
it is off or busy. A scheduled action on one Mac (`[actions]` in `ignite.toml`) runs one round of
this command: if the release ref's commit has no such binary, and the publishing machine is off
or has had `--wait-minutes` to make one, it cross-builds the `ignite` executable with the Linux
release build's `cargo-zigbuild` and Zig and uploads it under the same name. The hub never starts
an action while its last run is unfinished, so one machine builds at a time. Commits that the
release ref passed while a build ran are skipped.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from collections import deque
from pathlib import Path
from typing import Any

from . import cloud_builds, cloud_pack, linux_cross

RELEASE_REF: str = "refs/ignite/release"
# What the executable is built from, as `matching_inputs` in Ignite's `cloud_binary.rs` compares
# releases: a binary of any commit with the same entries serves a landing.
INPUTS: tuple[str, ...] = ("ignite", ".cargo", "rust-toolchain.toml", "rust-toolchain")
# Cores asked of the daemon. A batch run never takes the cores kept for tip builds.
CORES: int = 4


def state_file() -> Path:
    """When the release was first seen without a binary, and what this machine last published."""
    return cloud_pack.CLONE.parent / "ignite-release.json"


def read_state() -> dict[str, Any]:
    try:
        return json.loads(state_file().read_text())
    except (OSError, ValueError):
        return {}


def release_commit() -> str:
    """Fetches `staging`, which holds the commits that cygnus publishes, and the release ref
    into the clone, and returns the release's commit."""
    cloud_pack.staging_commit()
    cloud_pack.git("fetch", "--quiet", "origin", RELEASE_REF)
    return cloud_pack.git("rev-parse", "FETCH_HEAD")


def inputs(commit: str) -> str | None:
    """The source entries of `commit` that go into `ignite`, or `None` for a commit the clone
    does not have."""
    try:
        return cloud_pack.git("ls-tree", commit, "--", *INPUTS)
    except subprocess.CalledProcessError:
        return None


def published(commit: str) -> bool:
    """Whether a binary with `commit`'s inputs is on the hub, or was uploaded from here. The hub
    keeps only the newest two, but the mirror that containers read keeps older ones."""
    wanted = inputs(commit)
    if read_state().get("published") == wanted:
        return True
    prefix, suffix = "ignite-linux-", ".tar.zst"
    return any(
        item["name"].startswith(prefix)
        and item["name"].endswith(suffix)
        and inputs(item["name"][len(prefix) : -len(suffix)]) == wanted
        for item in cloud_pack.artifacts()
    )


def machine_off(name: str) -> bool:
    """Whether the fleet's settings have the machine `name` off. Unknown counts as on, so the
    build still happens after the wait."""
    listed = subprocess.run(
        ["ignite", "fleet", "--json"], capture_output=True, text=True, check=False
    )
    if listed.returncode != 0:
        return False
    machine = json.loads(listed.stdout)["settings"]["machines"].get(name, {})
    return machine.get("state") == "off"


def cross_build(commit: str) -> int:
    """Cross-builds `commit`'s `ignite` and uploads nothing. Returns cargo's exit status."""
    clone = cloud_pack.CLONE
    cloud_pack.git("checkout", "--quiet", "--force", "--detach", commit)
    env = []
    folder = linux_cross.zig_bin()
    if folder is None:
        print(
            f"cloud-ignite: no zig; run `{linux_cross.SETUP_COMMAND}`", file=sys.stderr
        )
        return 1
    if folder != Path():
        env = [f"CARGO_ZIGBUILD_ZIG_PATH={folder / 'zig'}"]
    # A toolchain upgrade brings a compiler that does not have the Linux target yet.
    added = subprocess.run(
        ["rustup", "target", "add", linux_cross.TARGET], cwd=clone / "ignite"
    )
    if added.returncode != 0:
        return added.returncode
    command = ["ignite", "run", "--class", "batch", "--cores", str(CORES), "--"]
    command += ["env", *env] if env else []
    command += linux_cross.cargo_command("build")
    command += ["--release", "--locked", "-p", "ignite_cli"]
    command += ["--target-dir", str(target_dir())]
    tail: deque[str] = deque(maxlen=cloud_builds.OUTPUT_LINES)
    return cloud_builds.run_waiting(command, clone / "ignite", None, tail)


def target_dir() -> Path:
    return cloud_pack.CLONE.parent / "ignite-release-target"


def publish(publisher: str, wait_seconds: float) -> int:
    """One round. Returns 0 unless a build or upload failed."""
    commit = release_commit()
    state = read_state()
    if published(commit):
        state.pop("since", None)
        state_file().write_text(json.dumps(state))
        return 0
    # Not restarted by a newer release, or a burst of them would postpone the build forever.
    since = state.setdefault("since", time.time())
    state_file().write_text(json.dumps(state))
    if not machine_off(publisher) and time.time() - since < wait_seconds:
        print(f"cloud-ignite: {commit[:10]}: waiting for {publisher} to publish")
        return 0
    superseded = False
    while True:
        began = time.monotonic()
        code = cross_build(commit)
        if code != 0:
            print(
                f"cloud-ignite: the build of {commit} failed ({code})", file=sys.stderr
            )
            return code
        print(f"cloud-ignite: {commit[:10]} built in {time.monotonic() - began:.0f} s")
        newest = release_commit()
        # Only one build is given up for a newer release, so that releases that keep arriving
        # during builds cannot stop every upload.
        if superseded or inputs(newest) == inputs(commit):
            break
        if published(newest):
            return 0
        print(f"cloud-ignite: {newest[:10]} supersedes {commit[:10]}")
        commit, superseded = newest, True
    code = cloud_pack.publish_ignite(
        target_dir() / linux_cross.TARGET / "release", commit
    )
    if code == 0:
        state_file().write_text(json.dumps({"published": inputs(commit)}))
    return code


def command(args: argparse.Namespace) -> int:
    if shutil.which("cargo-zigbuild") is None:
        # The daemon's `PATH` may lack Cargo's own binaries.
        os.environ["PATH"] += os.pathsep + str(Path.home() / ".cargo/bin")
    try:
        return publish(args.publisher, args.wait_minutes * 60)
    except cloud_builds.Failed as failed:
        print(f"cloud-ignite: {failed.step}", file=sys.stderr)
    except subprocess.CalledProcessError as error:
        print(f"cloud-ignite: {error}\n{error.stderr or ''}", file=sys.stderr)
    return 1


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "cloud-ignite",
        help="on a Mac, publish the release's Linux ignite if the publisher has not",
    )
    p.add_argument(
        "--publisher", required=True, help="the machine that publishes first"
    )
    p.add_argument("--wait-minutes", type=float, default=10.0)
    p.set_defaults(func=command)
