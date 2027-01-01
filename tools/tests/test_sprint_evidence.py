"""`vl sprint evidence`: what is already known about a mechanic in Arena, on one page."""

from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import bugs, video_cards
from vellum_tools.sprint import evidence

SECTION = """## arena-foretell. Arena match for Foretell

Film `ZHtP28qXqKs` at `32:38.5`, and `QijTBGmUyTY`. Not `EnterAsCopy`.
"""
EPICS: list[tuple[str, str, str, str]] = [
    ("E1", "Kaldheim (khm), proven", "closed", f"## common. Rules\n\n{SECTION}"),
    ("E2", "Kaldheim (khm), playable", "closed", "## arena-boast. Boast\n\nNo."),
    ("E3", "Open Set (ops), proven", "open", SECTION),
]


class Hub:
    """`ignite ticket`, which refuses its first `show` for too many requests."""

    def __init__(self) -> None:
        self.calls: int = 0
        self.refused: bool = False

    def __call__(self, *args: str) -> Any:
        self.calls += 1
        if args[0] == "list":
            return [
                {"id": i, "type": "epic", "title": title, "status": status}
                for i, title, status, _ in EPICS
            ]
        if not self.refused:
            self.refused = True
            raise bugs.TicketError("ignite ticket show: hub returned HTTP 429")
        return {"design": next(e[3] for e in EPICS if e[0] == args[1])}


def run(mechanic: str) -> int:
    return evidence.run(argparse.Namespace(mechanic=mechanic))


def test_a_cloud_session_asks_a_fleet_machine_for_the_recordings(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    (tmp_path / "session.json").write_text("{}")
    monkeypatch.setenv("IGNITE_CLOUD_DIR", str(tmp_path))
    monkeypatch.setenv("VELLUM_ARENA", str(tmp_path / "arena"))
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setattr(evidence, "PAUSE", 0.0)
    hub = Hub()
    monkeypatch.setattr(bugs, "ignite_ticket", hub)
    asked: list[list[str]] = []
    report: dict[str, object] = {
        "casts": {"ZHtP28qXqKs": {"Starnheim Unleashed": ["32:38.5"]}},
        "held": ["ZHtP28qXqKs"],
        "retired": [],
        "unindexed": [],
    }

    def delegate(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        asked.append(argv)
        return subprocess.CompletedProcess(argv, 0, json.dumps(report) + "\n", "")

    monkeypatch.setattr(subprocess, "run", delegate)

    assert run("Foretell") == 0
    out = capsys.readouterr().out
    assert asked == [["ignite", "delegate", "video", "mechanic", "foretell"]]
    assert "E1  Kaldheim (khm), proven: arena-foretell." in out
    assert "E2" not in out and "E3" not in out and "EnterAsCopy" not in out
    assert "ZHtP28qXqKs [can be filmed], QijTBGmUyTY [not in any list]" in out
    assert '"Special actions from the hand"' in out
    assert '"Foretold cards in exile"' in out
    assert "ZHtP28qXqKs [can be filmed]  Starnheim Unleashed 32:38.5" in out
    assert out.rstrip().endswith(evidence.LEAD)

    calls = hub.calls
    assert run("boast") == 0
    assert "E2  Kaldheim (khm), playable" in capsys.readouterr().out
    assert hub.calls == calls, "the epics are kept for a day"


def test_a_machine_with_indexes_names_the_casts_of_cards_with_the_mechanic(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_ARENA", str(tmp_path))
    monkeypatch.setattr(video_cards.video, "MOVIES", tmp_path / "movies")
    index = tmp_path / "abcDEF12345"
    index.mkdir()
    (index / "timeline.txt").write_text("")
    events = [
        {"t": 62, "kind": "spell", "name": "Starnheim Unleashed"},
        {"t": 70, "kind": "ability", "name": "Starnheim Unleashed"},
        {"t": 80, "kind": "spell", "name": "Lightning Bolt"},
    ]
    (index / "events.jsonl").write_text("\n".join(map(json.dumps, events)))
    (tmp_path / ".retired.json").write_text(
        json.dumps({"abcDEF12345": {"retired": True, "at": 1}})
    )

    (tmp_path / "Game [zyxWVU98765].mkv").write_text("")

    assert video_cards.mechanic_report("foretell") == {
        "casts": {
            "abcDEF12345": {"Starnheim Unleashed": ["1:02.0", "1:10.0 (ability)"]}
        },
        "held": [],
        "retired": ["abcDEF12345"],
        "unindexed": ["zyxWVU98765"],
    }
