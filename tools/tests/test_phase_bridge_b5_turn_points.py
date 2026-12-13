"""When in a turn an ability may be activated: Phase's restrictions as `Condition::During`."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import registry
from vellum_tools.phase_draft.node import Node

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b5-turn-points.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def during(turn: str, point: str) -> str:
    return f"Condition::During {{ turn: {turn}, point: TurnPoint::{point} }}"


def restricted(expression: str, *restrictions: dict[str, object]) -> str:
    for value in restrictions:
        node = Node(value, "restriction")
        expression = registry.RESTRICTIONS.reader(node.take("type"))(node, expression)
        node.finish()
    return expression


def test_during_your_upkeep_limits_augur_il_vec_to_your_upkeep() -> None:
    drafted = phase_draft.ability(CARDS["Augur il-Vec"])
    assert drafted.builder == (
        "Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))"
        f".only_if(&{during('Some(Players::You)', 'Step(TurnStep::Upkeep)')})"
    )
    assert drafted.effects == ("gain_life(you(), 4)",)


def test_during_your_turn_before_attackers_is_one_condition_of_your_turn() -> None:
    for name in ("Alaborn Veteran", "Shu Farmer"):
        drafted = phase_draft.ability(CARDS[name])
        assert drafted.builder == (
            "Ability::activated(Cost::TAP).only_if(&"
            f"{during('Some(Players::You)', 'BeforeStep(TurnStep::DeclareAttackers)')})"
        ), name


def test_before_attackers_alone_is_of_anyones_turn() -> None:
    restrictions = CARDS["Alaborn Veteran"]["activation_restrictions"]
    assert isinstance(restrictions, list)
    before = restrictions[1]
    assert restricted("Ability::activated(Cost::TAP)", before) == (
        "Ability::activated(Cost::TAP).only_if(&"
        f"{during('None', 'BeforeStep(TurnStep::DeclareAttackers)')})"
    )
    # "During your turn" after it names whose turn in the same condition.
    assert restricted("Ability::activated(Cost::TAP)", before, restrictions[0]) == (
        "Ability::activated(Cost::TAP).only_if(&"
        f"{during('Some(Players::You)', 'BeforeStep(TurnStep::DeclareAttackers)')})"
    )


def test_during_combat_and_during_your_turn_alone() -> None:
    restrictions = CARDS["Heart Wolf"]["activation_restrictions"]
    assert isinstance(restrictions, list)
    assert restricted("Ability::activated(Cost::TAP)", *restrictions) == (
        "Ability::activated(Cost::TAP).only_if(&"
        f"{during('None', 'Phase(TurnPhase::Combat)')})"
    )
    your_turn = CARDS["Alaborn Veteran"]["activation_restrictions"]
    assert isinstance(your_turn, list)
    assert restricted("Ability::activated(Cost::TAP)", your_turn[0]) == (
        "Ability::activated(Cost::TAP).during_your_turn()"
    )


def test_two_points_in_the_turn_are_all_of_them() -> None:
    upkeep = CARDS["Augur il-Vec"]["activation_restrictions"]
    combat = CARDS["Heart Wolf"]["activation_restrictions"]
    assert isinstance(upkeep, list) and isinstance(combat, list)
    assert restricted("Ability::activated(Cost::TAP)", *upkeep, *combat) == (
        "Ability::activated(Cost::TAP).only_if(&Condition::All(&["
        f"{during('Some(Players::You)', 'Step(TurnStep::Upkeep)')}, "
        f"{during('None', 'Phase(TurnPhase::Combat)')}]))"
    )


def test_only_during_your_main_phase_is_part_of_the_trigger_event() -> None:
    constraint = CARDS["Dovin's Acuity"]["constraint"]
    reader = registry.CONSTRAINTS.reader("OnlyDuringYourMainPhase")
    node = Node(constraint, "constraint")
    node.take("type")
    assert reader(node, phase_draft.Build(), "Ability::triggered(&CAST)") == (
        "Ability::triggered(&CAST).triggers_while(&"
        f"{during('Some(Players::You)', 'Phase(TurnPhase::Main)')})"
    )


def test_a_restriction_outside_the_list_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(CARDS["Save Point"])
    assert raised.value.node_kind == "restriction:BeforeCombatDamage"
