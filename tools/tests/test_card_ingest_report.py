"""`just card ingest-merge`: shard reports of one release and commit combine into the report of
one run, with `alone` recomputed and the whole-run buckets left out of it."""

from __future__ import annotations

import argparse
import json
from collections import Counter
from pathlib import Path

import pytest

from vellum_tools.card_ingest import register
from vellum_tools.card_ingest import report as reports
from vellum_tools.card_ingest.report import InfrastructureError, Report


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
    a.build_attempt(None, 2, 0, 10.0)
    merged = reports.merge([a, b])
    assert merged.crates == ["cards_a", "cards_b"]
    assert merged.counts() == {"build": 2, "passed": 1, "fuzz": 1}
    assert merged.buckets() == {
        "build:x": {"cards": 2, "alone": 1},
        "fuzz:y": {"cards": 2, "alone": 1},
    }
    assert merged.notes["seconds"] == {"total": 20.0}
    assert "build_attempts" not in merged.notes
    assert merged.notes["fuzz"] == {"games": 10, "failures": 2}


def test_ui_stage_costs_merge_with_older_reports_without_changing_totals(
    tmp_path: Path,
) -> None:
    old = shard("cards_a", {"A": []})
    recent = shard("cards_b", {"B": []})
    latest = shard("cards_c", {"C": []})
    counts = {"moments": 2, "recordings": 1, "tests": 4, "cpu_seconds": 0.5}
    old.note("ui", counts)
    for report in (recent, latest):
        report.note(
            "ui", {**counts, "stages": {"script": {"cpu_ms": 7, "elapsed_ms": 12}}}
        )
        report.note("seconds", {"baseline": 5.0, "select": 4.0, "total": 6.0})
    path = tmp_path / "recent.json"
    recent.write(path)
    merged = reports.merge([old, reports.load(path), latest])
    assert merged.notes["ui"] == {
        "moments": 6,
        "recordings": 3,
        "tests": 12,
        "cpu_seconds": 1.5,
        "stages": {"script": {"cpu_ms": 14, "elapsed_ms": 24}},
    }
    assert merged.notes["seconds"] == {"baseline": 10.0, "select": 8.0, "total": 22.0}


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
    assert made.raw_alone() == {
        "build:x": 0,
        "layout:sweep": 0,
        "oracle:could not run": 0,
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


def manifest_shard(
    cards: dict[str, list[str]],
    *,
    selected: dict[str, str] | None = None,
    skipped: dict[str, str] | None = None,
    release: str = "r1",
    commit: str = "c1",
    measure: bool = True,
) -> Report:
    made = shard("cards_a", cards, release=release, commit=commit, measure=measure)
    chosen = selected if selected is not None else {name: name for name in cards}
    omitted = skipped or {}
    made.selection = {
        "mode": "manifest",
        "manifest": "shard.json",
        "selected_names": chosen,
        "skipped_names": omitted,
        "requested": len(chosen) + len(omitted),
        "selected": len(chosen),
        "skipped": dict(Counter(omitted.values())),
    }
    made.complete = True
    if not measure:
        made.settle(made.failures, "kept")
    return made


def test_ingest_merge_checks_expected_manifest_and_recomputes_figures(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    first = manifest_shard(
        {"Front Face": ["oracle:xmage:unsupported", "oracle:xmage:unsupported"]},
        selected={"Front Face // Back Face": "Front Face"},
    )
    for failure in first.failures["Front Face"]:
        failure["old_rule"] = True
    second = manifest_shard(
        {"Another Card": [], "Third Card": ["oracle:xmage:unsupported", "build:x"]},
    )
    skipped = manifest_shard({}, skipped={"Written Card": "has a file"})
    files = [tmp_path / f"shard-{n}.json" for n in range(3)]
    for report, path in zip([first, second, skipped], files, strict=True):
        packet = report.packet()
        # These cached totals are independent of the per-card evidence.
        packet.update(counts={}, buckets={}, old_rule=999, raw_alone={})
        path.write_text(json.dumps(packet))
    expected = tmp_path / "expected.json"
    destination = tmp_path / "merged.json"
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        ["ingest-merge", "--manifest", str(expected), "--report", str(destination)]
        + [str(path) for path in reversed(files)]
    )
    names = ["Another Card", "Front Face // Back Face", "Third Card", "Written Card"]
    expected.write_text(json.dumps(names[:-1] + ["Wrong Card"]))
    assert args.func(args) == 1
    assert not destination.exists()
    output = capsys.readouterr().out
    assert "1 missing ['Wrong Card']" in output
    assert "1 unexpected ['Written Card']" in output

    expected.write_text(json.dumps(names))
    assert args.func(args) == 0
    combined = reports.load(destination)
    assert combined.complete is True
    assert combined.crates == ["cards_a"]
    assert combined.counts() == {"passed": 1, "oracle": 2}
    assert combined.old_rule() == 1
    assert combined.buckets() == {
        "oracle:xmage:unsupported": {"cards": 2, "alone": 1},
        "build:x": {"cards": 1, "alone": 0},
    }
    assert combined.packet()["raw_alone"] == {
        "oracle:xmage:unsupported": 1,
        "build:x": 0,
    }
    assert "store_name" not in json.loads(files[0].read_text())["cards"]["Front Face"]
    cards = json.loads(destination.read_text())["cards"]
    assert {name: card["store_name"] for name, card in cards.items()} == {
        "Another Card": "Another Card",
        "Front Face": "Front Face // Back Face",
        "Third Card": "Third Card",
    }
    assert combined.selection["skipped_names"] == {"Written Card": "has a file"}
    assert combined.selection["requested"] == 4
    assert reports.merge([combined], expected_names=names).packet() == combined.packet()


@pytest.mark.parametrize(
    ("requested", "message"),
    [
        (["Front Face", "Front Face"], "duplicate engine name"),
        (["Front Face", "Written Card"], "was skipped: has a file"),
        (["Front Face", "Missing Card"], "was not judged"),
        (["Front Face // Back Face"], "was not judged"),
        (["Front Face", 1], "non-empty strings"),
        ([], "non-empty JSON array"),
    ],
)
def test_bad_landing_selection_leaves_outputs_untouched(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], requested: object, message: str
) -> None:
    shard_path = tmp_path / "shard.json"
    manifest_shard(
        {"Front Face": []},
        selected={"Front Face // Back Face": "Front Face"},
        skipped={"Written Card": "has a file"},
    ).write(shard_path)
    expected = tmp_path / "expected.json"
    expected.write_text('["Front Face // Back Face", "Written Card"]')
    selection = tmp_path / "selection.json"
    selection.write_text(json.dumps(requested))
    merged = tmp_path / "merged.json"
    landing = tmp_path / "landing.json"
    landing.write_text('["Previous Card"]')
    parser = argparse.ArgumentParser()
    register(parser.add_subparsers())
    args = parser.parse_args(
        [
            "ingest-merge",
            "--manifest",
            str(expected),
            "--report",
            str(merged),
            "--landing-selection",
            str(selection),
            "--landing-manifest",
            str(landing),
            str(shard_path),
        ]
    )
    assert args.func(args) == 1
    assert message in capsys.readouterr().out
    assert not merged.exists()
    assert not reports.summary_path(merged).exists()
    assert landing.read_text() == '["Previous Card"]'


