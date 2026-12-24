"""The marks that make a drafted ability word a clause as its card does, where Oracle text
words one definition in two ways."""

from __future__ import annotations

import re
from collections.abc import Sequence
from dataclasses import replace

from . import render_diff
from .draft_borrow import SPELL
from .phase_draft.build import Ability

# Oracle paragraph breaks also delimit abilities on permanents. On spells Phase
# may return a builder for each sentence, even within a single paragraph.
SENTENCE: re.Pattern[str] = re.compile(r"(?<=[.!?])\s+|\n+")


def clauses(text: str, context: render_diff.Context) -> tuple[str, ...]:
    normalized = render_diff.normalize(text, context)
    if context.spell:
        return tuple(part for part in SENTENCE.split(normalized) if part)
    return tuple(normalized.splitlines())


# "Deals damage to target creature equal to ...": what is dealt damage comes first.
RECIPIENT_FIRST: re.Pattern[str] = re.compile(r"damage to .+ equal to ", re.IGNORECASE)


def lines_saying(
    said: Sequence[str], text: str, context: render_diff.Context
) -> list[str]:
    """The lines of `text`, a face's Oracle text, that have a clause of `said`. A clause
    is normalized, so only the line itself shows how the card words an amount."""
    return [
        line
        for line in text.splitlines()
        if any(part in said for part in clauses(line, context))
    ]


def worded(ability: Ability, lines: Sequence[str]) -> Ability:
    """`ability` with the marks that word it as `lines`, its card's text, do:
    `Ability::where_x` for "loses X life, where X is ..." and `Ability::recipient_first`
    for "deals damage to target creature equal to ..."."""
    marks = ""
    if any("where x is" in line.lower() for line in lines):
        marks += ".where_x()"
    if any(RECIPIENT_FIRST.search(line) for line in lines):
        marks += ".recipient_first()"
    return replace(ability, builder=ability.builder + marks) if marks else ability


def worded_apart(abilities: Sequence[Ability], lines: Sequence[str]) -> list[Ability]:
    """`abilities`, each marked by `worded`. A plain spell ability stays as it is: the
    spell's abilities merge into one, which is marked."""
    return [
        ability if ability.builder == SPELL else worded(ability, lines)
        for ability in abilities
    ]
