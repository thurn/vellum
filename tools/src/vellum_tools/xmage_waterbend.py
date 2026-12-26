"""Where the picks of a waterbend cost (CR 701.67a) end in XMage's script."""

from __future__ import annotations

from typing import TYPE_CHECKING

from .card_facts import Json
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def more_picks(exporter: Exporter, action: Json, p: Position) -> bool:
    """Whether another of the waterbend's permanents follows `action`, a forced pick or a
    scripted one."""
    if "purpose" in action:
        later = p.forced[next(i for i, a in enumerate(p.forced) if a is action) + 1 :]
        if any(a.get("purpose") == "waterbend" for a in later):
            return True
    return picks_next(exporter)


def picks_next(exporter: Exporter) -> bool:
    """Whether a waterbend pick follows, possibly after the ability's targets."""
    for action, position in zip(
        exporter.actions[exporter.index + 1 :], exporter.trace[exporter.index + 1 :]
    ):
        if any(answer.get("purpose") == "waterbend" for answer in position.forced):
            return True
        if action.get("kind") not in ("Target", "TargetCount"):
            return (
                action.get("kind") == "ManaPayment" and position.purpose == "waterbend"
            )
    return False


def stop(exporter: Exporter, who: str, p: Position) -> None:
    """Tells XMage that no more permanents are tapped, if it asks. It asks while it has a
    candidate, and it counts a source whose {T} it has not paid yet, so it asks where Vellum
    has none left to offer (North Pole Patrol's, Yue's). It also asks nothing where Vellum
    offered an end with nothing to tap (Waterbending Lesson's)."""
    exporter.emit(
        f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
    )
