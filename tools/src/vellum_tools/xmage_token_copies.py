"""The order XMage asks for where tokens may be made copies of a chosen permanent."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json, Unsupported
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter


def order_first(exporter: Exporter, action: Json, purpose: str | None) -> None:
    """Queues what XMage asks before "you may instead choose a creature" (Esix, Fractal Bloom)
    where another effect of the player's replaces the tokens too, as Parallel Lives does.

    XMage has the player order the two (`chooseReplacementEffect`). Vellum always offers the copies
    first, since the number of tokens comes out the same, so the card that offers them is named.
    """
    if purpose != "enter-as-copy":
        return
    players = cast(list[Json], exporter.setup.get("players", []))
    seat = cast(int, action["player"])
    if seat >= len(players):
        return
    here = [
        (name, ability["replaces_tokens"])
        for permanent in cast(list[Json], players[seat].get("battlefield", []))
        for name in [cast(str, permanent["card"])]
        for ability in exporter.cards.abilities(name, 0)
        if ability.get("replaces_tokens")
    ]
    choosers = [name for name, how in here if how == "Chosen"]
    if not choosers or len(here) == 1:
        return
    if len(here) > 2 or len(choosers) > 1:
        raise Unsupported("ordering more than two effects that replace tokens")
    who = exporter.player(seat)
    exporter.emit(f"setChoice({who}, {java_string(choosers[0])});")
