"""Signed changes to power and toughness by an amount: "gets -X/-X"."""

import copy
import json
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import effects, statics

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1-signed-pt.json"
CARDS: dict[str, Any] = json.loads(FIXTURE.read_text())


def static_parts(card: str, description: str | None = None) -> list[str]:
    """The Vellum modifications of the card's one static ability."""
    (ability,) = CARDS[card]["static_abilities"]
    build = phase_draft.Build(description=description or str(ability["description"]))
    return [statics.modification(m, build) for m in ability["modifications"]]


def pump(effect: dict[str, Any], description: str) -> str:
    build = phase_draft.Build(description=description)
    return effects.effect(
        phase_draft.Node(copy.deepcopy(effect), "effect"), build, "UntilEndOfTurn"
    )


def death_wind() -> tuple[dict[str, Any], str]:
    (ability,) = CARDS["Death Wind"]["abilities"]
    return ability["effect"], str(ability["description"])


def test_your_life_total_lowers_each_side() -> None:
    assert static_parts("Death's Shadow") == [
        "Modification::pt_by(&Amount::Life(Players::You), &Amount::Fixed(0), PtSigns::Minus)",
        "Modification::pt_by(&Amount::Fixed(0), &Amount::Life(Players::You), PtSigns::Minus)",
    ]


def test_another_players_life_total_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        static_parts(
            "Death's Shadow", "~ gets -X/-X, where X is an opponent's life total."
        )
    assert raised.value.node_kind == "statics:LifeTotal@other-player"


def test_a_factor_of_zero_is_rejected() -> None:
    (ability,) = CARDS["Death's Shadow"]["static_abilities"]
    zero = copy.deepcopy(ability["modifications"][0])
    zero["value"]["factor"] = 0
    build = phase_draft.Build(description=str(ability["description"]))
    with pytest.raises(phase_draft.Unsupported) as raised:
        statics.modification(zero, build)
    assert raised.value.node_kind == "Multiply.factor:0"


def test_a_minus_x_pump_lowers_by_the_spells_x() -> None:
    effect, description = death_wind()
    assert pump(effect, description) == (
        "modify(target(), &[Modification::minus_pt_by(&Amount::X, &Amount::X)], "
        "Duration::EndOfTurn)"
    )


def test_a_plus_x_pump_raises() -> None:
    effect, _ = death_wind()
    raised = {**effect, "power": {"type": "Variable", "value": "X"}}
    raised["toughness"] = {"type": "Variable", "value": "X"}
    assert "Modification::plus_pt_by(&Amount::X, &Amount::X)" in pump(
        raised, "Target creature gets +X/+X until end of turn."
    )


def test_a_variable_that_is_not_x_is_rejected() -> None:
    # Putrid Cyclops: "gets -X/-X until end of turn, where X is that card's mana value".
    (trigger,) = CARDS["Putrid Cyclops"]["triggers"]
    effect = trigger["execute"]["sub_ability"]["sub_ability"]["effect"]
    with pytest.raises(phase_draft.Unsupported) as raised:
        pump(effect, str(trigger["description"]))
    assert raised.value.node_kind == "Pump:Variable"


def test_x_that_the_text_defines_is_rejected() -> None:
    effect, _ = death_wind()
    with pytest.raises(phase_draft.Unsupported) as raised:
        pump(
            effect,
            "Target creature gets -X/-X, where X is the number of cards in your hand.",
        )
    assert raised.value.node_kind == "Pump:Variable@where"


def hoplite() -> tuple[dict[str, Any], str]:
    (trigger,) = CARDS["Akroan Hoplite"]["triggers"]
    return trigger["execute"]["effect"], str(trigger["description"])


def test_a_counted_pump_reads_the_amount() -> None:
    (ability,) = CARDS["Aspect of Hydra"]["abilities"]
    result = pump(ability["effect"], str(ability["description"]))
    assert "Modification::plus_pt_by(&Amount::" in result
    assert result.count("Devotion") == 2


def test_a_counted_side_beside_a_fixed_zero() -> None:
    effect, description = hoplite()
    result = pump(effect, description)
    assert "Amount::Fixed(0))" in result
    assert "Modification::plus_pt_by(&Amount::" in result


def test_a_negative_counted_side_lowers() -> None:
    effect, description = hoplite()
    lowered = copy.deepcopy(effect)
    inner = lowered["power"]["value"]
    lowered["power"]["value"] = {"type": "Multiply", "factor": -1, "inner": inner}
    assert "PtSigns::MinusPlus" in pump(lowered, description)


def test_a_counted_side_with_an_unread_field_is_rejected() -> None:
    effect, description = hoplite()
    extra = copy.deepcopy(effect)
    extra["power"]["extra"] = 1
    with pytest.raises(phase_draft.Unsupported):
        pump(extra, description)
