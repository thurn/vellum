"""The Attraction decks of a scenario (CR 718), as Forge's harness deals them.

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
def printings() -> list[JsonObject]:
    """Every printing of an Attraction, each at its number."""
    catalog = cast(JsonObject, json.loads(CATALOG.read_text()))
    return cast(list[JsonObject], catalog["attractions"])


def attraction_setup(setup: JsonObject) -> list[list[JsonObject]] | None:
    """Each seat's Attraction deck, top first, or None if no seat has one."""
    decks: list[list[JsonObject]] = []
    for player in cast(list[JsonObject], setup["players"]):
        if player.get("visits") is not None:
            raise Unsupported("a visit to an Attraction with no roll of a die")
        supplement = cast(JsonObject, player.get("supplement", {}))
        if supplement.get("sheets"):
            raise Unsupported("sticker sheets")
        decks.append(
            [
                {
                    "name": printings()[number]["name"],
                    "set": cast(str, printings()[number]["set"]).upper(),
                    "number": printings()[number]["collector_number"],
                }
                for number in cast(list[int], supplement.get("attractions", []))
            ]
        )
    return decks if any(decks) else None
