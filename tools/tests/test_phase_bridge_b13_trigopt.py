"""The limits on when a trigger counts, and an optional effect (`bridge/b13_trigopt.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-trigopt.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int = 0, **changes: object) -> tuple[list[str], Build]:
    """The abilities drafted from one of the card's triggers, with `changes` to the
    trigger's fields after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["triggers"])[index]
    build = Build(oracle_lines=lines.splitlines())
    drafted = abilities({**raw, **changes}, build)
    return [ability.expression() for ability in drafted], build


def rejection(card: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, index, **changes)
    return raised.value.node_kind


def test_an_opponents_second_spell_counts_their_spells() -> None:
    assert read("kraum, ludevic's opus")[0] == [
        "Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)"
        ".numbered(CastNumber::ByCaster(2))).effect(&draw(you(), 1))"
    ]


def test_a_first_noncreature_spell_counts_matching_spells() -> None:
    assert read("valeria richards, precocious")[0] == [
        "Ability::triggered(&Trigger::casts(Players::You, noncreature())"
        ".numbered(CastNumber::ByCasterMatching(1))).effect(&draw(you(), 1))"
    ]


def test_during_your_turn_limits_the_cast() -> None:
    assert read("chakram retriever")[0] == [
        "Ability::triggered(&Trigger::casts(Players::You, Filter::Any))"
        ".triggers_while(&Condition::TurnOf(Players::You))"
        ".target(&TargetSpec::creature()).effect(&Effect::Untap(target()))"
    ]


def test_an_opponents_turn_limits_the_cast() -> None:
    assert read("brineborn cutthroat")[0] == [
        "Ability::triggered(&Trigger::casts(Players::You, Filter::Any))"
        ".triggers_while(&Condition::TurnOf(Players::EachOpponent))"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    ]


def test_an_unread_limit_is_refused() -> None:
    constraint = {"type": "NoSuchKind"}
    assert rejection("brineborn cutthroat", constraint=constraint) == (
        "trigger.constraint"
    )


def test_a_first_spell_in_an_unknown_players_turns_is_refused() -> None:
    condition = {"type": "DuringPlayersTurn", "player": {"type": "NoSuchKind"}}
    assert rejection("dreamstalker manticore", condition=condition) == (
        "condition:DuringPlayersTurn:NoSuchKind"
    )


def test_an_ordinal_that_differs_is_refused() -> None:
    constraint = {"type": "NthSpellThisTurn", "n": 3}
    assert rejection("kraum, ludevic's opus", constraint=constraint) == (
        "constraint:NthSpellThisTurn.count"
    )


def test_an_effect_may_be_optional_where_the_trigger_is_not() -> None:
    exert, reflexive = read("champion of rhonas")[0]
    assert exert == "Ability::exert(Some(AbilityIx::new(1)))"
    assert reflexive.startswith(
        "Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[may_choose_hidden("
    )
