""" "Each opponent may ..." (`bridge/b15_each_may.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-each-may.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(raw: dict[str, object]) -> str:
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
    entry = shapes.card(copy.deepcopy(raw), lines, context)
    node = cast(list[object], entry["triggers"])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    return phase_draft.triggers.read(node, build)[-1].expression()


def test_each_opponent_is_offered_and_you_answer_each_who_accepts() -> None:
    treasure = "create_tokens({}, &TREASURE, 1)"
    expected = (
        "for_each_player(each_opponent(), &sequence(&[may(that_player(), "
        f"&{treasure.format('that_player()')}), if_then(Condition::Did, "
        f"&{treasure.format('you()')})]))"
    )
    assert expected in draft(CARDS["tempting contract"])


def test_another_reward_for_each_who_accepts_is_refused() -> None:
    raw = copy.deepcopy(CARDS["tempting contract"])
    trigger = cast("list[dict[str, object]]", raw["triggers"])[0]
    execute = cast("dict[str, object]", trigger["execute"])
    reward = cast("dict[str, object]", execute["sub_ability"])
    reward["repeat_timing"] = "NoSuchKind"
    with pytest.raises(Unsupported) as refused:
        draft(raw)
    assert refused.value.node_kind == "ability.optional@player_scope"


def draft_ability(raw: dict[str, object], field: str = "abilities") -> str:
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])], False)
    entry = shapes.card(copy.deepcopy(raw), lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


def test_defending_player_may_draw() -> None:
    assert draft_ability(CARDS["harbor guardian"], "triggers") == (
        "whenever_attacks(&may(defending_player(), &draw(defending_player(), 1)))"
    )


def test_each_player_may_scry() -> None:
    assert draft_ability(CARDS["eager construct"], "triggers") == (
        "when_enters(&for_each_player(each_player(), &may(that_player(), "
        "&scry(that_player(), 1))))"
    )


def test_each_player_may_draw_then_gain_life() -> None:
    assert draft_ability(CARDS["kwain, itinerant meddler"]) == (
        "Ability::activated(Cost::TAP).effect(&for_each_player(each_player(), "
        "&sequence(&[may(that_player(), &draw(that_player(), 1)), "
        "if_then(Condition::Did, &gain_life(that_player(), 1))])))"
    )


def test_each_player_may_discard_hand_and_draw() -> None:
    assert draft_ability(CARDS["raphael's technique"]) == (
        "Ability::spell().effect(&for_each_player(each_player(), "
        "&may(that_player(), &sequence(&[discard_cards(hand_of(&that_player())), "
        "draw(that_player(), 7)]))))"
    )


def test_unknown_chain_after_optional_draw_is_refused() -> None:
    raw = copy.deepcopy(CARDS["kwain, itinerant meddler"])
    ability = cast("list[dict[str, object]]", raw["abilities"])[0]
    follow = cast("dict[str, object]", ability["sub_ability"])
    follow["player_scope"] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported) as refused:
        draft_ability(raw)
    assert refused.value.node_kind == "ability.optional@player_scope"
