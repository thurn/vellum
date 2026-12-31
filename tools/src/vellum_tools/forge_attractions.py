"""The Attraction decks and sticker sheets of a scenario (CR 718, 123), as Forge's harness deals
them.

Vellum dumps each deck as the numbers of its printings, top first. A number is a row of
data/supplements.json, whose set and collector number name the printing to Forge, since a name
alone does not say which of its numbers are lit up.
"""

import json
from functools import cache
from typing import cast

from .oracle_errors import Unsupported
from .supplements import CATALOG

type JsonObject = dict[str, object]


@cache
def catalog() -> JsonObject:
    return cast(JsonObject, json.loads(CATALOG.read_text()))


def printings() -> list[JsonObject]:
    """Every printing of an Attraction, each at its number."""
    return cast(list[JsonObject], catalog()["attractions"])


def printing(number: int) -> JsonObject:
    if not 0 <= number < len(printings()):
        raise Unsupported(f"an Attraction printing numbered {number}, which is none")
    return printings()[number]


def sheet_name(number: int) -> str:
    sheets = cast(list[JsonObject], catalog()["sheets"])
    for sheet in sheets:
        if sheet["number"] == number:
            return cast(str, sheet["name"])
    raise Unsupported(f"a sticker sheet numbered {number}, which is none")


def sheet_setup(setup: JsonObject) -> list[list[str]] | None:
    """Each seat's sticker sheets by name, in the order given, or None if no seat has one."""
    seats = [
        [
            sheet_name(number)
            for number in cast(
                list[int],
                cast(JsonObject, player.get("supplement", {})).get("sheets", []),
            )
        ]
        for player in cast(list[JsonObject], setup["players"])
    ]
    return seats if any(seats) else None


def opened(player: JsonObject) -> list[JsonObject]:
    """The Attractions that start on the battlefield, each the first printing of its name, as
    Vellum's setup deals them. GameState finds no such card, since it reads the common cards.
    """
    found = []
    for permanent in cast(list[JsonObject], player.get("battlefield", [])):
        if permanent.get("token"):
            continue
        prints = (card for card in printings() if card["name"] == permanent["card"])
        if (card := next(prints, None)) is not None:
            found.append(card)
    return found


def named(card: JsonObject) -> JsonObject:
    """A printing as the harness finds it."""
    return {
        "name": card["name"],
        "set": cast(str, card["set"]).upper(),
        "number": card["collector_number"],
    }


def opened_setup(setup: JsonObject) -> list[list[JsonObject]] | None:
    """Each seat's Attractions on the battlefield, or None if no seat has one."""
    players = cast(list[JsonObject], setup["players"])
    seats = [[named(card) for card in opened(player)] for player in players]
    return seats if any(seats) else None


def attraction_setup(setup: JsonObject) -> list[list[JsonObject]] | None:
    """Each seat's Attraction deck, top first, or None if no seat has one."""
    decks: list[list[JsonObject]] = []
    for player in cast(list[JsonObject], setup["players"]):
        if player.get("visits") is not None:
            raise Unsupported("a visit to an Attraction with no roll of a die")
        supplement = cast(JsonObject, player.get("supplement", {}))
        decks.append(
            [
                named(printing(number))
                for number in cast(list[int], supplement.get("attractions", []))
            ]
        )
    return decks if any(decks) else None
