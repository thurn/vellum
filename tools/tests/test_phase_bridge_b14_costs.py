"""Costs that exert, return or counter the object itself, take chosen objects or tap them
as an effect resolves, read from real Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-costs.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def drafted(entry: Json) -> str:
    found = candidates(entry).abilities
    return "\n".join(" ".join((a.ability.builder, *a.ability.effects)) for a in found)


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        (
            "adaptive gemguard",
            "CostPart::Chosen(CostAction::Tap, Chosen { zone: Zone::Battlefield, "
            "filter: Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::ARTIFACT), "
            "Filter::Whose(&Players::You)]), Filter::All(&["
            "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])]), "
            "other: false, measure: Measure::Count(2) })",
        ),
        (
            "etchings of the chosen",
            "CostPart::sacrifice(Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Chosen(ChosenKind::CreatureType)]))",
        ),
        (
            "ayara, first of locthwain",
            "CostPart::sacrifice_another(Filter::All(&["
            "Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLACK)]))",
        ),
        (
            "akul the unrepentant",
            "CostPart::Chosen(CostAction::Sacrifice, Chosen { zone: "
            "Zone::Battlefield, filter: Filter::Types(Types::CREATURE), other: true, "
            "measure: Measure::Count(3) })",
        ),
        (
            "despoiler of souls",
            "CostPart::exile_other(2, Zone::Graveyard, Filter::Types(Types::CREATURE))",
        ),
        ("cabal surgeon", "CostPart::exile(2, Zone::Graveyard, Filter::Any)"),
        ("slate of ancestry", "CostPart::DiscardHand"),
        (
            "merchant's dockhand",
            "CostPart::tap_x(Filter::All(&[Filter::Types(Types::ARTIFACT), "
            "Filter::Whose(&Players::You)]))",
        ),
        ("rootha, mercurial artist", "CostPart::RETURN_THIS"),
        ("fervent paincaster", "CostPart::EXERT"),
        (
            "devoted druid",
            "CostPart::This(CostAction::PutCounters(CounterKind::MinusOne, 1))",
        ),
        (
            "ambulatory edifice",
            "may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)]))",
        ),
    ),
)
def test_a_cost(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "reason"),
    (
        # The engine pays none of these (`vellum_kernel`'s `payable`).
        ("amok", "cost.random"),
        ("recurring nightmare", "cost:Sacrifice@two"),
        ("copper-leaf angel", "cost.count"),
        ("oasis ritualist", "cost:Exert@mana"),
        ("gravelgill scoundrel", "PayCost.cost.another"),
    ),
)
def test_a_cost_the_engine_cannot_pay_is_refused(card: str, reason: str) -> None:
    assert reason in refusals(CARDS[card])


def test_a_property_the_reader_does_not_know_is_refused() -> None:
    entry = copy.deepcopy(CARDS["etchings of the chosen"])
    changed = json.dumps(entry).replace("IsChosenCreatureType", "NoSuchKind")
    assert "cost_target:NoSuchKind" in refusals(json.loads(changed))


def test_a_colour_the_text_does_not_say_is_refused() -> None:
    entry = copy.deepcopy(CARDS["ayara, first of locthwain"])
    text = cast(str, entry["oracle_text"])
    entry["oracle_text"] = text.replace("another black creature:", "another creature:")
    assert "cost_target@wording" in refusals(entry)
