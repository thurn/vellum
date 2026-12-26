"""Answers to XMage trigger-order questions."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .trigger_facts import (
    first_trigger_text,
    is_batched_trigger,
    trigger_selector,
    xmage_trigger_text,
)
from .xmage_java import trigger_order_choice

if TYPE_CHECKING:
    from .xmage import Exporter


def trigger_choice(
    exporter: Exporter, card: str, pick: Json, ref: Json | None
) -> str | None:
    """Match the recorded source and any rule needed to identify its trigger."""
    source = exporter.source_alias(ref) if ref else card
    if pick["pick"] == "Trigger":
        index = cast(int, pick["ability"])
        selector, keyword = trigger_selector(exporter.cards, card, index)
        return trigger_order_choice(
            source,
            selector if keyword else xmage_trigger_text(selector, card),
            keyword=keyword,
            batched=is_batched_trigger(exporter.cards, card, index),
        )
    if ref:
        return trigger_order_choice(source, "", keyword=False, batched=False)
    return order_by_card(exporter, card)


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
