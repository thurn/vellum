"""Ability words and flavor words (CR 207.2c, 207.2d), which Phase can drop from the
description of an ability.

A word has no rules meaning, so `draft.compose_face` matches a sentence that starts with one
against the ability of the text after the dash, and writes the word on that ability, since a
card must render its Oracle text exactly. The text after the dash has to match on its own,
so a word never lets an ability whose data says something else match the sentence.

Some keyword abilities are printed the same way but do add rules ("Exhaust — " can be
activated only once). Those are never split off.
"""

from __future__ import annotations

import re
from dataclasses import replace

from ..build import Ability

# "Landfall — ...", "Council's dilemma — ...", "Descend 4 — ...". A keyword's cost
# ("Ward—Pay 2 life.") has no spaces around its dash.
PRINTED: re.Pattern[str] = re.compile(
    r"^([A-Z][^—•\"(){}\[\]:.\n]{0,60}?) — ", re.MULTILINE
)
# The keyword abilities printed like a word, whose rules the text after the dash lacks.
KEYWORD_DASHES: frozenset[str] = frozenset(
    {
        "boast",
        "companion",
        "exhaust",
        "forecast",
        "max speed",
        "power-up",
        "solved",
        "to solve",
    }
)
# Saga chapter symbols, and the headers of a modal line.
NOT_A_WORD: re.Pattern[str] = re.compile(r"(?:[IVX]+(?:, [IVX]+)*$|Choose )")

# The words `Designation` has a builder for. Each of these needs a triggered ability.
ON_A_TRIGGER: frozenset[str] = frozenset(
    {
        "battalion",
        "enrage",
        "heroic",
        "inspired",
        "landfall",
        "magecraft",
        "valiant",
    }
)
# And these go on any ability.
ON_ANY: frozenset[str] = frozenset(
    {"coven", "domain", "imprint", "lieutenant", "revolt", "undergrowth"}
)
TRIGGERED: tuple[str, ...] = ("Ability::triggered(",)
# A builder call that already gives the ability a designation.
DESIGNATED: re.Pattern[str] = re.compile(
    rf"\.(?:{'|'.join(sorted(ON_A_TRIGGER | ON_ANY))}|strive|max_speed|solved"
    r"|infinity|anchored|at_class_level)\("
)


def printed(oracle: str) -> dict[str, str]:
    """The ability and flavor words that begin a line of `oracle`, by their folded case."""
    return {
        word.casefold(): word
        for word in PRINTED.findall(oracle)
        if word.casefold() not in KEYWORD_DASHES and not NOT_A_WORD.match(word)
    }


def split(sentence: str, words: dict[str, str]) -> tuple[str, str] | None:
    """The printed word a normalised clause begins with, and the rest of the clause."""
    prefix, dash, body = sentence.partition("—")
    word = words.get(prefix.strip().casefold()) if dash else None
    return None if word is None else (word, body.strip())


def worded(ability: Ability, word: str) -> Ability:
    """`ability` printed after `word`: by its `Designation` builder where it has one, else
    as a flavor word of the face."""
    # The renderer writes "Void" from the ability's condition.
    if word == "Void" or DESIGNATED.search(ability.builder):
        return ability
    name = word.casefold()
    if name in ON_ANY and ability.builder.startswith("Ability::"):
        # A spell ability stays as it is, so that `draft.spell_body` can merge it.
        if ability.builder != "Ability::spell()":
            return replace(ability, builder=f"{ability.builder}.{name}()")
    elif name in ON_A_TRIGGER and ability.builder.startswith(TRIGGERED):
        return replace(ability, builder=f"{ability.builder}.{name}()")
    return replace(ability, flavor_word=word)
