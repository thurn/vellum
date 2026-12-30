"""XMage's questions for "target player activates a mana ability of each land they control" (Drain
Power). Its effect asks the player which land is next for as long as two or more were left at the
start. Vellum asks nothing about a land with one mana ability, which makes the order no choice.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

EFFECT = "TargetPlayerActivatesAllManaAbilitiesEffect"


def target(exporter: Exporter) -> str | None:
    """The player targeted last before the action under way."""
    for action in reversed(exporter.actions[: exporter.index]):
        pick = cast(Json, action.get("pick") or {})
        if action["action"] == "Answer" and pick.get("pick") == "Player":
            return exporter.player(pick["player"])
    return None


def resolving(exporter: Exporter, p: Position) -> None:
    """Names the lands in the order Vellum tapped them, as the object on top resolves."""
    if not p.stack or not xmage_classes.uses(cast(str, p.stack[-1]["name"]), EFFECT):
        return
    who = target(exporter)
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if who is None or not following or len(following[0].taps) < 2:
        return
    for land in following[0].taps:
        exporter.emit(f"setChoice({who}, {java_string(land)});")
