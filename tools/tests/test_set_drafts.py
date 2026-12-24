"""`just set plan --measured` sorts a set's drafts by what a measuring run found."""

from __future__ import annotations

import json
from pathlib import Path

import pytest

from vellum_tools import set_drafts
from vellum_tools.card_ingest.report import Report


def failure(bucket: str) -> dict[str, object]:
    return {"outcome": bucket.partition(":")[0], "bucket": bucket, "detail": ""}


def measured(
    path: Path,
    cards: dict[str, list[str]],
    *,
    measure: bool = True,
    release: str = "pin",
    complete: bool = True,
) -> Path:
    """A report on `cards`, each with the buckets it failed in."""
    report = Report([], release, measure, "commit", complete=complete)
    for name, buckets in cards.items():
        report.failures[name] = [failure(bucket) for bucket in buckets]
    report.settle(cards, "passed")
    report.write(path)
    return path


def test_drafts_are_sorted_by_what_a_set_may_owe(tmp_path: Path) -> None:
    found = {
        "Passes": [],
        "Survivor": ["generated:Amount", "unmutated:Filter::Any"],
        "Unplayed": ["oracle:forge:a cost the exporter cannot write"],
        "Unconfirmed": ["oracle:forge:no exporter", "unconfirmed"],
        "Unexported": ["generated:May", "oracle:no scenarios"],
        "Misworded": ["generated:Amount", "render:'a' -> 'target'"],
        "Refuted": ["oracle:xmage:failed"],
        "Panics": ["generated:crashed"],
        "Unplayable": ["generated:unplayable"],
        "Silent": ["no-scenarios", "oracle:no scenarios"],
        "Disagrees": ["disagrees:draw a card."],
        "Front": [],
    }
    report = set_drafts.load(measured(tmp_path / "r.json", found), "pin")
    engine_names = {name: name for name in (*found, "New")}
    del engine_names["Front"]
    engine_names["Front // Back"] = "Front"

    drafts = set_drafts.sort(engine_names, engine_names, [report])

    assert drafts.passes == ["Passes", "Front // Back"]
    assert drafts.provisional == {
        "Survivor": ["proof"],
        "Unplayed": ["oracle-gap"],
    }
    assert drafts.rework == {
        "Unconfirmed": ["unconfirmed"],
        "Unexported": ["oracle:no scenarios"],
        "Misworded": ["render:'a' -> 'target'"],
        "Refuted": ["oracle:xmage:failed"],
        "Panics": ["generated:crashed"],
        "Unplayable": ["generated:unplayable"],
        "Silent": ["no-scenarios", "oracle:no scenarios"],
        "Disagrees": ["disagrees:draw a card."],
    }
    assert drafts.unmeasured == ["New"]


def test_a_later_report_replaces_an_earlier_verdict() -> None:
    old = {"Mended": ["render:x"], "Untouched": ["render:y"]}
    drafts = set_drafts.sort(
        ["Mended", "Untouched"],
        {"Mended": "Mended", "Untouched": "Untouched"},
        [old, {"Mended": []}],
    )
    assert drafts.passes == ["Mended"]
    assert list(drafts.rework) == ["Untouched"]


def test_an_older_report_gives_debts_among_the_failures(tmp_path: Path) -> None:
    """Before the debts had their own list, only `old_rule` said that a scenario had passed."""
    path = tmp_path / "old.json"
    report = Report([], "pin", True, "commit", complete=True)
    gap = failure("oracle:xmage:no exporter")
    report.failures = {
        "Owes": [failure("generated:Amount"), {**gap, "old_rule": True}],
        "Alone": [{**gap, "old_rule": False}],
        "Refuted": [
            {**gap, "old_rule": False},
            {**failure("oracle:forge:failed"), "old_rule": False},
        ],
    }
    packet = report.packet()
    for entry in packet["cards"].values():  # type: ignore[attr-defined]
        del entry["debts"], entry["owes"]
    path.write_text(json.dumps(packet))
    names = {name: name for name in report.failures}
    drafts = set_drafts.sort(names, names, [set_drafts.load(path, "pin")])
    assert drafts.provisional == {"Owes": ["proof", "oracle-gap"]}
    assert drafts.rework == {
        "Alone": ["unconfirmed"],
        "Refuted": ["oracle:forge:failed"],
    }


def test_a_new_report_keeps_debts_and_failures_apart(tmp_path: Path) -> None:
    report = Report([], "pin", True, "commit", complete=True)
    report.failures = {"Owes": [], "Refuted": [failure("oracle:xmage:failed")]}
    report.debts = {
        "Owes": [failure("layout:overlap")],
        "Refuted": [failure("generated:Amount")],
    }
    report.settle(report.failures, "passed")
    path = tmp_path / "new.json"
    report.write(path)
    names = {name: name for name in report.failures}
    drafts = set_drafts.sort(names, names, [set_drafts.load(path, "pin")])
    assert drafts.provisional == {"Owes": ["ui"]}
    assert drafts.rework == {"Refuted": ["oracle:xmage:failed"]}


def test_a_report_without_a_full_verdict_is_refused(tmp_path: Path) -> None:
    path = tmp_path / "r.json"
    # A landing run stops each card at its first failure, so it cannot say what else is wrong.
    with pytest.raises(ValueError, match="--measure"):
        set_drafts.load(measured(path, {"A": []}, measure=False), "pin")
    with pytest.raises(ValueError, match="did not finish"):
        set_drafts.load(measured(path, {"A": []}, complete=False), "pin")
    with pytest.raises(ValueError, match="did not finish"):
        set_drafts.load(measured(path, {"A": ["ui:setup"]}), "pin")
    with pytest.raises(ValueError, match="Phase release old"):
        set_drafts.load(measured(path, {"A": []}, release="old"), "pin")
    path.write_text(json.dumps({"measure": True, "phase_release": "pin"}))
    with pytest.raises(ValueError, match="cannot read"):
        set_drafts.load(path, "pin")
    with pytest.raises(ValueError, match="cannot read"):
        set_drafts.load(tmp_path / "absent.json", "pin")
