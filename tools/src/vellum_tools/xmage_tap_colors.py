"""The colors XMage asks for when a payment taps a permanent for mana, which its ability's text
leaves open."""

from __future__ import annotations

from typing import cast

from .card_facts import Cards, Json

MANA_SYMBOLS = {
    "{W}": "White",
    "{U}": "Blue",
    "{B}": "Black",
    "{R}": "Red",
    "{G}": "Green",
    "{C}": "Colorless",
}


def extra_type_choices(name: str, text: str, mana: list[Json]) -> list[str]:
    """Colors chosen for an `Added::TypeProduced` trigger (e.g. Mana Flare) when tapping a
    permanent whose mana ability produces more than one type of mana (e.g. `{T}: Add {W}{U}`).
    """
    _, _, tail = text.partition("Add ")
    printed: dict[str, int] = {}
    for sym, color in MANA_SYMBOLS.items():
        count = tail.count(sym)
        if count > 0:
            printed[color] = count
    if len(printed) <= 1:
        return []
    produced: dict[str, int] = {}
    for entry in mana:
        if entry.get("source") == name:
            color = cast(str, entry["color"])
            produced[color] = produced.get(color, 0) + cast(int, entry.get("amount", 1))
    choices: list[str] = []
    for color, base in printed.items():
        extra = produced.get(color, 0) - base
        if extra > 0:
            choices.extend([color] * extra)
    return choices


def _has_any_color_mana_change(cards: Cards) -> bool:
    """Whether any card in the scenario has an `Added::AnyColor` triggered mana ability
    (e.g. Fertile Ground, Market Festival), which makes XMage ask for the color(s) when the
    enchanted permanent is tapped for mana."""
    for name in cards.faces:
        if any(a.get("kind") == "ManaChange" for a in cards.abilities(name)) and any(
            "of any color" in p or "in any combination of colors" in p
            for p in cards.paragraphs(name)
        ):
            return True
    return False


def extra_any_color_choices(
    cards: Cards, name: str, text: str, mana: list[Json]
) -> list[str]:
    """Colors chosen for an `Added::AnyColor` trigger (e.g. Fertile Ground) when tapping a
    permanent for mana."""
    if not _has_any_color_mana_change(cards):
        return []
    _, _, tail = text.partition("Add ")
    printed: dict[str, int] = {}
    for sym, color in MANA_SYMBOLS.items():
        count = tail.count(sym)
        if count > 0:
            printed[color] = count
    produced: dict[str, int] = {}
    for entry in mana:
        if entry.get("source") == name:
            color = cast(str, entry["color"])
            produced[color] = produced.get(color, 0) + cast(int, entry.get("amount", 1))
    if tail == "one mana of any color" and produced:
        # The first mana is the source's own. The tap command already queues its color.
        first = next(iter(produced))
        printed[first] = 1
    choices: list[str] = []
    for color, total in produced.items():
        extra = total - printed.get(color, 0)
        if extra > 0:
            choices.extend([color] * extra)
    return choices
