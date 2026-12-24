"""Clauses that Phase splits, joins or words differently (`bridge/b14_words.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft

Json = card_store.Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-words.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def entry(name: str) -> Json:
    return copy.deepcopy(cast(Json, CARDS[name]["phase"]))


def drafted(name: str, phase: Json | None = None) -> draft.Draft:
    phase = entry(name) if phase is None else phase
    face = {
        "name": name,
        "type_line": CARDS[name]["type_line"],
        "oracle_text": phase["oracle_text"],
    }
    record: Json = {"name": name, "layout": "normal", "faces": [face]}
    return draft.compose(record, phase, tuple)


def abilities(name: str) -> str:
    result = drafted(name)
    assert result.complete, result.unresolved
    return result.expression


def test_umbra_armor_is_a_keyword_line() -> None:
    assert "    Ability::umbra_armor(),\n" in abilities("Boar Umbra")


def test_a_semicolon_separates_keywords() -> None:
    assert abilities("Mesa Pegasus") == (
        "Printed::MesaPegasus.keywords(Keywords::BANDING.union(Keywords::FLYING))"
        ".card()"
    )


def test_eerie_is_one_ability_of_two_events() -> None:
    result = drafted("Entity Tracker")
    assert result.complete, result.unresolved
    assert "Trigger::fully_unlocks_room(Players::You)" in result.preamble
    assert ".also(&" in result.preamble
    assert result.expression.count("Ability::triggered(") == 1


def test_another_unlock_than_a_rooms_is_refused() -> None:
    phase = entry("Entity Tracker")
    [_, unlock] = cast(list[Json], phase["triggers"])
    cast(Json, unlock["valid_card"])["type"] = "NoSuchKind"
    assert not drafted("Entity Tracker", phase).complete


def test_two_events_share_one_limit() -> None:
    result = drafted("MACH-1, Swooping Scoundrel")
    assert result.complete, result.unresolved
    assert "Trigger::ENTERS.also(&" in result.preamble
    assert result.expression.count(".triggers_once_each_turn()") == 1


def test_a_limit_of_another_order_is_refused() -> None:
    phase = entry("MACH-1, Swooping Scoundrel")
    cast(list[Json], phase["triggers"])[1]["limit_leader_offset"] = 2
    assert not drafted("MACH-1, Swooping Scoundrel", phase).complete


def test_strive_comes_from_the_cards_increase() -> None:
    assert (
        "    Ability::rule_change(&RuleChange::spell_costs(Players::You, Filter::Any, "
        'SpellCost::PerExtraTarget(&mana("{2}{W}")))).on_the_stack().strive(),\n'
    ) in abilities("Ajani's Presence")


def test_suspend_takes_its_own_triggers() -> None:
    result = abilities("Ancestral Vision")
    assert '    Ability::suspend(4, mana("{U}")),\n' in result
    assert "    SUSPEND_UPKEEP,\n    SUSPEND_CAST,\n" in result


def test_an_unlimited_deck_copy_limit_is_an_ability() -> None:
    assert "    Ability::ANY_NUMBER_IN_DECK,\n" in abilities("Rat Colony")


def test_a_numbered_deck_copy_limit_is_refused() -> None:
    result = drafted("Seven Dwarves")
    assert "deck_copy_limit:UpTo" in [c.node_kind for c in result.unresolved]


def test_a_graveyard_ability_sits_beside_the_spell() -> None:
    result = abilities("Gollum's Bite")
    assert result.index("Ability::spell()") < result.index("Ability::activated(")
    assert ".as_a_sorcery().in_graveyard().effect(&ring_tempts(you()))" in result


def test_a_mode_names_the_card_as_oracle_does() -> None:
    result = abilities("Commander Raffi Musiker")
    assert ".choosing(&Modal::choose_one(&[" in result


def test_a_mode_no_line_says_is_refused() -> None:
    phase = entry("Commander Raffi Musiker")
    execute = cast(Json, cast(list[Json], phase["triggers"])[0]["execute"])
    cast(list[str], cast(Json, execute["modal"])["mode_descriptions"])[1] = "Draw."
    assert not drafted("Commander Raffi Musiker", phase).complete


def test_each_equip_keyword_takes_the_line_of_its_cost() -> None:
    result = abilities("Steelclaw Lance")
    assert 'Ability::equip_quality(&KNIGHT_YOU_CONTROL, mana("{1}"))' in result
    assert 'Ability::equip(mana("{3}"))' in result


def test_a_rooms_door_unlocks() -> None:
    assert "Ability::triggered(&Trigger::UNLOCKS_THIS_DOOR)" in abilities("Glassworks")


def test_a_door_trigger_of_another_shape_is_refused() -> None:
    phase = entry("Glassworks")
    cast(list[Json], phase["triggers"])[0]["damage_kind"] = "NoSuchKind"
    assert not drafted("Glassworks", phase).complete
