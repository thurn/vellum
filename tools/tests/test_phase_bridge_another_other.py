"""Phase's `Another` property where it means "other than this object": `Objects::Other` in
conditions, counts and mass effects, and `TargetSpec::other()` on a permanent's target."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-another-other.json"
CARDS: dict[str, dict[str, list[dict[str, object]]]] = json.loads(FIXTURE.read_text())


def rejected(call: object) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        call()  # type: ignore[operator]
    return raised.value.node_kind


def test_static_condition_another_warrior() -> None:
    value = copy.deepcopy(CARDS["Ashenmoor Cohort"]["static_abilities"][0])
    assert phase_draft.statics.static(value, Build()).expression() == (
        "Ability::static_ability(&LayerSpec { affected: Objects::This, condition: "
        "Some(Condition::Compare(Amount::Count(&Objects::Other(&Objects::All { zone: "
        "Zone::Battlefield, filter: Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You), Filter::Colors(Colors::BLACK)]) })), "
        "Comparison::AtLeast, Amount::Fixed(1))), "
        "modifications: &[Modification::ModifyPt(1, 1)] })"
    )


def test_count_of_each_other_creature() -> None:
    value = copy.deepcopy(CARDS["Bravado"]["static_abilities"][0])
    other = (
        "Amount::Count(&Objects::Other(&permanents(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))))"
    )
    assert phase_draft.statics.static(value, Build()).expression() == (
        "Ability::static_ability(&LayerSpec { affected: Objects::AttachedTo, "
        f"condition: None, modifications: &[Modification::pt_by(&{other}, &{other}, "
        "PtSigns::Plus)] })"
    )


def test_mass_damage_to_each_other_creature() -> None:
    value = copy.deepcopy(CARDS["Chaos Maw"]["triggers"][0])
    assert phase_draft.triggered(value).expression() == (
        "when_enters(&Effect::DealDamage { to: Recipients::Permanents("
        "Objects::Other(&permanents(Filter::Types(Types::CREATURE)))), "
        "amount: Amount::Fixed(3) })"
    )


def test_another_target_of_a_permanent_with_alternatives() -> None:
    value = copy.deepcopy(CARDS["Mobile Garrison"]["triggers"][0])
    assert phase_draft.triggered(value).expression() == (
        "Ability::triggered(&Trigger::ATTACKS).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::AnyOf(&[Filter::All(&[Filter::Types("
        "Types::ARTIFACT), Filter::Whose(&Players::You)]), Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])])).other())"
        ".effect(&Effect::Untap(target()))"
    )


def test_destroy_all_other_with_a_dropped_exception_is_rejected() -> None:
    # Phase reads "all other permanents except for lands and tokens" without the exception.
    value = copy.deepcopy(CARDS["Elspeth Tirel"]["abilities"][2])
    assert (
        rejected(lambda: phase_draft.ability(value))
        == "effect:DestroyAll.target.properties"
    )


def test_another_on_a_spells_first_target_stays_rejected() -> None:
    value = copy.deepcopy(CARDS["Fall of the Hammer"]["abilities"][0])
    assert (
        rejected(lambda: phase_draft.ability(value))
        == "target_property:Another@first"
    )
