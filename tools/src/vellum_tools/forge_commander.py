"""What the Forge exporter says about Commander games (CR 903) that Forge's GameState can't
take from the scenario's players directly."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

JsonObject = dict[str, object]


class CommanderMark:
    """Marks a player's commanders in GameState text. GameState designates a commander by an
    `IsCommander` flag on the card wherever it starts, and each commander's flag goes on one
    card only."""

    def __init__(self, commanders: Sequence[str]) -> None:
        self.pending: list[str] = list(commanders)

    def mark(self, text: str, name: str | None = None) -> str:
        """`text`, a card or permanent line of the card `name` (default `text`), flagged as the
        commander if it is a commander and no earlier card was flagged for it."""
        if (name or text) in self.pending:
            self.pending.remove(name or text)
            return f"{text}|IsCommander"
        return text


def commander_setup(setup: JsonObject) -> JsonObject | None:
    """What GameState cannot say about a Commander game: how many times each seat has cast its
    commander (`casts`, by seat, which sets the tax of CR 903.8) and the combat damage dealt to
    each player by each seat's commander (`damage`, as `[victim, commander, amount]`). `colors`,
    there only when a seat chose one, is the color each seat chose for its commander before the
    game began (CR 903.4b), empty for a seat that chose none.
    """
    if setup.get("format") != "Commander":
        return None
    players = cast(list[JsonObject], setup["players"])
    damage = [
        [victim, cast(int, dealt["commander"]), cast(int, dealt["damage"])]
        for victim, player in enumerate(players)
        for dealt in cast(list[JsonObject], player.get("commander_damage", []))
    ]
    extras: JsonObject = {
        "casts": [cast(int, p.get("commander_casts", 0)) for p in players],
        "damage": damage,
    }
    colors = [cast(str, p.get("commander_color", "")) for p in players]
    if any(colors):
        extras["colors"] = colors
    return extras
