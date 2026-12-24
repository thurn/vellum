"""Counts of what happened this turn, read from the real Phase JSON of cards that ask."""

import copy
import json
from collections.abc import Iterator
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import amounts

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-tallies.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
ONE = "Comparison::AtLeast, Amount::Fixed(1))"


def nodes(
    value: object, description: str = ""
) -> Iterator[tuple[dict[str, object], str]]:
    """Every object of a card's entry, with the description of the ability it is in."""
    if isinstance(value, dict):
        said = value.get("description") or description
        yield value, str(said)
        for child in value.values():
            yield from nodes(child, str(said))
    elif isinstance(value, list):
        for child in value:
            yield from nodes(child, description)


def find(card: str, kind: str) -> tuple[dict[str, object], str]:
    """The card's first node of type `kind`, and its ability's description."""
    for value, description in nodes(CARDS[card]):
        if value.get("type") == kind:
            return copy.deepcopy(value), description.replace("this creature", "~")
    raise AssertionError(f"{card}: no {kind}")


def build(description: str) -> phase_draft.Build:
    built = phase_draft.Build(oracle_lines=[description])
    built.description = description
    return built


def condition(card: str) -> str:
    value, description = find(card, "QuantityComparison")
    return amounts.condition(value, build(description))


def quantity(card: str) -> str:
    value, description = find(card, "Ref")
    return amounts.amount(value, build(description))


def rejected(read: object, card: str) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        read(card)  # type: ignore[operator]
    return raised.value.node_kind


def tally(kind: str, players: str = "You") -> str:
    return f"Amount::Tally(Players::{players}, Tally::{kind}, Span::ThisTurn)"


def test_attacked_this_turn() -> None:
    assert condition("Shipwreck Looter") == (
        f"Condition::Compare({tally('AttackersDeclared')}, {ONE}"
    )


def test_spells_cast_this_turn() -> None:
    assert quantity("Aetherflux Reservoir") == tally("SpellsCast")


def test_a_spell_of_a_kind_was_cast() -> None:
    assert condition("H.E.R.B.I.E., Lovable Robot") == (
        "Condition::CastSpellThisTurn(Players::You,"
        " &Filter::Not(&Filter::Types(Types::CREATURE)))"
    )


def test_a_count_of_one_kind_of_spell_or_from_a_zone_is_refused() -> None:
    assert rejected(condition, "Lyse Hext") == "qty:SpellsCast.filter"
    assert rejected(condition, "Jem Lightfoote, Sky Explorer") == (
        "qty:SpellsCast.filter"
    )


def test_a_permanent_left() -> None:
    assert condition("Foot Mystic") == (
        f"Condition::Compare({tally('PermanentsLeft')}, {ONE}"
    )


def test_creatures_that_died_under_your_control_are_not_your_graveyards() -> None:
    assert quantity("Priest of the Crossing") == tally("CreaturesDied")
    assert rejected(quantity, "Fresh Meat") == (
        "qty:ZoneChangeCountThisTurn@description"
    )


def test_entries_of_a_type_and_of_a_filter() -> None:
    assert condition("Iron Man, Master of Machines") == (
        f"Condition::Compare({tally('ArtifactsEntered')}, {ONE}"
    )
    assert quantity("Gallant Pie-Wielder").startswith(
        "Amount::Tally(Players::You, Tally::EnteredMatching(&Filter::"
    )


def test_an_opponents_entries_are_the_most_of_any_one() -> None:
    most = f"Amount::Most(Players::EachOpponent, &{tally('CreaturesEntered')})"
    assert quantity("Lictor") == most


def test_another_creature_entering_is_refused() -> None:
    assert rejected(quantity, "Bellowing Elk") == (
        "qty:BattlefieldEntriesThisTurn.filter.Another"
    )
