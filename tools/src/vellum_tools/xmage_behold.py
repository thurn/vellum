"""XMage's answers to what a cost beholds (CR 701.4a) or reveals, to a payment of a discard or
mana as an ability resolves (CR 118.12), and to an anchor word (CR 614.12c)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .additional_costs import BEHOLDS_SEVERAL, beholds_several
from .oracle_errors import Unsupported
from .xmage_java import java_string

if TYPE_CHECKING:
    from .card_facts import Json
    from .xmage import Exporter
    from .xmage_trace import Position


def beholds(option: Json) -> bool:
    """Whether `option` is an optional cost of beholding, which XMage asks about only when the
    player has something to behold."""
    cost = option.get("cost")
    return isinstance(cost, dict) and any(
        part["action"] in ("Behold", *BEHOLDS_SEVERAL)
        for part in cast("list[Json]", cast("Json", cost).get("parts", []))
    )


def blights(option: Json) -> bool:
    """Whether `option` is an optional cost of blighting (CR 701.68a), as Pyrrhic Strike's "you
    may blight 2", which XMage's `BlightAbility` asks about only when a creature can take the
    counters."""
    cost = option.get("cost")
    return isinstance(cost, dict) and any(
        part["action"] == "PutCounters" and part.get("counter") == "MinusOne"
        for part in cast("list[Json]", cast("Json", cost).get("parts", []))
    )


def sacrifices_to_kick(option: Json) -> bool:
    """Whether `option` is a kicker with a cost other than mana, as Vicious Offering's
    "Kicker—Sacrifice a creature": XMage asks it, as it asks bargain, only when it can be
    paid."""
    cost = option.get("cost")
    return (
        option["keyword"] == "Kicker"
        and isinstance(cost, dict)
        and bool(cast("Json", cost).get("parts"))
    )


def reveals_up_to_one(card: str, option: Json) -> bool:
    """Whether `option` is the optional cost of revealing a Dragon card from hand, which XMage
    pays by choosing up to one card (`RevealDragonFromHandCost`) with no yes or no before it. The
    card's own name is the answer that reveals it, and the skip is the answer that doesn't, asked
    only of a player with a Dragon card."""
    return option["keyword"] == "Additional" and xmage_classes.uses(
        card, "new RevealDragonFromHandCost("
    )


@dataclass
class Together:
    """How far one cost that beholds several objects has been answered."""

    # How many spells were cast by then, which tells one such cost from the next.
    casts: int = 0
    # The permanents offered at the last question that were not picked.
    permanents: list[str] = field(default_factory=list)
    # Whether a card in hand was picked, which ends XMage's choice of permanents.
    in_hand: bool = False


def beheld_together(
    exporter: Exporter, who: str, card: str, position: Position
) -> None:
    """Queue one of several objects that a cost beholds. XMage asks for up to that many
    permanents, and then for the rest among the cards in hand (`BeholdType.doBehold`), so the first
    pick of a card in hand skips the permanents left."""
    casts = sum(exporter.casts.values())
    if exporter.hand_cards.beheld.casts != casts:
        exporter.hand_cards.beheld = Together(casts)
    beheld = exporter.hand_cards.beheld
    if position.purpose == "behold":
        beheld.permanents = list(position.behold_permanents)
    if card in beheld.permanents:
        if beheld.in_hand:
            raise Unsupported("a permanent beheld after a card in hand")
        beheld.permanents.remove(card)
    else:
        if beheld.permanents and not beheld.in_hand:
            exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        beheld.in_hand = True
    name = java_string(position.object_name(card))
    exporter.emit(f"setChoice({who}, {name});")


def answered(
    exporter: Exporter,
    who: str,
    pick: Json,
    position: Position,
    purpose: object,
    source: str | None = None,
) -> bool:
    """Queue the answer to a prompt for `purpose`, if it is one of these."""
    if purpose == "anchor" and pick["pick"] == "Named":
        # XMage chooses the word from a list of them (`ChooseModeEffect`).
        exporter.emit(f"setChoice({who}, {java_string(cast(str, pick['name']))});")
        return True
    if purpose == "may-pay-either":
        # XMage's `DoWhenCostPaid` asks whether to pay, and then its `OrCost` asks for the first
        # way or the second, only when both can be paid.
        paid = pick["pick"] == "Number"
        exporter.emit(f"setChoice({who}, {'true' if paid else 'false'});")
        if paid:
            way = java_string("Yes" if pick["n"] == 0 else "No")
            exporter.emit(f"setOptionalChoice({who}, {exporter.at(position)}, {way});")
        return True
    if pick["pick"] == "Card" and (
        purpose == "behold" or purpose == "choose" and position.behold_hand
    ):
        card = cast(str, pick["card"])
        if source is not None and beholds_several(exporter.cards, source):
            beheld_together(exporter, who, card, position)
            return True
        # XMage first asks "Choose a Dragon you control or reveal one from your hand?"
        # (`BeholdType.beholdOne`), yes for a permanent, only where there is one of each. A cost
        # that says "choose a creature you control or reveal a creature card from your hand" asks
        # the same.
        if position.behold_hand:
            permanent = "false" if card in position.behold_hand else "true"
            exporter.emit(f"setChoice({who}, {permanent});")
        name = java_string(position.object_name(card))
        exporter.emit(f"setChoice({who}, {name});")
        return True
    return False
