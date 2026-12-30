"""The costs of mana that a card's rule gives spells, as Amazing Spider-Man gives web-slinging,
Tannuk gives warp and Leyline of Mutation gives a cost that no keyword names: which one a Cast
pays, for the oracle exporters."""

from __future__ import annotations

from typing import cast

from .card_facts import Cards, Json, Unsupported
from .casting_facts import (
    GIVEN_COST,
    GIVEN_COST_FROM,
    GIVEN_WARP,
    KEYED,
    UNLISTED_WAY,
)

# The keywords the scenario tool names a cost with that no keyword of the game names
# (`GrantedKeyword::Cost`, `GrantedKeyword::CostFrom`).
UNNAMED: tuple[str, str] = ("Cost", "CostFrom")

# The keywords whose given cost XMage offers in the menu of alternative costs that the regular
# spell ability opens, named as a printed one is ("Cast with Prowl"), and not as a spell ability.
IN_THE_COST_MENU: tuple[str, str] = ("Evoke", "Prowl")


def all_given(cards: Cards) -> set[tuple[str, str]]:
    """The keyword and the mana of each cost that the rules of a game's cards give."""
    return {
        (cast(str, cost["keyword"]), cast(str, cost["mana"]))
        for faces in cards.faces.values()
        for face in faces
        for cost in cast(list[Json], face.get("gives_keyed", []))
    }


def escape_threshold(cards: Cards, costs: int) -> int:
    """The cards a graveyard must hold, the one cast among them, for a cast with escape that pays
    `costs`. The escape that a resolved effect gives exiles as many others as its card says, and
    any other escape of the card pool that an effect gives exiles three."""
    if costs & UNLISTED_WAY != GIVEN_COST_FROM:
        return 4
    exiled = {
        cast(int, cost["exiles"])
        for faces in cards.faces.values()
        for face in faces
        for cost in cast(list[Json], face.get("gives_keyed", []))
        if cost.get("exiles") is not None
    }
    return 1 + max(exiled, default=2)


def refuse_madness_choice(cards: Cards) -> None:
    """Refuses, for XMage, the pick of which of two madness abilities exiles a card. Vellum names
    the card for its own and the giver for the other, where XMage lists both under the card's name,
    and its TestPlayer takes no scripted pick of one."""
    if any(keyword == "Madness" for keyword, _ in all_given(cards)):
        raise Unsupported("a choice between two madness abilities")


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
    the spell, or None if the cast pays no such cost. A game's cards give at most one such cost of
    warp, one of another keyword, one that no keyword names and one of those for spells cast from
    a named zone. One that no keyword names may be paid beside the options the card lists.
    """
    code = costs & UNLISTED_WAY
    if code == GIVEN_WARP:
        named = {"Warp"}
    elif code & GIVEN_COST == GIVEN_COST:
        if code != GIVEN_COST:
            raise Unsupported(f"a cost given to {card} with a granted retrace")
        named = {"Cost"}
    elif code == GIVEN_COST_FROM:
        # A madness or a beam me up given for the card's mana cost, or a miracle, an evoke or a
        # flashback given for a cost of its own, takes the same place where no such cost is.
        named = {
            "CostFrom",
            "Madness",
            "BeamMeUp",
            "Miracle",
            "Evoke",
            "Escape",
            "Flashback",
        }
    elif code & KEYED == KEYED:
        named = {
            keyword
            for keyword, _ in all_given(cards)
            if keyword
            not in (
                "Warp",
                "Madness",
                "BeamMeUp",
                "Miracle",
                "Evoke",
                "Escape",
                "Flashback",
                *UNNAMED,
            )
        }
    else:
        return None
    given = {(k, mana) for k, mana in all_given(cards) if k in named}
    if len(given) != 1 or costs != code and not {k for k, _ in given} <= set(UNNAMED):
        raise Unsupported(f"a cost given to {card} with another cost")
    return given.pop()
