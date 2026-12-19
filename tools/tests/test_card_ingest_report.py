"""`just card ingest-merge`: shard reports of one release and commit combine into the report of
one run, with `alone` recomputed and the whole-run buckets left out of it."""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import pytest

from vellum_tools.card_ingest import register
from vellum_tools.card_ingest import report as reports
from vellum_tools.card_ingest.report import Report


def shard(
    crate: str,
    cards: dict[str, list[str]],
    *,
    release: str = "r1",
    commit: str = "c1",
    measure: bool = True,
    seconds: float = 10.0,
) -> Report:
    made = Report([crate], release, measure, commit)
    for name, buckets in cards.items():
        made.add(name)
        for bucket in buckets:
            made.failures[name].append(
                {"outcome": bucket.split(":")[0], "bucket": bucket, "detail": ""}
            )
    made.settle(made.failures, "passed")
    made.note("seconds", {"total": seconds})
    made.note("fuzz", {"games": 5, "failures": 1})
    return made


def test_merge_recomputes_counts_buckets_and_sums_notes() -> None:
    a = shard("cards_a", {"A": ["build:x"], "B": []})
    b = shard("cards_b", {"C": ["build:x", "fuzz:y"], "D": ["fuzz:y"]})
    merged = reports.merge([a, b])
    assert merged.crates == ["cards_a", "cards_b"]
    assert merged.counts() == {"build": 2, "passed": 1, "fuzz": 1}
    assert merged.buckets() == {
        "build:x": {"cards": 2, "alone": 1},
        "fuzz:y": {"cards": 2, "alone": 1},
    }
    assert merged.notes["seconds"] == {"total": 20.0}
    assert merged.notes["fuzz"] == {"games": 10, "failures": 2}


def test_alone_is_unknown_unless_every_input_measured() -> None:
    a = shard("cards_a", {"A": ["build:x"]})
    b = shard("cards_b", {"B": ["build:x"]}, measure=False)
    assert reports.merge([a, b]).buckets()["build:x"]["alone"] is None


def test_alone_ignores_a_whole_run_bucket() -> None:
    made = shard(
        "cards_a",
        {
            "A": ["layout:sweep", "oracle:could not run", "build:x"],
            "B": ["layout:sweep", "oracle:could not run"],
        },
    )
    assert made.buckets() == {
        "layout:sweep": {"cards": 2, "alone": 0},
        "oracle:could not run": {"cards": 2, "alone": 0},
        "build:x": {"cards": 1, "alone": 1},
    }


def test_merge_refuses_a_shared_crate_and_differing_releases_or_commits() -> None:
    a = shard("cards_a", {"A": []})
    with pytest.raises(ValueError, match="more than one report"):
        reports.merge([a, shard("cards_a", {"B": []})])
    with pytest.raises(ValueError, match="Phase releases"):
        reports.merge([a, shard("cards_b", {"B": []}, release="r2")])
    with pytest.raises(ValueError, match="commits"):
        reports.merge([a, shard("cards_b", {"B": []}, commit="c2")])


def test_written_reports_round_trip_and_the_summary_has_no_cards(
    tmp_path: Path,
) -> None:
    a = shard("cards_a", {"A": ["build:x"]})
    path = tmp_path / "a.json"
    a.write(path)
    loaded = reports.load(path)
    assert loaded.packet() == a.packet()
    summary = json.loads(reports.summary_path(path).read_text())
    assert "cards" not in summary
    assert summary["buckets"] == {"build:x": {"cards": 1, "alone": 1}}


@pytest.mark.parametrize("second_commit", ["a" * 40, "b" * 40])
def test_ingest_merge_checks_the_revisions_in_the_shard_files(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], second_commit: str
) -> None:
    first_commit = "a" * 40
    first = tmp_path / "first.json"
    second = tmp_path / "second.json"
    destination = tmp_path / "merged.json"
    shard("cards_a", {"A": []}, commit=first_commit).write(first)
    shard("cards_b", {"B": []}, commit=second_commit).write(second)
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        ["ingest-merge", "--report", str(destination), str(first), str(second)]
    )
    if second_commit == first_commit:
        assert args.func(args) == 0
        merged = reports.load(destination)
        assert merged.start_commit == first_commit
        assert merged.counts() == {"passed": 2}
    else:
        assert args.func(args) == 1
        output = capsys.readouterr().out
        assert "reports started at different commits" in output
        assert first_commit in output and second_commit in output
        assert not destination.exists()
