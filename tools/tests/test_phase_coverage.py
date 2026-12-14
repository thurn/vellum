"""`card phase-coverage` counts tiers, Phase statuses and blockers over a small store."""

import argparse
import json
from pathlib import Path

import pytest

from vellum_tools import card, card_store, paths, phase_coverage, phase_data

Json = card_store.Json


def spell(name: str, text: str) -> Json:
    return {
        "name": name,
        "first_set": "ths",
        "layout": "normal",
        "faces": [{"name": name, "type_line": "Instant", "oracle_text": text}],
    }


def translation(text: str, effect: Json) -> Json:
    return {
        "oracle_text": text,
        "abilities": [{"kind": "Spell", "description": text, "effect": effect}],
    }


def test_report_counts_tiers_blockers_and_compares(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    records = [spell("Scryer", "Scry 1."), spell("Blocked", "Do something new.")]
    store = tmp_path / "store"
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    (tmp_path / "cards").mkdir()
    escalations = tmp_path / "escalations.json"
    escalations.write_text("{}")
    sources = card.Sources(
        store=store, cards=tmp_path / "cards", escalations=escalations
    )
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    monkeypatch.setattr(phase_data, "read_gaps", lambda: set())
    monkeypatch.setattr(
        phase_data,
        "read",
        lambda: {
            "scryer": translation(
                "Scry 1.", {"type": "Scry", "count": {"type": "Fixed", "value": 1}}
            ),
            "blocked": translation("Do something new.", {"type": "Placeholder"}),
        },
    )
    destination = tmp_path / "out" / "report.json"
    args = argparse.Namespace(compare=None, crate=None)
    assert phase_coverage.run(args, sources, destination) == 0
    report = json.loads(destination.read_text())
    assert report["counts"]["complete_drafts"] == 1
    assert report["cards"]["Scryer"] == {"tier": "drafted", "blockers": []}
    assert report["cards"]["Blocked"] == {
        "tier": "vocabulary",
        "blockers": ["effect:Placeholder"],
    }
    assert "effect:Placeholder" in capsys.readouterr().out

    older = json.loads(destination.read_text())
    older["counts"]["complete_drafts"] = 0
    older["cards"]["Scryer"] = {"tier": "vocabulary", "blockers": ["effect:Scry"]}
    previous = tmp_path / "older.json"
    previous.write_text(json.dumps(older))
    args = argparse.Namespace(compare=str(previous), crate=None)
    assert phase_coverage.run(args, sources, destination) == 0
    out = capsys.readouterr().out
    assert "complete_drafts" in out and "+1" in out
    assert "-1  effect:Scry" in out


def test_phase_status_flags_missing_gap_and_unimplemented() -> None:
    data: dict[str, Json] = {
        "a": {"abilities": [{"effect": {"type": "Unimplemented"}}]},
        "b": {"parse_warnings": ["x"]},
    }
    assert phase_coverage.phase_status("A", data, {"a"}) == [
        "unimplemented_or_unknown",
        "phase_gap",
    ]
    assert phase_coverage.phase_status("B", data, set()) == ["parse_warnings"]
    assert phase_coverage.phase_status("C", data, set()) == ["no_phase_entry"]
