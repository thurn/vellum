"""Amounts and conditions of the Phase translator, from real cards' Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft, render_diff
from vellum_tools.phase_draft import amounts, shapes, targets

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-amounts.json"


def card(name: str) -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text())[name])


def section(name: str, field: str) -> object:
    return cast(list[object], card(name)[field])[0]


def build(name: str, *, spell: bool = True) -> phase_draft.Build:
    cost = card(name)["mana_cost"]
    shards = cast(list[object], cost["shards"])
    return phase_draft.Build(has_x="X" in shards, is_spell=spell)


def spell(name: str) -> str:
    return phase_draft.ability(section(name, "abilities"), build(name)).expression()


def trigger(name: str) -> str:
    return phase_draft.triggered(section(name, "triggers"), build(name)).expression()


def test_x_of_a_spell_whose_cost_has_x() -> None:
    assert spell("blaze") == (
        "Ability::spell().target(&TargetSpec::any_target()).effect("
        "&Effect::DealDamage { to: Recipients::target(SpecIx::new(0)), amount: Amount::X })"
    )


def test_x_is_refused_when_the_cost_has_no_x() -> None:
    plain = phase_draft.Build(is_spell=True)
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(section("blaze", "abilities"), plain)
    assert error.value.node_kind == "qty:Variable"


def test_a_variable_that_is_not_x_is_refused() -> None:
    named = cast(
        dict[str, object], json.loads(json.dumps(section("blaze", "abilities")))
    )
    effect = cast(dict[str, object], named["effect"])
    effect["amount"] = {
        "type": "Ref",
        "qty": {"type": "Variable", "name": "their power"},
    }
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(named, build("blaze"))
    assert error.value.node_kind == "qty:Variable"


def test_counts_the_objects_that_match_a_filter() -> None:
    assert trigger("anathemancer") == (
        "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::player()).effect("
        "&Effect::DealDamage { to: Recipients::Players(target_player()), amount: "
        "Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::LAND), "
        "Filter::Whose(&Players::You), Filter::Not(&Filter::Supertypes(Supertypes::BASIC))]))) })"
    )


def test_that_many_after_an_instruction_that_reports_a_count() -> None:
    assert spell("brightflame").endswith(
        "Effect::GainLife { player: you(), amount: Amount::ThatMany }]))"
    )


def test_a_trigger_event_amount_with_no_earlier_instruction_is_carried() -> None:
    assert trigger("ageless_entity") == (
        "Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::AddCounters { "
        "objects: this(), kind: CounterKind::PlusOne, count: Amount::Carried })"
    )


def test_an_event_amount_outside_such_a_trigger_is_refused() -> None:
    effect = cast(
        dict[str, object], json.loads(json.dumps(section("blaze", "abilities")))
    )
    effect["effect"] = {
        "type": "Draw",
        "count": {"type": "Ref", "qty": {"type": "EventContextAmount"}},
    }
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(effect, build("blaze"))
    assert error.value.node_kind == "qty:EventContextAmount"


def test_the_stat_of_a_sacrificed_object_is_read_from_the_cost() -> None:
    ability = phase_draft.ability(
        section("cinder_shade", "abilities"), build("cinder_shade")
    )
    expression = ability.expression()
    assert ".target(&TargetSpec::creature())" in expression
    assert expression.endswith(
        "Recipients::Permanents(target()), "
        "amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)) })"
    )


def test_the_stat_of_a_triggering_object() -> None:
    assert trigger("boulderbranch_golem") == (
        "when_enters(&Effect::GainLife { player: you(), amount: "
        "Amount::Power(Objects::TriggeredOn) })"
    )


def test_a_stat_amount_requires_the_objects_named_in_the_spell() -> None:
    assert spell("crumble").endswith(
        "amount: Amount::ManaValue(Objects::Target(SpecIx::new(0))) }]))"
    )

    # Phase kept only one of the two creature targets named in Aggressive Instinct.
    with pytest.raises(phase_draft.Unsupported) as error:
        spell("aggressive_instinct")
    assert error.value.node_kind == "ability.target@count"


def test_the_size_of_your_hand() -> None:
    assert spell("dangerous_wager").startswith(
        "Ability::spell().effect(&sequence(&[Effect::Discard { player: you(), "
        "count: Amount::Count(&hand_of(&Players::You)) }"
    )


def test_a_tracked_set_after_a_mill_is_refused() -> None:
    with pytest.raises(phase_draft.Unsupported) as error:
        phase_draft.ability(section("dune_chanter", "abilities"), build("dune_chanter"))
    assert error.value.node_kind == "qty:TrackedSetSize"


def test_if_you_do_follows_the_instruction_before() -> None:
    assert spell("flush_out") == (
        "Ability::spell().effect(&sequence(&[discard(you(), 1), "
        "if_then(Condition::Did, &draw(you(), 2))]))"
    )


def test_when_you_do_is_a_reflexive_ability_with_its_own_targets() -> None:
    made = phase_draft.Build()
    ability = phase_draft.triggered(
        section("auron_venerated_guardian", "triggers"), made
    )
    assert ability.expression() == (
        "whenever_attacks(&sequence(&[add_counters(this(), CounterKind::PlusOne, 1), "
        "reflexive(Condition::Did, 1)]))"
    )
    assert made.following == [
        "Ability::triggered(&Trigger::REFLEXIVE).target(&TargetSpec::creature())"
        ".effect(&exile_until_this_leaves(target()))"
    ]


def shaped(name: str, field: str, index: int = 0) -> dict[str, object]:
    """The node as drafting reads it, after `shapes`."""
    entry = card(name)
    text = str(entry["oracle_text"])
    context = render_diff.Context((str(entry["name"]),))
    read = shapes.card(cast(dict[str, object], entry), text.splitlines(), context)
    return cast(list[dict[str, object]], read[field])[index]


def drafted_ability(node: object) -> str:
    return phase_draft.ability(node, phase_draft.Build()).expression()


def drafted_trigger(node: object) -> str:
    return phase_draft.triggered(node, phase_draft.Build()).expression()


def changed(node: dict[str, object], old: str, new: str) -> object:
    text = json.dumps(node)
    assert old in text
    return json.loads(text.replace(old, new))


def refusal(node: object, *, triggered: bool = False) -> str:
    with pytest.raises(phase_draft.Unsupported) as error:
        (drafted_trigger if triggered else drafted_ability)(node)
    return error.value.node_kind


def test_a_clamp_at_zero_is_removed_from_any_quantity() -> None:
    node = shaped("armored_armadillo", "abilities")
    assert drafted_ability(node) == (
        'Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&modify(this(), '
        "&[Modification::plus_pt_by(&Amount::Toughness(Objects::This), "
        "&Amount::Fixed(0))], Duration::EndOfTurn))"
    )


def test_a_clamp_at_another_minimum_is_refused() -> None:
    raw = cast(dict[str, object], section("armored_armadillo", "abilities"))
    other = changed(raw, '"minimum": 0', '"minimum": 1')
    context = render_diff.Context(("Armored Armadillo",))
    read = shapes.card({"abilities": [other]}, [], context)
    assert refusal(cast(list[object], read["abilities"])[0]) == "qty:ClampMin"


def test_the_source_scope_is_this_permanent_after_it_is_sacrificed() -> None:
    assert drafted_ability(shaped("aerie_ouphes", "abilities")).endswith(
        "Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Power(Objects::This) })"
    )


def test_a_dead_creatures_own_power() -> None:
    assert drafted_trigger(shaped("bottle_golems", "triggers")) == (
        "Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife { player: you(), "
        "amount: Amount::Power(Objects::This) })"
    )


def test_the_demonstrative_scope_is_the_triggers_object() -> None:
    node = shaped("rakdos_joins_up", "triggers", 1)
    assert drafted_trigger(node).endswith(
        "amount: Amount::Power(Objects::TriggeredOn) })"
    )


def test_a_demonstrative_that_could_be_a_target_is_refused() -> None:
    node = changed(
        shaped("rakdos_joins_up", "triggers", 1),
        '"type_filters": [], "controller": "Opponent"',
        '"type_filters": ["Creature"], "controller": "Opponent"',
    )
    assert refusal(node, triggered=True) == "qty:Power.scope"


def test_a_target_deals_its_power_back() -> None:
    assert drafted_ability(shaped("karplusan_yeti", "abilities")) == (
        "Ability::activated(Cost::TAP).target(&TargetSpec::creature()).effect("
        "&sequence(&[Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Power(Objects::This) }, damage_from(target(), "
        "&Recipients::Permanents(this()), Amount::Power(target()))]))"
    )


def test_a_bite_back_at_a_target_that_is_not_any_creature_is_refused() -> None:
    node = changed(
        shaped("karplusan_yeti", "abilities"),
        '"controller": null',
        '"controller": "Opponent"',
    )
    assert refusal(node) == "effect:DealDamage.damage_source@back"


@pytest.mark.parametrize("name", ["dreamstealer", "needle_specter"])
def test_a_previous_amount_of_a_combat_damage_trigger_is_carried(name: str) -> None:
    assert drafted_trigger(section(name, "triggers")) == (
        "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect("
        "&Effect::Discard { player: that_player(), count: Amount::Carried })"
    )


def test_a_previous_amount_with_nothing_to_report_it_is_refused() -> None:
    effect = cast(
        dict[str, object], json.loads(json.dumps(section("blaze", "abilities")))
    )
    effect["effect"] = {
        "type": "Draw",
        "count": {"type": "Ref", "qty": {"type": "PreviousEffectAmount"}},
    }
    assert refusal(effect) == "qty:PreviousEffectAmount"


def test_a_count_of_cards_in_a_graveyard_is_not_a_count_of_permanents() -> None:
    creature = "Filter::Types(Types::CREATURE)"
    yours = "Filter::Whose(&Players::You)"
    buried = "Filter::InZone(Zone::Graveyard)"
    assert amounts.objects_of(f"Filter::All(&[{creature}, {yours}, {buried}])") == (
        f"cards_in(Zone::Graveyard, &Players::You, {creature})"
    )
    assert amounts.objects_of(f"Filter::All(&[{creature}, {buried}])") == (
        f"Objects::All {{ zone: Zone::Graveyard, filter: {creature} }}"
    )
    assert amounts.objects_of(creature) == f"permanents({creature})"


def test_alternatives_that_differ_in_type_alone_say_the_rest_once() -> None:
    hurt = "Filter::DealtDamageThisTurn"
    creature = "Filter::Types(Types::CREATURE)"
    walker = "Filter::Types(Types::PLANESWALKER)"
    assert targets.any_of([[creature, hurt], [walker, hurt]]) == (
        f"Filter::All(&[Filter::AnyOf(&[{creature}, {walker}]), {hurt}])"
    )
    assert targets.any_of([[creature, hurt], [walker]]).startswith("Filter::AnyOf(")
