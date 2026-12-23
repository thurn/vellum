"""Answers XMage asks only optionally: a question it skips where there is only one thing to
do, or a yes or no before a pick."""

from __future__ import annotations

from itertools import pairwise
from typing import TYPE_CHECKING, cast

from .card_facts import Cards, Json
from .xmage_java import java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def may_discard(cards: Cards, card: str | None) -> bool:
    """Whether `card` offers a discard: XMage asks nothing of a player with no card to
    discard, where Vellum still asks yes or no."""
    if card is None:
        return False
    return any(
        i["kind"] == "Discard" and i.get("may") for i in cards.instructions(card)
    )


def forced_to_discard_next(exporter: Exporter) -> bool:
    """Whether the picks to discard from here end in one Vellum made without asking. If they
    empty the hand, XMage discards it without asking for any of them."""
    i = exporter.index + 1
    while i < len(exporter.trace):
        if any(a.get("purpose") == "discard" for a in exporter.trace[i].forced):
            return True
        if exporter.trace[i].purpose != "discard":
            break
        i += 1
    return False


def optional_answer(exporter: Exporter, who: str, p: Position, choice: str) -> str:
    """`choice` for a question that XMage may skip."""
    return f"setOptionalChoice({who}, {exporter.at(p)}, {java_string(choice)});"


def optional_pick(exporter: Exporter, card: str) -> tuple[bool, str] | None:
    """Whether XMage asks a yes or no before picking a card, and which queue it uses."""
    for ability in exporter.cards.abilities(card):
        instructions = cast(list[Json], ability.get("instructions", []))
        if any(
            i["kind"] == "Dig" and i.get("top") and i.get("optional")
            for i in instructions
        ):
            # "You may put one of those cards back on top of your library": XMage's look takes
            # up to one card as a target, with no yes or no.
            return (False, "addTarget")
        previous: Json | None = None
        for choose, move in pairwise(instructions):
            before, previous = previous, choose
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "ReturnToHand"
                and move.get("objects") == "Those"
            ):
                if before is not None and before["kind"] == "Mill":
                    # "Mill three cards. You may put a land card from among them into your
                    # hand": one optional choice among the milled cards, no yes or no.
                    return (False, "setChoice")
                if choose.get("objects") == "InZoneOf Graveyard":
                    # XMage asks for up to one graveyard card in a single choice.
                    return (False, "setChoice")
                # XMage asks whether to return a permanent, then takes it from the
                # target queue without treating it as a target of the ability.
                return (True, "addTarget")
    return exporter.cards.may_choose(card)
