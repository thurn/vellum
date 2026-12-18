"""`just card phase-pin` with the downloads faked."""

from __future__ import annotations

import gzip
import hashlib
import json
from collections.abc import Iterator
from pathlib import Path

import pytest

from vellum_tools import paths, phase_data, phase_pin


def coverage(release: str) -> bytes:
    return json.dumps({"card_data_hash": release, "cards": []}).encode()


def test_pin_writes_the_record_archive_and_caches(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path / "cache")
    data = tmp_path / "data"
    data.mkdir()
    (data / "phase-coverage-older.json.gz").write_bytes(b"x")
    report: bytes = coverage("new")
    cards: bytes = b'{"cards": 1}'

    def fetch(url: str) -> bytes:
        return report if url == phase_pin.COVERAGE_URL else cards

    assert phase_pin.pin(fetch, data) == "new"

    record = json.loads((data / "phase-data.json").read_text())
    assert record == {
        "card_data_hash": "new",
        "sha256": hashlib.sha256(cards).hexdigest(),
        "coverage_sha256": hashlib.sha256(report).hexdigest(),
    }
    assert sorted(path.name for path in data.glob("phase-coverage-*")) == [
        "phase-coverage-new.json.gz"
    ]
    archive = data / "phase-coverage-new.json.gz"
    assert gzip.decompress(archive.read_bytes()) == report
    assert archive.read_bytes() == gzip.compress(report, compresslevel=9, mtime=0)
    assert phase_data.cache_path("card-data", "new").read_bytes() == cards


def test_a_release_between_downloads_is_retried(tmp_path: Path) -> None:
    served: list[bytes] = [
        coverage("a"),
        b"{}",
        coverage("b"),
        coverage("b"),
        b"{}",
        coverage("b"),
    ]

    def fetch(url: str) -> bytes:
        return served.pop(0)

    first, _ = phase_pin.consistent_pair(fetch)
    assert first == coverage("b")


def test_three_inconsistent_attempts_fail() -> None:
    count: Iterator[int] = iter(range(100))

    def fetch(url: str) -> bytes:
        return str(next(count)).encode()

    with pytest.raises(RuntimeError, match="3 download attempts"):
        phase_pin.consistent_pair(fetch)
