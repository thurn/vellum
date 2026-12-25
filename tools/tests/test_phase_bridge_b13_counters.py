"""Named counters removed as a cost (`bridge/b13_counters.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, compose, shapes
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-counters.json"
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


def test_a_cost_removes_counters_of_a_named_kind() -> None:
    assert (
        activated("arcane spyglass", 1)
        == "Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Charge, 3)])).effect(&draw(you(), 1))"
    )
    assert (
        activated("serum tank", 0)
        == 'Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::remove(CounterKind::Charge)])).effect(&draw(you(), 1))'
    )
