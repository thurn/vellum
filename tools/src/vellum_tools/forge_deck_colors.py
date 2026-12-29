"""The colors a player marked on a card as they built their deck (CR 207.5), such as the two
circled on Cryptic Spires, for which Forge's GameState has no word."""

from __future__ import annotations

from collections.abc import Callable
from typing import cast

from .card_facts import Unsupported

JsonObject = dict[str, object]

# The zones of a setup whose cards the harness can find again after GameState loads them.
ZONES = ("hand", "battlefield", "graveyard", "exile", "library")


def deck_colors_setup(
    setup: JsonObject, printed_name: Callable[[str], str]
) -> list[JsonObject]:
    """Each marked card of the setup, by its owner's seat, its zone and its place among the cards
    of its name there. The harness marks them (`applyDeckColors`)."""
    marked: list[JsonObject] = []
    for seat, player in enumerate(cast(list[JsonObject], setup["players"])):
        for entry in cast(list[JsonObject], player.get("deck_colors", [])):
            if entry["zone"] not in ZONES:
                raise Unsupported(f"marked colors on a card in the {entry['zone']}")
            name = printed_name(cast(str, entry["card"]))
            marked.append({**entry, "player": seat, "card": name})
    return marked
