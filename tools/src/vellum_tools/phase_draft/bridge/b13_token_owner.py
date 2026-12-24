"""What `b5_arrival` asks about a creating sentence: who "its controller creates" is,
and which of its words are about the token. It imports no reader, so that `b5_arrival` can
import it."""

from __future__ import annotations

import re

CONTROLLER: re.Pattern[str] = re.compile(
    r"\b(?:its|that (?:creature|permanent|spell|artifact|enchantment|land)'s) controller"
    r" creates\b",
    re.I,
)


# What follows the creation in its sentence, and "the number of opponents you have".
AFTER_CREATING: re.Pattern[str] = re.compile(
    r"(?:, then\b|,? and you (?:gain|lose|draw)\b).*", re.I | re.S
)


def creating_words(clause: str) -> str:
    """The part of a creating sentence that can say something about the token, which
    `b5_arrival` searches for a "with", "has" or "gains" clause Phase left out."""
    clause = AFTER_CREATING.sub("", clause)
    return re.sub(r"\b(opponents) you have\b", r"\1", clause, flags=re.I)


def controller_says(description: str) -> bool:
    """Whether the text gives the token to the controller of one thing. "That permanent's
    controller or that player" also names a player, which `controller_of` cannot."""
    return CONTROLLER.search(description) is not None
