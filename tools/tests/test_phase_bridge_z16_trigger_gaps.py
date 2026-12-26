"""Trigger events the vocabulary already says (`bridge/z16_trigger_gaps.py`), fed Phase's
own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-z16-trigger-gaps.json"
)
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def triggered(card: str) -> list[tuple[str, tuple[str, ...]]]:
    result = candidates(CARDS[card])
    assert [clause.reason for clause in result.rejected] == []
    return [
        (each.ability.builder, each.ability.effects)
        for each in result.abilities
        if "triggered(" in each.ability.builder
    ]


def blocks(what: str, who: str) -> str:
    return (
        "Ability::triggered(&const { Trigger::of("
        f"vellum_card::TriggerEvent::Blocks {{ what: {what} }}, "
        f"vellum_card::Subject::{who}) }})"
    )


CREATURE = "Filter::Types(Types::CREATURE)"


@pytest.mark.parametrize(
    ("card", "builder", "effect"),
    (
        (
            "drake haven",
            "Ability::triggered(&Trigger::discards(Players::You))",
            'sequence(&[may_pay(you(), mana("{1}")), '
            "if_then(if_you_do(), &create_tokens(you(), &DRAKE, 1))])",
        ),
        (
            "archfiend of ifnir",
            "Ability::triggered(&const { Trigger::of("
            "vellum_card::TriggerEvent::Discards, "
            "vellum_card::Subject::Another(Filter::Any)).whose(Players::You) })",
            f"add_counters(permanents(Filter::All(&[{CREATURE}, "
            "Filter::Whose(&Players::EachOpponent)])), CounterKind::MinusOne, 1)",
        ),
        (
            "burning-tree shaman",
            "Ability::triggered(&Trigger::activates(Players::EachPlayer))",
            "deal_damage_to(that_player(), 1)",
        ),
        (
            "rings of brighthearth",
            "Ability::triggered(&Trigger::activates(Players::You))",
            'sequence(&[may_pay(you(), mana("{2}")), '
            "if_then(if_you_do(), &copy_spell(Objects::TriggeredOn))])",
        ),
        (
            "battle strain",
            blocks("None", f"A({CREATURE})"),
            "deal_damage_to(Players::ControllerOf(Objects::TriggeredOn), 1)",
        ),
        (
            "dwindle",
            blocks("None", "AttachedTo"),
            "destroy(Objects::TriggeredOn)",
        ),
        (
            "shield of the righteous",
            blocks(f"Some(&{CREATURE})", "AttachedTo"),
            "skip_next_untap(Objects::TriggeredOn)",
        ),
    ),
)
def test_the_event_and_its_effect(card: str, builder: str, effect: str) -> None:
    assert (builder, (effect,)) in triggered(card)


@pytest.mark.parametrize(
    "card",
    (
        "sorin, solemn visitor",
        "rat king, pale piper",
        "radagast, wizard of wilds",
        "sontaran general",
    ),
)
def test_a_repeated_target_zone_or_mode_header_is_read(card: str) -> None:
    assert candidates(CARDS[card]).rejected == ()


@pytest.mark.parametrize(
    ("card", "field"),
    (
        ("drake haven", "valid_target"),
        ("burning-tree shaman", "condition"),
        ("battle strain", "valid_target"),
    ),
)
def test_an_unknown_node_is_refused(card: str, field: str) -> None:
    entry = copy.deepcopy(CARDS[card])
    cast(list[Json], entry["triggers"])[0][field] = {"type": "NoSuchKind"}
    assert candidates(entry).rejected
