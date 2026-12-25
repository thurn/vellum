"""XMage's questions for "unless they sacrifice a nonland permanent or discard a card", which
Vellum asks as one pick of a permanent or a card, or none."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def queue_gives_up(
    exporter: Exporter,
    p: Position,
    action: Json,
    resolving: str,
    card: str | None,
    who: str,
) -> bool:
    """Queues XMage's answers to such a pick, and returns whether the action was one."""
    offers = p.gives_up
    if action.get("purpose", p.purpose) != "sacrifice-or-discard" or offers is None:
        return False
    permanents = cast("list[str]", offers["permanents"])
    cards = cast("list[str]", offers["cards"])
    left = cast(int, offers["left"])

    def says(yes: bool) -> None:
        exporter.emit(f"setChoice({who}, {'true' if yes else 'false'});")

    def names(name: str) -> None:
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(name))});")

    sacrifices = card in permanents
    if any(
        i["kind"] == "LoseLifeUnlessEach"
        for i in exporter.cards.instructions(resolving)
    ):
        # The effect's own class asks once for each pick left: "Sacrifice a permanent?" of a
        # player with one, and after a no, "Discard a card?" of a player with one.
        if card is None:
            for _ in range(left):
                for offered in (permanents, cards):
                    if offered:
                        says(False)
            return True
        if permanents:
            says(sacrifices)
        if not sacrifices:
            says(True)
        # XMage discards the only card of a hand without asking which.
        if sacrifices or len(cards) > 1:
            names(card)
        return True
    # `DoUnlessTargetPlayerOrTargetsControllerPaysEffect` asks whether to pay, and its `OrCost`
    # which of two costs the player could pay, yes for the first.
    says(card is not None)
    if card is not None:
        if permanents and cards:
            says(sacrifices != discard_first(exporter, resolving))
        names(card)
    return True


def discard_first(exporter: Exporter, resolving: str) -> bool:
    """Whether the card offers the discard before the sacrifice, the order of XMage's costs."""
    for instruction in exporter.cards.instructions(resolving):
        cost = cast("Json | None", instruction.get("cost")) or {}
        for part in cast("list[Json]", cost.get("parts", [])):
            if part.get("action") == "OneOf":
                first = cast("list[Json]", part["one_of"])[0]
                return cast("list[Json]", first["parts"])[0]["action"] == "Discard"
    return False
