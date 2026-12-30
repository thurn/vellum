"""The order in which a player's lands are tapped for XMage's Drain Power."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import xmage_classes, xmage_tap_each
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_trace import Position


def emitted(monkeypatch: pytest.MonkeyPatch, taps: list[str], effect: str) -> list[str]:
    def uses(card: str, name: str) -> bool:
        return card == "Drain Power" and name == effect

    monkeypatch.setattr(xmage_classes, "uses", uses)
    lines: list[str] = []
    before = cast(Position, SimpleNamespace(stack=[{"name": "Drain Power"}], taps=[]))
    after = cast(Position, SimpleNamespace(stack=[], taps=taps))
    exporter = SimpleNamespace(
        actions=[
            {"action": "Cast", "player": 0},
            {
                "action": "Answer",
                "player": 0,
                "pick": {"pick": "Player", "player": 1},
            },
            {"action": "Resolve"},
        ],
        trace=[before, before, before, after],
        index=2,
        player=lambda seat: f"player{'AB'[seat]}",
        emit=lines.append,
    )
    xmage_tap_each.resolving(cast(Exporter, exporter), before)
    return lines


def test_the_targeted_player_names_each_land(monkeypatch: pytest.MonkeyPatch) -> None:
    assert emitted(monkeypatch, ["Swamp", "Mountain"], xmage_tap_each.EFFECT) == [
        'setChoice(playerB, "Swamp");',
        'setChoice(playerB, "Mountain");',
    ]


def test_one_land_or_another_effect_asks_nothing(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    assert emitted(monkeypatch, ["Swamp"], xmage_tap_each.EFFECT) == []
    assert emitted(monkeypatch, ["Swamp", "Mountain"], "OtherEffect") == []
