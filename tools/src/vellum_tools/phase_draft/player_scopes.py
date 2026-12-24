"""Which players follow an instruction, from an ability's `player_scope`."""

from __future__ import annotations

from typing import cast

from .build import Build
from .node import Json, Unsupported, node_kind, tag
from .registry import PLAYER_SCOPES, SCOPE_PLAYERS

SCOPES = {"Opponent": "each_opponent()", "All": "each_player()"}


def acting_players(
    value: object, effect: object, following: object, link: object, build: Build
) -> str | None:
    """The `Players` expression of who follows the instruction, or None when the ability has
    no `player_scope`. `effect` is the instruction's Phase `type`, `following` the next link
    of its chain, which can depend on the same players, `link` the whole ability node, and
    `build` the ability being read.
    `PLAYER_SCOPES` holds the effects that can be read so."""
    if value is None:
        return None
    name = tag(value)
    name = str(name)
    named = name in SCOPES and value == {"type": name}
    if not (named or name in SCOPE_PLAYERS) or effect not in PLAYER_SCOPES:
        raise Unsupported(
            f"ability.player_scope: unsupported value {value!r} for this ability",
            node_kind("ability.player_scope", name) or "ability.player_scope",
        )
    PLAYER_SCOPES.reader(effect).check(cast(Json, link), following, build.description)
    return SCOPES[name] if named else SCOPE_PLAYERS.reader(name)(value, build)
