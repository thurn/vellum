"""The untap symbol and milling as costs: Phase's `Untap` and `Mill` cost parts."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.costs import cost_parts
from vellum_tools.phase_draft.node import Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b5-new-costs.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
MILLS_FOR_COLORLESS = (
    "Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Mill(1)]))"
    ".effect(&add_mana_of_kind(you(), ManaColor::Colorless, Amount::Fixed(1)))"
)


def test_pili_palas_untap_is_a_mana_ability_with_a_price() -> None:
    drafted = phase_draft.ability(CARDS["Pili-Pala"])
    assert drafted.expression() == (
        'Ability::mana(Cost::of(mana("{2}"), &[CostPart::UNTAP]), ManaSet::any_color(1))'
    )


def test_silkbind_faeries_cost_reads_untap() -> None:
    cost = CARDS["Silkbind Faerie"]["cost"]
    assert isinstance(cost, dict)
    costs = cost["costs"]
    assert isinstance(costs, list)
    assert cost_parts(costs[1], Build()) == ("ManaCost::NONE", ["CostPart::UNTAP"])


def test_a_cost_that_mills_drafts_an_activated_ability_not_a_mana_ability() -> None:
    for name in ("Deranged Assistant", "Millikin"):
        assert (
            phase_draft.ability(CARDS[name]).expression() == MILLS_FOR_COLORLESS
        ), name


def test_a_variable_mill_count_is_rejected() -> None:
    card = copy.deepcopy(CARDS["Millikin"])
    cost = card["cost"]
    assert isinstance(cost, dict)
    costs = cost["costs"]
    assert isinstance(costs, list)
    costs[1] = {"type": "Mill", "count": {"type": "Variable", "name": "X"}}
    with pytest.raises(Unsupported):
        phase_draft.ability(card)
