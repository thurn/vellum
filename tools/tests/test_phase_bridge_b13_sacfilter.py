"""What a cost or an instruction may take (`bridge/b13_sacfilter.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, compose, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-sacfilter.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def node(card: str, field: str, index: int) -> tuple[Json, Build]:
    """One ability or trigger of the card after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    return cast(list[Json], entry[field])[index], Build(oracle_lines=lines.splitlines())


def activated(card: str, index: int = 0) -> str:
    raw, build = node(card, "abilities", index)
    return compose.ability(raw, build).expression()


def rejection(card: str, index: int = 0) -> str:
    with pytest.raises(Unsupported) as raised:
        activated(card, index)
    return raised.value.node_kind


def triggered(card: str) -> list[str]:
    raw, build = node(card, "triggers", 0)
    return [ability.expression() for ability in abilities(raw, build)]


def test_a_discard_cost_takes_a_card_type() -> None:
    assert (
        activated("lotleth troll")
        == "Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(Types::CREATURE))])).effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


def test_a_discard_cost_takes_either_of_two() -> None:
    assert (
        activated("sanctum of shattered heights")
        == 'Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::AnyOf(&[Filter::Types(Types::LAND), Filter::Subtype(Subtype::Shrine)]))])).target(&TargetSpec::one(TargetKind::Permanent, Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::PLANESWALKER)]))).effect(&Effect::DealDamage { to: Recipients::Permanents(target()), amount: Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Shrine), Filter::Whose(&Players::You)]))) })'
    )


def test_an_instruction_sacrifices_another() -> None:
    assert triggered("ashnod, flesh mechanist") == [
        "whenever_attacks(&sequence(&[may(you(), &sacrifice_another(you(), Filter::Types(Types::CREATURE))), if_then(Condition::Did, &create_tapped_tokens(you(), &POWERSTONE, 1))]))"
    ]


def test_an_instruction_sacrifices_one_of_several_kinds() -> None:
    assert triggered("braids, cabal minion") == [
        "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(&sacrifice_chosen(that_player(), Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]), 1))"
    ]


def test_a_random_discard_cost_is_refused() -> None:
    assert rejection("amok") == "cost.random"
