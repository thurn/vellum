"""Reduced activation costs, and who may activate, read from real Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-activator.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


@pytest.mark.parametrize(
    ("card", "builder"),
    (
        (
            "seafloor stalker",
            'Ability::activated(Cost::mana(mana("{4}{U}")))'
            ".costs_less_by(&Amount::Party(Players::You))",
        ),
        (
            "diary of dreams",
            'Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))'
            ".costs_less_by(&Amount::Counters(Objects::This, CounterKind::Page))",
        ),
        (
            "esquire of the king",
            'Ability::activated(Cost::of(mana("{4}{W}"), &[CostPart::TAP]))'
            ".costs_less_by(&Amount::If { condition: &Condition::Compare("
            "Amount::Count(&permanents(Filter::All(&["
            "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
            "Filter::InZone(Zone::Battlefield), "
            "Filter::Supertypes(Supertypes::LEGENDARY)]))), Comparison::AtLeast, "
            "Amount::Fixed(1)), then: &Amount::Fixed(2), "
            "otherwise: &Amount::Fixed(0) })",
        ),
    ),
)
def test_a_reduced_activation_cost(card: str, builder: str) -> None:
    assert candidates(CARDS[card]).abilities[0].ability.builder == builder


@pytest.mark.parametrize(
    ("card", "reason"),
    (
        ("loreseeker's stone", "ability.cost_reduction.mode:Raise"),
        ("aether storm", "ability.activator_filter:All"),
        ("devoted druid", "cost:EffectCost.PutCounter@SelfRef"),
    ),
)
def test_a_shape_without_vocabulary_is_refused(card: str, reason: str) -> None:
    assert reason in refusals(CARDS[card])


def test_two_for_each_thing_is_refused() -> None:
    entry = copy.deepcopy(CARDS["seafloor stalker"])
    abilities = cast(list[Json], entry["abilities"])
    cast(Json, abilities[0]["cost_reduction"])["amount_per"] = 2
    assert "ability.cost_reduction.amount_per" in refusals(entry)
