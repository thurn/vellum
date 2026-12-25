"""Target counts that are quantities or limited together (`bridge/b14_multi.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-multi.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities", **changed: object) -> Ability:
    """The card's first ability or trigger of `field`, as the drafter hands it over, with
    the fields of `changed` replaced on that node."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    nodes = cast(list[object], entry[field])
    node = cast(dict[str, object], nodes[0])
    node.update(changed)
    build = Build(oracle_lines=lines, is_spell=field == "abilities")
    if field == "abilities":
        return ability(node, build)
    (drafted,) = triggers.abilities(node, build)
    return drafted


def rejection(card: str, field: str = "abilities", **changed: object) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field, **changed)
    return raised.value.node_kind


def test_cards_from_a_single_graveyard() -> None:
    drafted = draft("Decompose")
    assert drafted.targets == (
        "TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).same_owner()",
    )
    assert drafted.effects == ("exile(target())",)


def test_cards_with_a_total_power() -> None:
    (spec,) = draft("Reunion of the House").targets
    assert spec.endswith(".total_at_most(Stat::Power, &Amount::Fixed(10))")


def test_up_to_one_permanent_for_each_opponent() -> None:
    drafted = draft("Grasp of Fate", "triggers")
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::Permanent, "
        "Filter::Not(&Filter::Types(Types::LAND))).for_each_opponent()",
    )


def test_up_to_that_many_permanents() -> None:
    (spec,) = draft("Cephalid Constable", "triggers").targets
    assert spec == (
        "TargetSpec::up_to_carried(TargetKind::Permanent, Filter::Any)"
        ".that_player_controls()"
    )


def test_damage_divided_by_the_number_of_age_counters() -> None:
    drafted = draft("Magmatic Core", "triggers")
    (spec,) = drafted.targets
    assert spec.endswith(".range(0, u8::MAX)")
    assert drafted.effects == (
        "Effect::DealDamage { to: Recipients::target(SpecIx::new(0)), "
        "amount: Amount::Divided { spec: SpecIx::new(0), "
        "total: DividedTotal::Of(&Amount::Counters(Objects::This, CounterKind::Age)) } }",
    )


def test_x_damage_divided() -> None:
    drafted = draft("Hail of Arrows")
    assert drafted.effects == ("deal_x_divided()",)


def test_a_count_of_counters_is_refused() -> None:
    assert rejection("Rumbling Crescendo") == "ability.multi_target@range-quantity"


def test_an_unknown_constraint_is_refused() -> None:
    kind = rejection("Decompose", target_constraints=[{"type": "NoSuchKind"}])
    assert kind == "ability.target_constraints:NoSuchKind"
