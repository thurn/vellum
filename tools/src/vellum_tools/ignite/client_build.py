"""Build the native app or the GPU-free inspector and prepare recordings on demand."""

from __future__ import annotations

import os
import subprocess
import sys
import time
from collections.abc import Iterator
from contextlib import contextmanager
from functools import cache
from pathlib import Path

from .. import workspace
from ..client import pack, paths
from ..system import exe

# The workspace feature unifier matches the features enabled by the native client. All three binaries then reuse its test-profile libraries.
HEADLESS_BUILD: list[str] = [
    *["cargo", "build", "--locked", "-q", "--profile", "test", "--no-default-features"],
    *["-p", "vellum_inspect", "-p", "vellum_record"],
    *["-p", "client_workspace_hack"],
    *["--lib"],
    *["--bin", "client", "--bin", "gate", "--bin", "record"],
]

# The packages whose runtime inputs declare the recorder in client.toml.
PACK_READERS = {
    "vellum_client",
    "vellum_inspect",
    "vellum_inspect_tests",
    "vellum_pictures",
}


# Keep the workspace libraries and dev features in sync with client-tests.
# Autoplay runs `vellum`. Completion listings also run `record` to find or
# create the pack. Only the headless families need the inspector binaries
# `client` and `gate`, so let HEADLESS_BUILD link them.
def shared_build() -> list[str]:
    """The `client` product's build. A function, since the scope lists the workspace's members
    (see `vellum_tools.workspace`)."""
    # Only the native product needs the final app. Module checks use package flags.
    native = workspace.side_scope(paths.WORKSPACE, include_apps=True)
    return [
        *["cargo", "build", "--locked", "-q", *native],
        *["--profile", "test"],
        *["--lib", "--bin", "record", "--bin", "vellum"],
        *["--features", "game_play/driver,vellum_host/drive,tools"],
    ]


@contextmanager
def timed(operation: str) -> Iterator[None]:
    """Keep timings off the listing and result streams."""
    start = time.monotonic()
    before = os.times()
    try:
        yield
    finally:
        after = os.times()
        elapsed = time.monotonic() - start
        message = f"client {operation} took {elapsed:.3f} s wall"
        if os.name != "nt":
            cpu = (
                after.children_user
                + after.children_system
                - before.children_user
                - before.children_system
            )
            message += f", {cpu:.3f} s child CPU"
        print(message, file=sys.stderr, flush=True)


def build(to_stderr: bool = False, *, headless: bool = False) -> int:
    """Build only the binaries. The consumers that play recordings request the pack."""
    with timed("headless build" if headless else "native build"):
        return subprocess.run(
            HEADLESS_BUILD if headless else shared_build(),
            cwd=paths.WORKSPACE,
            stdout=sys.stderr if to_stderr else None,
            check=False,
        ).returncode


@cache
def recordings_selection(debug: Path, *selection: str) -> Path:
    """Share one lookup per command. The recorder locks each source hash across processes."""
    with timed("recording pack"):
        return pack.record(exe(debug / "record"), *selection)


@cache
def recordings(debug: Path, *groups: str) -> Path:
    """With `groups`, the pack needs to hold only the recordings in them."""
    return recordings_selection(debug, *([pack.GROUPS, *groups] if groups else []))


def recording_manifest(
    debug: Path, *, stop_on_missing: bool = False
) -> set[tuple[str, int]]:
    """Discover the full pack's entry names and seats without recording their views."""
    with timed("verified recording manifest"):
        text = pack.manifest(
            exe(debug / "record"), verify=True, stop_on_missing=stop_on_missing
        )
        return pack.manifest_entries(text)


def nextest(debug: Path, command: list[str]) -> int:
    """Ignite supplies a workspace or explicit packages and appends its exact test filter."""
    selected = {
        name for flag, name in zip(command, command[1:], strict=False) if flag == "-p"
    }
    if selected and not selected & PACK_READERS:
        return subprocess.run(command, check=False).returncode

    def find() -> Path:
        # A path from an earlier lookup can name a pack that the cache has since evicted.
        recordings.cache_clear()
        recordings_selection.cache_clear()
        return recordings(debug)

    with pack.pinned(find) as recorded:
        env = {**os.environ, pack.PACK_ENV: str(recorded)}
        return subprocess.run(command, env=env, check=False).returncode


def run_out(
    command: list[str],
    cwd: Path = paths.WORKSPACE,
    input: str | None = None,
    stderr: int | None = subprocess.PIPE,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=cwd,
        input=input,
        stdout=subprocess.PIPE,
        stderr=stderr,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
