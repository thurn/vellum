"""Normalizations of `render_diff` for a whole clause that Oracle text and the renderer word
differently. Each pattern is bounded by the words around it that make the two mean the same.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .render_diff import Context


# A player who may discard any number of cards may discard none, so "you may" adds nothing.
OPTIONAL_ANY_NUMBER: re.Pattern[str] = re.compile(
    r"\b[Yy]ou may discard(?= any number of cards\b)"
)

# The cards a permanent's leaves-the-battlefield ability returns are the ones it exiled
# (CR 607.2a), whether it calls them "the exiled card" or "the cards exiled with ~".
RETURN_EXILED: re.Pattern[str] = re.compile(
    r"(\bleaves the battlefield, return )"
    r"(?:the exiled cards?|(?:the|all) cards exiled with ~)"
    r"( to the battlefield under )(?:its owner's|their owners') control\b"
)

# "If it's not that player's turn". Only this turn: other rules read "if it's not your turn".
IS_NOT: re.Pattern[str] = re.compile(r"\b([Ii]f it) isn't(?= that player's turn\b)")

EMPTY_GRAVEYARD: re.Pattern[str] = re.compile(
    r"\b([Aa]s long as) your graveyard has no cards in it\b"
)

# "You gain life equal to the number of creature cards in all graveyards"
LIFE_PER_CARD: re.Pattern[str] = re.compile(
    r"\b([Yy]ou gain) life equal to the number of ((?:\w+ )?)cards in all graveyards\b"
)

# "Each player loses life equal to the number of Swamps each player controls"
LIFE_PER_PERMANENT: re.Pattern[str] = re.compile(
    r"\b([Ee]ach player loses) life equal to the number of (\w+)s each player controls\b"
)

ONE_PLUS: re.Pattern[str] = re.compile(r"\b([Ww]here X is) 1 plus\b")

# What follows "discard any number of cards" and counts them as "that many".
AFTER_DISCARD = r"(\b[Dd]iscard any number of cards\.[^\n]*?)"

PAY_PER_DISCARD: re.Pattern[str] = re.compile(
    AFTER_DISCARD + r"\bpays \{X\}, where X is (\d+) times that many\b"
)

BONUS_PER_DISCARD: re.Pattern[str] = re.compile(
    AFTER_DISCARD
    + r"\b(gets? )\+(0|X)/\+(0|X) until end of turn, where X is that many\b"
)


def bonus_per_discard(match: re.Match[str]) -> str:
    power, toughness = ("1" if part == "X" else part for part in (match[3], match[4]))
    return (
        f"{match[1]}{match[2]}+{power}/+{toughness} for each card discarded this way"
        " until end of turn"
    )


def unify_equivalent_clauses(text: str, context: Context) -> str:
    """Writes each clause above one way."""
    text = OPTIONAL_ANY_NUMBER.sub("discard", text)
    text = RETURN_EXILED.sub(r"\1the exiled cards\2their owners' control", text)
    text = IS_NOT.sub(r"\1's not", text)
    text = EMPTY_GRAVEYARD.sub(r"\1 there are no cards in your graveyard", text)
    text = LIFE_PER_CARD.sub(
        r"\1 1 life for each \2card in each player's graveyard", text
    )
    text = LIFE_PER_PERMANENT.sub(r"\1 1 life for each \2 they control", text)
    text = ONE_PLUS.sub(r"\1 one plus", text)
    text = PAY_PER_DISCARD.sub(r"\1pays {\2} for each card discarded this way", text)
    return BONUS_PER_DISCARD.sub(bonus_per_discard, text)
