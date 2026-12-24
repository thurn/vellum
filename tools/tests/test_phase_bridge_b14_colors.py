"""A color list that Phase marks as fixed (`node.color_list`), fed Phase's own JSON for
each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, compose, shapes, triggers
from vellum_tools.phase_draft.node import Json, color_list

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-colors.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def node(card: str, field: str) -> tuple[Json, Build]:
    """The first ability or trigger of the card after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    return cast(list[Json], entry[field])[0], Build(oracle_lines=lines.splitlines())


def test_devotion_to_a_fixed_color() -> None:
    raw, build = node("nylea's disciple", "triggers")
    assert triggers.triggered(raw, build).expression() == (
        "when_enters(&Effect::GainLife { player: you(), amount: "
        "Amount::Devotion { players: Players::You, colors: Colors::GREEN } })"
    )
    raw, build = node("sanguimancy", "abilities")
    assert compose.ability(raw, build).expression() == (
        "Ability::spell().effect(&sequence(&[Effect::Draw { player: you(), count: "
        "Amount::Devotion { players: Players::You, colors: Colors::BLACK } }, "
        "Effect::LoseLife { player: you(), amount: "
        "Amount::Devotion { players: Players::You, colors: Colors::BLACK } }]))"
    )


def test_both_forms_of_a_color_list_are_read() -> None:
    assert color_list(["Green"]) == ["Green"]
    assert color_list({"type": "Fixed", "value": ["Green"]}) == ["Green"]


def test_another_form_of_a_color_list_is_refused() -> None:
    with pytest.raises(Unsupported):
        color_list({"type": "NoSuchKind", "value": ["Green"]})
