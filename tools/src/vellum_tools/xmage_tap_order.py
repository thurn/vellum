"""The order of a payment's taps in an XMage script, and what each tap's own cost spends."""

from __future__ import annotations

from typing import cast

from .mana_symbols import SYMBOLS, made_for_taps
from .xmage_java import Json, java_string


def feeding_prices(taps: list[str], mana: list[Json]) -> list[tuple[str, list[Json]]]:
    """Each tap with the mana it made, in an order that leaves XMage no choice of what
    pays a tap's mana cost: the taps that made the mana Vellum spent on it, then that tap,
    then the rest. In trace order XMage can spend a color the spell still needs.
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
            for feeder in feeders[:count]:
                waiting.remove(feeder)
                ordered.append(feeder)
        ordered.append(pair)
    return ordered + waiting


def spending(line: str, produced: list[Json]) -> str:
    """`line`, a `tapSource` command, with the colors that paid the tap's mana cost."""
    spent = next((cast(list[int], m["spent"]) for m in produced if "spent" in m), [])
    colors = [c for c, count in zip(SYMBOLS, spent) for _ in range(count)]
    if not colors:
        return line
    return f"{line.removesuffix(');')}, {java_string(','.join(colors))});"
