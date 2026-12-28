"""The order of a payment's taps in an XMage script, and what each tap's own cost spends."""

from __future__ import annotations

from collections.abc import Collection
from typing import cast

from .mana_symbols import SYMBOLS, made_for_taps
from .xmage_java import Json, java_string


def feeding_prices(
    taps: list[str], mana: list[Json], snow: Collection[str] = ()
) -> list[tuple[str, list[Json]]]:
    """Each tap with the mana it made, in an order that leaves XMage no choice of what
    pays a tap's mana cost: the taps that made the mana Vellum spent on it, then that tap,
    then the rest. In trace order XMage can spend a color the spell still needs. The trace
    doesn't say which of two sources of one color paid the price, so one in `snow` pays only
    where no other can: the spell or ability may need its mana for {S} (CR 107.4h).
    """
    waiting = list(zip(taps, made_for_taps(taps, mana), strict=True))
    ordered: list[tuple[str, list[Json]]] = []
    for pair in list(waiting):
        spent = next((m["spent"] for m in pair[1] if "spent" in m), None)
        if spent is None or pair not in waiting:
            continue
        waiting.remove(pair)
        for color, count in zip(SYMBOLS, cast(list[int], spent), strict=True):
            feeders = [f for f in waiting if any(m["color"] == color for m in f[1])]
            feeders.sort(key=lambda f: f[0] in snow)
            for feeder in feeders[:count]:
                waiting.remove(feeder)
                ordered.append(feeder)
        ordered.append(pair)
    return ordered + waiting


def prices_with_a_choice(fed: list[tuple[str, list[Json]]]) -> set[int]:
    """The places in `fed`, `feeding_prices`' order, of the taps with a mana cost whose script
    has to name the mana that pays it: each of two or more, since an earlier one's output floats
    while a later one is paid, and one paid while more mana floats than it costs.
    """
    floating = 0
    priced = set()
    chosen = set()
    for i, (_, produced) in enumerate(fed):
        spent = next((m["spent"] for m in produced if "spent" in m), None)
        if spent is not None:
            priced.add(i)
            floating -= sum(cast(list[int], spent))
            if floating > 0:
                chosen.add(i)
        floating += sum(cast(int, m.get("amount", 1)) for m in produced)
    return priced if len(priced) > 1 else chosen


def spending(line: str, produced: list[Json]) -> str:
    """`line`, a `tapSource` command, with the colors that paid the tap's mana cost."""
    spent = next((cast(list[int], m["spent"]) for m in produced if "spent" in m), [])
    colors = [c for c, count in zip(SYMBOLS, spent) for _ in range(count)]
    if not colors:
        return line
    return f"{line.removesuffix(');')}, {java_string(','.join(colors))});"
