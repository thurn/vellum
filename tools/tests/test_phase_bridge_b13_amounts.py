"""Counts of players and values, read from the real Phase JSON of cards that ask."""

import copy
import json
from collections.abc import Iterator
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import amounts

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-amounts.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
YOUR_LIFE = "Amount::Life(Players::You)"


def nodes(value: object, said: str = "") -> Iterator[tuple[dict[str, object], str]]:
    """Every object of a card's entry, with the description of the ability it is in."""
    if isinstance(value, dict):
        said = str(value.get("description") or said)
        yield value, said
        for child in value.values():
            yield from nodes(child, said)
    elif isinstance(value, list):
        for child in value:
            yield from nodes(child, said)


def find(card: str, kind: str) -> tuple[dict[str, object], str]:
    """The card's first node of type `kind`, and its ability's description."""
    for value, description in nodes(CARDS[card]):
        if value.get("type") == kind:
            return copy.deepcopy(value), description
    raise AssertionError(f"{card}: no {kind}")


def build(description: str) -> phase_draft.Build:
    built = phase_draft.Build(oracle_lines=[description])
    built.description = description
    return built


def condition(card: str, kind: str = "QuantityComparison") -> str:
    value, description = find(card, kind)
    return amounts.condition(value, build(description))


def quantity(card: str) -> str:
    value, description = find(card, "Ref")
    return amounts.amount(value, build(description))


def rejected(card: str) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        quantity(card)
    return raised.value.node_kind


def test_an_opponent_controls_more_lands_than_you() -> None:
    lands = (
        "Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::LAND),"
        " Filter::Whose(&Players::You)])))"
    )
    assert condition("Land Tax") == (
        f"Condition::Compare(Amount::Most(Players::EachOpponent, &{lands}),"
        f" Comparison::MoreThan, {lands})"
    )


def test_how_many_opponents_control_more_lands_is_refused() -> None:
    assert rejected("Priest of the Blessed Graf") == (
        "qty:PlayerCount.filter:ControlsCount"
    )


def test_life_of_yours_and_of_the_lowest_opponent() -> None:
    assert condition("Divinity of Pride") == (
        f"Condition::Compare({YOUR_LIFE}, Comparison::AtLeast, Amount::Fixed(25))"
    )
    assert condition("Glorious Enforcer") == (
        f"Condition::Compare({YOUR_LIFE}, Comparison::MoreThan,"
        f" Amount::Fewest(Players::EachOpponent, &{YOUR_LIFE}))"
    )


def test_more_cards_than_each_opponent() -> None:
    hand = "Amount::Count(&hand_of(&Players::You))"
    assert condition("Secretkeeper") == (
        f"Condition::Compare({hand}, Comparison::MoreThan,"
        f" Amount::Most(Players::EachOpponent, &{hand}))"
    )


def test_an_opponent_with_poison_counters() -> None:
    poison = "Amount::PlayerCounters(Players::You, CounterKind::Poison)"
    assert condition("Incisor Glider") == (
        f"Condition::Compare(Amount::Most(Players::EachOpponent, &{poison}),"
        " Comparison::AtLeast, Amount::Fixed(3))"
    )


def test_how_many_opponents_were_dealt_damage() -> None:
    damaged = "Amount::Tally(Players::You, Tally::DealtDamage, Span::ThisTurn)"
    assert quantity("Furious Spinesplitter") == (
        "Amount::PlayersWho(Players::EachOpponent, &Condition::Compare("
        f"{damaged}, Comparison::AtLeast, Amount::Fixed(1)))"
    )


def test_different_powers_but_not_different_mana_values() -> None:
    value = quantity("Candlegrove Witch")
    assert value.startswith("Amount::Distinct(Quality::Power, &permanents(")
    assert rejected("Aven Heartstabber") == "qty:ObjectCountDistinct.qualities"
