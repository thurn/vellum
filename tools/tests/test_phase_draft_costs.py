"""Phase's activation costs and restrictions, read from real cards' Phase JSON."""

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import costs
from vellum_tools.phase_draft.node import Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-costs.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def build(key: str) -> phase_draft.Build:
    """A build reading the card's ability, with its Oracle text split into lines."""
    oracle = re.sub(r"\([^)]*\)", "", str(CARDS[key]["oracle"]))
    return phase_draft.Build(oracle_lines=oracle.splitlines())


def ability(key: str) -> dict[str, object]:
    return cast(dict[str, object], CARDS[key]["ability"])


def cost(key: str) -> str:
    return costs.cost(ability(key)["cost"], build(key))


def rejected(key: str) -> Unsupported:
    with pytest.raises(Unsupported) as raised:
        cost(key)
    return raised.value


def test_sacrifices_a_chosen_permanent() -> None:
    assert cost("sac_creature") == (
        "Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])"
    )
    assert cost("sac_artifact") == (
        "Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])"
    )
    assert cost("sac_subtype") == (
        "Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Saproling))])"
    )
    assert cost("sac_token") == (
        'Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::sacrifice(Filter::Token)])'
    )


def test_sacrifices_another_permanent() -> None:
    assert cost("sac_another") == (
        "Cost::of_parts(&[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))])"
    )


def test_sacrifice_rejects_words_phase_dropped() -> None:
    # "Sacrifice up to three permanents" is one permanent of any kind to Phase, and
    # "Sacrifice another colorless creature" has no type or colour.
    assert rejected("sac_up_to").node_kind == "cost_target@wording"
    assert rejected("sac_colorless").node_kind == "cost_target@wording"


def test_sacrifices_several_with_a_count() -> None:
    node = {
        "type": "Sacrifice",
        "count": 2,
        "target": {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [],
        },
    }
    two = phase_draft.Build(oracle_lines=["Sacrifice two creatures: Draw a card."])
    assert costs.cost_parts(node, two) == (
        "ManaCost::NONE",
        ["CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 2)"],
    )
    one = phase_draft.Build(oracle_lines=["Sacrifice a creature: Draw a card."])
    with pytest.raises(Unsupported):
        costs.cost_parts(node, one)


def test_discards_this_card_or_a_card() -> None:
    assert cost("discard_self") == 'Cost::of(mana("{1}{B}"), &[CostPart::DISCARD])'
    assert cost("discard_card") == (
        'Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::discard(Filter::Any)])'
    )


def test_discard_rejects_a_named_card_type() -> None:
    # Phase's filter is null for "Discard a land card" too.
    assert rejected("discard_land").node_kind == "Discard@wording"


def test_exiles_cards_from_a_zone() -> None:
    assert cost("exile_graveyard") == (
        'Cost::of(mana("{5}"), &[CostPart::exile(1, Zone::Graveyard, '
        "Filter::Types(Types::CREATURE))])"
    )
    assert cost("exile_two") == (
        'Cost::of(mana("{1}{G}"), &[CostPart::exile(2, Zone::Graveyard, Filter::Any)])'
    )
    assert cost("exile_hand") == (
        "Cost::of_parts(&[CostPart::exile(1, Zone::Hand, Filter::Any)])"
    )
    assert cost("exile_battlefield") == (
        'Cost::of(mana("{2}{B}"), &[CostPart::TAP, CostPart::exile(1, Zone::Battlefield, '
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))])"
    )


def test_exiles_itself() -> None:
    assert cost("exile_self") == (
        'Cost::of(mana("{1}{U}"), &[CostPart::This(CostAction::Exile)])'
    )


def test_exile_rejects_an_unsupported_count_or_zone() -> None:
    node = dict(cast(dict[str, object], ability("exile_graveyard")["cost"]))
    exile = cast(list[dict[str, object]], node["costs"])[1]
    with pytest.raises(Unsupported):
        costs.cost_parts({**exile, "count": 0}, build("exile_graveyard"))
    with pytest.raises(Unsupported):
        costs.cost_parts({**exile, "zone": "Library"}, build("exile_graveyard"))


def test_pays_life() -> None:
    assert cost("life") == "Cost::of_parts(&[CostPart::Life(4)])"
    with pytest.raises(Unsupported):
        costs.cost_parts({"type": "PayLife", "amount": {"type": "Ref"}}, build("life"))


def test_life_cost_node_pays_life_too() -> None:
    assert costs.cost_parts(
        {"type": "Life", "amount": {"type": "Fixed", "value": 2}}, build("life")
    ) == ("ManaCost::NONE", ["CostPart::Life(2)"])


def test_taps_untapped_creatures() -> None:
    assert cost("tap") == (
        "Cost::of_parts(&[CostPart::Chosen(CostAction::Tap, Chosen { zone: "
        "Zone::Battlefield, filter: Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]), other: false, measure: Measure::Count(5) })])"
    )
    uses: set[str] = set()
    state = build("tap")
    costs.cost(ability("tap")["cost"], state)
    uses |= state.uses
    assert uses == {"use vellum_card::cost::{Chosen, Measure};"}


def test_tap_rejects_any_number() -> None:
    assert rejected("tap_any").node_kind == "cost.count"


