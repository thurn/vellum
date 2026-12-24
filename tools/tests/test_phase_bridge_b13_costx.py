"""{X} and hybrid mana in an activation cost (`bridge/b13_costx.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, compose, shapes
from vellum_tools.phase_draft.bridge.b13_costx import activation_mana
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-costx.json"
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


def test_an_activation_cost_with_x_lets_the_effect_read_it() -> None:
    assert (
        activated("silklash spider")
        == 'Ability::activated(Cost::mana(mana("{X}{G}{G}"))).effect(&Effect::DealDamage { to: Recipients::Permanents(permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Keywords(Keywords::FLYING)]))), amount: Amount::X })'
    )


def test_a_hybrid_symbol_stands_beside_x() -> None:
    assert (
        activated("fiend artisan")
        == 'Ability::activated(Cost::of(mana("{X}{B/G}"), &[CostPart::TAP, CostPart::sacrifice_another(Filter::Types(Types::CREATURE))])).as_a_sorcery().effect(&search(you(), Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]), Found::OntoBattlefield))'
    )


def test_a_snow_symbol_is_refused() -> None:
    assert rejection("frostpeak yeti") == ("mana cost.shards: unsupported shard 'Snow'")


def test_x_paid_as_a_trigger_resolves_is_refused() -> None:
    raw, build = node("flameblast dragon", "triggers", 0)
    cost = cast(Json, cast(Json, raw["execute"])["effect"])["cost"]
    with pytest.raises(Unsupported):
        activation_mana(cast(Json, cost)["cost"], build)
