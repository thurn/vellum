"""Cast payments where letting XMage choose the mana would change the replay."""

from __future__ import annotations

import re
from collections import Counter
from typing import TYPE_CHECKING, cast

from .card_facts import Cards, Json
from .mana_symbols import SYMBOLS, sacrifice_tap_text, tap_text
from .xmage_trace import ObjectPayment, Position

if TYPE_CHECKING:
    from .xmage import Exporter


def for_cast(
    exporter: Exporter, who: str, before: Position, paid: Position | None, spell: str
) -> str | None:
    """Spend recorded mana inside a plain cast when XMage might spend floating
    mana or tap a different permanent for an amplified or borrowed mana ability."""
    if paid is None or not paid.taps or not paid.mana:
        return None
    if any(m.get("spent") or m.get("restricted") for m in paid.mana):
        return None
    cards = exporter.cards
    cost = exporter.faces.mana_cost.get(spell, "")
    if not covers(cost, paid.mana):
        return None
    if cards.change_land_types():
        return None
    if not (before.mana and not before.taps) and not any(
        alternate_tap(cards, exporter.setup, m) for m in paid.mana
    ):
        return None
    return exporter.payments.for_cast(
        who,
        ObjectPayment("mana", [], [], paid.taps, paid.mana),
        lambda name, made: cards.made_text(name, made)
        or alternate_tap(cards, exporter.setup, made),
    )


def covers(cost: str, mana: list[Json]) -> bool:
    """Whether the recorded taps alone cover a plain printed cost."""
    if not re.fullmatch(r"(?:\{(?:[0-9]+|[WUBRGC])\})+", cost):
        return False
    available: Counter[str] = Counter()
    for m in mana:
        available[SYMBOLS[cast(str, m["color"])]] += cast(int, m.get("amount", 1))
    for symbol in SYMBOLS.values():
        available[symbol] -= cost.count(symbol)
    generic = sum(map(int, re.findall(r"\{([0-9]+)\}", cost)))
    return min(available.values()) >= 0 and available.total() >= generic


def alternate_tap(cards: Cards, setup: Json, made: Json) -> str | None:
    """Name a tap whose recorded product includes extra mana or comes from an
    ability the permanent borrows from creature cards in graveyards."""
    name = cast(str, made["source"])
    if cards.made_text(name, made) is not None:
        return None
    # A land can make the whole amount by sacrificing itself, as Crystal Vein
    # does. Do not mistake that activation for an amplified plain tap.
    if sacrifice_tap_text(cards.abilities(name), made) is not None:
        return None
    amount = cast(int, made.get("amount", 1))
    if amount > 1 and any(
        "any type that land produced" in p
        for card in cards.faces
        if any(a["kind"] == "ManaChange" for a in cards.abilities(card))
        for p in cards.paragraphs(card)
    ):
        if text := cards.made_text(name, {**made, "amount": amount - 1}):
            return text
    if not any(
        "activated abilities of all creature cards in all graveyards" in p
        for p in cards.paragraphs(name)
    ):
        return None
    donors = {
        card
        for player in cast(list[Json], setup["players"])
        for card in cast(list[str], player.get("graveyard", []))
    }
    color = cast(str, made["color"])
    rules = {
        text
        for donor in donors
        for ability in cards.abilities(donor)
        if ability["kind"] == "Mana"
        and ability.get("cost") == {"parts": [{"action": "Tap", "of": "This"}]}
        and bool(ability.get("restricted")) == bool(made.get("restricted"))
        and color in cast(list[str], cast(Json, ability["produces"])["colors"])
        and cast(Json, ability["produces"])["amount"] == amount
        if (text := tap_text(ability))
        or (
            amount == 1
            and any(
                p.startswith("{T}: Add one mana of any color")
                for p in cards.paragraphs(donor)
            )
            and (text := "{T}: Add one mana of any color")
        )
    }
    return next(iter(rules)) if len(rules) == 1 else None
