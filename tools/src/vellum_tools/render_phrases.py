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


# "Whenever a creature you control attacks alone, that creature gets"
ALONE_ATTACKER: re.Pattern[str] = re.compile(r"(\battacks alone, )that creature\b")


def name_lone_attacker(text: str, context: Context) -> str:
    """Writes the creature that attacked alone as "it": Oracle says "whenever a creature you
    control attacks alone, it gets ..." on some cards and "that creature gets ..." on others, and
    the trigger names only that creature. The renderer says the second."""
    return ALONE_ATTACKER.sub(r"\1it", text)


# "You may cast it without paying its mana cost"
CAST_IT_FREE: re.Pattern[str] = re.compile(
    r"\b(you may cast) it(?= without paying its mana cost\b)", re.IGNORECASE
)


def name_card_cast_free(text: str, context: Context) -> str:
    """Writes the card a player may cast for free as "that card": Oracle says "look at the top
    card of your library. You may cast that card without paying its mana cost" on some cards and
    "you may cast it without paying its mana cost" on others, for the one card the text named
    before. The renderer says the second."""
    return CAST_IT_FREE.sub(r"\1 that card", text)


# "+1/+1 for each creature you control until end of turn", "+1/+1 until end of turn for each
# creature you control" and "+X/+X until end of turn, where X is the number of creatures you
# control".
BONUS_FOR_EACH: re.Pattern[str] = re.compile(
    r"\+1/\+1 (?:for each ([^.,\n\"]+) until end of turn|until end of turn for each ([^.,\n\"]+))"
)
BONUS_X: re.Pattern[str] = re.compile(
    r"\+X/\+X until end of turn, where X is the number of ([^.,\n\"]+)"
)


def count_bonus_as_x(text: str, context: Context) -> str:
    """Writes a bonus of +1/+1 per object, until end of turn, one way: Oracle says "gets +X/+X
    until end of turn, where X is the number of creatures you control" on some cards and "gets
    +1/+1 until end of turn for each creature you control" on others, for the same bonus counted
    as the effect begins (CR 611.2c). The renderer says "gets +1/+1 for each creature you control
    until end of turn". The counted noun is singular in one form and plural in the other, so both
    lose the "s" that ends a word."""

    def bonus(match: re.Match[str]) -> str:
        counted = next(group for group in match.groups() if group)
        counted = re.sub(r"(?<=[a-rt-z])s\b", "", counted)
        return f"+X/+X until end of turn, where X is the number of {counted}"

    return BONUS_X.sub(bonus, BONUS_FOR_EACH.sub(bonus, text))
