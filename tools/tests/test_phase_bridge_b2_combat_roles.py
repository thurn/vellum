"""The combat role properties: blocking, and "attacking or blocking" read from the
ability's Oracle text."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.targets import target

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b2_combat_roles.json"

ATTACKING_OR_BLOCKING = (
    "Filter::All(&[Filter::Types(Types::CREATURE), "
    "Filter::AnyOf(&[Filter::Attacking, Filter::Blocking])])"
)


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def test_righteousness_targets_a_blocking_creature(
    phase: dict[str, card_store.Json],
) -> None:
    assert phase_draft.ability(phase["righteousness"]).expression() == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking])))"
        ".effect(&modify(target(), &[Modification::ModifyPt(7, 7)], Duration::EndOfTurn))"
    )


def test_divine_verdict_targets_an_attacking_or_blocking_creature(
    phase: dict[str, card_store.Json],
) -> None:
    assert phase_draft.ability(phase["divine_verdict"]).expression() == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        f"{ATTACKING_OR_BLOCKING})).effect(&destroy(target()))"
    )


def eiganjo_target(phase: dict[str, card_store.Json], description: str) -> str:
    ability = cast(dict[str, object], phase["eiganjo_seat_of_the_empire"])
    effect = cast(dict[str, object], ability["effect"])
    build = Build(description=description)
    return target(copy.deepcopy(effect["target"]), build).spec


def test_eiganjo_channel_target_says_attacking_or_blocking(
    phase: dict[str, card_store.Json],
) -> None:
    ability = cast(dict[str, object], phase["eiganjo_seat_of_the_empire"])
    description = cast(str, ability["description"])
    assert eiganjo_target(phase, description) == (
        f"TargetSpec::one(TargetKind::Permanent, {ATTACKING_OR_BLOCKING})"
    )


def test_attacking_and_blocking_without_or_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        eiganjo_target(
            phase,
            "It deals 4 damage to target attacking creature and blocking creature.",
        )
    assert raised.value.node_kind == "properties:Attacking+Blocking"


def test_a_lone_attacking_property_stays_unsupported() -> None:
    node = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": None,
        "properties": [{"type": "Attacking"}],
    }
    with pytest.raises(phase_draft.Unsupported) as raised:
        target(node, Build(description="Destroy target attacking creature."))
    assert raised.value.node_kind == "target_property:Attacking"


def test_unblocked_is_a_filter() -> None:
    node = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": None,
        "properties": [{"type": "Unblocked"}],
    }
    built = target(node, Build(description="Target unblocked creature gets +1/+1."))
    assert built.spec == (
        "TargetSpec::one(TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Unblocked]))"
    )
