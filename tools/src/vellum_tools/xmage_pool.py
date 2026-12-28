"""Which of the mana in the pool pays a spell or ability, where XMage would pick other colors.

XMage pays generic mana from the pool in an order of its own, so a payment that leaves mana
over (Crystal Quarry's {W}{U}{B}{R}{G} for a four-mana spell) can leave another color than
Vellum left.
"""

from __future__ import annotations

import re
from collections import Counter
from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .mana_symbols import SYMBOLS
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter


def spend_for_ability(
    exporter: Exporter, who: str, card: str, how: str, index: int
) -> None:
    """`spend_recorded` for the ability of `card` just activated."""
    ability = exporter.cards.ability(card, how, index) or {}
    cost = cast(Json, ability.get("cost") or {})
    spend_recorded(exporter, who, cast(str, cost.get("mana", "")))


def spend_recorded(exporter: Exporter, who: str, cost: str) -> None:
    """Has the cast or activation scripted last pay `cost` with the colors Vellum paid, where
    the trace tells them and some mana is left over."""
    if who in exporter.payments.left_to_xmage:
        return
    if spent := spent_colors(exporter, cost):
        exporter.emit(f"spendFromPool({who}, {java_string(','.join(spent))});")


def spent_colors(exporter: Exporter, cost: str) -> list[str]:
    """The color of each mana Vellum paid the plain mana cost `cost` with: what the recorded taps
    made, less their own prices and what the next assertion of the pool says is left. Empty where
    they don't add up to `cost`, or where XMage has no choice of colors."""
    paid = exporter.payment()
    if paid is None or not re.fullmatch(r"(?:\{(?:[0-9]+|[WUBRGC])\})+", cost):
        return []
    # The script taps the recorded sources before the spell. XMage uses one that makes mana
    # without tapping, as Composite Golem, only while it pays.
    if any(m.get("restricted") or m["source"] not in paid.taps for m in paid.mana):
        return []
    pool: Counter[str] = Counter()
    prices: dict[object, list[int]] = {}
    for m in paid.mana:
        pool[cast(str, m["color"])] += cast(int, m.get("amount", 1))
        if "spent" in m:
            prices[m.get("tap")] = cast(list[int], m["spent"])
    for price in prices.values():
        pool.subtract(dict(zip(SYMBOLS, price, strict=True)))
    left = next_pool(exporter)
    if left is None or not left.total() or len(+pool) < 2:
        return []
    pool.subtract(left)
    printed = {color: cost.count(symbol) for color, symbol in SYMBOLS.items()}
    generic = sum(map(int, re.findall(r"\{([0-9]+)\}", cost)))
    if any(pool[color] < n for color, n in printed.items()) or (
        pool.total() != sum(printed.values()) + generic
    ):
        return []
    # XMage puts each mana to a symbol of its color first, whatever the order.
    return [color for color in SYMBOLS for _ in range(pool[color])]


def next_pool(exporter: Exporter) -> Counter[str] | None:
    """The mana the acting player has after the action at hand, from the first assertion of it
    with nothing between that makes or spends mana. None without one."""
    action = exporter.actions[exporter.index]
    paid = exporter.payment()
    for later, position in zip(
        exporter.actions[exporter.index + 1 :],
        exporter.trace[exporter.index + 1 :],
        strict=False,
    ):
        if position is not paid and position.mana:
            return None
        if later["action"] == "Answer" and position.purpose == "mana":
            continue
        if later["action"] not in ("Assert", "Resolve"):
            return None
        asserted = cast(Json, later.get("assertion", {}))
        if asserted.get("assert") == "ManaPool" and (
            asserted["player"] == action["player"]
        ):
            amounts = cast(list[int], asserted["amounts"])
            return Counter(dict(zip(SYMBOLS, amounts, strict=True)))
    return None
