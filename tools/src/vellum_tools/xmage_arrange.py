"""Vellum's one-at-a-time picks of cards to put back, as XMage takes them."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import TYPE_CHECKING

from . import xmage_classes
from .xmage_java import java_string

if TYPE_CHECKING:
    from .card_facts import Cards
    from .xmage import Exporter


@dataclass
class Surveil:
    """Collects Vellum's picks until XMage's whole response can be queued."""

    remaining: list[str]
    graveyard: list[str] = field(default_factory=list)
    top: list[str] = field(default_factory=list)

    def pick(self, kind: str, card: str | None) -> bool:
        """Apply a pick and return whether the arrangement is complete."""
        if card is None:
            return len(self.remaining) <= 1
        self.remaining.remove(card)
        if kind == "ChooseUpTo":
            self.graveyard.append(card)
            return not self.remaining
        self.top.append(card)
        return len(self.remaining) == 1

    def commands(self, who: str) -> list[str]:
        graveyard = (
            java_string("^".join(self.graveyard))
            if self.graveyard
            else "TestPlayer.TARGET_SKIP"
        )
        # XMage places the cards left on top from the bottom up and adds the
        # topmost card itself. Vellum asks from the top down and adds the lowest.
        top_choices = reversed((self.top + self.remaining)[1:])
        return [f"addTarget({who}, {graveyard});"] + [
            f"setChoice({who}, {java_string(card)});" for card in top_choices
        ]


def orders_library_top(cards: Cards, source: str) -> bool:
    """Whether resolving `source` puts cards back on top in an order that Vellum picks from
    the top down and XMage takes from the bottom up."""
    if cards.instruction(source, "BuryThoseRestOnTop") is not None:
        return True
    move = cards.instruction(source, "PutIntoLibrary")
    if move is not None and move.get("rest") == "TopOwnerOrder":
        return True
    dig = cards.instruction(source, "Dig")
    return (
        dig is not None
        and not dig.get("take")
        and not dig.get("top")
        and dig.get("rest") == "Top"
    )


def takes_then_orders_library_top(cards: Cards, source: str) -> bool:
    """Whether XMage asks which cards to take before ordering the rest on top."""
    dig = cards.instruction(source, "Dig")
    return (
        dig is not None
        and isinstance(dig.get("take"), int)
        and not dig.get("top")
        and dig.get("rest") == "Top"
        and xmage_classes.uses(source, "new LookLibraryAndPickControllerEffect(")
    )


def finish_order(exporter: Exporter, who: str, order: Surveil) -> None:
    """Queue the top order without a surveil's graveyard target."""
    exporter.lines.extend(order.commands(who)[1:])


def reorder(exporter: Exporter, who: str, looked: list[str], card: str) -> None:
    """One pick, from the top down, of the cards to put back. XMage takes the whole order
    at once, so the lines come with the last pick."""
    order = exporter.surveil or Surveil(looked.copy())
    done = order.pick("ChooseObject", card)
    if done:
        finish_order(exporter, who, order)
    exporter.surveil = None if done else order
