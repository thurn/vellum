"""Build the native app or the GPU-free inspector and prepare recordings on demand."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
import time
from collections.abc import Iterator
from contextlib import contextmanager
from functools import cache
from pathlib import Path

from .. import workspace
from ..client import pack, paths
from ..system import exe

# Keep the workspace libraries and dev features in sync with client-tests.
# Autoplay runs `vellum`. Completion listings also run `record` to find or
# create the pack. Only the headless families need the inspector binaries
# `client` and `gate`, so let HEADLESS_BUILD link them.
SHARED_BUILD: list[str] = [
    *["cargo", "build", "--locked", "-q", *workspace.CLIENT_SCOPE],
    *["--profile", "test"],
    *["--lib", "--bin", "record", "--bin", "vellum"],
    *["--features", "game_play/driver,vellum_host/drive,tools"],
]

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
            HEADLESS_BUILD if headless else SHARED_BUILD,
            cwd=paths.WORKSPACE,
            stdout=sys.stderr if to_stderr else None,
            check=False,
        ).returncode


@cache
def recordings(debug: Path) -> Path:
    """Share one lookup per command. The recorder locks each source hash across processes."""
    with timed("recording pack"):
        return pack.record(exe(debug / "record"))


def nextest(debug: Path, command: list[str]) -> int:
    """Ignite supplies a workspace or explicit packages and appends its exact test filter."""
    selected = {
        name for flag, name in zip(command, command[1:], strict=False) if flag == "-p"
    }
    if selected and not selected & PACK_READERS:
        return subprocess.run(command, check=False).returncode

    # Each test process opens the pack independently. Keep a private name until
    # nextest exits so that pruning the shared cache cannot remove its inputs.
    with tempfile.TemporaryDirectory(prefix="vellum-nextest-") as directory:
        pinned = Path(directory) / "recordings.bin"
        source = recordings(debug)
        try:
            pin_pack(source, pinned)
        except FileNotFoundError:
            # The cache evicted the pack between the recorder returning and our open.
            recordings.cache_clear()
            pin_pack(recordings(debug), pinned)
        env = {**os.environ, pack.PACK_ENV: str(pinned)}
        return subprocess.run(command, env=env, check=False).returncode


def pin_pack(source: Path, dest: Path) -> None:
    try:
        os.link(source, dest)
    except FileNotFoundError:
        raise
    except OSError:
        # The cache and the temporary directory can be on different volumes.
        shutil.copyfile(source, dest)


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
