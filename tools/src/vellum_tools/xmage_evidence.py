"""XMage's answers to a cost of chosen objects that an ability offers as it resolves: "you
may collect evidence N" (see CR 701.59a) and "you may tap two untapped creatures"."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def collects_evidence(exporter: Exporter, card: str | None) -> bool:
    """Whether resolving `card` offers to collect evidence, which Vellum asks as one pick of
    graveyard cards that may be none, and XMage as a yes or no ("Collect evidence 3?") and
    then the cards, one at a time, from the choice queue: an optional or "unless" cost
    (ward's), or Lamplight Phoenix's exile and collect."""
    return card is not None and (
        any(
            i["kind"] == "ExileAndCollectEvidence"
            or (i["kind"] in ("MayPay", "Unless") and is_evidence(i))
            for i in exporter.cards.instructions(card)
        )
        or wards_with_evidence(exporter, card)
    )


def is_evidence(priced: Json) -> bool:
    """Whether the cost of `priced`, an instruction or an ability, collects evidence."""
    cost = cast(Json, priced.get("cost") or {})
    return any(
        part.get("total_mana_value") is not None
        for part in cast(list[Json], cost.get("parts", []))
    )


def wards_with_evidence(exporter: Exporter, card: str) -> bool:
    """Whether `card` has "Ward—Collect evidence N", whose cost is the ability's own."""
    return any(
        is_evidence(ability)
        and any(
            i["kind"] == "Ward"
            for i in cast(list[Json], ability.get("instructions", []))
        )
        for ability in exporter.cards.abilities(card)
    )


def collects_x(exporter: Exporter, card: str | None) -> bool:
    """Whether resolving `card` asks "you may collect evidence X": the yes or no and X come
    before the cards, so no yes is added before the first."""
    return card is not None and any(
        i["kind"] == "CollectEvidenceX" for i in exporter.cards.instructions(card)
    )


def permanents_paid(exporter: Exporter, card: str | None, action: str) -> int:
    """How many permanents resolving `card` offers to tap, sacrifice or return, as `action` says
    ("you may tap two untapped creatures and/or Treasures you control"), or 0. Vellum asks for them one
    pick at a time, the first of which may decline, and XMage's `DoIfCostPaid` asks a yes or no
    and then for each."""
    if card is None:
        return 0
    for instruction in exporter.cards.instructions(card):
        if instruction["kind"] != "MayPay":
            continue
        cost = cast(Json, instruction.get("cost") or {})
        for part in cast(list[Json], cost.get("parts", [])):
            if part["action"] == action and part.get("of") == "Chosen":
                return cast(int, part["count"])
    return 0


def tap_answer(
    exporter: Exporter, who: str, p: Position, card: str | None, count: int
) -> None:
    """Queues one pick of [`permanents_paid`]: a yes before the first and each by name, or a
    no where the first declines."""
    if card is None:
        exporter.emit(f"setChoice({who}, false);")
        return
    if not exporter.evidence_picks:
        exporter.emit(f"setChoice({who}, true);")
    exporter.evidence_picks = (exporter.evidence_picks + 1) % count
    exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")


def ends_activation(
    exporter: Exporter, action: Json, p: Position, source: str | None
) -> bool:
    """Whether this pick is the last of the evidence that an ability of `source` collects as
    it is activated, and leaves cards in the graveyard. Vellum stops asking once no card
    above the last pick is left; XMage would take the next queued choice too. A pick that
    Vellum made without asking (one with a `purpose`) comes before the exporter's position.
    """
    unasked = "purpose" in action
    at = exporter.index + (0 if unasked else 1)
    decider = p.decider
    if source is None or decider is None or at >= len(exporter.trace):
        return False
    after = exporter.trace[at]
    later = after.forced
    if unasked:
        places = [i for i, pick in enumerate(later) if pick is action]
        later = later[places[0] + 1 :] if places else []
    return (
        any(
            ability["kind"] == "Activated" and is_evidence(ability)
            for ability in exporter.cards.abilities(source)
        )
        and after.purpose != "exile-cost"
        and all(pick.get("purpose") != "exile-cost" for pick in later)
        and after.graveyard_cards is not None
        and after.graveyard_cards[decider] > 0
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
    already begun included, or of permanents to tap or sacrifice, and if so queues it
    ([`answer`], [`tap_answer`])."""
    offered = {
        "tap-cost": "Tap",
        "may-sacrifice": "Sacrifice",
        "return-to-hand-cost": "ReturnToHand",
    }.get(str(purpose))
    if offered and (count := permanents_paid(exporter, source, offered)):
        tap_answer(exporter, who, p, card, count)
        return True
    if (
        purpose == "exile-cost"
        and card
        and ends_activation(exporter, action, p, source)
    ):
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        return True
    announced = collects_x(exporter, source)
    if purpose != "exile-cost" or not (
        exporter.evidence_picks or announced or collects_evidence(exporter, source)
    ):
        return False
    if exporter.ward_payers and source and wards_with_evidence(exporter, source):
        # This answer is the one the ward trigger asks its payer for.
        exporter.ward_payers.pop()
    answer(exporter, who, action, p, card, asks=not announced)
    return True


def answer(
    exporter: Exporter,
    who: str,
    action: Json,
    p: Position,
    card: str | None,
    *,
    asks: bool,
) -> None:
    """Queues one of Vellum's picks: a yes before the first card, each card by name, and on
    Done a no when no card was picked. XMage's `CollectEvidenceCost` takes any number of
    cards and stops by itself once no graveyard card is left to add, so a Done after picks
    is a skip only while cards are left. Vellum exiles the picks together at the end, so
    the graveyard still holds them when it asks. Vellum leaves its last Done unasked when
    no card above the last pick is left (it takes graveyard cards bottom up), and exports
    it at the position after the exile, where the ability may have left the stack. Without
    `asks`, the yes was answered before, ahead of X."""
    if card is not None:
        if asks and not exporter.evidence_picks:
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
