"""Formats the engine's Rust: `python -m vellum_tools.card_rustfmt [--check]`, run in `engine/` by
`just fmt`.

This stays out of `card_files.py`, which the oracle's exporters load: an import of the card
tooling there, even inside a function, makes every module it loads look like part of an export
(`tools/tests/test_ignite_inputs.py`).
"""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from . import card_files
from .card_ingest.format import core_grant

# The card files given to one `rustfmt` process. All of them together are longer than a command
# line may be: 1 MB on macOS, and 32,767 characters on Windows.
RUSTFMT_FILES = 400


def rustfmt_step(*args: str) -> int:
    """Formats the workspace in the working directory, `engine/`, or with `--check` says what is
    not formatted: `cargo fmt --all`, then the card files, which rustfmt does not reach from a
    crate's root because a build script writes their `mod` lines. A failure in one batch of
    card files does not stop the others."""
    code = subprocess.run(["cargo", "fmt", "--all", *args], check=False).returncode
    if code != 0:
        return code
    cards = [str(path) for path in card_files.files(Path("cards"))]
    commands = [
        ["rustfmt", "--edition", "2024", *args, *cards[start : start + RUSTFMT_FILES]]
        for start in range(0, len(cards), RUSTFMT_FILES)
    ]
    with ThreadPoolExecutor(max_workers=core_grant()) as pool:
        codes = pool.map(lambda c: subprocess.run(c, check=False).returncode, commands)
        return next((code for code in list(codes) if code != 0), 0)


if __name__ == "__main__":
    sys.exit(rustfmt_step(*sys.argv[1:]))
