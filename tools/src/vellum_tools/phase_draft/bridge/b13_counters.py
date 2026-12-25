"""Counters of a named kind removed as a cost: "Remove three spore counters from this
creature" and "Remove a charge counter from this artifact".

Every kind that `CounterKind` names is read, from the one table of them
(`b7_amounts_refs.counter_variants`). Phase gives the cost no target, so the Oracle cost must
say that the counters come from "this" object.

Phase writes "X", "all" and "any number of" counters as a count of 4294967295, 4294967294 and
4294967293. `b15_counter_cost` reads those of a named kind. Any other is rejected by name.
"""

from __future__ import annotations

import re

from ..build import Build
from ..cost_words import phrases
from ..node import Unsupported
from .b7_amounts_refs import counter_variants

# The counts that stand for words, not numbers.
UNCOUNTED: dict[int, str] = {
    4294967295: "X",
    4294967294: "all",
    4294967293: "any-number",
}


def check_counted(count: object) -> None:
    """Rejects a cost of "X", "all" or "any number of" counters."""
    if type(count) is int and count in UNCOUNTED:
        which = UNCOUNTED[count]
        raise Unsupported(
            f"RemoveCounter: {which} counters", f"RemoveCounter.count:{which}"
        )


def remove_named(kind: str, n: int, word: str, build: Build) -> str:
    """The `CostPart` that removes `n` counters of `kind`, which Oracle text counts as
    `word`, from the object the cost is on."""
    variants = counter_variants()
    if kind not in variants:
        raise Unsupported(
            f"cost.counter_type: unsupported {kind!r}",
            f"RemoveCounter.counter_type:{kind}",
        )
    article = "(?:a|an)" if n == 1 else word
    say = re.compile(
        rf"{article} {re.escape(kind)} counters? from this [a-z]+", re.IGNORECASE
    )
    if not any(say.fullmatch(found) for found in phrases(build, "Remove")):
        raise Unsupported(
            "cost: the Oracle text does not remove the counter from this object",
            "RemoveCounter.target",
        )
    counter = f"CounterKind::{variants[kind]}"
    if n == 1:
        return f"CostPart::remove({counter})"
    return f"CostPart::remove_n({counter}, {n})"
