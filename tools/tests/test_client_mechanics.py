"""The records of `data/client/mechanics` and the list of those still missing: each rule of the
format, broken, is reported with its file and field."""

import copy
import json
from collections.abc import Callable
from datetime import date
from pathlib import Path
from typing import Any

import pytest

from vellum_tools.client import mechanics
from vellum_tools.sprint import calendar

Record = dict[str, Any]
MECHANICS: frozenset[str] = frozenset({"open an attraction", "visit", "reach"})
FILE: str = "data/client/mechanics/open-an-attraction.json"

GOOD: Record = {
    "name": "open an attraction",
    "covers": ["open an attraction", "visit"],
    "level": "signature",
    "family": None,
    "icon": {"mark": "attraction", "when": "always, on the card"},
    "act": {"on": "card", "click": "visits the Attraction"},
    "prompt": {"shape": "pick", "default": "the die"},
    "events": [
        {
            "on": "open",
            "effect": "attraction-open",
            "sound": [{"base": "cast", "pitch": 3, "gain": -4, "at_ms": 0}],
        }
    ],
    "refused": {"points_at": "what forbids it"},
    "silent": [{"choice": "which die to roll", "why": "all are the same"}],
    "interactions": [
        {
            "name": "visit the Attraction",
            "verdict": "match",
            "exception": None,
            "convention": None,
            "arena": [
                {
                    "recording": "0f6xcsv1cA8",
                    "from": "43:00",
                    "to": "43:02.5",
                    "seat": "you",
                    "shows": "the die rolls",
                }
            ],
            "vellum": [{"recording": "attractions-open", "at": "end", "seat": "you"}],
            "unknown": None,
            "searched": None,
            "adapted": ["phone"],
        }
    ],
    "shown": [{"recording": "attractions-open", "from": "start", "to": "end"}],
}


def write(root: Path, path: str, text: str) -> None:
    (root / path).parent.mkdir(parents=True, exist_ok=True)
    (root / path).write_text(text, encoding="utf-8")


@pytest.fixture
def root(tmp_path: Path) -> Path:
    write(tmp_path, "data/audio/manifest.json", '{"sounds": {"cast": {}}}')
    write(tmp_path, "data/client/effects/attraction-open.json", "{}")
    write(tmp_path, "data/client/screens.json", '{"prompt_shapes": {"pick": "x"}}')
    write(tmp_path, "data/client/corpus.txt", "card/scenario\n")
    entries = [
        {"number": 3, "kind": "exception", "name": "No question"},
        {"kind": "settled", "name": "A Vehicle"},
        {"kind": "not-seen", "name": "A die"},
        {"kind": "open", "name": "An open question"},
    ]
    write(tmp_path, "data/ui-conventions.json", json.dumps({"entries": entries}))
    write(
        tmp_path,
        "data/client/fixtures.json",
        '{"fixtures": [{"name": "attractions-open"}]}',
    )
    write(tmp_path, FILE, json.dumps(GOOD))
    write(tmp_path, mechanics.MISSING, "reach\n")
    return tmp_path


def test_a_complete_record_and_list_pass(root: Path) -> None:
    assert mechanics.problems(root, MECHANICS) == []


AT: tuple[str, int] = ("interactions", 0)


def put(*path: str | int) -> Callable[[object], Callable[[Record], None]]:
    def with_value(value: object) -> Callable[[Record], None]:
        def change(record: Record) -> None:
            target: Any = record
            for key in path[:-1]:
                target = target[key]
            target[path[-1]] = value

        return change

    return with_value


@pytest.mark.parametrize(
    ("change", "field"),
    [
        (put("extra")(1), "extra"),
        (lambda record: record.pop("shown"), "shown"),
        (put("name")("Open an Attraction"), "name"),
        (put("name")("open attractions"), "name"),
        (put("covers")(["visit"]), "covers"),
        (put("covers")([]), "covers"),
        (put("covers")(["open an attraction", "flying"]), "covers"),
        (put("level")("loud"), "level"),
        (put("family")("reach"), "family"),
        (put("level")("family"), "family"),
        (put("family")(3), "family"),
        (put("icon")({"mark": "attraction"}), "icon.when"),
        (put("act", "on")("table"), "act.on"),
        (put("act", "click")(""), "act.click"),
        (put("act")(None), "act"),
        (put("prompt", "shape")("wheel"), "prompt.shape"),
        (put("events")([]), "events"),
        (put("events", 0, "on")(""), "events[0].on"),
        (put("events", 0, "effect")("confetti"), "events[0].effect"),
        (put("events", 0, "sound")([]), "events"),
        (put("events", 0, "sound", 0, "base")("kazoo"), "events[0].sound[0].base"),
        (put("events", 0, "sound", 0, "pitch")("high"), "events[0].sound[0].pitch"),
        (put("events", 0, "sound", 0, "gain")(None), "events[0].sound[0].gain"),
        (put("events", 0, "sound", 0, "at_ms")(-1), "events[0].sound[0].at_ms"),
        (put("refused")({}), "refused.points_at"),
        (put("silent")(None), "silent"),
        (put("silent")([{"choice": "a die"}]), "silent[0].why"),
        (put("interactions")([]), "interactions"),
        (put(*AT, "name")(""), "interactions[0].name"),
        (put(*AT, "verdict")("close"), "interactions[0].verdict"),
        (put(*AT, "convention")("A Mount"), "interactions[0].convention"),
        (put(*AT, "exception")(3), "interactions[0].exception"),
        (put(*AT, "unknown")(""), "interactions[0].unknown"),
        (put(*AT, "searched")("crew"), "interactions[0].searched"),
        (put(*AT, "adapted")(["tablet"]), "interactions[0].adapted"),
        (put(*AT, "arena")(None), "interactions[0].arena"),
        (
            put(*AT, "arena", 0, "recording")("short"),
            "interactions[0].arena[0].recording",
        ),
        (put(*AT, "arena", 0, "to")("later"), "interactions[0].arena[0].to"),
        (put(*AT, "arena", 0, "seat")("them"), "interactions[0].arena[0].seat"),
        (put(*AT, "arena", 0, "shows")(""), "interactions[0].arena[0].shows"),
        (put(*AT, "vellum")([]), "interactions[0].vellum"),
        (
            put(*AT, "vellum", 0, "recording")("no"),
            "interactions[0].vellum[0].recording",
        ),
        (put(*AT, "vellum", 0, "seat")("me"), "interactions[0].vellum[0].seat"),
        (put("shown")([]), "shown"),
        (put("shown", 0, "recording")("nowhere"), "shown[0].recording"),
        (put("shown", 0, "to")(""), "shown[0].to"),
    ],
)
def test_a_broken_rule_names_the_file_and_the_field(
    root: Path, change: Callable[[Record], None], field: str
) -> None:
    record = copy.deepcopy(GOOD)
    change(record)
    write(root, FILE, json.dumps(record))
    found = mechanics.problems(root, MECHANICS)
    assert any(line.startswith(f"{FILE}: {field} ") for line in found), found


