"""Divided damage and distributed counters (`b5_divide`): Rolling Thunder, Abzan Charm,
Elven Rite, Fury, and rejected Fireball (`distribute:EvenSplitDamage`)."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import compose, triggers

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b5-divide.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def spell(card: str, index: int, description: str = "") -> phase_draft.Ability:
    raw = CARDS[card]["abilities"][index]  # type: ignore[index]
    build = phase_draft.Build(description=description)
    return compose.ability(raw, build)


def test_rolling_thunder_x_divided_damage() -> None:
    drafted = spell("Rolling Thunder", 0)
    assert drafted.effects == ("deal_x_divided()",)
    assert drafted.targets == (
        "TargetSpec::up_to_x(TargetKind::PermanentOrPlayer, Filter::Any)",
    )


def test_abzan_charm_mode_3_distributes_counters() -> None:
    modes: list[str] = CARDS["Abzan Charm"]["modal"]["mode_descriptions"]  # type: ignore[index]
    drafted = spell("Abzan Charm", 2, modes[2])
    assert drafted.effects == ("distribute_counters(CounterKind::PlusOne, 2)",)
    assert drafted.targets == ("TargetSpec::creature().range(1, 2)",)


def test_elven_rite_distributes_counters() -> None:
    drafted = spell("Elven Rite", 0)
    assert drafted.effects == ("distribute_counters(CounterKind::PlusOne, 2)",)
    assert drafted.targets == ("TargetSpec::creature().range(1, 2)",)


def test_fury_etb_divided_damage() -> None:
    raw = CARDS["Fury"]["triggers"][0]  # type: ignore[index]
    build = phase_draft.Build()
    drafted = triggers.triggered(raw, build)
    assert drafted.effects == ("deal_divided(4)",)
    assert drafted.targets == (
        "TargetSpec::permanent(Filter::AnyOf(&[Filter::Types(Types::CREATURE), "
        "Filter::Types(Types::PLANESWALKER)])).range(0, 4)",
    )


def test_fireball_even_split_damage_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        spell("Fireball", 0)
    assert raised.value.node_kind == "distribute:EvenSplitDamage"


def test_distribute_without_target_is_rejected() -> None:
    raw = dict(CARDS["Elven Rite"]["abilities"][0])  # type: ignore[index,arg-type]
    raw["effect"] = dict(raw["effect"], target=None)  # type: ignore[arg-type]
    with pytest.raises(phase_draft.Unsupported) as raised:
        compose.ability(raw, phase_draft.Build())
    assert raised.value.node_kind == "distribute.target"


def test_positive_x_cannot_be_divided_among_zero_targets() -> None:
    raw = dict(CARDS["Rolling Thunder"]["abilities"][0])  # type: ignore[index,arg-type]
    raw["multi_target"] = {"min": 0, "max": None}
    with pytest.raises(phase_draft.Unsupported) as raised:
        compose.ability(raw, phase_draft.Build())
    assert raised.value.node_kind == "ability.multi_target"
