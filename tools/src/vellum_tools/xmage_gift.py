"""The opponent a gift is promised to, which XMage asks for as the last of a spell's costs."""

from __future__ import annotations

from typing import TYPE_CHECKING

from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter

# The purposes of the picks that pay a spell's other costs from the choice queue.
OBJECT_COSTS: frozenset[str] = frozenset({"discard", "sacrifice"})


def promise(exporter: Exporter, who: str, card: str, costs: int, face: int) -> None:
    """Queues the opponent for a gift promised with `card`, by name in the choice queue.
    Vellum asks only when there are several opponents, and its answer then queues the name.

    `GiftAbility` adds its cost (`PromiseGiftCost`) after the costs the spell already has, so
    XMage first takes the card discarded for Sazacap's Brew and then the opponent."""
    bit = exporter.cards.casting_bit(card, "Gift", face)
    if bit is None or not costs >> bit & 1:
        return
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if following and following[0].purpose == "choose-player":
        return
    answer_object_costs(exporter)
    opponent = "PlayerB" if who == "playerA" else "PlayerA"
    exporter.emit(f"setChoice({who}, {java_string(opponent)});")


def answer_object_costs(exporter: Exporter) -> None:
    """Queues the picks that pay the costs of the spell being cast, which later positions of
    the trace hold, and marks them as taken so that they are not queued again."""
    cast_at = exporter.index
    for at in range(cast_at + 1, len(exporter.trace)):
        p = exporter.trace[at]
        exporter.index = at
        answers = [a for a in p.forced if a.get("purpose") in OBJECT_COSTS]
        if p.kind != "Priority" and p.purpose in OBJECT_COSTS:
            answers.append(exporter.actions[at])
        for answer in answers:
            exporter.answer(answer, p)
            exporter.taken.add(id(answer))
        if p.kind == "Priority":
            break  # The spell has been cast.
    exporter.index = cast_at
