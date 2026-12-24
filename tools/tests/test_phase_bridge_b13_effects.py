"""Coin flips, switches, forced blocks and extra turns (`bridge/b13_effects.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-effects.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int = 0) -> str:
    """The ability drafted from one of the card's `abilities`, after the drafter's
    normalization."""
    entry = copy.deepcopy(CARDS[card])
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["abilities"])[index]
    return ability(
        raw, Build(oracle_lines=lines.splitlines(), card_name=name)
    ).expression()


def rejection(card: str, index: int = 0) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, index)
    return raised.value.node_kind


def test_a_switch_lasts_the_turn() -> None:
    assert read("about face") == (
        "Ability::spell().target(&TargetSpec::creature()).effect(&modify(target(), "
        "&[Modification::SwitchPt], Duration::EndOfTurn))"
    )


def test_a_flip_says_each_result() -> None:
    assert read("frenetic efreet") == (
        "Ability::activated(Cost::mana(ManaCost::NONE)).effect(&sequence(&["
        "flip_coin(you()), if_then(if_you_win_the_flip(), &phase_out(this())), "
        "if_then(if_you_lose_the_flip(), &sacrifice(this()))]))"
    )


def test_a_named_attacker_is_forced_to_be_blocked() -> None:
    assert (
        "change_rule(&RuleChange { players: Players::You, what: "
        "Governed::BlocksIfAble { blockers: target(), attackers: this() }, when: "
        "When::AsUsual }, Duration::EndOfTurn)"
    ) in read("maraleaf rider")


def test_blocking_with_no_named_attacker_is_refused() -> None:
    assert rejection("nacatl hunt-pride", 1) == "effect:ForceBlock.attacker"


def test_an_extra_turn_is_taken() -> None:
    assert "extra_turn(you())" in read("temporal mastery")


def test_two_extra_turns_are_refused() -> None:
    assert rejection("time stretch") == "effect.count"
