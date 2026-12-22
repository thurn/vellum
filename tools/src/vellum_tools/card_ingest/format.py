"""Batched `rustfmt` formatting for generated Phase card drafts.

Writing a batch of unformatted card files into one temporary directory and invoking
`rustfmt` on bounded chunks (parallelized within `IGNITE_CORES`) avoids spawning one
`rustfmt` subprocess per card during `just card recall`, `source:phase-drafts`, and
`just card ingest`.
"""

from __future__ import annotations

import math
import os
import tempfile
from collections.abc import Mapping, Sequence
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from .. import card_check, paths

# Upper bound on files passed to one `rustfmt` process: keeps command lines well below
# platform limits (including Windows) and bounds fallback work if one file fails `rustfmt`.
CHUNK_SIZE: int = 128

# Batches smaller than this run in a single `rustfmt` process (unless `chunk_size` splits
# them) so small calls do not pay thread-pool or extra-process overhead.
MIN_PARALLEL_FILES: int = 32


def core_grant(env: Mapping[str, str] | None = None) -> int:
    """The core count granted to this run from `IGNITE_CORES_FILE` or `IGNITE_CORES`,
    falling back to `os.cpu_count()` when no Ignite grant is set, and to 1 on invalid
    values."""
    source = os.environ if env is None else env
    cores_file = source.get("IGNITE_CORES_FILE", "").strip()
    if cores_file:
        try:
            raw = Path(cores_file).read_text(encoding="utf-8").strip()
            if raw.isdigit() and int(raw) >= 1:
                return int(raw)
        except OSError:
            pass
    if "IGNITE_CORES" in source:
        raw = source["IGNITE_CORES"].strip()
        if raw.isdigit() and int(raw) >= 1:
            return int(raw)
        return 1
    return max(1, os.cpu_count() or 1)


def _rustfmt_base() -> list[str]:
    return [
        "rustfmt",
        "--edition",
        "2024",
        "--config-path",
        str(paths.REPO / "rustfmt.toml"),
    ]


def _format_chunk(entries: Sequence[tuple[Path, str]]) -> None:
    # A long name can take a line past rustfmt's width; formatting is best effort. The files
    # are outside the tree, so the repository's settings are named.
    base = _rustfmt_base()
    result = card_check.command([*base, *(str(path) for path, _ in entries)])
    if result.returncode == 0 or len(entries) == 1:
        return
    # A failing file in a multi-file call can leave other files unformatted or partially
    # written. Rewriting each file from its original source and formatting it alone matches
    # single-card formatting byte for byte.
    for path, raw in entries:
        path.write_text(raw, encoding="utf-8")
        card_check.command([*base, str(path)])


def rustfmt_batch(
    raws: Sequence[str],
    *,
    chunk_size: int = CHUNK_SIZE,
    workers: int | None = None,
) -> list[str]:
    """Formats each Rust source string in `raws` using the repository's `rustfmt.toml`,
    returning the formatted strings in the same order."""
    if chunk_size < 1:
        raise ValueError("chunk_size must be at least 1")
    if not raws:
        return []
    grant = max(1, core_grant() if workers is None else workers)
    if len(raws) >= MIN_PARALLEL_FILES and grant > 1:
        size = max(1, min(chunk_size, math.ceil(len(raws) / grant)))
    else:
        size = chunk_size
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        entries: list[tuple[Path, str]] = []
        for index, raw in enumerate(raws):
            path = root / f"{index:06d}.rs"
            path.write_text(raw, encoding="utf-8")
            entries.append((path, raw))
        chunks = [entries[i : i + size] for i in range(0, len(entries), size)]
        pool_workers = min(grant, len(chunks))
        if pool_workers <= 1:
            for chunk in chunks:
                _format_chunk(chunk)
        else:
            with ThreadPoolExecutor(max_workers=pool_workers) as pool:
                list(pool.map(_format_chunk, chunks))
        return [path.read_text(encoding="utf-8") for path, _ in entries]
