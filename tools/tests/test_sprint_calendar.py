"""`vellum_tools.sprint.calendar`: which day owns each provisional card."""

from __future__ import annotations

import json
from pathlib import Path

from vellum_tools import card_store, set_groups
from vellum_tools.sprint import calendar

PROVISIONAL = "// Provisional (ui): `just set debt` says what is left to settle.\n"


def record(name: str, keywords: list[str], text: str = "") -> card_store.Json:
    face = {"name": name, "type_line": "Creature", "oracle_text": text}
    return {
        "name": name,
        "first_set": "abc",
        "layout": "normal",
        "keywords": keywords,
        "faces": [face],
    }


RECORDS: list[card_store.Json] = [
    record("Common Rare", ["Haste", "Morph"]),
    record("Morph Two", ["Morph"]),
    record("Morph Three", ["Morph"]),
    record("Hasty One", ["Haste"]),
    record("Hasty Two", ["Haste"]),
    record("Hasty Three", ["Haste"]),
    record("Fighter", ["Fight"]),
    record("Destroyer", [], "Destroy target creature."),
    record("Vanilla", []),
    record("Settled", ["Morph"]),
]


def made_up(root: Path) -> tuple[Path, Path, Path]:
    """The card files, store and calendar of a made-up pool."""
    root.mkdir(exist_ok=True)
    store = root / "cards.jsonl"
    lines = [card_store.line("card", str(r["name"]), r) for r in RECORDS]
    card_store.write(store, lines)
    cards = root / "cards"
    folder = cards / "cards_1993" / "abc"
    folder.mkdir(parents=True)
    for r in RECORDS:
        line = "" if r["name"] == "Settled" else PROVISIONAL
        module = set_groups.card_module(str(r["name"]))
        (folder / f"{module}.rs").write_text(line, encoding="utf-8")
    days = [
        (1, ["morph"], ["haste"], 2),
        (2, ["fight"], ["destroy"], 2),
        (3, [], ["none"], 2),
    ]
    settings = root / "sprint.json"
    settings.write_text(
        json.dumps(
            {
                "start": "2027-01-03T22:00:00-08:00",
                "days": [
                    {
                        "day": number,
                        "family": "Made up",
                        "mechanics": mechanics,
                        "themes": themes,
                        "size": size,
                    }
                    for number, mechanics, themes, size in days
                ],
            }
        ),
        encoding="utf-8",
    )
    return cards, store, settings


def assign(root: Path, from_day: int = 1) -> dict[int, list[str]]:
    cards, store, settings = made_up(root)
    return calendar.assign(from_day, cards=cards, store=store, path=settings)


def every_card(assigned: dict[int, list[str]]) -> list[str]:
    return sorted(name for names in assigned.values() for name in names)


def test_each_provisional_card_is_on_one_day(tmp_path: Path) -> None:
    provisional = sorted(str(r["name"]) for r in RECORDS if r["name"] != "Settled")
    assert every_card(assign(tmp_path)) == provisional


def test_a_card_goes_with_its_rarest_mechanic(tmp_path: Path) -> None:
    # Haste is on four cards and morph on three.
    assert "Common Rare" in assign(tmp_path)[1]


def test_a_full_day_overflows_to_later_days_by_theme(tmp_path: Path) -> None:
    assigned = assign(tmp_path)
    assert assigned[1] == ["Common Rare", "Morph Three"]
    assert assigned[2] == ["Destroyer", "Fighter"]
    # The third morph card finds no room before the last day, which takes the rest.
    assert {"Morph Two", "Vanilla"} <= set(assigned[3])


def test_a_card_whose_day_is_past_moves_on(tmp_path: Path) -> None:
    assigned = assign(tmp_path, from_day=2)
    assert sorted(assigned) == [2, 3]
    assert "Common Rare" in every_card(assigned)


def test_two_runs_agree(tmp_path: Path) -> None:
    assert assign(tmp_path / "a") == assign(tmp_path / "b")


def test_the_calendar_of_the_plan_dates_its_days() -> None:
    days = calendar.days()
    assert [day.number for day in days] == list(range(1, 32))
    assert str(days[0].ends) == "2027-01-04"
    assert str(days[-1].ends) == "2027-02-03"
    mechanics = [m for day in days for m in day.mechanics]
    assert len(mechanics) == len(set(mechanics))
