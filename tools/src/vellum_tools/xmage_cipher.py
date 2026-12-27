"""XMage answers for cipher: the creature a card is encoded on, and the cast of its copy."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def answered(
    exporter: Exporter, who: str, pick: Json, p: Position, purpose: object
) -> bool:
    """Queues the answer to one of cipher's two questions, and returns whether it was one."""
    if purpose == "encode-creature":
        # XMage's `CipherEffect` asks whether to encode the card, then on which creature.
        card = cast("str | None", pick.get("card"))
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"addTarget({who}, {java_string(p.object_name(card))});")
        return True
    if purpose == "cast-encoded-copy":
        # XMage's cipher trigger is optional, so it asks whether to use it, and then casts the
        # copy with no other question than the spell's own.
        declined = pick["pick"] == "Pass"
        exporter.emit(f"setChoice({who}, {'false' if declined else 'true'});")
        return True
    return False
