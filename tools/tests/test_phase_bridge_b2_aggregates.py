"""The greatest value and the number of distinct values among objects, read from Phase's
`Aggregate`, `BasicLandTypeCount` and `DistinctCardTypesInZone` quantities."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import amounts

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b2-aggregates.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
QUANTITIES = ("Aggregate", "BasicLandTypeCount", "DistinctCardTypesInZone")


def refs(value: object, description: str = "") -> list[tuple[dict[str, object], str]]:
    """Each `Ref` amount of these quantities in `value`, with the description of the
    ability it is in."""
    found: list[tuple[dict[str, object], str]] = []
    if isinstance(value, dict):
        description = str(value.get("description", description))
        qty = value.get("qty")
        if value.get("type") == "Ref" and isinstance(qty, dict):
            if qty.get("type") in QUANTITIES:
                found.append((value, description))
        for field in value.values():
            found += refs(field, description)
    elif isinstance(value, list):
        for field in value:
            found += refs(field, description)
    return found


def node(card: str) -> tuple[dict[str, object], str]:
    """The card's first amount this module reads, and its ability's description."""
    value, description = refs(CARDS[card])[0]
    return copy.deepcopy(value), description


def read(card: str, value: dict[str, object] | None = None) -> str:
    ref, description = node(card)
    return amounts.amount(value or ref, phase_draft.Build(description=description))


def rejected(card: str, value: dict[str, object] | None = None) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        read(card, value)
    return raised.value.node_kind


def test_greatest_power_among_creatures_you_control() -> None:
    assert read("Fungal Sprouting") == (
        "Amount::Greatest(Stat::Power, &permanents(Filter::All(&[Filter::Types("
        "Types::CREATURE), Filter::Whose(&Players::You)])))"
    )


def test_greatest_toughness() -> None:
    assert read("Abzan Monument").startswith("Amount::Greatest(Stat::Toughness, ")


def test_a_sum_of_powers_is_rejected() -> None:
    """Ghalta's cost reduction counts the total power, which Phase writes as a bare
    `Aggregate` in its `ReduceCost`; read as an amount, it is refused."""
    statics = CARDS["Ghalta, Primal Hunger"]["static_abilities"]
    total = statics[0]["mode"]["ReduceCost"]["dynamic_count"]  # type: ignore[index]
    ref = {"type": "Ref", "qty": copy.deepcopy(total)}
    assert rejected("Fungal Sprouting", ref) == "qty:Aggregate.function"


def test_domain_counts_basic_land_types_among_your_lands() -> None:
    assert read("Tribal Flames") == (
        "Amount::Distinct(Quality::BasicLandType, &permanents(Filter::All(&["
        "Filter::Types(Types::LAND), Filter::Whose(&Players::You)])))"
    )


def test_basic_land_types_with_other_wording_are_rejected() -> None:
    ref, _ = node("Tribal Flames")
    with pytest.raises(phase_draft.Unsupported) as raised:
        amounts.amount(
            ref,
            phase_draft.Build(
                description="where X is the number of basic land types among lands"
                " target player controls"
            ),
        )
    assert raised.value.node_kind == "qty:BasicLandTypeCount@description"


def test_card_types_among_cards_in_your_graveyard() -> None:
    assert read("Dragon's Rage Channeler") == (
        "Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You))"
    )


def test_card_types_in_another_zone_are_rejected() -> None:
    ref, _ = node("Dragon's Rage Channeler")
    ref["qty"]["zone"] = "Exile"  # type: ignore[index]
    assert rejected("Dragon's Rage Channeler", ref) == (
        "qty:DistinctCardTypesInZone.zone"
    )
