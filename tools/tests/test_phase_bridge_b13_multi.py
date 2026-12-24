"""Phase's `multi_target`: an instance of "target" that takes any number of targets but one."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-multi.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
ETB = "Ability::triggered(&Trigger::ENTERS)"


def ability(card: str) -> object:
    """The card's one spell ability, or the effect of its one trigger."""
    entry = cast(dict[str, list[dict[str, object]]], shapes.convert(CARDS[card], ""))
    if entry.get("abilities"):
        return entry["abilities"][0]
    return entry["triggers"][0]["execute"]


def drafted(card: str, trigger: str = "", has_x: bool = False) -> str:
    build = phase_draft.Build(has_x=has_x)
    return phase_draft.ability(ability(card), build, trigger).expression()


def rejected(card: str, trigger: str = "") -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card, trigger)
    return raised.value.node_kind


def test_up_to_three_targets_of_a_spell() -> None:
    assert drafted("Early Frost") == (
        "Ability::spell()"
        ".target(&TargetSpec::up_to(3, TargetKind::Permanent, "
        "Filter::Types(Types::LAND)))"
        ".effect(&Effect::Tap(target()))"
    )


def test_exactly_two_targets_of_a_trigger() -> None:
    assert drafted("Sea Drake", ETB) == (
        f"{ETB}.target(&TargetSpec::exactly(2, TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)])))"
        ".effect(&return_to_hand(target()))"
    )


def test_x_targets_of_a_spell_whose_cost_has_x() -> None:
    assert drafted("Glimpse the Sun God", has_x=True) == (
        "Ability::spell()"
        ".target(&TargetSpec::exactly_x(TargetKind::Permanent, "
        "Filter::Types(Types::CREATURE)))"
        ".effect(&sequence(&[Effect::Tap(target()), scry(you(), 1)]))"
    )
    assert rejected("Glimpse the Sun God") == "ability.multi_target@x-source"


def test_counted_cards_leaving_a_graveyard_are_exiled() -> None:
    assert drafted("Ambush Wolf", ETB) == (
        f"{ETB}.target(&TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Any))"
        ".effect(&exile(target()))"
    )


def test_cards_returned_from_your_graveyard() -> None:
    assert drafted("March of the Returned") == (
        "Ability::spell()"
        ".target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, "
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)])))"
        ".effect(&return_to_hand(target()))"
    )


def test_one_target_for_each_opponent_is_rejected() -> None:
    assert rejected("Bilbo's Burglaring") == "ability.multi_target@range"


def test_one_or_more_targets_is_rejected() -> None:
    assert rejected("Dwarven Song") == "ability.multi_target@range-open"
