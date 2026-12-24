"""Every Phase tag a reader dispatches on is looked up in one registry of `phase_draft`."""

import json
from pathlib import Path

import pytest

from vellum_tools import draft, phase_draft
from vellum_tools.phase_draft import registry

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-registries.json"


def phase_fields(value: object, found: set[str]) -> set[str]:
    if isinstance(value, dict):
        for key, item in value.items():
            found.add(key)
            phase_fields(item, found)
    elif isinstance(value, list):
        for item in value:
            phase_fields(item, found)
    return found


def test_a_key_registered_twice_raises() -> None:
    effects = registry.Registry[registry.Reader]("effect")
    effects.register("Draw", lambda node, build: "draw(you(), 1)")
    with pytest.raises(registry.RegistryError, match="Draw"):
        effects.register("Draw", lambda node, build: "draw(you(), 2)")


def test_a_bridge_module_cannot_take_a_family_module_key() -> None:
    with pytest.raises(registry.RegistryError, match="Destroy"):
        registry.EFFECTS.register("Destroy", lambda node, build: "destroy(target())")


def test_a_missing_key_raises_unsupported_with_its_node_kind() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        registry.TRIGGERS.reader("NotAPhaseTrigger")
    assert raised.value.node_kind == "trigger:NotAPhaseTrigger"
    with pytest.raises(phase_draft.Unsupported) as raised:
        registry.EFFECTS.reader("Unimplemented")
    assert raised.value.node_kind == ""


def test_an_ability_field_needs_a_place_in_the_wrapper_order() -> None:
    fields = registry.AbilityFieldRegistry()
    with pytest.raises(registry.RegistryError, match="ABILITY_FIELD_ORDER"):
        fields.register("not_a_phase_field", lambda value, build, link: None)
    order = registry.ABILITY_FIELD_ORDER
    assert len(order) == len(set(order))
    assert set(registry.ABILITY_FIELDS) <= set(order)


def test_every_registry_is_filled_or_left_to_bridge_modules() -> None:
    import vellum_tools.phase_draft.bridge as bridge

    assert bridge.MODULES == tuple(sorted(bridge.MODULES))
    for name, listed in registry.ALL.items():
        assert len(listed) or listed.bridge_only, name


def test_every_registry_is_keyed_by_a_real_phase_field() -> None:
    fields = phase_fields(json.loads(FIXTURE.read_text()), set())
    for name, listed in registry.ALL.items():
        # The card's own fields key `CARD_FIELDS`.
        assert listed.field in fields or name == "CARD_FIELDS", name


def test_a_field_a_reader_does_not_accept_names_its_path() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.triggered(
            {
                "mode": "ChangesZone",
                "valid_card": {"type": "SelfRef"},
                "destination": "Battlefield",
                "optional": True,
                "description": "When this creature enters, draw a card.",
                "execute": {"kind": "Spell", "effect": {"type": "Draw"}},
            }
        )
    assert raised.value.node_kind == "trigger.optional"


def test_several_targets_use_targeting() -> None:
    ability = phase_draft.Ability(
        draft.SPELL,
        ("destroy(target())",),
        ("TargetSpec::creature()", "TargetSpec::player()"),
    )
    assert ability.expression() == (
        "Ability::spell().targeting(&[TargetSpec::creature(), TargetSpec::player()])"
        ".effect(&destroy(target()))"
    )


def test_the_definition_emits_each_part_the_build_collects() -> None:
    build = phase_draft.Build(
        casting=["CastingOption::FLASHBACK"],
        grants=["Ability::spell()"],
        creating=["&SERVO"],
        flags=["Keywords::FLYING"],
        delayed=["Ability::delayed()"],
        uses={"use crate::tokens::SERVO;"},
        statics=["static WARRIOR: CardDef = WARRIOR_TOKEN;"],
    )
    record: dict[str, object] = {
        "name": "Example",
        "layout": "normal",
        "faces": [{"name": "Example", "type_line": "Creature", "oracle_text": ""}],
    }
    assert draft.definition(record, [], [], build) == (
        "Printed::Example.keywords(Keywords::FLYING)"
        ".abilities(&[\n    Ability::delayed(),\n])"
        ".casting(&[CastingOption::FLASHBACK]).grants(&[Ability::spell()])"
        ".card().creating(&[&SERVO])"
    )
    assert draft.preamble(build) == (
        "use crate::tokens::SERVO;\nstatic WARRIOR: CardDef = WARRIOR_TOKEN;\n"
    )
