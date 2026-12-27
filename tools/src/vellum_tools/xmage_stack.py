"""Commands made over an ability on the stack wait for the stack Vellum made them at."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .xmage_java import java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .card_facts import Cards, Json
    from .xmage import Exporter

# The actions that are one command of their player's queue at a priority.
_COMMANDS = ("Cast", "Activate", "PlayLand", "TurnFaceUp")


def wait_for_top(exporter: Exporter, who: str, p: Position) -> None:
    """Before `who`'s cast or activation over an occupied stack. XMage runs a command (including
    `tapSource` for its payment) as soon as its player holds priority, and its stack clauses
    name only spells anywhere on the stack, so without a wait the command would run over an
    earlier object: a player answering a land's scry trigger would act while the fetch land
    before it was still waiting to resolve, or a Counterspell after Fork resolves would tap
    and cast while Fork is still on top. The wait is needed only if the stack was different at
    some position since the player's last command. A permanent spell and its own enters trigger
    share a name, so being a spell is part of the difference.
    """
    if not p.stack:
        return
    seat = exporter.actions[exporter.index].get("player")
    objects = [(item["name"], item["spell"]) for item in p.stack]
    for i in range(exporter.index - 1, -1, -1):
        q, action = exporter.trace[i], exporter.actions[i]
        if (q.turn, q.step) != (p.turn, p.step):
            return
        if action["action"] in _COMMANDS and action.get("player") == seat:
            return
        if q.stack and [(item["name"], item["spell"]) for item in q.stack] != objects:
            break
    else:
        return
    spells = sum(1 for item in p.stack if item["spell"])
    top = java_string(cast(str, p.stack[-1]["name"]))
    exporter.emit(
        f"waitStackTop({exporter.at(p)}, {who}, {spells}, "
        f"{len(p.stack) - spells}, {top});"
    )


def ward_triggers(cards: Cards, p: Position) -> list[Json]:
    """The ward triggers on the stack at `p`: abilities of cards with ward that wait with the
    opponent's spell or ability they ask about. Another trigger of such a card, as one at the
    beginning of the end step, waits with none."""
    return [
        item
        for item in p.stack
        if not item["spell"]
        and cards.has_ward(cast(str, item["name"]))
        and any(other["controller"] != item["controller"] for other in p.stack)
    ]
