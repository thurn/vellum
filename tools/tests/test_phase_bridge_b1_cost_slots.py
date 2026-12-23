"""Equip with a quality, kicker with a cost other than mana, and "the top N cards" of a
library: Phase's nodes as Vellum's equip abilities, kicker options and `ExileTop`."""

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import shapes
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1-cost-slots.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def build_of(name: str) -> Build:
    """The build of the card's face: its Oracle lines without reminder text."""
    card = CARDS[name]
    text = card["oracle_text"]
    cost = card["mana_cost"]
    assert isinstance(text, str) and isinstance(cost, dict)
    lines = [re.sub(r" \(.*\)$", "", line) for line in text.splitlines()]
    return Build(oracle_lines=lines, has_x="X" in cost["shards"])


def keywords(name: str) -> list[object]:
    found = CARDS[name]["keywords"]
    assert isinstance(found, list)
    return found


def equips(name: str) -> tuple[list[str], Build]:
    build = build_of(name)
    drafted = []
    for value in keywords(name):
        result = phase_draft.keywords.keyword(value, build)
        assert result is not None and not isinstance(result, str)
        drafted.append(result.expression())
    return drafted, build


def first_ability(name: str, build: Build) -> str:
    abilities = CARDS[name]["abilities"]
    assert isinstance(abilities, list)
    return phase_draft.ability(abilities[0], build).expression()


def test_equip_human_is_equip_quality_with_a_static_target() -> None:
    drafted, build = equips("Dúnedain Blade")
    assert drafted == [
        'Ability::equip_quality(&HUMAN_YOU_CONTROL, mana("{1}"))',
        'Ability::equip(mana("{3}"))',
    ]
    assert len(build.statics) == 1
    assert "Filter::Subtype(Subtype::Human)" in build.statics[0]
    assert "static HUMAN_YOU_CONTROL: [TargetSpec; 1]" in build.statics[0]


def test_equip_legendary_creature_is_the_legendary_quality() -> None:
    drafted, build = equips("Blackblade Reforged")
    assert drafted == [
        'Ability::equip_quality(&LEGENDARY_CREATURE, mana("{3}"))',
        'Ability::equip(mana("{7}"))',
    ]
    assert "Filter::Supertypes(Supertypes::LEGENDARY)" in build.statics[0]


def test_equip_drops_the_attach_abilities_phase_spells_out() -> None:
    _, build = equips("Dúnedain Blade")
    abilities = cast(list[dict[str, object]], CARDS["Dúnedain Blade"]["abilities"])
    assert all(
        any(drop("abilities", node) for drop in build.drops) for node in abilities
    )


def test_equip_of_another_quality_is_rejected() -> None:
    build = build_of("Dúnedain Blade")
    build.oracle_lines = ["Equip Human Soldier {1}", "Equip {3}"]
    with pytest.raises(Unsupported) as error:
        phase_draft.keywords.keyword(keywords("Dúnedain Blade")[0], build)
    assert error.value.node_kind == "Equip:quality"


def test_a_mana_kicker_is_a_casting_option() -> None:
    build = build_of("Urborg Emissary")
    assert phase_draft.keywords.keyword(keywords("Urborg Emissary")[0], build) is None
    assert build.casting == [
        'CastingOption::Kicker { cost: mana("{1}{U}"), min_x: 0, parts: &[] }'
    ]


def test_vicious_offering_is_kicked_by_a_sacrifice_and_pumps_that_creature() -> None:
    build = build_of("Vicious Offering")
    assert first_ability("Vicious Offering", build) == (
        "Ability::spell().target(&TargetSpec::creature())"
        ".effect(&if_else(Condition::Paid(CastingKind::Kicker), "
        "&modify(target(), &[Modification::ModifyPt(-5, -5)], Duration::EndOfTurn), "
        "&modify(target(), &[Modification::ModifyPt(-2, -2)], Duration::EndOfTurn)))"
    )
    assert build.casting == [
        "CastingOption::Kicker { cost: ManaCost::NONE, min_x: 0, parts: "
        "&[CostPart::sacrifice(Filter::Types(Types::CREATURE))] }"
    ]


