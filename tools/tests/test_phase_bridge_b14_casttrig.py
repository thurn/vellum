"""Trigger events said with a turn, a player or a quality (`bridge/b14_casttrig.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-casttrig.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def node(card: str, index: int = 0) -> tuple[Json, Build]:
    """One trigger of the card after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    return cast(list[Json], entry["triggers"])[index], Build(
        oracle_lines=lines.splitlines()
    )


def drafted(card: str, index: int = 0) -> str:
    raw, build = node(card, index)
    return triggers.triggered(raw, build).expression()


def head(card: str, index: int = 0) -> str:
    raw, build = node(card, index)
    return triggers.triggered(raw, build).builder


def rejection(raw: Json, build: Build) -> str:
    with pytest.raises(Unsupported) as raised:
        triggers.triggered(raw, build)
    return raised.value.node_kind


def test_an_enchanted_lands_controller_gets_the_mana() -> None:
    assert drafted("overgrowth") == (
        "Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, "
        "Added::Of(ManaSet::of(ManaColor::Green, 2))))"
    )
    assert drafted("heartbeat of spring") == (
        "Ability::mana_change(&ManaChange::adds(Tapped::A(land()), Added::TypeProduced))"
    )


def test_a_scope_of_another_player_is_refused() -> None:
    raw, build = node("overgrowth")
    cast(Json, raw["execute"])["player_scope"] = {"type": "NoSuchKind"}
    assert rejection(raw, build) == "trigger.execute.player_scope"


@pytest.mark.parametrize(
    "card,expected",
    [
        (
            "dream spoilers",
            "Ability::triggered(&Trigger::casts(Players::You, Filter::Any))"
            ".triggers_while(&Condition::TurnOf(Players::EachOpponent))",
        ),
        (
            "overzealous muscle",
            "Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)"
            ".triggers_while(&Condition::TurnOf(Players::You))",
        ),
        (
            "patrolling peacemaker",
            "Ability::triggered(&const { Trigger::commits_crime(each_opponent()) })",
        ),
        (
            "forge boss",
            "Ability::triggered(&const { Trigger::sacrifices(Players::You, "
            "vellum_card::Subject::Another(Filter::Types(Types::CREATURE))).batched() })"
            ".triggers_once_each_turn()",
        ),
        (
            "nykthos paragon",
            "Ability::triggered(&Trigger::YOU_GAIN_LIFE).do_only_once_each_turn()",
        ),
        (
            "vengeful warchief",
            "Ability::triggered(&const { Trigger::loses_life(Players::You) })"
            ".first_time_each_turn()",
        ),
    ],
)
def test_the_event_and_its_limit(card: str, expected: str) -> None:
    assert head(card) == expected


def test_that_many_is_milled_by_the_player_of_the_event() -> None:
    assert drafted("mindcrank") == (
        "Ability::triggered(&const { Trigger::loses_life(each_opponent()) })"
        ".effect(&Effect::Mill { player: that_player(), count: Amount::Carried })"
    )


def test_a_target_said_twice_is_read_once() -> None:
    assert drafted("ruthless deathfang").startswith(
        "Ability::triggered(&const { Trigger::sacrifices(Players::You, "
        "vellum_card::Subject::A(Filter::Types(Types::CREATURE))) })"
        ".target(&TargetSpec::opponent())"
    )


def test_counters_of_any_kind_that_you_put() -> None:
    raw, build = node("generous patron", 1)
    expression = triggers.triggered(raw, build).expression()
    said = "\n".join([*build.statics, expression])
    assert "Trigger::counters_put(None, vellum_card::Subject::A(" in said
    assert ".batched().whose(Players::You)" in said


def test_a_spell_with_a_power() -> None:
    raw, build = node("gwenna, eyes of gaea")
    expression = triggers.triggered(raw, build).expression()
    said = "\n".join([*build.statics, expression])
    assert "Trigger::casts(Players::You, " in said


def test_a_crime_of_an_unread_player_is_refused() -> None:
    raw, build = node("overzealous muscle")
    raw["valid_target"] = {"type": "NoSuchKind"}
    assert rejection(raw, build) == "triggers:CommitCrime.valid_target"
