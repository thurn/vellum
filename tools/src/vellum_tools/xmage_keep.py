"""The answers that pick any number of permanents: those kept from a sacrifice, by their number or
their total power, and those sacrificed for a total power."""

from __future__ import annotations


from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .xmage_java import java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def keep_up_to(exporter: Exporter, who: str, card: str | None, p: Position) -> None:
    """XMage asks once for up to N permanents to keep, and takes one command naming
    each, "A^B". The picks of one choice are merged into it, and a Done ends it with a
    skip. The test player answers `Player.choose` from its choices instead of its targets.
    """
    source = cast(str, p.stack[-1]["name"]) if p.stack else ""
    chooses = xmage_classes.uses(source, "player.choose(outcome, target, source, game)")
    command, skip = (
        ("setChoice", "CHOICE_SKIP") if chooses else ("addTarget", "TARGET_SKIP")
    )
    queue_joined(exporter, who, command, skip, card, p)


def takes_one_of_each_milled(source: str) -> bool:
    """Whether resolving `source` mills, then asks once which card of each of two types to
    take from among the milled cards (Sludge Titan)."""
    return (
        bool(source)
        and xmage_classes.uses(source, "new TargetCardAndOrCard(")
        and xmage_classes.uses(source, "millCards(")
    )


def queue_joined(
    exporter: Exporter,
    who: str,
    command: str,
    skip: str,
    card: str | None,
    p: Position,
) -> None:
    """One command naming every pick of a choice XMage asks once, "A^B". The picks of one
    choice are merged into it, and a Done ends it with a `skip`."""
    if card is None:
        exporter.emit(f"{command}({who}, TestPlayer.{skip});")
        return
    last = exporter.keep_queued
    cards = [p.object_name(card)]
    if last is not None and exporter.lines and exporter.lines[-1] == last[2]:
        if last[0] == who:
            cards = [*last[1], *cards]
            exporter.lines.pop()
    line = f"{command}({who}, {java_string('^'.join(cards))});"
    exporter.emit(line)
    exporter.keep_queued = (who, cards, line)


def keep_by_power(exporter: Exporter, who: str, card: str | None, p: Position) -> None:
    """XMage asks for an explicit stop if there are creatures left but none fit.
    Vellum ends the choice automatically there. Offer the stop only after the
    last pick, since a choice can include several creatures of the same name.
    """
    if card is None:
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        return
    exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if not following or (following[0].purpose, following[0].decider) != (
        p.purpose,
        p.decider,
    ):
        exporter.emit(
            f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
        )


def sacrifice_by_power(
    exporter: Exporter, who: str, card: str | None, p: Position
) -> None:
    """ "Sacrifice it unless you sacrifice any number of creatures with total power N or
    greater": XMage asks a yes or no before the picks, which are those of
    `keep_by_power`. In Vellum the first pick may decline."""
    before = exporter.trace[max(exporter.index - 1, 0) : exporter.index]
    if not before or (before[0].purpose, before[0].decider) != (p.purpose, p.decider):
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is None:
            return
    keep_by_power(exporter, who, card, p)