def test_a_kicker_of_another_cost_is_rejected() -> None:
    build = build_of("Vicious Offering")
    build.oracle_lines[0] = "Kicker—Discard a card."
    with pytest.raises(Unsupported) as error:
        first_ability("Vicious Offering", build)
    assert error.value.node_kind == "Kicker:non-mana"


def test_primal_growth_is_rejected_on_its_search_not_its_kicker() -> None:
    build = build_of("Primal Growth")
    with pytest.raises(Unsupported) as error:
        first_ability("Primal Growth", build)
    assert not error.value.node_kind.startswith("Kicker")
    assert "AdditionalCostPaidInstead" not in error.value.node_kind


def test_exile_top_of_a_fixed_count() -> None:
    build = build_of("Act on Impulse")
    abilities = cast(list[dict[str, object]], CARDS["Act on Impulse"]["abilities"])
    effect = phase_draft.Node(abilities[0]["effect"], "effect")
    assert (
        phase_draft.effects.effect(effect, build, None)
        == "exile(top_of_library(&you(), 3))"
    )


def test_exile_top_of_an_announced_x() -> None:
    build = build_of("Commune with Lava")
    abilities = cast(list[dict[str, object]], CARDS["Commune with Lava"]["abilities"])
    effect = phase_draft.Node(abilities[0]["effect"], "effect")
    assert (
        phase_draft.effects.effect(effect, build, None)
        == "exile(top_of_library_amount(&you(), &Amount::X))"
    )


def test_memorial_vaults_x_defined_in_the_text_is_rejected() -> None:
    build = build_of("Memorial Vault")
    abilities = cast(list[dict[str, object]], CARDS["Memorial Vault"]["abilities"])
    build.description = str(abilities[0]["description"])
    effect = phase_draft.Node(abilities[0]["effect"], "effect")
    with pytest.raises(Unsupported) as error:
        phase_draft.effects.effect(effect, build, None)
    assert error.value.node_kind == "ExileTop.count:X-in-text"


def test_vicious_offering_alternative_rejects_unexpected_fields() -> None:
    build = build_of("Vicious Offering")
    abilities = cast(list[dict[str, object]], CARDS["Vicious Offering"]["abilities"])
    ability = json.loads(json.dumps(abilities[0]))
    ability["sub_ability"]["optional"] = True
    with pytest.raises(Unsupported):
        phase_draft.ability(ability, build)


def test_exile_top_rejects_non_x_variable_name() -> None:
    build = build_of("Commune with Lava")
    abilities = cast(list[dict[str, object]], CARDS["Commune with Lava"]["abilities"])
    effect = json.loads(json.dumps(abilities[0]["effect"]))
    effect["count"]["qty"]["name"] = "Y"
    with pytest.raises(Unsupported) as error:
        phase_draft.effects.effect(phase_draft.Node(effect, "effect"), build, None)
    assert error.value.node_kind == "ExileTop.count:Y"


def shaped(name: str, field: str, build: Build) -> object:
    """The card's first node of `field`, after `shapes.card` as the drafter reads it."""
    context = render_diff.context_of(name, [name], False)
    nodes = shapes.card(CARDS[name], build.oracle_lines, context)[field]
    assert isinstance(nodes, list)
    return cast(list[object], nodes)[0]


def trigger_of(name: str) -> str:
    build = build_of(name)
    drafted = phase_draft.triggers.abilities(shaped(name, "triggers", build), build)
    return drafted[0].expression()


def test_that_land_is_a_mountain_deals_the_other_damage_instead() -> None:
    assert trigger_of("Akoum Hellkite") == (
        "Ability::triggered(&TRIGGER_0).target(&TargetSpec::any_target())"
        ".effect(&if_else(Condition::Is(that_card(), "
        "Filter::Subtype(Subtype::Mountain)), &deal_damage_to_any_target(2), "
        "&deal_damage_to_any_target(1)))"
    )


def test_an_equipped_vampire_gets_two_counters_instead() -> None:
    assert trigger_of("Blade of the Bloodchief").endswith(
        ".effect(&if_else(Condition::Is(Objects::AttachedTo, "
        "Filter::Subtype(Subtype::Vampire)), "
        "&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 2), "
        "&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)))"
    )


