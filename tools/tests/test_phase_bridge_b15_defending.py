"""The defending player of any creature's attack (`bridge/b15_defending.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, statics
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-defending.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
SLIVER_ATTACKS = "Whenever a Sliver you control attacks"


def entry_of(card: str, edit: tuple[str, str]) -> tuple[Json, Build]:
    """The card's Phase entry with `edit`'s first piece of JSON replaced by its second."""
    text = json.dumps(CARDS[card])
    assert edit[0] in text
    if edit[0]:
        text = text.replace(edit[0], edit[1])
    entry = cast(Json, json.loads(text))
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(copy.deepcopy(entry), lines.splitlines(), context)
    build = Build(oracle_lines=lines.splitlines(), card_name=str(entry["name"]))
    return entry, build


def last(card: str, edit: tuple[str, str] = ("", "")) -> str:
    """The card's last triggered ability, or its first static ability without one."""
    entry, build = entry_of(card, edit)
    if triggers := cast(list[Json], entry["triggers"]):
        return abilities(triggers[-1], build)[-1].expression()
    return static(card, edit)


def static(card: str, edit: tuple[str, str] = ("", "")) -> str:
    entry, build = entry_of(card, edit)
    return statics.static(
        cast(list[Json], entry["static_abilities"])[0], build
    ).expression()


def rejection(card: str, edit: tuple[str, str] = ("", "")) -> str:
    with pytest.raises(Unsupported) as raised:
        last(card, edit)
    return raised.value.node_kind


def controls(filter_expression: str) -> str:
    return (
        "Condition::Compare(Amount::Count(&permanents_controlled_by("
        f"&Players::DefendingPlayer, {filter_expression})), Comparison::AtLeast, "
        "Amount::Fixed(1))"
    )


def rule(what: str, when: str) -> str:
    return (
        "Ability::rule_change(&RuleChange { players: Players::You, what: "
        f"Governed::{what}(Objects::This), when: When::{when} }})"
    )


def test_a_creature_that_cant_be_blocked_while_the_defending_player_controls() -> None:
    artifact = controls("Filter::Types(Types::ARTIFACT)")
    assert last("neurok spy") == f"{rule('BeBlocked', 'AsUsual')}.only_if(&{artifact})"
    assert "Filter::Whose(&Players::DefendingPlayer)" in static(
        "ayesha tanaka, armorer"
    )


def test_a_creature_that_cant_attack_a_player_who_controls() -> None:
    land = controls(
        "Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)])"
    )
    assert last("branded brawlers") == f"{rule('Attack', 'Never')}.only_if(&{land})"


def test_other_creatures_defending_player_is_not_this_ones() -> None:
    assert rejection("tanglewalker") == "condition:DefendingPlayerControls@text"


def test_another_creatures_attack() -> None:
    assert last("leeching sliver").endswith(
        ".effect(&lose_life(defending_player(), 1))"
    )


def test_an_event_that_records_no_attacked_player_is_refused() -> None:
    both = "Whenever a Sliver you control enters or attacks"
    assert (
        rejection("leeching sliver", (SLIVER_ATTACKS, both))
        == "trigger:Attacks.wording"
    )


def test_an_unblocked_creatures_defending_player() -> None:
    assert last("swamp mosquito") == (
        "Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect("
        "&add_player_counters(defending_player(), CounterKind::Poison, 1))"
    )


def test_a_target_the_defending_player_controls() -> None:
    assert last("elite scaleguard").endswith(
        ".target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::Types(Types::CREATURE)).that_player_controls())"
        ".effect(&Effect::Tap(target()))"
    )


def test_attacks_alone() -> None:
    assert last("reaper's talisman").endswith(
        ".effect(&sequence(&[lose_life(defending_player(), 2), gain_life(you(), 2)]))"
    )


def test_the_defending_player_controls_none() -> None:
    walls = (
        "Condition::Compare(Amount::Count(&permanents_controlled_by("
        "&Players::DefendingPlayer, Filter::Subtype(Subtype::Wall))), "
        "Comparison::Equal, Amount::Fixed(0))"
    )
    assert f".only_if(&{walls})" in last("siege dragon")


def test_the_defending_player_sacrifices() -> None:
    assert last("thresher beast") == (
        "Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&sacrifice_chosen("
        "defending_player(), Filter::Types(Types::LAND), 1))"
    )


def test_the_opponent_attacked_is_that_player() -> None:
    expression = last("calculating lich")
    assert ".attacking(Players::EachOpponent)" in expression
    assert expression.endswith(".effect(&lose_life(that_player(), 1))")
    edit = ('"AsDeclared"', '"NoSuchKind"')
    assert rejection("calculating lich", edit) == "target:DefendingPlayer.reading"
