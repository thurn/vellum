"""The answers of a script that Forge is not told, as it never asks for them."""

from __future__ import annotations

from vellum_tools.forge_orders import not_told

ROOM = {"pick": "Card", "card": "Charred Foyer // Warped Space"}


def test_forge_is_not_told_whose_offer_a_cast_uses() -> None:
    actions: list[dict[str, object]] = [
        {"action": "Cast", "player": 0, "card": "Shivan Dragon"},
        {"action": "Answer", "player": 0, "kind": "ChooseObject", "pick": ROOM},
        {"action": "Answer", "player": 0, "kind": "ChooseObject", "pick": ROOM},
    ]
    trace: list[dict[str, object]] = [
        {"purpose": "priority"},
        {"purpose": "offer-to-use"},
        {"purpose": "sacrifice"},
    ]
    assert not_told(actions, trace, {}) == {1}