def test_returns_a_permanent_to_hand() -> None:
    assert cost("return") == (
        'Cost::of(mana("{2}"), &[CostPart::return_to_hand(Filter::All(&['
        "Filter::Types(Types::LAND), Filter::Whose(&Players::You)]))])"
    )


def test_return_rejects_this_permanent_read_as_any() -> None:
    # "Return this enchantment to its owner's hand" is a filter with no type to Phase.
    entry = cast(list[dict[str, object]], ability("return_self")["cost"]["costs"])  # type: ignore[index]
    with pytest.raises(Unsupported) as raised:
        costs.cost_parts(entry[2], build("return_self"))
    assert raised.value.node_kind == "cost_filter@wording"


def test_pays_energy() -> None:
    assert cost("energy") == (
        "Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 1)])"
    )
    assert costs.cost_parts(
        {"type": "Energy", "amount": {"type": "Fixed", "value": 2}}, build("energy")
    ) == ("ManaCost::NONE", ["CostPart::PayCounters(CounterKind::Energy, 2)"])


def test_energy_rejects_x() -> None:
    # Phase writes "Pay X {E}" as an amount of 0.
    assert rejected("return_self").node_kind == "cost.amount"


def test_loyalty_costs() -> None:
    assert cost("loyalty") == "Cost::loyalty(1)"
    assert cost("loyalty_negative") == "Cost::loyalty(-10)"


def test_loyalty_rejects_a_computed_amount() -> None:
    with pytest.raises(Unsupported):
        costs.cost_parts(
            {"type": "Loyalty", "amount": {"type": "Ref"}}, build("loyalty")
        )


def test_only_once_each_turn() -> None:
    restricted = ability("once")["activation_restrictions"]
    assert costs.restrictions(
        [r for r in restricted if r["type"] == "OnlyOnceEachTurn"],  # type: ignore[attr-defined,union-attr]
        "Ability::activated(Cost::TAP)",
    ) == ("Ability::activated(Cost::TAP).once_each_turn()")


def test_requires_a_condition() -> None:
    assert costs.restrictions(
        ability("requires")["activation_restrictions"],
        "Ability::activated(Cost::TAP)",
        build("requires"),
    ) == (
        "Ability::activated(Cost::TAP).only_if(&Condition::Compare("
        "Amount::Count(&graveyard_of(&you())), Comparison::AtLeast, Amount::Fixed(7)))"
    )


def test_requires_condition_rejects_a_null_condition() -> None:
    with pytest.raises(Unsupported) as raised:
        costs.restrictions(
            ability("requires_null")["activation_restrictions"],
            "Ability::activated(Cost::TAP)",
            build("requires_null"),
        )
    assert raised.value.node_kind == "activation_restrictions:RequiresCondition"


def test_rejects_an_unregistered_restriction() -> None:
    with pytest.raises(Unsupported) as raised:
        costs.restrictions([{"type": "MaxTimesEachTurn", "data": {"count": 2}}], "x")
    assert raised.value.node_kind == "restriction:MaxTimesEachTurn"


def test_sacrifices_one_of_two_types() -> None:
    assert cost("sac_either") == (
        'Cost::of(mana("{1}{R}"), &[CostPart::TAP, CostPart::sacrifice('
        "Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]))])"
    )


def test_sacrifices_another_of_two_types() -> None:
    assert cost("sac_another_either") == (
        "Cost::of_parts(&[CostPart::TAP, CostPart::sacrifice_another("
        "Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::ARTIFACT)]))])"
    )


def test_either_sacrifice_needs_its_oracle_words() -> None:
    # The Oracle text says "an artifact or land"; a swapped order is not what Phase read.
    CARDS["sac_either"]["oracle"] = str(CARDS["sac_either"]["oracle"]).replace(
        "an artifact or land", "a land or artifact"
    )
    try:
        assert rejected("sac_either").node_kind == "cost_target@wording"
    finally:
        CARDS.update(json.loads(FIXTURE.read_text()))


def test_either_sacrifice_of_colours_is_rejected() -> None:
    # "Sacrifice a black or artifact creature" is an `Or` of colour and type, not of types.
    assert rejected("sac_colors").node_kind == "cost_target.type_filters"


def test_exiles_itself_from_graveyard_carries_zone_to_ability() -> None:
    assert phase_draft.ability(
        ability("exile_self"), build("exile_self")
    ).expression() == (
        'Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::This(CostAction::Exile)]))'
        ".in_graveyard().effect(&draw(you(), 1))"
    )


def test_return_from_graveyard_carries_zone_to_ability() -> None:
    assert phase_draft.ability(
        ability("sanitarium_skeleton"), build("sanitarium_skeleton")
    ).expression() == (
        'Ability::activated(Cost::mana(mana("{2}{B}")))'
        ".in_graveyard().effect(&return_to_hand(this()))"
    )


def test_graveyard_zone_rejects_conflicting_trigger_or_cost() -> None:
    with pytest.raises(Unsupported) as raised:
        phase_draft.triggered(
            CARDS["aurora_eidolon"]["trigger"], build("aurora_eidolon")
        )
    assert raised.value.node_kind == "ability.zone@graveyard"

    tap_and_return = {
        **ability("sanitarium_skeleton"),
        "cost": {"type": "Tap"},
    }
    with pytest.raises(Unsupported) as raised_cost:
        phase_draft.ability(tap_and_return, build("sanitarium_skeleton"))
    assert raised_cost.value.node_kind == "ability.zone@graveyard"
