"""Phase's `GainEnergy`, `GivePlayerCounter` and a `PayEnergy` that may be paid."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.bridge.b5_may_pay import paid

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-energy.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, index: int = 0) -> tuple[str, Build]:
    """The expression of the card's `index`th trigger or ability, and its build."""
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(card, [card], False)
    entry = shapes.card(dict(raw), lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"], card_name=card)
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression(), build
    return phase_draft.compose.ability(node, build).expression(), build


def rejected(card: str, field: str) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field)
    return raised.value.node_kind


def energy(count: int) -> str:
    return f"add_player_counters(you(), CounterKind::Energy, {count})"


@pytest.mark.parametrize(
    ("card", "count"), [("Aether Chaser", 2), ("Aethertide Whale", 6)]
)
def test_getting_energy(card: str, count: int) -> None:
    assert draft(card, "triggers")[0] == f"when_enters(&{energy(count)})"


def test_energy_equal_to_an_amount() -> None:
    assert (
        "Effect::AddPlayerCounters { player: you(), kind: CounterKind::Energy, "
        "count: Amount::ManaValue(target()) }"
    ) in draft("Electrosiphon", "abilities")[0]


@pytest.mark.parametrize(
    ("card", "field", "counters"),
    [
        ("Acquired Mutation", "triggers", "defending_player(), CounterKind::Rad, 2"),
        ("Marsh Viper", "triggers", "that_player(), CounterKind::Poison, 2"),
        (
            "Pistus Strike",
            "abilities",
            "controller_of(target()), CounterKind::Poison, 1",
        ),
        ("Phyrexian Vatmother", "triggers", "you(), CounterKind::Poison, 1"),
        ("Hand of the Praetors", "triggers", "target_player(), CounterKind::Poison, 1"),
    ],
)
def test_a_player_gets_counters(card: str, field: str, counters: str) -> None:
    assert f"add_player_counters({counters})" in draft(card, field)[0]


def test_paying_energy() -> None:
    triggers = cast(list[dict[str, object]], CARDS["Aether Chaser"]["triggers"])
    execute = cast(dict[str, dict[str, object]], triggers[1]["execute"])
    assert paid(execute["effect"]["cost"], Build()) == (
        "may_pay_cost",
        "Cost::of(ManaCost::NONE, &[CostPart::PayCounters(CounterKind::Energy, 2)])",
        "pay {E}{E}",
    )


def test_an_unknown_counter_is_refused() -> None:
    raw = json.loads(json.dumps(CARDS["Marsh Viper"]))
    raw["triggers"][0]["execute"]["effect"]["counter_kind"] = "NoSuchKind"
    CARDS["invented"] = raw
    assert rejected("invented", "triggers") == "effect:GivePlayerCounter.counter_kind"
