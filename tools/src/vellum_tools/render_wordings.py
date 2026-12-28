"""Normalizations of `render_diff` for wordings that differ by one short phrase. Each writes
Oracle's way and the renderer's way as one."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .render_diff import Context

PHRASES: tuple[tuple[re.Pattern[str], str], ...] = tuple(
    (re.compile(pattern, re.IGNORECASE), plain)
    for pattern, plain in (
        # "Attack while creatures you control have total power 8 or greater" counts all of them.
        (r"\ball (creatures you control have total power)\b", r"\1"),
        # A permanent returned to a hand from the battlefield was put there.
        (
            r"\bwas returned to (your hand from the battlefield)\b",
            r"was put into \1",
        ),
        # "They" after "each opponent loses life" is that opponent.
        (
            r"\b(each opponent loses life equal to the life )they lost\b",
            r"\1that player lost",
        ),
        # The article before the second kind of card a search finds may be left out.
        (r"\b(basic land card or )an? (\w+ card)\b", r"\1\2"),
        # "Nontoken" before the first of two types covers both.
        (
            r"\b(nontoken (?:artifact|creature|enchantment|land) or )nontoken ",
            r"\1",
        ),
        # "The exiled card" is every card exiled with the object (CR 607.2a), which the renderer
        # lists where it can't tell that there is only one.
        (
            r"\breturn (?:all|the) cards exiled with ~ to the battlefield under their owners'"
            r" control\b",
            "return the exiled card to the battlefield under its owner's control",
        ),
        # Sacrificing and then searching is the same in one sentence or two.
        (r"\b(sacrifice any number of lands you control), then (search)\b", r"\1. \2"),
        # An activation limit and a cost reduction say the same in either order.
        (
            r"\b(activate only once each turn\.) (this ability costs [^.\n]*\.)",
            r"\2 \1",
        ),
    )
)


def unify_short_wordings(text: str, context: Context) -> str:
    """Applies `PHRASES`, and reads a card named for two people as one object: "when David and
    Carol Marcus enter" is "when ~ enters"."""
    for pattern, plain in PHRASES:
        text = pattern.sub(plain, text)
    if any(" and " in name for name in context.names):
        text = re.sub(r"~ enter\b", "~ enters", text)
    return text
