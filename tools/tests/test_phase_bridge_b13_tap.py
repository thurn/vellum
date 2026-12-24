""" "Tap target creature" as Phase writes it now, a `SetTapState`, fed Phase's own JSON
for each card."""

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

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-tap.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(
    card: str, list_name: str, index: int = 0, **changes: object
) -> tuple[str, Build]:
    """The ability drafted from one of the card's `triggers` or `abilities`, with
    `changes` to its fields after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = {**cast(list[Json], entry[list_name])[index], **changes}
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    if list_name == "triggers":
        [drafted] = abilities(raw, build)
    else:
        drafted = ability(raw, build)
    return drafted.expression(), build


def rejection(card: str, list_name: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, list_name, index, **changes)
    return raised.value.node_kind


def test_up_to_two_target_creatures_are_tapped() -> None:
    assert read("repel the darkness", "abilities")[0] == (
        "Ability::spell().target(&TargetSpec::up_to(2, TargetKind::Permanent, "
        "Filter::Types(Types::CREATURE)))"
        ".effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))"
    )


def test_a_tap_keeps_the_instruction_after_it() -> None:
    assert read("pressure point", "abilities")[0] == (
        "Ability::spell().target(&TargetSpec::creature())"
        ".effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))"
    )


def test_an_activated_tap_of_an_opponents_creature() -> None:
    assert read("inquisitor greyfax", "abilities")[0] == (
        'Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))'
        ".target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::EachOpponent)])))"
        ".effect(&sequence(&[Effect::Tap(target()), investigate()]))"
    )


def test_tapping_all_creatures_stays_unread() -> None:
    assert rejection("mu yanling", "abilities", 2) == "effect:TapAll"
