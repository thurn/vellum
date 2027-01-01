"""`vellum_tools.sprint.calendar`: which day owns each provisional card."""

from __future__ import annotations

import json
from pathlib import Path

from vellum_tools import card_store, paths, set_groups
from vellum_tools.client import mechanics as client_mechanics
from vellum_tools.sprint import calendar, plan, spellings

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
                "batch": {"Deep": 25, "Standard": 50, "Plain": 100},
                "prices": {"Deep": 6, "Standard": 5, "Plain": 2.8},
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


def standard(name: str) -> str:
    return "Standard"


def assign(root: Path, from_day: int = 1) -> dict[int, list[str]]:
    cards, store, settings = made_up(root)
    return calendar.assign(
        from_day, level=standard, cards=cards, store=store, path=settings
    )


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
    assert {"Common Rare", "Morph Three"} <= set(assigned[1])
    assert {"Destroyer", "Fighter"} <= set(assigned[2])
    # The third morph card finds no room on its own day.
    assert "Morph Two" not in assigned[1]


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


def test_what_fits_no_day_is_spread_over_all_of_them(tmp_path: Path) -> None:
    # Nine cards, and room for six.
    assert [len(names) for names in assign(tmp_path).values()] == [3, 3, 3]


def plain_days(*sizes: int) -> tuple[calendar.Day, ...]:
    end = calendar.start().date()
    return tuple(
        calendar.Day(number, end, "Made up", (), ("none",), size)
        for number, size in enumerate(sizes, 1)
    )


def test_a_costly_day_gives_cards_to_the_cheapest_day_after_it() -> None:
    records = {f"Card {i:02}": record(f"Card {i:02}", []) for i in range(30)}
    # At $10 a card, fifteen cards of the first day cost $150.
    found = calendar.place(
        records, plain_days(15, 10, 10), lambda _: "Deep", {"Deep": 10.0}
    )
    assert [len(found.cards[n]) for n in (1, 2, 3)] == [14, 10, 6]
    dear = {name for name in records if name < "Card 15"}
    found = calendar.place(
        records,
        plain_days(15, 10, 10),
        lambda name: "Deep" if name in dear else "Plain",
        {"Deep": 10.0, "Plain": 1.0},
    )
    assert len(dear & set(found.cards[1])) < 15
    assert sum(len(names) for names in found.cards.values()) == 30


def test_a_filed_day_keeps_its_cards_after_they_lose_their_line(
    tmp_path: Path,
) -> None:
    cards, store, settings = made_up(tmp_path)
    # "Settled" has no line, and "Vanilla" has one: day 1 lists both.
    listed = ("Vanilla", "Settled")
    held = plan.Filed("EPIC", frozenset({1}), frozenset(listed), {1: listed})
    assigned = calendar.assign(
        level=standard,
        lists=held.lists,
        held=held.cards,
        cards=cards,
        store=store,
        path=settings,
    )
    assert assigned[1] == ["Settled", "Vanilla"]
    assert "Vanilla" not in assigned[2] + assigned[3]
    assert len(every_card(assigned)) == len(RECORDS)
    chosen = spellings.chosen(
        1, None, cards=cards, store=store, path=settings, filed=lambda: held
    )
    assert [name for name, _, _ in chosen] == ["Settled", "Vanilla"]


def test_the_days_left_share_the_cards_of_lost_days() -> None:
    records = calendar.provisional_cards()
    left = calendar.days()[2:]
    # Every card is Standard, so that no price moves one.
    found = calendar.place(records, left, standard, {"Standard": 0.1})
    assert every_card(found.cards) == sorted(records)
    assert max(len(names) for names in found.cards.values()) <= calendar.MOST_CARDS


def test_every_mechanic_without_a_record_has_one_owner() -> None:
    schedule = calendar.days()
    for name in client_mechanics.missing_names(paths.REPO):
        assert sum(name in day.mechanics for day in schedule) <= 1, name
        assert calendar.owner(name, schedule) >= 1, name
    assert [calendar.owner(m) for m in ("flying", "haste", "first strike")] == [
        11,
        14,
        2,
    ]
