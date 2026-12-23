"""The keyword costs that a card's rule gives spells, as Amazing Spider-Man gives web-slinging
and Tannuk gives warp: which one a Cast pays, for the oracle exporters."""

from __future__ import annotations

from typing import cast

from .card_facts import Cards, Json, Unsupported
from .casting_facts import ESCAPE, FREE, GIVEN_WARP, GRANTED_MAYHEM, KEYED

# The bits of the code of a way of casting that no face lists.
UNLISTED: int = FREE | ESCAPE | GRANTED_MAYHEM


def all_given(cards: Cards) -> set[tuple[str, str]]:
    """The keyword and the mana of each cost that the rules of a game's cards give."""
    return {
        (cast(str, cost["keyword"]), cast(str, cost["mana"]))
        for faces in cards.faces.values()
        for face in faces
        for cost in cast(list[Json], face.get("gives_keyed", []))
    }


def printed_beside_given(cards: Cards, card: str, costs: int, face: int) -> str | None:
    """The mana of the keyword cost a Cast's `costs` pays where the card prints it and a rule of
    another card gives the same keyword for another cost, which the oracle may offer too.
    """
    if given_keyed(cards, card, costs) is not None:
        return None
    given = {keyword for keyword, _ in all_given(cards)}
    for option in cards.casting(card, face):
        if costs & (1 << cast(int, option["bit"])) and option["keyword"] in given:
            mana = cast(Json, option["cost"]).get("mana")
            return None if mana is None else cast(str, mana)
    return None


def given_keyed(cards: Cards, card: str, costs: int) -> tuple[str, str] | None:
    """The keyword and the mana of the cost a Cast's `costs` pays where a rule gives it to
    the spell, or None if the cast pays no such cost. A game's cards give
    at most one such cost of warp, and one of another keyword."""
    if costs & UNLISTED == GIVEN_WARP:
        bits, warp = GIVEN_WARP, True
    elif costs & KEYED == KEYED:
        bits, warp = KEYED, False
    else:
        return None
    given = {
        (keyword, mana)
        for keyword, mana in all_given(cards)
        if (keyword == "Warp") == warp
    }
    if costs != bits or len(given) != 1:
        raise Unsupported(f"a keyword cost given to {card} with another cost")
    return given.pop()
