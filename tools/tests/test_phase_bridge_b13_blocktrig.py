"""Block and unblocked attack triggers (`bridge/b13_blocktrig.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-blocktrig.json"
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


def test_blocks_or_becomes_blocked() -> None:
    assert read("raging gorilla")[0] == [
        "Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(this(), "
        "&[Modification::ModifyPt(2, -2)], Duration::EndOfTurn))"
    ]


def test_destroying_the_other_creature_at_end_of_combat_is_delayed() -> None:
    drafted, build = read("dread specter")
    assert drafted == [
        "Ability::triggered(&const { Trigger::blocks_or_becomes_blocked_by(&const { "
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Not(&Filter::Colors(Colors::BLACK))]) }) })"
        ".effect(&delay_with($DELAYED0, Objects::TriggeredOn))"
    ]
    assert build.delayed == [
        "Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)"
        ".next()).effect(&destroy(Objects::Carried))"
    ]


def test_it_is_the_enchanted_creature() -> None:
    assert read("ferocity")[0] == [
        "Ability::triggered(&const { Trigger::of("
        "vellum_card::TriggerEvent::BlocksOrBecomesBlocked { by: None }, "
        "vellum_card::Subject::AttachedTo) }).effect(&may(you(), "
        "&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)))"
    ]


def test_attacks_and_is_not_blocked() -> None:
    assert read("eternal of harsh truths")[0] == [
        "Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&draw(you(), 1))"
    ]


def test_battalion_names_itself() -> None:
    assert read("bomber corps")[0] == [
        "Ability::triggered(&Trigger::BATTALION).target(&TargetSpec::any_target())"
        ".effect(&deal_damage_to_any_target(1))"
    ]


def test_wording_that_says_more_than_the_event_is_refused() -> None:
    said = "Whenever ~ attacks and isn't blocked alone, draw a card."
    assert rejection("eternal of harsh truths", description=said) == (
        "trigger:AttackerUnblocked.wording"
    )
    more = "Whenever ~ blocks or becomes blocked alone, it gets +2/-2."
    assert rejection("raging gorilla", description=more) == (
        "trigger:BlocksOrBecomesBlocked.wording"
    )


def test_that_creature_is_the_other_one() -> None:
    assert read("ornery goblin")[0] == [
        "Ability::triggered(&const { Trigger::blocks_or_becomes_blocked_by("
        "&Filter::Types(Types::CREATURE)) }).effect(&Effect::DealDamage { to: "
        "Recipients::Permanents(Objects::TriggeredOn), amount: Amount::Fixed(1) })"
    ]


def test_a_borrowed_subtype_filter_has_its_own_const_block() -> None:
    other = {
        "type": "Typed",
        "type_filters": [{"Subtype": "Vampire"}],
        "controller": None,
        "properties": [],
    }
    said = "Whenever ~ blocks or becomes blocked by a Vampire, ~ deals 1 damage to that creature."
    changed = read("ornery goblin", description=said, valid_target=other)[0][0]
    assert "const { Filter::Subtype(Subtype::Vampire) }" in changed
