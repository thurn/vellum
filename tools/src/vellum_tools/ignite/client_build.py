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

# Share test-profile libraries with client-tests. The client's package scope
# also includes dev features on vellum_client and the vellum binary.
#
# The product's consumers (the autoplay and completion families in client.toml)
# execute only `vellum`, and `record` when a listing finds no recordings pack.
# The inspector's `client` and `gate` binaries come from `HEADLESS_BUILD`, whose
# families need them. The headless build reuses every library unit this build
# compiles, so linking them here only paid for those links again in trees that
# never run a headless family.
PRODUCT_BINARIES: tuple[str, ...] = ("record", "vellum")
SHARED_BUILD: list[str] = [
    *["cargo", "build", "--locked", "-q", *workspace.CLIENT_SCOPE],
    *["--profile", "test"],
    "--lib",
    *(arg for binary in PRODUCT_BINARIES for arg in ("--bin", binary)),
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
    if not selected or selected & PACK_READERS:
        recordings(debug)
    return subprocess.run(command, check=False).returncode
