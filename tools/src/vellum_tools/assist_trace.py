"""What a scenario's trace says of assist (CR 702.132a): how much another player paid for a spell,
and with which of the sources Vellum tapped for it."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

from .mana_symbols import made_for_taps

Json = dict[str, object]

# The purposes of the caster's choice of a player, and of that player's choice of an amount.
HELPER = "assist-helper"
PAY = "assist-pay"


def amount(actions: Sequence[Json], trace: Sequence[Json], start: int, end: int) -> int:
    """The generic mana another player paid for the spell cast at `actions[start]`, which its caster
    pays the rest of at `trace[end]`."""
    return sum(
        cast(int, cast(Json, actions[i]["pick"])["n"])
        for i in range(start + 1, min(end, len(actions)))
        if actions[i]["action"] == "Answer" and trace[i].get("purpose") == PAY
    )


def helper_taps(position: Json, paid: int) -> int:
    """How many of the taps in `position` are the helper's, who paid `paid` mana: theirs come first,
    since they pay before the caster does."""
    names = cast(list[str], position.get("taps", []))
    mana = cast(list[Json], position.get("mana", []))
    made = taps = 0
    for product in made_for_taps(names, mana):
        if made >= paid:
            break
        made += sum(cast(int, m.get("amount", 1)) for m in product)
        taps += 1
    return taps


def undone(after: Json, card: object) -> bool:
    """Whether the cast of `card` was undone (CR 734.1): the spell is not on the stack once the
    helper has answered, and nothing was tapped for it."""
    stack = cast(list[Json], after.get("stack", []))
    return not after.get("taps") and all(item.get("name") != card for item in stack)