@pytest.mark.parametrize(
    ("fields", "field", "says"),
    [
        ({"verdict": "mismatch"}, "verdict", "never lands"),
        ({"arena": []}, "arena", "evidence-missing"),
        ({"arena": [], "convention": "A die"}, "arena", "evidence-missing"),
        ({"verdict": "exception", "exception": 12}, "exception", "the number"),
        ({"verdict": "exception"}, "exception", "the number"),
        ({"verdict": "no-equivalent"}, "convention", "not-seen"),
        (
            {"verdict": "no-equivalent", "convention": "A Vehicle"},
            "convention",
            "not-seen",
        ),
        (
            {"verdict": "evidence-missing", "searched": ["visit"]},
            "unknown",
            "no recording shows",
        ),
        (
            {"verdict": "evidence-missing", "unknown": "the die"},
            "searched",
            "searches",
        ),
        (
            {"verdict": "evidence-missing", "unknown": "the die", "searched": []},
            "searched",
            "searches",
        ),
    ],
)
def test_a_verdict_without_what_it_needs_fails(
    root: Path, fields: Record, field: str, says: str
) -> None:
    record = copy.deepcopy(GOOD)
    record["interactions"][0] |= fields
    write(root, FILE, json.dumps(record))
    found = mechanics.problems(root, MECHANICS)
    start = f"{FILE}: interactions[0].{field} "
    assert any(line.startswith(start) and says in line for line in found), found


@pytest.mark.parametrize(
    "fields",
    [
        {"arena": [], "convention": "A Vehicle"},
        {"verdict": "exception", "exception": 3},
        {"verdict": "no-equivalent", "convention": "A die", "arena": []},
        {
            "verdict": "evidence-missing",
            "unknown": "the die",
            "searched": ["visit"],
            "arena": [],
        },
    ],
)
def test_a_verdict_with_what_it_needs_passes(root: Path, fields: Record) -> None:
    record = copy.deepcopy(GOOD)
    record["interactions"][0] |= fields
    write(root, FILE, json.dumps(record))
    assert mechanics.problems(root, MECHANICS) == []


def test_a_name_covered_twice_is_reported(root: Path) -> None:
    second = copy.deepcopy(GOOD) | {"name": "visit", "covers": ["visit"]}
    write(root, "data/client/mechanics/visit.json", json.dumps(second))
    found = mechanics.problems(root, MECHANICS)
    assert any("visit.json: covers 'visit'" in line for line in found), found


@pytest.mark.parametrize(
    ("listed", "message"),
    [
        ("", "write the record for 'reach'"),
        ("reach\nvisit\n", "remove the line"),
        ("reach\nshroud\n", "no card has"),
        ("reach\nreach\n", "must be sorted"),
    ],
)
def test_the_missing_list_follows_the_records(
    root: Path, listed: str, message: str
) -> None:
    write(root, mechanics.MISSING, listed)
    found = mechanics.problems(root, MECHANICS)
    assert any(message in line for line in found), found


def test_the_report_groups_missing_mechanics_by_day(root: Path) -> None:
    write(root, mechanics.MISSING, "reach\nshroud\n")
    days = (calendar.Day(1, date(2027, 1, 4), "Creatures", ("reach",), (), 1),)
    assert mechanics.report(root, days) == [
        "By level:",
        "  signature: 1 recorded",
        "  family: 0 recorded",
        "  quiet: 0 recorded",
        "  no record, so no level yet: 2",
        "By day, the mechanics without a record:",
        "  day 1 (1): reach",
        "  no day names these (1): shroud",
    ]
