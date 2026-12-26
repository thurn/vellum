"""How both oracle exporters read an answer a scenario's trace records."""

from __future__ import annotations

from typing import cast

Json = dict[str, object]


def printed_mode(answer: Json) -> int | None:
    """The zero-based printed index of a mode, even if earlier modes were unaffordable."""
    if answer.get("kind") != "Mode":
        return None
    pick = cast(Json, answer["pick"])
    return cast(int, pick["n"]) if pick["pick"] == "Number" else None


def as_their_own(action: Json, decides_for: object) -> Json:
    """`action` as the player it was decided for takes it (CR 724.5): neither oracle scripts
    a controlling player, so both play the decision as the controlled player's.

    A block stays the answer of the player who made it. Only the active player's turn is ever
    controlled, and that player never blocks, so another player who answers for a blocker's
    controller was told to choose how those creatures block, which both oracles ask of them.
    `chosen_for` then names the creatures' controller."""
    if decides_for is None or "player" not in action:
        return action
    if action.get("kind") in ("Blocker", "BlockTarget"):
        return {**action, "chosen_for": decides_for}
    return {**action, "player": decides_for}
