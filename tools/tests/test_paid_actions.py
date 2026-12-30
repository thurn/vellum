"""How the oracle scripts take an action that a card lets its controller pay for again and again,
as Guardian Angel does (`ScenarioCardData.grants_paid_action`)."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import forge, xmage
from vellum_tools.card_facts import Cards, Json, Unsupported

PAYS: Json = {"action": "CancelDelayed", "player": 1, "card": "Guardian Angel"}


def cards(paid_action: bool) -> Cards:
    ability = {"index": "Own 1", "kind": "Triggered", "paid_action": paid_action}
    return Cards(
        {
            "Guardian Angel": {
                "faces": [{"name": "Guardian Angel", "abilities": [ability]}]
            }
        }
    )


def test_forge_activates_the_effect_that_the_card_left() -> None:
    step = cast("dict[str, object]", forge.step(dict(PAYS), cards(True)))
    assert (step["op"], step["player"], step["card"]) == (
        "activate",
        1,
        "Guardian Angel",
    )
    assert step["of_effect"] is True


def test_forge_cannot_pay_to_stop_a_delayed_ability() -> None:
    with pytest.raises(Unsupported):
        forge.step(dict(PAYS), cards(False))


def test_xmage_takes_the_special_action_of_that_card() -> None:
    emitted: list[str] = []
    stand_in = SimpleNamespace(
        player=lambda seat: "playerB",
        prepare=lambda who, p: None,
        pay=lambda who, p, source: None,
        at=lambda p: "1, PhaseStep.PRECOMBAT_MAIN",
        emit=emitted.append,
    )
    xmage.Exporter.special_action(
        cast(Any, stand_in),
        dict(PAYS),
        cast(Any, SimpleNamespace(stack=[])),
        "Prevent the next ",
    )
    [line] = emitted
    assert "1, PhaseStep.PRECOMBAT_MAIN, playerB" in line
    assert 'getRule().contains("Prevent the next ")' in line
    assert 'getName().equals("Guardian Angel")' in line
