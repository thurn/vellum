"""The colors XMage asks for when a payment taps a permanent for mana, which its ability's text
leaves open."""

from __future__ import annotations

import re
from collections.abc import Sequence
from typing import cast

from .card_facts import Cards, Json
from .mana_symbols import SYMBOLS, has_variable_mana_tap

MANA_SYMBOLS = {
    "{W}": "White",
    "{U}": "Blue",
    "{B}": "Black",
    "{R}": "Red",
    "{G}": "Green",
    "{C}": "Colorless",
}


_REFLECTED_TAP: re.Pattern[str] = re.compile(
    r"^\{T\}(?:, Pay \d+ life)?: Add one mana of any (?:color|type) that .+ could produce"
)


def reflected_tap(paragraphs: list[str]) -> str | None:
    """The tap for mana of a type another land could produce, whether it costs only {T} or
    also life, as Horizon of Progress's does."""
    return next((m[0] for p in paragraphs if (m := _REFLECTED_TAP.match(p))), None)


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


def counted_mana_text(cards: Cards, source: str, made: Json) -> str | None:
    """Select a single tap ability whose fixed color matches the recorded mana.

    XMage computes the amount when the ability resolves, so its text does not
    contain the number of mana symbols that the payment records.
    """
    if (
        made["restricted"]
        or source in cards.modal_back
        or not has_variable_mana_tap(cards.abilities(source))
    ):
        return None
    text = "{T}: Add " + SYMBOLS[cast(str, made["color"])]
    if any(p.startswith(text + " for each ") for p in cards.paragraphs(source)):
        return text
    return None


_BASIC_LAND_COLORS = {
    "Plains": "White",
    "Island": "Blue",
    "Swamp": "Black",
    "Mountain": "Red",
    "Forest": "Green",
}
_ADDED_BASIC_LAND_TYPE: re.Pattern[str] = re.compile(
    r"\b(?:Each|All) lands? (?:is|are) (?:a |an )?"
    r"(Plains|Island|Swamp|Mountain|Forest)\b"
    r" in addition to (?:its|their) other land types\.",
    re.IGNORECASE,
)


def gives_every_basic_land_type(cards: Cards) -> bool:
    """Whether a card of the scenario gives lands all five basic land types."""
    return any(
        "gain all basic land types" in paragraph
        or "are every basic land type" in paragraph
        for name in cards.faces
        for paragraph in cards.paragraphs(name)
    )


def added_basic_land_colors(cards: Cards) -> set[str]:
    """The mana colors of basic land types added to all lands by cards in the
    scenario that change land types (e.g. Forest adds Green, Swamp adds Black).
    """
    if gives_every_basic_land_type(cards):
        return set(_BASIC_LAND_COLORS.values())
    colors: set[str] = set()
    for name in cards.faces:
        if not any(a.get("changes_land_types") for a in cards.abilities(name)):
            continue
        for paragraph in cards.paragraphs(name):
            for match in _ADDED_BASIC_LAND_TYPE.finditer(paragraph):
                colors.add(_BASIC_LAND_COLORS[match.group(1).capitalize()])
    return colors


def asks_any_color(cards: Cards, source: str) -> bool:
    """Whether `source` has a mana ability making one mana of any color, whose color XMage
    asks with a choice prompt each time it taps the source. A payment XMage chooses the
    sources of can tap it, and the script has no choice queued to answer the prompt
    ("Missing CHOICE def", as with Gemstone Mine as the only source of the needed color).
    """
    return any(
        ": Add " in p and "mana of any color" in p.partition(": Add ")[2]
        for p in cards.paragraphs(source)
    )


def described_tap_text(
    abilities: Sequence[Json], paragraphs: Sequence[str]
) -> str | None:
    """The first sentence of a card's one mana ability that costs only a tap, where it says
    what the mana depends on before it adds any, as Bloom Tender's "{T}: For each color among
    permanents you control, add one mana of that color"."""
    mana = [a for a in abilities if a["kind"] == "Mana"]
    if len(mana) != 1 or mana[0].get("cost") != {
        "parts": [{"action": "Tap", "of": "This"}]
    }:
        return None
    found = [
        match[1]
        for p in paragraphs
        if (
            match := re.match(
                r"(?:[\w' ]+ \u2014 )?(\{T\}: For each [^.]*, add [^.]*)", p
            )
        )
    ]
    return found[0] if len(found) == 1 else None


def sacrificed_bundle_text(paragraphs: list[str], produced: list[Json]) -> str | None:
    """The paragraph that made the several unrestricted mana `produced` by sacrificing their
    source, as Geothermal Crevice's "{T}, Sacrifice this land: Add {B}{G}"."""
    if len(produced) < 2 or any(m["restricted"] for m in produced):
        return None
    symbols = sorted(
        SYMBOLS[cast(str, m["color"])]
        for m in produced
        for _ in range(cast(int, m.get("amount", 1)))
    )
    found = [
        match[1]
        for p in paragraphs
        if (
            match := re.fullmatch(
                r"(\{T\}, Sacrifice this \w+: Add (?:\{[WUBRGC]\})+)\.", p
            )
        )
        and sorted(re.findall(r"\{[WUBRGC]\}", match[1].partition(": Add ")[2]))
        == symbols
    ]
    return found[0] if len(found) == 1 else None
