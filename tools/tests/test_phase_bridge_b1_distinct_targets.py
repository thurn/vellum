"""Phase's `Another` target property on a spell's later target: `TargetSpec::distinct()`."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import targets
from vellum_tools.phase_draft.bridge import b1_distinct_targets

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b1-distinct-targets.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def spell(card: str) -> dict[str, object]:
    abilities = CARDS[card]["abilities"]
    assert isinstance(abilities, list)
    return abilities[0]


def rejected(value: object, build: phase_draft.Build | None = None) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(value, build)
    return raised.value.node_kind


def test_consume_strengths_second_creature_is_another_target() -> None:
    drafted = phase_draft.ability(spell("Consume Strength"))
    assert drafted.targets == (
        "TargetSpec::creature()",
        "TargetSpec::creature().distinct()",
    )
    assert drafted.expression() == (
        "Ability::spell()"
        ".targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])"
        ".effect(&sequence(&["
        "modify(target(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn), "
        "modify(nth_target(1), &[Modification::ModifyPt(-2, -2)], Duration::EndOfTurn)"
        "]))"
    )


def test_bond_of_passions_damage_goes_to_any_other_target() -> None:
    # Bond of Passion's first link, gaining control, has no reader yet: read its damage
    # link after the creature target it follows.
    link = spell("Bond of Passion")
    while isinstance(link, dict) and link["effect"]["type"] != "DealDamage":  # type: ignore[index]
        link = link["sub_ability"]  # type: ignore[assignment]
    assert isinstance(link, dict)
    build = phase_draft.Build(description=str(spell("Bond of Passion")["description"]))
    build.add_target("TargetSpec::creature()")
    expression = b1_distinct_targets.read_link(link["effect"], None, build)
    assert build.targets == [
        "TargetSpec::creature()",
        "TargetSpec::any_target().distinct()",
    ]
    assert expression == (
        "Effect::DealDamage { to: Recipients::target(SpecIx::new(1)), "
        "amount: Amount::Fixed(2) }"
    )
    assert "use vellum_card::SpecIx;" in build.uses


def test_bond_of_passion_stops_at_gaining_control_of_the_second_target() -> None:
    assert rejected(spell("Bond of Passion")) == "target:ParentTarget@SecondTarget"


def test_another_on_a_spells_first_target_is_rejected() -> None:
    # Phase drops Fall of the Hammer's "target creature you control", so its "another
    # target creature" is the only target it parsed.
    assert rejected(spell("Fall of the Hammer")) == "target_property:Another@first"


def test_another_on_a_permanents_later_target_is_rejected() -> None:
    # Phantom Blade's trigger: "attach it to up to one target creature you control. Destroy
    # up to one other target creature." Its "other" may mean "not this Equipment", which the
    # reader can't tell without the card's types.
    triggers = CARDS["Phantom Blade"]["triggers"]
    assert isinstance(triggers, list)
    execute = triggers[0]["execute"]
    later = execute["sub_ability"]["effect"]["target"]
    build = phase_draft.Build(description=str(triggers[0]["description"]))
    build.add_target("TargetSpec::up_to_one(TargetKind::Permanent, Filter::Any)")
    with pytest.raises(phase_draft.Unsupported) as raised:
        targets.target(later, build)
    assert raised.value.node_kind == "target_property:Another@multi-target-permanent"


def test_another_on_an_activated_abilitys_sub_ability_is_rejected() -> None:
    # An activated ability's sub_ability carries kind "Spell" in Phase, so the fold must
    # not treat a cost-colon description as a spell.
    ability = {
        **spell("Consume Strength"),
        "kind": "Activated",
        "cost": {"type": "Tap"},
        "description": (
            "{T}: Target creature gets +2/+2 until end of turn. "
            "Another target creature gets -2/-2 until end of turn."
        ),
    }
    assert rejected(ability) == "target_property:Another@multi-target-permanent"
