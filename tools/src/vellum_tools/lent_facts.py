"""Which card lends an ability that a scenario activates of another permanent."""

from __future__ import annotations

from collections.abc import Callable, Iterable, Sequence
from typing import cast

from .oracle_errors import Unsupported

Json = dict[str, object]


def lender(
    card: str,
    names: Iterable[str],
    abilities_of: Callable[[str], Sequence[Json]],
    grants: Sequence[tuple[str, Sequence[Json]]],
) -> tuple[str, str, int]:
    """The ability that another card of the scenario lends `card`, as Prodigal Sorcerer does
    Necrotic Ooze, as the lender's name, how it has the ability and its index. `names`
    are the cards described, `abilities_of` gives the abilities of one, and `grants` has those
    each card grants. The scenario doesn't say which card
    lends it, so it is known only where one card has or grants one activated ability that uses
    the stack."""
    found = [
        (name, "Own", int(cast(str, a["index"]).removeprefix("Own ")))
        for name in names
        if name != card
        for a in abilities_of(name)
        if a["kind"] == "Activated"
    ] + [
        (name, "Granted", i)
        for name, granted in grants
        if name != card
        for i, a in enumerate(granted)
        if a["kind"] == "Activated"
    ]
    if len(found) != 1:
        raise Unsupported(f"an ability lent to {card} by one of several")
    return found[0]