def test_threshold_is_read_with_the_alternatives_own_sentence() -> None:
    build = build_of("Grizzly Fate")
    bear: dict[str, object] = {
        "name": "Bear Token",
        "faces": [
            {
                "name": "Bear Token",
                "type_line": "Token Creature — Bear",
                "oracle_text": "",
                "power": "2",
                "toughness": "2",
                "colors": ["G"],
            }
        ],
    }
    build.made_tokens = lambda: [bear]
    node = shaped("Grizzly Fate", "abilities", build)
    drafted = phase_draft.ability(node, build).expression()
    assert drafted == (
        "Ability::spell().effect(&if_else(Condition::Compare("
        "Amount::Count(&graveyard_of(&Players::You)), Comparison::AtLeast, "
        "Amount::Fixed(7)), &create_tokens(you(), &BEAR, 4), "
        "&create_tokens(you(), &BEAR, 2)))"
    )


def test_an_alternative_keeps_its_instructions_target() -> None:
    drafted = first_ability("Frost Bite", build_of("Frost Bite"))
    assert drafted.count("TargetSpec::") == 1
    assert drafted.endswith(
        "&Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Fixed(3) }, "
        "&Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Fixed(2) }))"
    )


def test_an_alternative_with_another_target_is_rejected() -> None:
    abilities = json.loads(json.dumps(CARDS["Frost Bite"]["abilities"]))
    abilities[0]["sub_ability"]["effect"]["target"] = {"type": "Any"}
    with pytest.raises(Unsupported) as error:
        phase_draft.ability(abilities[0], build_of("Frost Bite"))
    assert error.value.node_kind == "condition:ConditionInstead@target"


def test_instead_after_two_instructions_is_rejected() -> None:
    abilities = json.loads(json.dumps(CARDS["Frost Bite"]["abilities"]))
    first = json.loads(json.dumps(abilities[0]))
    first["sub_ability"] = {**abilities[0], "condition": None}
    with pytest.raises(Unsupported) as error:
        phase_draft.ability(first, build_of("Frost Bite"))
    assert error.value.node_kind == "condition:ConditionInstead@chain"


def link(effect: dict[str, object], **fields: object) -> dict[str, object]:
    """A Phase ability node with this effect, and `fields` in place of its empty ones."""
    return {
        "kind": "Spell",
        "effect": effect,
        "cost": None,
        "sub_ability": None,
        "duration": None,
        "description": None,
        "target_prompt": None,
        "sorcery_speed": False,
        "condition": None,
        "optional_targeting": False,
        "optional": False,
        "forward_result": False,
    } | fields


def draw_then_kicked_discard() -> dict[str, object]:
    """Probe's last sentence after a draw: "Draw three cards. If this spell was kicked,
    target player discards two cards." """
    discard = link(
        {
            "type": "Discard",
            "count": {"type": "Fixed", "value": 2},
            "target": {"type": "Player"},
        },
        condition={"type": "AdditionalCostPaid"},
    )
    return link(
        {
            "type": "Draw",
            "count": {"type": "Fixed", "value": 3},
            "target": {"type": "Controller"},
        },
        sub_ability=discard,
    )


def kicker_build() -> Build:
    return Build(
        casting=['CastingOption::Kicker { cost: mana("{1}{B}"), min_x: 0, parts: &[] }']
    )


def test_a_target_named_only_if_kicked_is_chosen_only_if_kicked() -> None:
    drafted = phase_draft.ability(draw_then_kicked_discard(), kicker_build())
    assert drafted.expression() == (
        "Ability::spell()"
        ".target(&TargetSpec::player().if_paid(CastingKind::Kicker))"
        ".effect(&sequence(&[draw(you(), 3), "
        "if_then(Condition::Paid(CastingKind::Kicker), &discard(target_player(), 2))]))"
    )


def test_a_triggered_ability_asks_for_its_target_whatever_was_paid() -> None:
    drafted = phase_draft.ability(
        draw_then_kicked_discard(),
        kicker_build(),
        trigger="Ability::triggered(&Trigger::ENTERS)",
    )
    assert "if_paid" not in drafted.expression()
