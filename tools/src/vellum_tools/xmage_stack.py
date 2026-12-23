"""Commands made over an ability on the stack wait for the stack Vellum made them at."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .xmage_java import java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter

# The actions that are one command of their player's queue at a priority.
_COMMANDS = ("Cast", "Activate", "PlayLand", "TurnFaceUp")


def wait_for_top(exporter: Exporter, who: str, p: Position) -> None:
    """Before `who`'s cast or activation over an ability. XMage runs a command as soon as its
    player holds priority, and its stack clauses name only spells, so without a wait the
    command would run over an earlier ability: a player answering a land's scry trigger would
    act while the fetch land before it was still waiting to resolve. The wait is needed only
    if the stack was different at some position since the player's last command."""
    if not p.stack or p.stack[-1]["spell"]:
        return
    seat = exporter.actions[exporter.index].get("player")
    names = [item["name"] for item in p.stack]
    for i in range(exporter.index - 1, -1, -1):
        q, action = exporter.trace[i], exporter.actions[i]
        if (q.turn, q.step) != (p.turn, p.step):
            return
        if action["action"] in _COMMANDS and action.get("player") == seat:
            return
        if q.stack and [item["name"] for item in q.stack] != names:
            break
    else:
        return
    spells = sum(1 for item in p.stack if item["spell"])
    top = java_string(cast(str, p.stack[-1]["name"]))
    exporter.emit(
        f"waitStackTop({exporter.at(p)}, {who}, {spells}, "
        f"{len(p.stack) - spells}, {top});"
    )
