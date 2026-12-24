"""Permanents that another player controls (`bridge/b13_controllers.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-controllers.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, edit: tuple[str, str] = ("", "")) -> list[str]:
    """The abilities of the card's first trigger or spell ability, with `edit`'s first
    piece of the Phase JSON replaced by its second."""
    text = json.dumps(CARDS[card])
    assert edit[0] in text
    if edit[0]:
        text = text.replace(edit[0], edit[1])
    entry = cast(Json, json.loads(text))
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(copy.deepcopy(entry), lines.splitlines(), context)
    build = Build(oracle_lines=lines.splitlines())
    if entry.get("triggers"):
        raw = cast(list[Json], entry["triggers"])[0]
        return [a.expression() for a in abilities(raw, build)]
    raw = cast(list[Json], entry["abilities"])[0]
    return [ability(raw, build).expression()]


def rejection(card: str, edit: tuple[str, str] = ("", "")) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, edit)
    return raised.value.node_kind


def test_a_target_the_defending_player_controls() -> None:
    assert read("master of diversion") == [
        "Ability::triggered(&Trigger::ATTACKS).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::Types(Types::CREATURE))"
        ".that_player_controls()).effect(&Effect::Tap(target()))"
    ]


def test_another_creatures_attack_records_no_defending_player() -> None:
    assert (
        rejection("silumgar, the drifting death")
        == "target.controller:DefendingPlayer@trigger"
    )


def test_each_creature_of_the_player_dealt_damage() -> None:
    assert read("shockmaw dragon") == [
        "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect("
        "&Effect::DealDamage { to: Recipients::Permanents(permanents(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::ThatPlayer)]))), "
        "amount: Amount::Fixed(1) })"
    ]


def test_a_target_the_player_dealt_damage_controls() -> None:
    assert read("dawning purist") == [
        "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).target("
        "&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT))"
        ".that_player_controls()).effect(&may(you(), &destroy(target())))"
    ]


def test_another_player_before_that_player_is_refused() -> None:
    edit = ("to a player, you may", "to a player, target player and you may")
    assert (
        rejection("dawning purist", edit)
        == "target.controller:TriggeringPlayer@trigger"
    )


def test_either_type_the_defending_player_controls() -> None:
    assert read("rust scarab") == [
        "Ability::triggered(&Trigger::BECOMES_BLOCKED).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
        "Filter::Types(Types::ENCHANTMENT)])).that_player_controls())"
        ".effect(&may(you(), &destroy(target())))"
    ]


def test_a_group_a_target_player_controls() -> None:
    assert read("arms of hadar") == [
        "Ability::spell().target(&TargetSpec::player()).effect(&modify(permanents("
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&target_player())])), &[Modification::ModifyPt(-2, -2)], "
        "Duration::EndOfTurn))"
    ]


def test_a_target_a_target_player_controls_is_refused() -> None:
    edit = ('"type": "PumpAll"', '"type": "Pump"')
    assert rejection("arms of hadar", edit) == "target.controller:TargetPlayer@target"


@pytest.mark.parametrize("card", ["skullsnatcher", "fire nation salvagers"])
def test_a_card_in_the_damaged_players_graveyard(card: str) -> None:
    """Phase gives these targets no controller."""
    [expression] = read(card)
    assert "TargetKind::GraveyardCard" in expression
    assert ".that_player_controls())" in expression


def test_another_player_before_that_players_graveyard_is_refused() -> None:
    edit = ("to a player, exile", "to a player, target player and you exile")
    assert rejection("skullsnatcher", edit) == "target.controller:None@graveyard-player"
