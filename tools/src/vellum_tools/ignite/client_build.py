"""Build the native app or the GPU-free inspector and prepare recordings on demand."""

from __future__ import annotations

import os
import subprocess
import sys
import time
import tomllib
from collections.abc import Iterator
from contextlib import contextmanager
from functools import cache
from pathlib import Path

from .. import workspace
from ..client import pack, paths
from ..system import exe

# The workspace feature unifier lets every binary reuse the native test-profile libraries.
RECORDER_BUILD: list[str] = [
    *["cargo", "build", "--locked", "-q", "--profile", "test", "--no-default-features"],
    *["-p", "vellum_inspect", "-p", "vellum_record"],
    *["-p", "client_workspace_hack"],
    *["--lib"],
    *["--bin", "record"],
]
HEADLESS_BUILD: list[str] = [*RECORDER_BUILD, "--bin", "client"]
# The frame tools depend on libraries already selected by the recorder build.
FRAME_BUILD: list[str] = [*RECORDER_BUILD, "-p", "vellum_frames", "--bin", "gate"]
HEADLESS_BUILDS: dict[str, list[str]] = {
    "headless": HEADLESS_BUILD,
    "recorder": RECORDER_BUILD,
    "frames": FRAME_BUILD,
}

INTERFACE_FAMILY = "client-interface"
NIGHTLY_INTERFACE = "client-interface-nightly"
FRAME_LIMITS_FAMILY = "client-interface-frame-limits"
FRAME_FAMILIES: tuple[str, ...] = (
    "client-gate",
    "client-frame-counts",
    "client-frame-trend",
)
RECORDING_FAMILIES: tuple[str, ...] = (
    NIGHTLY_INTERFACE,
    INTERFACE_FAMILY,
    FRAME_LIMITS_FAMILY,
    "client-corpus",
    "client-corpus-coverage",
    *FRAME_FAMILIES,
)


def recording_inputs(repo: Path) -> list[str]:
    """Check that replay families inherit the recorder and inspector's library inputs."""
    manifest = tomllib.loads((repo / "ignite/checks/client.toml").read_text())
    required = {
        "crate-lib:vellum_inspect",
        "crate-lib:vellum_record",
        "crate-lib:client_workspace_hack",
    }
    found = []
    for product in ("client-headless", "client-frames", "client-recorder"):
        inputs = manifest["product"].get(product, {}).get("inputs", [])
        for pattern in sorted(required.difference(inputs)):
            found.append(
                f"ignite/checks/client.toml: product.{product} is missing {pattern}"
            )
    for name in RECORDING_FAMILIES:
        product = "client-frames" if name in FRAME_FAMILIES else "client-headless"
        if product not in manifest["family"][name].get("needs", []):
            found.append(
                f"ignite/checks/client.toml: {name} must need the {product} product"
            )
    return found


# The packages whose runtime inputs declare the recorder in client.toml.
PACK_READERS = {
    "vellum_client",
    "vellum_inspect",
    "vellum_inspect_tests",
    "vellum_pictures",
}


# Keep the workspace libraries and dev features in sync with client-tests.
# Autoplay runs `vellum`. Completion listings also run `record` to find or
# create the pack. The headless products link `client` and `gate` on demand.
def shared_build() -> list[str]:
    """The `client` product's build. A function, since the scope lists the workspace's members
    (see `vellum_tools.workspace`)."""
    # Only the native product needs the final app. Module checks use package flags.
    native = workspace.client_scope()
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


def build(to_stderr: bool = False, *, product: str = "build") -> int:
    """Build only the binaries. The consumers that play recordings request the pack."""
    with timed("native build" if product == "build" else f"{product} build"):
        return subprocess.run(
            shared_build() if product == "build" else HEADLESS_BUILDS[product],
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
