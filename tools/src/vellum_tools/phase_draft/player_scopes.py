"""Which players follow an instruction, from an ability's `player_scope`."""

from __future__ import annotations

from .node import Unsupported, node_kind, tag


def acting_players(value: object, effect: object, following: object) -> str | None:
    """The `Players` expression of who follows the instruction, or None when the ability has
    no `player_scope`. `effect` is the instruction's Phase `type`, and `following` the next
    link of its chain, which can depend on the same players."""
    if value is None:
        return None
    if value != {"type": "All"} or effect != "LoseLife" or following is not None:
        raise Unsupported(
            f"ability.player_scope: unsupported value {value!r} for this ability",
            node_kind("ability.player_scope", tag(value)) or "ability.player_scope",
        )
    return "each_player()"
