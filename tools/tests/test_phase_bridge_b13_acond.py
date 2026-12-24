"""A condition on one ability (`bridge/b13_acond.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-acond.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> tuple[dict[str, object], Build]:
    """The card's Phase entry, adapted from the pinned release as the drafter adapts it."""
    raw = copy.deepcopy(CARDS[card])
    text = str(raw["oracle_text"])
    context = render_diff.context_of(card, [card])
    lines = render_diff.strip_reminder_text(text, context).splitlines()
    entry = shapes.card(raw, lines, context)
    return entry, Build(oracle_lines=text.split("\n"), card_type=entry["card_type"])


def node_of(entry: dict[str, object], field: str, index: int) -> dict[str, object]:
    return cast(list[dict[str, object]], entry[field])[index]


def ability(card: str, index: int = 0, **changes: object) -> str:
    entry, build = entry_of(card)
    node = {**node_of(entry, "abilities", index), **changes}
    return phase_draft.ability(node, build).expression()


def trigger(card: str, index: int = 0) -> str:
    entry, build = entry_of(card)
    drafted = phase_draft.triggers.read(node_of(entry, "triggers", index), build)
    assert len(drafted) == 1
    return drafted[0].expression()


def refused(node_kind: str, card: str, field: str, **changes: object) -> None:
    """Drafting the card's first `field` node with `changes` raises `node_kind`."""
    entry, build = entry_of(card)
    node = {**node_of(entry, field, 0), **changes}
    with pytest.raises(Unsupported) as raised:
        if field == "abilities":
            phase_draft.ability(node, build)
        else:
            phase_draft.triggers.read(node, build)
    assert raised.value.node_kind == node_kind


def test_a_condition_wraps_the_instruction() -> None:
    assert ability("idle thoughts") == (
        'Ability::activated(Cost::mana(mana("{2}"))).effect(&if_then('
        "Condition::Compare(Amount::Count(&hand_of(&Players::You)), Comparison::Equal, "
        "Amount::Fixed(0)), &draw(you(), 1)))"
    )


def test_a_condition_names_the_target_the_instruction_adds() -> None:
    assert ability("soul rend").startswith(
        "Ability::spell().target(&TargetSpec::creature()).effect(&sequence(&[if_then("
        "Condition::Is(Objects::Target(SpecIx::new(0)), Filter::Colors(Colors::WHITE)), "
        "&destroy_without_regeneration(target()))"
    )


def test_an_intervening_if_gates_the_whole_trigger() -> None:
    assert trigger("kyoshi warrior exemplars") == (
        "Ability::triggered(&Trigger::ATTACKS).only_if(&Condition::Compare("
        "Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::LAND), "
        "Filter::Whose(&Players::You), Filter::InZone(Zone::Battlefield)]))), "
        "Comparison::AtLeast, Amount::Fixed(8))).effect(&modify(permanents("
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])), "
        "&[Modification::ModifyPt(2, 2)], Duration::EndOfTurn))"
    )


def test_winning_a_clash_is_a_condition() -> None:
    assert trigger("oaken brawler") == (
        "when_enters(&sequence(&[clash_with_an_opponent(), if_then("
        "if_you_win_the_clash(), &add_counters(this(), CounterKind::PlusOne, 1))]))"
    )


def test_winning_without_a_clash_is_refused() -> None:
    refused(
        "condition:EventOutcomeWon",
        "idle thoughts",
        "abilities",
        condition={"type": "EventOutcomeWon"},
    )
