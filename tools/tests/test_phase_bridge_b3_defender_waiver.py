"""Defender waivers: Phase's `CanAttackWithDefender` static mode and `GenericEffect` form
as `Governed::AttackDespiteDefender` rule changes."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b3-defender-waiver.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def test_drowsing_tyrannodon_conditional_static() -> None:
    value = copy.deepcopy(CARDS["Drowsing Tyrannodon"])
    assert phase_draft.statics.static(value, Build()).expression() == (
        "Ability::rule_change(&attack_despite_defender(Objects::This))"
        ".only_if(&Condition::Compare("
        "Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "power_at_least(4)]) }), Comparison::AtLeast, Amount::Fixed(1)))"
    )


def test_wall_of_one_thousand_cuts_activated_waiver() -> None:
    value = copy.deepcopy(CARDS["Wall of One Thousand Cuts"])
    assert phase_draft.ability(value).expression() == (
        'Ability::activated(Cost::mana(mana("{W}"))).effect('
        "&Effect::ChangeRule { rule: &attack_despite_defender(Objects::This), "
        "duration: Duration::EndOfTurn })"
    )


def test_static_all_creatures_you_control() -> None:
    value = copy.deepcopy(CARDS["Drowsing Tyrannodon"])
    value["condition"] = None
    value["affected"] = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": "You",
        "properties": [],
    }
    assert phase_draft.statics.static(value, Build()).expression() == (
        "Ability::rule_change(&attack_despite_defender("
        "Objects::All { zone: Zone::Battlefield, filter: "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]) }))"
    )


def test_waiver_for_target_opponent_controls_is_rejected() -> None:
    value = copy.deepcopy(CARDS["Wall of One Thousand Cuts"])
    effect = value["effect"]
    assert isinstance(effect, dict)
    effect["target"] = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": "Opponent",
        "properties": [],
    }
    effect["static_abilities"][0]["affected"] = {"type": "ParentTarget"}
    with pytest.raises(phase_draft.Unsupported):
        phase_draft.ability(value)
