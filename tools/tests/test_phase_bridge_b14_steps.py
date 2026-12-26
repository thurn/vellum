"""Step, attack, block and entry triggers (`bridge/b14_steps.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-steps.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int = 0, **changes: object) -> str:
    """The trigger's constant, if it needs one, and the builder drafted from one of the
    card's triggers without its effect, with `changes` to the trigger's fields after the
    drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["triggers"])[index]
    build = Build(oracle_lines=lines.splitlines())
    drafted = abilities({**raw, **changes}, build)
    builder = drafted[0].expression().split(".effect(")[0].split(".target(")[0]
    return " ".join([*build.statics, builder])


def rejection(card: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, index, **changes)
    return raised.value.node_kind


def test_each_of_your_postcombat_main_phases() -> None:
    assert read("kirri, talented sprout") == (
        "Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You))"
    )


def test_one_or_more_attack_a_player() -> None:
    assert read("attuma, atlantean warlord") == (
        "Ability::triggered(&const { Trigger::attack_with(Players::You, Filter::Subtype(Subtype::Merfolk), Declared::at_least(1).at_player()) })"
    )


def test_any_creatures_attack() -> None:
    assert read("duelist's heritage") == (
        "Ability::triggered(&const { Trigger::attack_with(Players::EachPlayer, Filter::Types(Types::CREATURE), Declared::at_least(1)) })"
    )


def test_creatures_attack_you() -> None:
    assert read("orim's prayer") == (
        "Ability::triggered(&const { Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you()) })"
    )


def test_a_creature_you_control_becomes_blocked() -> None:
    assert read("close quarters") == (
        "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::BecomesBlocked{ by: None }, vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))); Ability::triggered(&TRIGGER_0)"
    )


def test_enters_untapped() -> None:
    assert read("gingerbread cabin") == (
        "Ability::triggered(&Trigger::ENTERS_UNTAPPED)"
    )


def test_attacks_you_or_your_planeswalkers() -> None:
    assert read("isperia, supreme judge") == (
        "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::Attacks, vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), Filter::AttackingYouOrYourPlaneswalkers]))); Ability::triggered(&TRIGGER_0)"
    )


def test_a_neighbouring_shape_is_refused() -> None:
    assert rejection("attuma, atlantean warlord", attack_target_filter="NoSuchKind")
    assert rejection("maddening wind", valid_target={"type": "NoSuchKind"})
