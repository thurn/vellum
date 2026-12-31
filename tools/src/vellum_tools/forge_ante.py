"""What the Forge exporter says about a game played for ante (CR 407), whose zone Forge's
GameState has no line for."""

from __future__ import annotations

from collections.abc import Callable
from typing import cast

JsonObject = dict[str, object]


def listed(player: JsonObject, zone: str) -> list[str]:
    """The cards of a player's setup that GameState lists in `zone`. Exile also has those that the
    player exiled before the game, as Arcane Savant does, which the harness then notes
    (`noteExiled`). Those that start in the ante zone go last there, from where the harness moves
    them (`applyAnteSetup`)."""
    names = cast(list[str], player[zone])
    if zone != "exile":
        return names
    return [*names, *exiled_before_the_game(player), *anted(player)]


def exiled_before_the_game(player: JsonObject) -> list[str]:
    """The cards a player exiled before the game with each card that lets them, as the scenario's
    draft notes list them."""
    notes = cast(list[JsonObject], player.get("draft_notes") or [])
    return [name for noted in notes for name in cast(list[str], noted["exiled"])]


def anted(player: JsonObject) -> list[str]:
    return cast(list[str], player.get("ante", []))


def ante_setup(
    setup: JsonObject, printed_name: Callable[[str], str]
) -> list[list[str]] | None:
    """The cards each seat owns in the ante zone, as GameState names them, or None for a game that
    isn't for ante."""
    if not setup.get("ante"):
        return None
    players = cast(list[JsonObject], setup["players"])
    return [[printed_name(name) for name in anted(player)] for player in players]
