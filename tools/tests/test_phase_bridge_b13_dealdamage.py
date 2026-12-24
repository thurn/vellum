"""Damage that names its recipient through another instruction or through the trigger
(`bridge/b13_dealdamage.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-dealdamage.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities") -> Ability:
    """The card's first ability or trigger of `field`, as the drafter hands it over."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    nodes = entry[field]
    assert isinstance(nodes, list)
    node = nodes[0]
    assert isinstance(node, dict)
    build = Build(oracle_lines=lines, is_spell=field == "abilities")
    if field == "abilities":
        return ability(node, build)
    (drafted,) = triggers.abilities(node, build)
    return drafted


def rejection(card: str, field: str = "abilities") -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field)
    return raised.value.node_kind


def test_and_damage_to_you_after_damage_to_a_target() -> None:
    assert draft("Char").effects == (
        "deal_damage_to_any_target(4)",
        "deal_damage_to(you(), 2)",
    )


def test_damage_to_the_controller_of_the_target() -> None:
    assert draft("Chandra's Outrage").effects == (
        "Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Fixed(4) }",
        "deal_damage_to(controller_of(target()), 2)",
    )


def test_that_much_damage_to_you() -> None:
    assert draft("Firedrinker Satyr", "triggers").effects == (
        "Effect::DealDamage { to: Recipients::Players(you()), "
        "amount: Amount::Carried }",
    )


def test_damage_to_itself() -> None:
    assert draft("Psionic Entity").effects == (
        "deal_damage_to_any_target(2)",
        "Effect::DealDamage { to: Recipients::Permanents(this()), "
        "amount: Amount::Fixed(3) }",
    )


def test_the_event_target_is_the_damaged_creature() -> None:
    assert draft("Dripping Dead", "triggers").effects == (
        "destroy_without_regeneration(that_card())",
    )


def test_the_event_target_without_a_creature_recipient_is_rejected() -> None:
    assert rejection("Death Pits of Rath", "triggers") == "target:EventTarget@recipient"


def test_an_opponent_or_planeswalker_has_no_vocabulary() -> None:
    kind = "target:Or.filters@OpponentOrPlaneswalker"
    assert rejection("Scalding Tongs", "triggers") == kind


def test_a_condition_on_what_the_destroyed_target_was_is_rejected() -> None:
    assert rejection("Molten Rain") == "effect:DealDamage.target@WasThatKind"
