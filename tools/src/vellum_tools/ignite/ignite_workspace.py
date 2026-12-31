"""The `ignite-lint` and `ignite-clippy` check families of `rest.py`: Cargo commands over
the `ignite/` workspace."""

from __future__ import annotations

import os
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import Any

from .results import append, tail

# --- ignite-lint ---

IGNITE_COMMANDS: dict[str, list[str]] = {
    "fmt": ["cargo", "fmt", "--check"],
    "clippy": [
        "cargo",
        "clippy",
        "--locked",
        "--all-targets",
        # A directory of its own: no test build waits for this check to release one.
        "--target-dir",
        "target/clippy",
        "--",
        "-D",
        "warnings",
    ],
}
IGNITE_DIR = "ignite"
# Ignite's daemon reads the check manifests from the main checkout, which lags the trees it runs
# checks in. A checkout whose manifest predates the `ignite-lint` family still declares `ignite`
# as a family of this adapter, with `ignite:test` running `cargo test`. These keep that family
# working in a tree that holds this file until no checkout's manifest declares it.
LEGACY_IGNITE = "ignite"
LEGACY_IGNITE_COMMANDS: dict[str, list[str]] = {
    **IGNITE_COMMANDS,
    "test": ["cargo", "test", "--locked", "-q"],
}


# What marks a line of Clippy's output as part of a diagnostic: its header, its place, or the
# note or link that names its lint. A refused landing's record reads lint names and error codes
# line by line (`ignite/crates/ignite_daemon/src/land/lint_names.rs`).
DIAGNOSTIC_STARTS = ("error", "warning", "-->")
LINT_MARKS = ("index.html#", "`-D ", "`#[warn(", "`#[deny(", "`#[forbid(")
# The longest message that keeps them.
DIAGNOSTIC_LIMIT = 4000


def diagnostics(output: str) -> str:
    """The diagnostic lines of Cargo's `output`, each once, or "" when it has none."""
    kept = dict.fromkeys(
        line
        for line in map(str.strip, output.splitlines())
        if line.startswith(DIAGNOSTIC_STARTS) or any(m in line for m in LINT_MARKS)
    )
    return "\n".join(kept)[:DIAGNOSTIC_LIMIT]


def ignite_env(platform: str = sys.platform) -> dict[str, str]:
    """The environment of Ignite's Cargo commands. Each pass of a landing lints the workspace
    again at a new tip, and after a one-line edit to `ignite_core` Clippy took 65 CPU-seconds
    with its incremental caches and 171 without them. On Windows rustc fails to finalize its
    session directory ("Access is denied", os error 5) when an indexer or virus scanner holds
    it, so there it keeps none."""
    if platform == "win32":
        return {**os.environ, "CARGO_INCREMENTAL": "0"}
    return dict(os.environ)


def run_ignite(names: Sequence[str], root: Path, results: Path) -> None:
    for name in names:
        family, _, short = name.partition(":")
        commands = (
            LEGACY_IGNITE_COMMANDS if family == LEGACY_IGNITE else IGNITE_COMMANDS
        )
        command = commands.get(short)
        if command is None:
            continue
        done = subprocess.run(
            command,
            cwd=root / IGNITE_DIR,
            env=ignite_env(),
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            check=False,
        )
        output = done.stdout + done.stderr
        if done.returncode == 0:
            result: dict[str, Any] = {"outcome": "pass"}
        elif done.returncode in (1, 101):
            # `cargo fmt --check` exits 1 when it would reformat, and cargo exits 101 when the
            # build or a test failed; clippy's lints and rustc's errors exit 101 as well.
            said = diagnostics(output) if short == "clippy" else ""
            result = {"outcome": "fail", "message": said or tail(output) or "failed"}
        else:
            continue
        append(results, [{"check": name, **result}])
