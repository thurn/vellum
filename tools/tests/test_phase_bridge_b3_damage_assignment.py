"""Combat damage by toughness, none, or as though unblocked: Phase's
`AssignDamageFromToughness`, `AssignDamageAsThoughUnblocked` and `AssignNoCombatDamage` as
`Governed::AssignsCombatDamage` rule changes."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b3-damage-assignment.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(name: str, **changes: object) -> str:
    value = copy.deepcopy(CARDS[name])
    value.update(changes)
    return phase_draft.statics.static(value, Build()).expression()


def no_damage(**changes: object) -> str:
    """The effect of Ophidian's "If you do, this creature assigns no combat damage this
    turn.", with `changes` to its one static ability."""
    trigger = copy.deepcopy(CARDS["Ophidian"])
    body = trigger["execute"]["sub_ability"]["effect"]  # type: ignore[index]
    body["static_abilities"][0].update(changes)
    return phase_draft.effects.effect(Node(body, "effect"), Build(), body["duration"])


def test_doran_makes_each_creature_assign_its_toughness() -> None:
    assert static("Doran, the Siege Tower") == (
        "Ability::rule_change(&assigns_combat_damage(Objects::All { zone: "
        "Zone::Battlefield, filter: Filter::Types(Types::CREATURE) }, "
        "Assigns::Toughness))"
    )


def test_brontodon_makes_your_creatures_assign_their_toughness() -> None:
    assert static("Belligerent Brontodon") == (
        "Ability::rule_change(&assigns_combat_damage(Objects::All { zone: "
        "Zone::Battlefield, filter: Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]) }, Assigns::Toughness))"
    )


def test_toughness_assignment_for_a_target_creature_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static(
            "Doran, the Siege Tower",
            affected={"type": "Targeted", "filter": None},
        )
    assert error.value.node_kind == "AssignDamageFromToughness:affected"


def test_toughness_assignment_with_other_words_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        static(
            "Doran, the Siege Tower",
            description="Each creature with defender assigns combat damage equal to "
            "its toughness rather than its power.",
        )
    assert error.value.node_kind == "AssignDamageFromToughness:description"


def test_rhox_may_assign_as_though_unblocked() -> None:
    assert static("Rhox") == (
        "Ability::rule_change(&assigns_combat_damage(Objects::This, "
        "Assigns::AsThoughUnblocked))"
    )


def test_as_though_unblocked_for_other_creatures_is_rejected() -> None:
    doran = CARDS["Doran, the Siege Tower"]
    with pytest.raises(phase_draft.Unsupported) as error:
        static("Rhox", affected=copy.deepcopy(doran["affected"]))
    assert error.value.node_kind == "AssignDamageAsThoughUnblocked:affected"


def test_ophidian_assigns_no_combat_damage_this_turn() -> None:
    assert no_damage() == (
        "change_rule(&assigns_combat_damage(Objects::This, Assigns::Nothing), "
        "Duration::EndOfTurn)"
    )


def test_no_damage_for_other_creatures_is_rejected() -> None:
    doran = CARDS["Doran, the Siege Tower"]
    with pytest.raises(phase_draft.Unsupported) as error:
        no_damage(affected=copy.deepcopy(doran["affected"]))
    assert error.value.node_kind == "AssignNoCombatDamage:affected"


def test_no_damage_with_mismatched_effect_duration_is_rejected() -> None:
    trigger = copy.deepcopy(CARDS["Ophidian"])
    body = trigger["execute"]["sub_ability"]["effect"]  # type: ignore[index]
    body["duration"] = "Permanent"
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.effects.effect(Node(body, "effect"), Build(), "UntilEndOfTurn")
    assert error.value.node_kind == "AssignNoCombatDamage:duration"
