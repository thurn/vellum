"""Normalizations of `render_diff` for one phrase that Oracle text writes two ways each."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .render_diff import Context


def unify_nonlegendary_copy(text: str, context: Context) -> str:
    """Writes the exception that a copied spell isn't legendary one way. Oracle says "except it
    isn't legendary if the spell is legendary" on some cards and "except the copy isn't
    legendary" on others: a copy of a spell that isn't legendary isn't either way. Both become
    "except it isn't legendary"."""
    return re.sub(
        r"\bexcept (?:it|the copy) isn't legendary(?: if the spell is legendary)?",
        "except it isn't legendary",
        text,
    )


# "Gets +1/+1 until end of turn for each creature you control"
DURATION_THEN_COUNT: re.Pattern[str] = re.compile(
    r"\b(gets? [+-]\w+/[+-]\w+) until end of turn (for each [^.,\"\n]+)"
)


def put_count_before_duration(text: str, context: Context) -> str:
    """Moves "until end of turn" after what a bonus counts: Oracle says "gets +1/+1 until end
    of turn for each creature you control" on most cards and "gets +1/+1 for each permanent
    card in your graveyard until end of turn" on some, and the renderer says the first. Both
    become "gets +1/+1 for each creature you control until end of turn"."""
    return DURATION_THEN_COUNT.sub(r"\1 \2 until end of turn", text)


# "You gain 2 life. Create a Lander token."
LIFE_THEN_TOKENS: re.Pattern[str] = re.compile(r"\b([Yy]ou gain \w+ life)\. [Cc]reate ")


def join_life_and_tokens(text: str, context: Context) -> str:
    """Joins gaining life and creating tokens into one sentence: Oracle says "you gain 3 life
    and create two tokens" on some cards and "You gain 2 life. Create a token." on others, for
    the same two instructions in the same order, and the renderer says the first."""
    return LIFE_THEN_TOKENS.sub(r"\1 and create ", text)
