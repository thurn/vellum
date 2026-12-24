"""The readers of cost changes (`bridge/b13_reduce.py`), fed Phase's own JSON for each
card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-reduce.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(card: str, **changes: object) -> str:
    """The first static ability of `card`, with the fields of `changes` replaced."""
    entry = copy.deepcopy(CARDS[card])
    lines = str(entry["oracle_text"]).split("\n")
    entry = shapes.card(entry, lines, render_diff.context_of(card, [card]))
    nodes = entry["static_abilities"]
    assert isinstance(nodes, list)
    build = Build(oracle_lines=lines, card_type=entry["card_type"], card_name=card)
    return phase_draft.statics.static({**nodes[0], **changes}, build).expression()


def change(players: str, spells: str, cost: str) -> str:
    return (
        "Ability::rule_change(&RuleChange::spell_costs("
        f"Players::{players}, {spells}, SpellCost::{cost}))"
    )


def test_a_spells_own_reduction_works_on_the_stack_under_its_condition() -> None:
    assert static("academy journeymage") == change("You", "Filter::Any", "Less(1)") + (
        ".on_the_stack().only_if(&Condition::Compare(Amount::Count(&Objects::All { "
        "zone: Zone::Battlefield, filter: Filter::All(&[Filter::Subtype(Subtype::Wizard), "
        "Filter::Whose(&Players::You), Filter::InZone(Zone::Battlefield)]) }), "
        "Comparison::AtLeast, Amount::Fixed(1)))"
    )


def test_a_party_counts_toward_a_reduction() -> None:
    assert static("shatterskull minotaur") == change(
        "You", "Filter::Any", "LessBy(&Amount::Party(Players::You))"
    ) + (".on_the_stack()")


def test_a_reduction_for_a_target() -> None:
    assert static("ajani's response") == change(
        "You",
        "Filter::Targets { what: &Recipients::Permanents(Objects::All { zone: "
        "Zone::Battlefield, filter: Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Tapped]) }), only: false }",
        "Less(3)",
    ) + (".on_the_stack()")


def test_an_increase_for_everyone_and_for_opponents() -> None:
    assert static("lodestone golem") == change(
        "EachPlayer", "Filter::Not(&Filter::Types(Types::ARTIFACT))", "More(1)"
    )
    assert static("esior, wardwing familiar") == change(
        "EachOpponent",
        "Filter::Targets { what: &Recipients::Permanents(Objects::All { zone: "
        "Zone::Battlefield, filter: Filter::All(&[Filter::Whose(&Players::You), "
        "Filter::Commander]) }), only: false }",
        "More(3)",
    )


def test_the_second_spell_of_a_turn() -> None:
    assert static("alisaie leveilleur") == (
        "Ability::rule_change(&RuleChange::nth_spell_costs("
        "2, Players::You, Filter::Any, SpellCost::Less(2)))"
    )


def test_an_increase_of_colored_mana_is_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        static("alabaster leech")
    assert refused.value.node_kind == "ModifyCost.amount.shards"


def test_a_dropped_condition_is_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        static("academy journeymage", condition=None)
    assert refused.value.node_kind == "ReduceCost.wording"
