"""Counters removed, moved and multiplied (`bridge/b14_counters.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-counters.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, list_name: str, index: int = 0) -> str:
    """The ability drafted from one of the card's ability lists, after the drafter's
    normalization."""
    entry = copy.deepcopy(CARDS[card])
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry[list_name])[index]
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    build.card_type = entry.get("card_type")
    if list_name == "triggers":
        [drafted] = abilities(raw, build)
        return drafted.expression()
    return ability(raw, build).expression()


def test_a_counter_is_removed_from_a_creature_the_payer_chooses() -> None:
    assert (
        "CostPart::remove_counter_from(CounterKind::PlusOne, "
        "Filter::Types(Types::CREATURE))"
    ) in read("bolrac-clan crusher", "abilities")


def test_a_counter_of_any_kind_is_removed_from_a_chosen_creature() -> None:
    assert (
        "CostPart::Chosen(CostAction::RemoveCounter(None), Chosen { "
        "zone: Zone::Battlefield, filter: Filter::Types(Types::CREATURE), "
        "other: false, measure: Measure::Count(1) })"
    ) in read("fain, the broker", "abilities", 1)


def test_counters_come_from_among_creatures() -> None:
    assert (
        "CostPart::remove_any_counters_among(3, Filter::Types(Types::CREATURE))"
    ) in read("lieutenant commander data", "abilities")


def test_counters_are_removed_as_the_permanent_is_sacrificed() -> None:
    assert (
        "CostPart::remove_n(CounterKind::Quest, 3), CostPart::SACRIFICE"
    ) in read("khalni heart expedition", "abilities")


def test_a_counter_of_the_cards_kind_is_removed_as_it_resolves() -> None:
    assert "remove_counters(this(), CounterKind::PlusOne, 1)" in read(
        "clockwork hydra", "triggers"
    )


def test_up_to_five_counters_of_any_kind_are_removed() -> None:
    assert "remove_up_to_counters(target(), None, 5)" in read(
        "render inert", "abilities"
    )


def test_a_counter_moves_between_two_targets() -> None:
    drafted = read("daghatar the adamant", "abilities")
    assert "move_counter(CounterKind::PlusOne, target(), nth_target(1))" in drafted


def test_the_counters_a_creature_had_are_put_on_another() -> None:
    drafted = read("iron apprentice", "triggers")
    assert (
        "only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))" in drafted
    )
    assert "put_counters_of(Objects::TriggeredOn, target())" in drafted


def test_a_creature_had_a_counter_of_one_kind() -> None:
    assert (
        "Condition::Is(Objects::TriggeredOn, with_counter(CounterKind::PlusOne))"
    ) in read("grakmaw, skyclave ravager", "triggers")


def test_counters_are_doubled_on_each_creature() -> None:
    drafted = read("bristly bill, spine sower", "abilities")
    assert "double_counters(permanents(" in drafted


def test_counters_are_doubled_on_the_creature_already_named() -> None:
    assert "double_counters(target(), CounterKind::PlusOne)" in read(
        "growth curve", "abilities"
    )


def test_a_filter_names_a_counter_kind() -> None:
    assert "with_counter(CounterKind::Bounty)" in read(
        "bounty hunter", "abilities", 1
    )


def test_an_unknown_counter_cost_count_is_refused() -> None:
    raw = cast(Json, CARDS["hexavus"])
    assert raw
    entry = copy.deepcopy(raw)
    costs = cast(Json, cast(list[Json], entry["abilities"])[0]["cost"])
    removal = next(
        part
        for part in cast(list[Json], costs["costs"])
        if part["type"] == "RemoveCounter"
    )
    removal["selection"] = "NoSuchKind"
    build = Build(oracle_lines=str(entry["oracle_text"]).splitlines())
    with pytest.raises(Unsupported) as raised:
        ability(cast(list[Json], entry["abilities"])[0], build)
    assert raised.value.node_kind == "cost.selection"
