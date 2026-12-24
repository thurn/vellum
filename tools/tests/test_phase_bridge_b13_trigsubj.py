"""The objects and players that set a trigger off (`bridge/b13_trigsubj.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-trigsubj.json"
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


def put_into_graveyard(whose: str) -> str:
    return (
        "Ability::triggered(&const { Trigger::of("
        "vellum_card::TriggerEvent::PutIntoGraveyard { from: Some(Zone::Battlefield) }, "
        "vellum_card::Subject::A(Filter::Types(Types::CREATURE)))"
        f".whose({whose}) }})"
    )


def test_becomes_blocked_by_a_creature_names_that_creature() -> None:
    assert read("acolyte of the inferno")[0] == [
        "Ability::triggered(&const { Trigger::becomes_blocked_by("
        "&Filter::Types(Types::CREATURE)) }).effect(&Effect::DealDamage { "
        "to: Recipients::Permanents(Objects::TriggeredOn), amount: Amount::Fixed(2) })"
    ]


def test_a_block_word_phase_dropped_is_refused() -> None:
    text = "Whenever ~ becomes blocked by a creature with flying, it deals 2 damage."
    assert rejection("acolyte of the inferno", description=text) == (
        "trigger:BecomesBlocked.wording"
    )


def test_a_creature_attacks_you() -> None:
    (drafted,) = read("barbed foliage")[0]
    assert drafted.startswith(
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Attacks, "
        "vellum_card::Subject::A(Filter::Types(Types::CREATURE)))"
        ".attacking(Players::You) })"
    )


def test_a_filtered_planeswalker_defender_is_refused() -> None:
    assert rejection("palazzo archers") == (
        "trigger:Attacks.filtered-planeswalker-defender"
    )


def test_while_saddled_is_the_permanent_itself() -> None:
    (drafted,) = read("alacrian jaguar")[0]
    assert drafted.startswith(
        "Ability::triggered(&Trigger::ATTACKS)"
        ".triggers_while(&Condition::Is(Objects::This, Filter::Saddled))"
    )


def test_put_into_your_or_an_opponents_graveyard() -> None:
    assert read("mortuary")[0] == [
        put_into_graveyard("Players::You")
        + ".effect(&put_into_library(that_card(), LibraryPosition::Top))"
    ]
    assert read("magus of the bridge", 1)[0] == [
        put_into_graveyard("Players::EachOpponent") + ".effect(&exile(this()))"
    ]


def test_this_creature_put_into_your_graveyard() -> None:
    (drafted,) = read("brood of cockroaches")[0]
    assert drafted.startswith(
        "Ability::triggered(&const { "
        "Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) })"
    )


def test_a_graveyard_owner_the_words_do_not_say_is_refused() -> None:
    text = "Whenever a creature dies, put that card on top of your library."
    assert rejection("mortuary", description=text) == (
        "trigger:ChangesZone.owner-wording"
    )


def test_a_spell_or_ability_an_opponent_controls() -> None:
    drafted, build = read("shapers' sanctuary")
    assert drafted == [
        "Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))"
    ]
    assert build.statics == [
        "const TRIGGER_0: Trigger = Trigger::of("
        "vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility, "
        "vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))).whose(Players::EachOpponent);"
    ]


def test_a_source_the_words_do_not_say_is_refused() -> None:
    assert rejection("shapers' sanctuary", valid_source=None) == (
        "trigger:BecomesTarget.valid_source"
    )
