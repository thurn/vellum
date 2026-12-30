"""The readers of discard, counter, exiled-stat and mana-spent quantities
(`bridge/b16_quantities.py` and `bridge/b13_kicked.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, amounts

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b16-quantities.json"
NODES: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def read(card: str, build: Build) -> str:
    return amounts.amount(copy.deepcopy(NODES[card]), build)


def refused(card: str, build: Build) -> str:
    with pytest.raises(Unsupported) as error:
        read(card, build)
    return error.value.node_kind


def test_cards_discarded_this_turn() -> None:
    build = Build(description="draw a card for each card you've discarded this turn")
    assert read("Change of Fortune", build) == (
        "Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn)"
    )
    build = Build(description="cards target opponent discarded this turn")
    assert read("Dream Salvage", build) == (
        "Amount::Tally(Players::Target(SpecIx::new(0)), "
        "Tally::CardsDiscarded, Span::ThisTurn)"
    )
    assert build.targets == ["TargetSpec::opponent()"]
    assert refused("Change of Fortune", Build(description="no such words")) == (
        "qty:CardsDiscardedThisTurn@description"
    )


def test_counters_on_a_target() -> None:
    build = Build(targets=["TargetSpec::creature()"])
    assert read("Rite of the Serpent", build) == (
        "Amount::Counters(nth_target(0), CounterKind::PlusOne)"
    )
    assert read("Parting Thoughts", build) == "Amount::AllCounters(&nth_target(0))"
    assert refused("Parting Thoughts", Build()) == "qty:CountersOn.scope"


def test_stat_of_the_exiled_card() -> None:
    build = Build(description="where X is the power of the exiled card.")
    assert read("Bishop of Binding", build) == (
        "Amount::Power(Objects::ExiledWithThis)"
    )
    assert refused("Battle Cry Goblin", Build()) == (
        "qty:PropertyAggregate.source:TrackedSet"
    )


def test_adamant_mana_of_one_color() -> None:
    build = Build(description="If at least three black mana was spent to cast this")
    node = copy.deepcopy(NODES["Foreboding Fruit"])
    assert amounts.condition(node, build) == 'Condition::SpentMana(mana("{B}{B}{B}"))'


def test_mana_from_a_treasure() -> None:
    assert read("Marut", Build()) == (
        "Amount::Paid(PaidAmount::ManaSpentFrom { objects: Objects::This, from: Subtype::Treasure })"
    )
    assert refused("Graven Lore", Build()) == (
        "qty:ManaSpentToCast.metric:FromSource.source_filter.properties"
    )
