"""XMage's answers to a card that takes some of the cards it looked at into the hand: the
hand pick, queued as one target list, and the pick of the bottom."""

from __future__ import annotations

from typing import TYPE_CHECKING

from .xmage_java import java_string
from .xmage_trace import AutomaticTake

if TYPE_CHECKING:
    from .xmage import Exporter


def conditionally_takes(exporter: Exporter, source: str) -> bool:
    """Whether a dig takes a number decided during resolution, then bottoms the rest."""
    dig = exporter.cards.instruction(source, "Dig")
    return (
        dig is not None
        and not dig.get("top")
        and dig.get("rest") == "Any"
        and isinstance(dig.get("take"), dict)
    )


def automatic_take(exporter: Exporter, take: AutomaticTake) -> None:
    """Queues the hand pick XMage asks for even when every card looked at goes to hand."""
    source = take.source
    if exporter.cards.takes(source) is None and not conditionally_takes(
        exporter, source
    ):
        return
    if exporter.take_pending == source:
        exporter.take_pending = None
    queue_take(exporter, exporter.player(take.player), take.cards)


def queue_take(exporter: Exporter, who: str, cards: list[str]) -> None:
    exporter.emit(f"addTarget({who}, {java_string('^'.join(cards))});")


def take(
    exporter: Exporter, who: str, source: str, card: str, remaining: int | None = None
) -> None:
    """One pick of a `Cards.takes` card: for the hand, queued as one target list once all are
    chosen, then for the bottom, from the choice queue."""
    if exporter.take_pending == source or (
        remaining is not None and exporter.taking is None
    ):
        exporter.take_pending = None
        exporter.taking = []
    taking = exporter.taking
    if taking is None:
        exporter.emit(f"setChoice({who}, {java_string(card)});")
        return
    taking.append(card)
    complete = (
        remaining == 1
        if remaining is not None
        else len(taking) == exporter.cards.takes(source)
    )
    if complete:
        queue_take(exporter, who, taking)
        exporter.taking = None
        if exporter.copy_takes.get(source):
            # The copy resolves first and the original waits for its own pick.
            exporter.copy_takes[source] -= 1
            exporter.take_pending = source
