"""XMage's answers to "you may collect evidence N" as an ability resolves (see CR
701.59a)."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def collects_evidence(exporter: Exporter, card: str | None) -> bool:
    """Whether resolving `card` offers to collect evidence, which Vellum asks as one pick of
    graveyard cards that may be none, and XMage's `DoWhenCostPaid` as a yes or no ("Collect
    evidence 3?") and then the cards, one at a time, from the choice queue."""
    return card is not None and any(
        i["kind"] == "MayPay"
        and any(
            part.get("total_mana_value") is not None
            for part in cast(
                list[Json], cast(Json, i.get("cost") or {}).get("parts", [])
            )
        )
        for i in exporter.cards.instructions(card)
    )


def answered(
    exporter: Exporter,
    who: str,
    action: Json,
    p: Position,
    card: str | None,
    source: str | None,
    purpose: object,
) -> bool:
    """Whether the answer is a pick of evidence collected as `source` resolves, a pick
    already begun included, and if so queues it ([`answer`])."""
    if purpose != "exile-cost" or not (
        exporter.evidence_picks or collects_evidence(exporter, source)
    ):
        return False
    answer(exporter, who, action, p, card)
    return True


def answer(
    exporter: Exporter, who: str, action: Json, p: Position, card: str | None
) -> None:
    """Queues one of Vellum's picks: a yes before the first card, each card by name, and on
    Done a no when no card was picked. XMage's `CollectEvidenceCost` takes any number of
    cards and stops by itself once no graveyard card is left to add, so a Done after picks
    is a skip only while cards are left. Vellum exiles the picks together at the end, so
    the graveyard still holds them when it asks. Vellum leaves its last Done unasked when
    no card above the last pick is left (it takes graveyard cards bottom up), and exports
    it at the position after the exile, where the ability may have left the stack."""
    if card is not None:
        if not exporter.evidence_picks:
            exporter.emit(f"setChoice({who}, true);")
        exporter.evidence_picks += 1
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return
    picks, exporter.evidence_picks = exporter.evidence_picks, 0
    if not picks:
        exporter.emit(f"setChoice({who}, false);")
        return
    graveyard = p.graveyard_cards
    # An unasked Done's position is after the exile, without the picks.
    picked = 0 if "purpose" in action else picks
    if graveyard is None or graveyard[cast(int, action["player"])] > picked:
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