def test_landing_export_requires_unambiguous_measurement_membership() -> None:
    names = ["Front Face // One Back", "Front Face // Other Back"]
    ambiguous = manifest_shard(
        {"Front Face": []}, selected={name: "Front Face" for name in names}
    )
    with pytest.raises(ValueError, match="ambiguous engine names"):
        reports.merge([ambiguous], expected_names=names)
    with pytest.raises(
        ValueError, match="card 'Front Face' is in more than one report"
    ):
        reports.merge(
            [
                manifest_shard({"Front Face": []}, selected={name: "Front Face"})
                for name in names
            ],
            expected_names=names,
        )
    landing = manifest_shard({"Front Face": []}, measure=False)
    combined = reports.merge([landing], expected_names=["Front Face"])
    with pytest.raises(ValueError, match="requires manifest measurement reports"):
        reports.landing_manifest(combined, ["Front Face"])


@pytest.mark.parametrize(
    "second",
    [
        manifest_shard({"A": []}),
        manifest_shard({}, skipped={"A": "has a file"}),
    ],
)
def test_manifest_merge_rejects_overlap_even_if_a_shard_skipped_the_card(
    second: Report,
) -> None:
    with pytest.raises(ValueError, match="manifest cards in more than one report"):
        reports.merge([manifest_shard({"A": []}), second], expected_names=["A"])


@pytest.mark.parametrize(
    ("second", "message"),
    [
        (shard("cards_b", {"B": []}), "mix crate and manifest"),
        (manifest_shard({"B": []}, measure=False), "mix measurement and landing"),
        (manifest_shard({"B": []}, commit="c2"), "different commits"),
        (manifest_shard({"B": []}, release="r2"), "different Phase releases"),
    ],
)
def test_manifest_merge_requires_compatible_shards(
    second: Report, message: str
) -> None:
    with pytest.raises(ValueError, match=message):
        reports.merge([manifest_shard({"A": []}), second], expected_names=["A", "B"])


def test_manifest_merge_requires_expected_membership_and_a_pin() -> None:
    made = manifest_shard({"A": []}, commit="")
    with pytest.raises(ValueError, match="expected manifest"):
        reports.merge([made])
    with pytest.raises(ValueError, match="pinned start commit"):
        reports.merge([made], expected_names=["A"])
    with pytest.raises(ValueError, match="membership does not match the report"):
        lost = manifest_shard({}, selected={"A": "A"})
        reports.merge([lost], expected_names=["A"])


@pytest.mark.parametrize(
    "outcome", ["dry run", "pending", "missing report", "old report"]
)
def test_manifest_merge_rejects_incomplete_shards(outcome: str) -> None:
    made = manifest_shard(
        {"A": ["oracle:could not run"] if outcome == "missing report" else []}
    )
    if outcome == "dry run":
        made.complete = False
        made.outcomes["A"] = "drafted"
    if outcome == "pending":
        made.outcomes.clear()
    if outcome == "old report":
        made.complete = None
    with pytest.raises(ValueError, match="incomplete manifest run"):
        reports.merge([made], expected_names=["A"])


def test_infrastructure_failure_round_trips_and_blocks_merge(tmp_path: Path) -> None:
    broken = shard("cards_a", {"A": []})
    broken.fail_infrastructure(
        InfrastructureError("oracles", "oracle:incomplete", "missing forge")
    )
    assert not broken.completed
    path = tmp_path / "broken.json"
    broken.write(path)
    loaded = reports.load(path)
    assert not loaded.completed
    assert loaded.packet() == broken.packet()
    assert loaded.infrastructure_failure == {
        "step": "oracles",
        "bucket": "oracle:incomplete",
        "detail": "missing forge",
    }
    with pytest.raises(ValueError, match="incomplete report"):
        reports.merge([loaded, shard("cards_b", {"B": []})])
