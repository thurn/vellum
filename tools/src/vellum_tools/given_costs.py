"""The keyword costs that a card's rule gives spells, as Amazing Spider-Man gives web-slinging:
which one a Cast pays, for the oracle exporters."""

from __future__ import annotations

from typing import cast

from .card_facts import Cards, Json, Unsupported
from .casting_facts import KEYED


def given_keyed(cards: Cards, card: str, costs: int) -> tuple[str, str] | None:
    """The keyword and the mana of the cost a Cast's `costs` pays where a rule gives it to
    the spell, or None if the cast pays no such cost. A game's cards give
    at most one such cost."""
    if costs & KEYED != KEYED:
        return None
    given = {
        (cast(str, cost["keyword"]), cast(str, cost["mana"]))
        for faces in cards.faces.values()
        for face in faces
        for cost in cast(list[Json], face.get("gives_keyed", []))
    }
    if costs != KEYED or len(given) != 1:
        raise Unsupported(f"a keyword cost given to {card} with another cost")
    return given.pop()
