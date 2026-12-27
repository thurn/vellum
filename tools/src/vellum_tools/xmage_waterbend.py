"""Where the picks of a waterbend cost (CR 701.67a) end in XMage's script."""

from __future__ import annotations

from typing import TYPE_CHECKING

from .card_facts import Json
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def more_picks(exporter: Exporter, action: Json, p: Position) -> bool:
    """Whether another of this payment's permanents follows its current choice."""
    i = exporter.index
    if "purpose" in action:
        later = p.forced[
            next(j for j, answer in enumerate(p.forced) if answer is action) + 1 :
        ]
        return any(a.get("purpose") == "waterbend" for a in later) or _scripted_pick(
            exporter, i
        )
    return _picks_at(exporter, i + 1)


def picks_next(exporter: Exporter) -> bool:
    """Whether waterbend picks follow the announcement of an ability's X and targets."""
    for i in range(exporter.index + 1, len(exporter.trace)):
        if _picks_at(exporter, i):
            return True
        if i >= len(exporter.actions):
            break
        if exporter.actions[i].get("action") == "Assert":
            continue
        if exporter.actions[i].get("kind") not in (
            "X",
            "Target",
            "TargetCount",
        ):
            break
    return False


def _picks_at(exporter: Exporter, i: int) -> bool:
    return i < len(exporter.trace) and (
        _scripted_pick(exporter, i)
        or any(a.get("purpose") == "waterbend" for a in exporter.trace[i].forced)
    )


def _scripted_pick(exporter: Exporter, i: int) -> bool:
    return i < len(exporter.actions) and (
        exporter.actions[i].get("kind") == "ManaPayment"
        and exporter.trace[i].purpose == "waterbend"
    )


def stop(exporter: Exporter, who: str, p: Position) -> None:
    """Tells XMage that no more permanents are tapped, if it asks. It asks while it has a
    candidate, and it counts a source whose {T} it has not paid yet, so it asks where Vellum
    has none left to offer (North Pole Patrol's, Yue's). It also asks nothing where Vellum
    offered an end with nothing to tap (Waterbending Lesson's)."""
    exporter.emit(
        f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
    )
