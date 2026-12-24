"""The discard, becomes-target, counters-put and exploit triggers
(`bridge/b13_events.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-events.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int = 0, **changes: object) -> str:
    """The ability drafted from one of the card's triggers, with `changes` to the
    trigger's fields after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["triggers"])[index]
    build = Build(oracle_lines=lines.splitlines())
    (drafted,) = abilities({**raw, **changes}, build)
    return drafted.expression()


def rejection(card: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, index, **changes)
    return raised.value.node_kind


def test_an_opponent_discards_a_card() -> None:
    assert read("abyssal nocturnus") == (
        "Ability::triggered(&Trigger::discards(each_opponent())).effect(&modify(this(), "
        "&[Modification::ModifyPt(2, 2), Modification::AddKeywords(Keywords::FEAR)], "
        "Duration::EndOfTurn))"
    )


def test_a_filtered_discard_is_refused() -> None:
    assert rejection("bone miser") == "trigger:Discarded.valid_card:filtered"


def test_a_discard_caused_by_an_opponent_is_refused() -> None:
    assert rejection("mangara's blessing") == "trigger.constraint"


def test_becomes_the_target_of_a_spell_or_ability() -> None:
    assert read("angelic protector") == (
        "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)"
        ".effect(&modify(this(), &[Modification::ModifyPt(0, 3)], Duration::EndOfTurn))"
    )


def test_becomes_the_target_for_the_first_time_each_turn() -> None:
    assert read("angelic cub") == (
        "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)"
        ".first_time_each_turn()"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )
    text = "Whenever ~ becomes the target of a spell or ability during combat, draw."
    assert rejection("angelic protector", description=text) == (
        "trigger:BecomesTarget.wording"
    )


def test_one_or_more_counters_are_put() -> None:
    assert read("benthic biomancer") == (
        "Ability::triggered(&const { Trigger::counters_put(Some(CounterKind::PlusOne), "
        "vellum_card::Subject::This).batched() })"
        ".effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))"
    )


def test_a_counter_is_put() -> None:
    assert read("fathom mage") == (
        "Ability::triggered(&const { Trigger::counters_put(Some(CounterKind::PlusOne), "
        "vellum_card::Subject::This) }).effect(&may(you(), &draw(you(), 1)))"
    )


def test_a_counter_threshold_is_refused() -> None:
    assert rejection("robot domination", 1) == (
        "triggers:CounterAdded.counter_filter.threshold"
    )


def test_this_creature_exploits_a_creature() -> None:
    assert read("fell stinger") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Exploits, "
        "vellum_card::Subject::This) }).target(&TargetSpec::player())"
        ".effect(&sequence(&[draw(target_player(), 2), lose_life(target_player(), 2)]))"
    )


def test_a_restricted_exploited_creature_is_refused() -> None:
    restricted = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": None,
        "properties": [{"type": "NonToken"}],
    }
    assert rejection("fell stinger", valid_card=restricted) == (
        "trigger:Exploited.valid_card"
    )
