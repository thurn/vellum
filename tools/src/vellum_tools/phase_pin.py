"""`just card phase-pin`: move the pinned Phase release to the latest one."""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import re
import sys
import urllib.request
from collections.abc import Callable
from pathlib import Path
from typing import cast

from . import paths, phase_data

COVERAGE_URL = "https://data.phase-rs.dev/coverage-data.json"
ATTEMPTS = 3


def download(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=300) as response:
        return cast(bytes, response.read())


def consistent_pair(fetch: Callable[[str], bytes]) -> tuple[bytes, bytes]:
    """Coverage then card data then coverage again; retry if a release came between."""
    for _ in range(ATTEMPTS):
        first = fetch(COVERAGE_URL)
        release = str(json.loads(first)["card_data_hash"])
        if not re.fullmatch(r"[0-9a-f]{16}", release):
            raise ValueError(f"invalid Phase card_data_hash: {release}")
        cards = fetch(phase_data.card_data_url(release))
        if fetch(COVERAGE_URL) != first:
            continue
        if not hashlib.sha256(cards).hexdigest().startswith(release):
            raise ValueError(f"card data SHA-256 differs from Phase release {release}")
        return first, cards
    raise RuntimeError(
        f"Phase published a release during each of {ATTEMPTS} download attempts"
    )


def pin(
    fetch: Callable[[str], bytes] = download,
    data_dir: Path = paths.REPO / "data",
) -> str:
    """Write the pin and the coverage archive; return the new `card_data_hash`."""
    coverage, cards = consistent_pair(fetch)
    card_data_hash = str(json.loads(coverage)["card_data_hash"])
    archive = data_dir / f"phase-coverage-{card_data_hash}.json.gz"
    # mtime 0 and a fixed level keep the archive's bytes deterministic.
    archive.write_bytes(gzip.compress(coverage, compresslevel=9, mtime=0))
    for older in data_dir.glob("phase-coverage-*.json.gz"):
        if older != archive:
            older.unlink()
    record = {
        "card_data_hash": card_data_hash,
        "sha256": hashlib.sha256(cards).hexdigest(),
        "coverage_sha256": hashlib.sha256(coverage).hexdigest(),
    }
    (data_dir / "phase-data.json").write_text(json.dumps(record, indent=2) + "\n")
    # Seed the caches so the first run after the move needs no download.
    for kind, raw in (("card-data", cards), ("coverage-data", coverage)):
        target = phase_data.cache_path(kind, card_data_hash)
        target.parent.mkdir(parents=True, exist_ok=True)
        for other in target.parent.glob(f"{kind}-*.json"):
            other.unlink()
        target.write_bytes(raw)
    return card_data_hash


def run(args: argparse.Namespace) -> int:
    try:
        card_data_hash = pin()
    except (OSError, ValueError, KeyError, RuntimeError) as error:
        print(f"phase-pin failed: {error}", file=sys.stderr)
        return 1
    print(f"Pinned Phase release {card_data_hash}")
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = sub.add_parser(
        "phase-pin", help="move data/phase-data.json to Phase's latest release"
    )
    parser.set_defaults(func=run)
