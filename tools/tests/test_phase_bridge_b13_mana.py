"""Mana abilities and effects that make several mana (`bridge/b13_mana.py`)."""

import copy
import json
from pathlib import Path
from typing import Any

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-mana.json"
CARDS: dict[str, Any] = json.loads(FIXTURE.read_text())


def proposal(name: str, phase: Any = None, oracle: str | None = None) -> draft.Draft:
    record = copy.deepcopy(CARDS[name]["record"])
    entry = copy.deepcopy(phase if phase is not None else CARDS[name]["phase"])
    if oracle is not None:
        record["faces"][0]["oracle_text"] = oracle
    return draft.compose(record, entry, tuple)


def expression(name: str) -> str:
    drafted = proposal(name)
    assert drafted.complete, drafted.unresolved
    return drafted.expression


def test_two_colorless_is_one_set() -> None:
    assert (
        "    Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),\n"
        in expression("Sol Ring")
    )


def test_four_mana_of_one_kind_is_one_set() -> None:
    phase = copy.deepcopy(CARDS["Sol Ring"]["phase"])
    oracle = "{T}: Add {G}{G}{G}{G}."
    phase["oracle_text"] = phase["abilities"][0]["description"] = oracle
    phase["abilities"][0]["effect"]["produced"] = {
        "colors": ["Green"] * 4,
        "type": "Fixed",
    }
    drafted = proposal("Sol Ring", phase, oracle)
    assert drafted.complete, drafted.unresolved
    assert (
        "Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 4))" in drafted.expression
    )


def test_two_colors_are_two_terms() -> None:
    assert (
        'Ability::mana_of(Cost::of(mana("{1}"), &[CostPart::TAP]), '
        "&[Term::one(ManaColor::Blue), Term::one(ManaColor::Black)]),"
        in expression("Dimir Signet")
    )


def test_an_amount_of_one_color_is_counted() -> None:
    assert (
        "Ability::mana_of(Cost::TAP, &[Term::counted(ManaColor::Green, "
        "Amount::Power(Objects::This))])," in expression("Marwyn, the Nurturer")
    )
    assert (
        "Term::counted(ManaColor::Red, Amount::Greatest(Stat::Power, "
        "&permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You), Filter::EnteredThisTurn]))))"
        in expression("Alena, Kessig Trapper")
    )


def test_a_counted_effect_adds_one_color() -> None:
    assert (
        "Ability::spell().effect(&add_mana_of_kind(you(), ManaColor::Red, "
        "Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))))),"
        in expression("Brightstone Ritual")
    )


def test_five_colors_are_five_terms() -> None:
    assert (
        "&[Term::one(ManaColor::White), Term::one(ManaColor::Blue), "
        "Term::one(ManaColor::Black), Term::one(ManaColor::Red), "
        "Term::one(ManaColor::Green)]" in expression("Kaleidostone")
    )
