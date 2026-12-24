"""Counts of attachments, party and land types, read from real Phase JSON."""

import copy
import json
from collections.abc import Iterator
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import amounts
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import PROPERTIES

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-attcounts.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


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


def find(card: str, kind: str) -> tuple[dict[str, object], phase_draft.Build]:
    """The card's first node of type `kind`, and a build of its ability."""
    for value, description in nodes(CARDS[card]):
        if value.get("type") == kind:
            built = phase_draft.Build(oracle_lines=[description], card_name=card)
            built.description = description
            return copy.deepcopy(value), built
    raise AssertionError(f"{card}: no {kind}")


def filtered(card: str, kind: str) -> str:
    """The `Filter` of the card's property of type `kind`."""
    value, built = find(card, kind)
    node = Node(value, "properties")
    node.take("type")
    result = PROPERTIES.reader(kind)(node, built)
    node.finish()
    return result


def quantity(card: str) -> str:
    value, built = find(card, "Ref")
    return amounts.amount(value, built)


def test_equipment_attached_to_the_source() -> None:
    assert filtered("Goblin Gaveleer", "AttachedTo") == (
        "Filter::AttachedTo(&Objects::This)"
    )


def test_attached_to_each_damaged_creature_is_refused() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        filtered("Baki's Curse", "AttachedTo")
    assert raised.value.node_kind == "target_property:AttachedTo@description"


def test_party_size() -> None:
    assert quantity("Allied Assault") == "Amount::Party(Players::You)"


def test_domain_of_your_lands_only() -> None:
    lands = (
        "permanents(Filter::All(&[Filter::Types(Types::LAND),"
        " Filter::Whose(&Players::You)]))"
    )
    assert quantity("Exotic Curse") == (
        f"Amount::Distinct(Quality::BasicLandType, &{lands})"
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        quantity("Allied Strategies")
    assert raised.value.node_kind == "qty:BasicLandTypeCount.controller"


def test_the_same_name_as_another_creature_but_no_shared_type() -> None:
    assert filtered("Pattern Matcher", "SharesQuality") == (
        "Filter::SameNameAs(&Objects::Other(&permanents(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))))"
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        filtered("Alpha Status", "SharesQuality")
    assert raised.value.node_kind == (
        "target_property:SharesQuality.quality:CreatureType"
    )
