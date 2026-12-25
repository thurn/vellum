"""The setup commands for a Room that starts on the battlefield in an XMage test."""

from __future__ import annotations

from typing import cast

from .card_facts import Json, UNLOCKED_DOORS, Unsupported, setup_face


def room_card(who: str, name: str, permanent: Json, step: str) -> list[str]:
    """The commands for a Room of the player `who`, with its `name` as a Java string, in a
    scenario that starts in `step`. XMage puts one onto the battlefield with both doors locked,
    and the test player unlocks those the scenario starts with, without events.
    """
    if permanent["tapped"] or permanent["counters"] is not None:
        raise Unsupported(f"{permanent['card']} starting tapped or with counters")
    left, right = UNLOCKED_DOORS[setup_face(permanent)]
    lines = [f"addCard(Zone.BATTLEFIELD, {who}, {name}, 1, false);"]
    if left or right:
        doors = f"{str(left).lower()}, {str(right).lower()}"
        lines.append(
            f"doorsAtStart(playerA, {who}, PhaseStep.{step}, {name}, {doors});"
        )
    return lines


def chosen_name(setup: Json, seat: int, card: str) -> str:
    """The name XMage gives `card` on the battlefield when a player chooses it. A Room has the
    names of its unlocked doors alone (CR 709.5)."""
    permanents = cast(list[Json], setup["players"])[seat]["battlefield"]
    for permanent in cast(list[Json], permanents):
        if permanent["card"] == card and " // " in card:
            left, right = UNLOCKED_DOORS[setup_face(permanent)]
            if left != right:
                return card.split(" // ")[0 if left else 1]
    return card
