"""The reader of "Do this only once each turn" (`Limit::DoOnceEachTurn`).

Phase folds three different rules into `constraint: OncePerTurn`, which
`triggers.constraint_key` tells apart by the ability's wording. This module reads the one
that says "Do this only once each turn", as Irreverent Gremlin's "you may discard a card. If
you do, draw a card. Do this only once each turn."

The constraint reader sees only the drafted builder, not the effect, so the optional action
the limit needs is decided from the ability's Oracle wording: its effect starts "you may",
and the limit is its last sentence. Phase drops Ancient Cornucopia's "for each of that
spell's colors" (its `GainLife` amount is `Fixed 1`), so that wording is rejected, and the
card is written by hand.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported
from ..registry import CONSTRAINTS

LIMIT: str = "Do this only once each turn."

# A trigger condition, its comma, then an effect that offers a choice: "Whenever [...],
# you may [...]. Do this only once each turn."
OPTIONAL: re.Pattern[str] = re.compile(
    r"(?:When|Whenever|At) [^,]+, you may [^.]+\.(?: [^.]+\.)* "
)

# The wording Phase reads as a fixed amount.
COLORS_OF_THAT_SPELL: str = "for each of that spell's colors"


def do_once(node: Node, build: Build, expression: str) -> str:
    """`.do_only_once_each_turn()` on a trigger whose effect its controller may take or
    decline."""
    node.expect("type", "OncePerTurn")
    node.finish()
    description = build.description
    if COLORS_OF_THAT_SPELL in description:
        raise Unsupported(
            'constraint: Phase drops "for each of that spell\'s colors"',
            "constraint:OncePerTurn:do-once.colors",
        )
    if not description.endswith(f" {LIMIT}") or not OPTIONAL.fullmatch(
        description[: -len(LIMIT)]
    ):
        raise Unsupported(
            'constraint: "Do this only once each turn" without an optional action',
            "constraint:OncePerTurn:do-once",
        )
    return f"{expression}.do_only_once_each_turn()"


CONSTRAINTS.register("OncePerTurn:do-once", do_once)
