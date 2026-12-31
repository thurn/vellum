"""XMage's questions about which effect applies first (CR 616.1) as it puts a scenario's starting
permanents onto the battlefield, which Vellum never asks: a permanent a scenario starts with
did not enter."""

from __future__ import annotations

import re
from collections.abc import Sequence
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter


_ENTER_UNTAPPED: re.Pattern[str] = re.compile(r"(\w+)s you control enter untapped\.")


_REPLACES_COUNTERS = (
    "GameEvent.EventType.ADD_COUNTERS",
    "ModifyCountersAddedEffect",
)


def setup_order(battlefield: Sequence[Json]) -> list[tuple[int, Json]]:
    """`battlefield` with its positions, in the order XMage is to place it. A permanent that
    replaces the placing of counters, as Doubling Season does, comes last when another starts
    with counters: XMage would apply it to the loyalty that one enters with, and ask which of
    two such effects applies first."""
    order = list(enumerate(battlefield))
    if not any(p.get("counters") for p in battlefield):
        return order
    return sorted(
        order,
        key=lambda at: not at[1].get("counters")
        and any(
            xmage_classes.uses(cast(str, at[1]["card"]), code)
            for code in _REPLACES_COUNTERS
        ),
    )


def order_entering_untapped(exporter: Exporter, seat: object, card: str) -> None:
    """Answers XMage's question about a land that enters tapped, or taps unless its player pays
    life, where a permanent they start with says "Lands you control enter untapped." or the
    same of a land type the card has, as Gond Gate does of Gates. XMage asks which effect to
    apply first (CR 616.1), and then for the life. Vellum asks nothing: the land's own effect
    applies first, no life is paid, and the land enters untapped."""
    player = cast("list[Json]", exporter.setup["players"])[cast(int, seat)]
    battlefield = cast("list[Json]", player["battlefield"])
    _order_beside(exporter, exporter.player(seat), card, battlefield)


def order_setup_untapped(
    exporter: Exporter, seat: object, placed: Sequence[Json]
) -> None:
    """`order_entering_untapped` for the last of `placed`, permanents `seat` starts with. XMage
    puts them onto the battlefield one by one, and asks the same question about one that
    follows the permanent with the effect."""
    *beside, entering = placed
    _order_beside(exporter, exporter.player(seat), cast(str, entering["card"]), beside)


def _order_beside(
    exporter: Exporter, who: str, card: str, beside: Sequence[Json]
) -> None:
    oracle = exporter.cards.oracle
    text = oracle.get(card, "")
    pays = "enters, you may pay" in text
    if not (pays or "enters tapped" in text):
        return
    kinds = {"Land", *exporter.faces.subtypes.get(card, [])}
    if any(
        said[1] in kinds
        for p in beside
        for said in _ENTER_UNTAPPED.finditer(oracle.get(cast(str, p["card"]), ""))
    ):
        exporter.emit(f"setChoice({who}, {java_string(card)});")
        if pays:
            exporter.emit(f"setChoice({who}, false);")
