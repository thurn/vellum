"""Delayed abilities with an event of their own and two durations
(`bridge/b14_delayed.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-delayed.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(
    card: str, field: str, index: int = 0, raw: dict[str, object] | None = None
) -> tuple[str, list[str]]:
    """One ability of `field`, and the delayed abilities it lists."""
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        (drafted,) = phase_draft.triggers.abilities(node, build)
    else:
        drafted = phase_draft.compose.ability(node, build)
    return drafted.expression(), build.delayed


def test_until_end_of_turn_whenever_is_a_granted_trigger() -> None:
    drafted, delayed = draft("mistway spy", "triggers")
    assert drafted == (
        "Ability::triggered(&Trigger::TURNED_FACE_UP)"
        ".effect(&grant_trigger($DELAYED0))"
    )
    assert delayed == [
        "Ability::triggered(&Trigger::deals_damage(Subject::A(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])), "
        "Dealing::Combat, DealtTo::Player).until(Duration::EndOfTurn))"
        ".effect(&investigate())"
    ]


def test_an_event_that_names_that_creature_is_rejected() -> None:
    raw = copy.deepcopy(CARDS["mistway spy"])
    for holder in (raw, cast(list[dict[str, object]], raw["triggers"])[0]):
        key = "oracle_text" if holder is raw else "description"
        holder[key] = str(holder[key]).replace("a creature you", "that creature you")
    with pytest.raises(Unsupported) as error:
        draft("mistway spy", "triggers", raw=raw)
    assert error.value.node_kind == "CreateDelayedTrigger.condition@that"


def test_when_you_next_cast_is_a_delay_of_one_event() -> None:
    drafted, delayed = draft("chandra, the firebrand", "abilities", 1)
    assert drafted == "Ability::activated(Cost::loyalty(-2)).effect(&delay($DELAYED0))"
    assert delayed == [
        "Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())"
        ".next_this_turn()).effect(&copy_spell(Objects::TriggeredOn))"
    ]


def test_until_your_next_turn() -> None:
    drafted, _ = draft("sly instigator", "abilities")
    assert drafted.count("Duration::UntilYourNextTurn") == 1


def test_for_as_long_as_it_has_the_counter() -> None:
    drafted, _ = draft("aven mimeomancer", "triggers")
    assert "Duration::WhileAffectedHas(CounterKind::Feather)" in drafted


def test_a_batched_attack_until_your_next_turn_is_rejected() -> None:
    with pytest.raises(Unsupported) as error:
        draft("garruk, curse breaker", "abilities", 2)
    assert error.value.node_kind == "trigger:Attacks.batched"
