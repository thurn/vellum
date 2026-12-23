"""The answer to a trigger-order question that names only the trigger's source."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .trigger_facts import first_trigger_text

if TYPE_CHECKING:
    from .xmage import Exporter


def order_by_card(exporter: Exporter, card: str) -> str | None:
    """The start of XMage's text of `card`'s first trigger, where `card` has two on one event
    (`first_trigger_text`). None where the source's name says enough: it has one such trigger,
    or its first is its own enters trigger and another object entered, so that only the other
    of its triggers is waiting (Airbender Ascension as a creature enters)."""
    text = first_trigger_text(exporter.cards, card)
    if text is None or not text.startswith("When {this} enters") or not exporter.index:
        return text
    before = exporter.actions[exporter.index - 1]
    stack = exporter.trace[exporter.index - 1].stack
    if before["action"] == "PlayLand":
        entered = before.get("card")
    else:
        entered = cast(str, stack[-1]["name"]) if stack else None
    return None if entered is not None and entered != card else text
