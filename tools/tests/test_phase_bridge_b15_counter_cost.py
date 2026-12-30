"""Costs of X, any number of or all the counters of a kind (`bridge/b15_counter_cost.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b15-counter-cost.json"
)
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int, entry: Json | None = None) -> str:
    """The activated ability at `index`, after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card] if entry is None else entry)
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["abilities"])[index]
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    build.card_type = entry.get("card_type")
    return ability(raw, build).expression()


def test_mana_for_each_of_any_number_of_counters() -> None:
    assert read("fountain of cho", 1) == (
        "Ability::mana_of(Cost::of_parts(&[CostPart::TAP, "
        "CostPart::remove_any_number(CounterKind::Storage)]), "
        "&[Term::counted(ManaColor::White, Amount::Paid(PaidAmount::CountersPaid))])"
    )


def test_mana_and_an_additional_mana_for_each_counter() -> None:
    assert read("black mana battery", 1) == (
        "Ability::mana_of(Cost::of_parts(&[CostPart::TAP, "
        "CostPart::remove_any_number(CounterKind::Charge)]), "
        "&[Term::one(ManaColor::Black), "
        "Term::counted(ManaColor::Black, Amount::Paid(PaidAmount::CountersPaid))])"
    )


def test_x_mana_in_any_combination() -> None:
    assert read("molten slagheap", 2) == (
        'Ability::mana_of(Cost::of(mana("{1}"), '
        "&[CostPart::remove_x(CounterKind::Storage)]), "
        "&[Term::counted_each_of((1 << ManaColor::Black.index()) | "
        "(1 << ManaColor::Red.index()), Amount::X)])"
    )
    assert "Term::counted_each_of(0b1_1111, Amount::X)" in read(
        "crucible of the spirit dragon", 2
    )
    assert "Term::counted_of_one_color(Amount::X)" in read("petalmane baku", 0)


def test_x_damage_for_x_counters() -> None:
    drafted = read("cruel sadist", 1)
    assert "CostPart::remove_x(CounterKind::PlusOne)" in drafted
    assert "amount: Amount::X" in drafted


def test_an_effect_counts_the_counters_removed() -> None:
    assert read("essence bottle", 1) == (
        "Ability::activated(Cost::of_parts(&[CostPart::TAP, "
        "CostPart::remove_all(CounterKind::Elixir)]))"
        ".effect(&Effect::GainLife { player: you(), "
        "amount: Amount::Times(2, &Amount::Paid(PaidAmount::CountersPaid)) })"
    )
    assert "amount: Amount::Paid(PaidAmount::CountersPaid)" in read(
        "geistflame reservoir", 0
    )
    # The token made first is not what "removed this way" counts.
    assert "count: Amount::Paid(PaidAmount::CountersPaid)" in read("geometric nexus", 0)


def test_a_loyalty_ability_costs_x() -> None:
    assert read("chandra, flamecaller", 2).startswith(
        "Ability::activated(Cost::loyalty_x())"
    )


@pytest.mark.parametrize(
    "printed",
    [
        "Remove any number of storage counters from target land",
        "Remove X storage counters from this land",
    ],
)
def test_a_cost_in_other_words_is_refused(printed: str) -> None:
    entry = copy.deepcopy(CARDS["fountain of cho"])
    text = str(entry["oracle_text"])
    said = "Remove any number of storage counters from this land"
    assert said in text
    entry["oracle_text"] = text.replace(said, printed)
    with pytest.raises(Unsupported) as refusal:
        read("fountain of cho", 1, entry)
    assert refusal.value.node_kind == "RemoveCounter.target"


def test_a_counter_type_of_another_form_is_refused() -> None:
    entry = copy.deepcopy(CARDS["fountain of cho"])
    cost = cast(Json, cast(list[Json], entry["abilities"])[1]["cost"])
    cast(list[Json], cost["costs"])[1]["counter_type"] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported):
        read("fountain of cho", 1, entry)
