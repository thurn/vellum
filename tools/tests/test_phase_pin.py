"""`just card phase-pin` with the downloads faked."""

from __future__ import annotations

import gzip
import hashlib
import io
import json
import urllib.request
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
    cards: bytes = b'{"cards": 1}'

    release: str = hashlib.sha256(cards).hexdigest()[:16]
    report: bytes = coverage(release)

    def fetch(url: str) -> bytes:
        if url == phase_pin.COVERAGE_URL:
            return report
        assert url == f"https://data.phase-rs.dev/card-data-{release}.json"
        return cards

    assert phase_pin.pin(fetch, data) == release

    record = json.loads((data / "phase-data.json").read_text())
    assert record == {
        "card_data_hash": release,
        "sha256": hashlib.sha256(cards).hexdigest(),
        "coverage_sha256": hashlib.sha256(report).hexdigest(),
    }
    assert sorted(path.name for path in data.glob("phase-coverage-*")) == [
        f"phase-coverage-{release}.json.gz"
    ]
    archive = data / f"phase-coverage-{release}.json.gz"
    assert gzip.decompress(archive.read_bytes()) == report
    assert archive.read_bytes() == gzip.compress(report, compresslevel=9, mtime=0)
    cached = phase_data.cache_path("card-data", release)
    assert cached.read_bytes() == cards

    cached.unlink()

    def open_cards(url: str, timeout: int) -> io.BytesIO:
        assert url == f"https://data.phase-rs.dev/card-data-{release}.json"
        return io.BytesIO(cards)

    monkeypatch.setattr(urllib.request, "urlopen", open_cards)
    assert phase_data.read(data / "phase-data.json") == {"cards": 1}
    assert cached.read_bytes() == cards


def test_a_release_between_downloads_is_retried() -> None:
    old, new = b"{}", b'{"cards": 1}'
    first = coverage(hashlib.sha256(old).hexdigest()[:16])
    second = coverage(hashlib.sha256(new).hexdigest()[:16])
    served = iter([first, old, second, second, new, second])

    assert phase_pin.consistent_pair(lambda url: next(served)) == (second, new)


def test_three_inconsistent_attempts_fail() -> None:
    cards = b"{}"
    report: bytes = coverage(hashlib.sha256(cards).hexdigest()[:16])
    served = iter([report, cards, coverage("changed")] * 3)

    with pytest.raises(RuntimeError, match="3 download attempts"):
        phase_pin.consistent_pair(lambda url: next(served))


def test_pin_refuses_cards_from_another_release(tmp_path: Path) -> None:
    report: bytes = coverage("63afd55f125ac2b4")

    def fetch(url: str) -> bytes:
        return report if url == phase_pin.COVERAGE_URL else b"{}"

    with pytest.raises(ValueError, match="63afd55f125ac2b4"):
        phase_pin.pin(fetch, tmp_path)
    assert not list(tmp_path.iterdir())


@pytest.mark.parametrize("release", ["", "12cfd6", "x" * 16])
def test_malformed_release_is_rejected_before_download(release: str) -> None:
    def fetch(url: str) -> bytes:
        assert url == phase_pin.COVERAGE_URL
        return coverage(release)

    with pytest.raises(ValueError, match="card_data_hash"):
        phase_pin.consistent_pair(fetch)


def test_pinned_cards_match_the_coverage_release() -> None:
    record = json.loads(phase_data.PIN.read_text())
    assert record["sha256"][:16] == record["card_data_hash"]
