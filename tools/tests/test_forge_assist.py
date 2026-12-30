"""The part of a payment that another player made for a spell with assist."""

from __future__ import annotations

from vellum_tools import forge_assist
from vellum_tools.forge_sources import payment

CAST: dict[str, object] = {"action": "Cast", "player": 0, "card": "Game Plan"}
PAYS: dict[str, object] = {
    "action": "Answer",
    "player": 1,
    "kind": "Mode",
    "pick": {"pick": "Number", "n": 2},
}


def made(source: str) -> dict[str, object]:
    return {"source": source, "color": "Blue", "amount": 1, "restricted": False}


PAID: dict[str, object] = {
    "taps": ["Island", "Swamp", "Forest"],
    "mana": [made("Island"), made("Swamp"), made("Forest")],
    "stack": [{"name": "Game Plan"}],
}


def test_the_helpers_taps_come_first() -> None:
    assert forge_assist.helper_taps(PAID, 2) == 2
    trace: list[dict[str, object]] = [{}, {"purpose": "assist-pay"}, PAID]
    assert payment(CAST, [CAST, PAYS, {"action": "Resolve"}], trace, 0) == [
        (2, "Forest")
    ]


def test_a_cast_that_was_undone_left_the_stack_and_tapped_nothing() -> None:
    assert forge_assist.undone({"stack": [], "taps": []}, "Game Plan")
    assert not forge_assist.undone(PAID, "Game Plan")
