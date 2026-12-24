"""Phase's `unless_pay`, read as `Effect::Unless`."""

import copy
import json
from pathlib import Path

from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-unless.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, raw: dict[str, object] | None = None) -> str:
    """The expression of the card's first trigger or ability."""
    raw = raw or CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(card, [card], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


def rejected(card: str, field: str) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field)
    return raised.value.node_kind


def test_a_life_payment() -> None:
    assert (
        draft("Carnophage", "triggers")
        == "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(&Effect::Tap(this()), you(), Cost::of_parts(&[CostPart::Life(1)])))"
    )


def test_a_discarded_card() -> None:
    assert (
        draft("Wrench Mind", "abilities")
        == "Ability::spell().target(&TargetSpec::player()).effect(&unless(&discard(target_player(), 2), target_player(), Cost::of_parts(&[CostPart::discard(Filter::Types(Types::ARTIFACT))])))"
    )


def test_a_sacrificed_permanent() -> None:
    assert (
        draft("Vulshok War Boar", "triggers")
        == "when_enters(&unless(&sacrifice(this()), you(), Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])))"
    )


def test_a_tapped_permanent() -> None:
    assert (
        draft("Command Bridge", "triggers")
        == "when_enters(&unless(&sacrifice(this()), you(), Cost::of_parts(&[CostPart::Chosen(CostAction::Tap, Chosen { zone: Zone::Battlefield, filter: Filter::Any, other: false, measure: Measure::Count(1) })])))"
    )


def test_a_target_player_pays() -> None:
    assert (
        draft("Demanding Dragon", "triggers")
        == "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::opponent()).effect(&unless(&deal_damage_to(target_player(), 5), target_player(), Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])))"
    )


def test_the_targets_controller_pays_mana() -> None:
    assert (
        draft("Rhystic Deluge", "abilities")
        == 'Ability::activated(Cost::mana(mana("{U}"))).target(&TargetSpec::creature()).effect(&unless_pays(&Effect::Tap(target()), its_controller(), mana("{1}")))'
    )


def test_mana_for_each_card() -> None:
    assert (
        draft("Circular Logic", "abilities")
        == "Ability::spell().target(&TargetSpec::spell()).effect(&unless(&counter(target()), its_controller(), Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any))))))"
    )


def test_mana_equal_to_power() -> None:
    assert (
        draft("Mausoleum Wanderer", "abilities")
        == "Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).target(&TargetSpec::one(TargetKind::Spell, Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]))).effect(&unless(&counter(target()), its_controller(), Cost::part(&CostPart::GenericFor(&Amount::Power(Objects::This)))))"
    )


def test_any_player_paying_is_rejected() -> None:
    assert rejected("Nakaya Shade", "abilities") == "unless_pay.payer:AllPlayers"


def test_a_cost_no_reader_knows_is_rejected() -> None:
    changed = copy.deepcopy(CARDS["Cosmic Larva"])
    trigger = cast(list[dict[str, dict[str, object]]], changed["triggers"])[0]
    trigger["unless_pay"]["cost"] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported) as raised:
        draft("Cosmic Larva", "triggers", changed)
    assert raised.value.node_kind == "unless_pay.cost:NoSuchKind"
