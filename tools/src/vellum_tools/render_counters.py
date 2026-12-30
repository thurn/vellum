"""The step of the card text comparison (`render_diff.NORMALIZATIONS`) for the counter that a card
is put onto the battlefield with."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .render_diff import Context

# "to the battlefield with an additional +1/+1 counter on it"
ADDITIONAL_COUNTER: re.Pattern[str] = re.compile(
    r"(\b(?:to|onto) the battlefield\b[^.\n]* with )an additional (\S+)(?= counter on it\b)"
)


def drop_additional_counter(text: str, context: Context) -> str:
    """Writes the counter a card is put onto the battlefield with as "a" counter. Oracle says
    "with an additional +1/+1 counter on it" on some cards and "with a +1/+1 counter on it" on
    others, for the same counter: either way the card also gets every counter it enters with by
    itself. The renderer says the second. "Return target creature card from your graveyard to
    the battlefield with an additional +1/+1 counter on it" becomes "... with a +1/+1 counter on
    it"."""
    return ADDITIONAL_COUNTER.sub(r"\1a \2", text)


def drop_choice_of_counter(text: str, context: Context) -> str:
    """Writes "put your choice of a reach or haste counter" as "put a reach or haste
    counter". Its controller chooses the kind either way, and Oracle text says both."""
    return re.sub(
        r"\b(put) your choice of (an? [^.\"\n]*?\bcounter\b)",
        r"\1 \2",
        text,
        flags=re.IGNORECASE,
    )


def unify_not_a_subtype(text: str, context: Context) -> str:
    """Writes "Vampire that isn't a Demon" as "non-Demon Vampire"."""
    return re.sub(
        r"(?<!\bor )(?<!\band )\b([A-Z][a-z]+) that isn't an? ([A-Z][a-z]+)\b",
        r"non-\2 \1",
        text,
    )
