"""Checks of a cost's Oracle wording against the Phase cost node read from it.

Phase drops words from some costs: "Sacrifice another colorless creature" is a `Sacrifice` of
an `Another` permanent with no colour, "Sacrifice up to three permanents" is one permanent,
and "Return this enchantment to its owner's hand" is a `ReturnToHand` of any permanent. A
reader that builds a chosen cost part from such a node would state a different cost than the
card prints. So each reader of a chosen object gives this module the words its own reading
accounts for, and the cost is accepted only when the face's Oracle text has a phrase of
exactly those words after the cost's verb.
"""

from __future__ import annotations

import re

from .build import Build
from .node import Unsupported

COUNT_WORDS: dict[str, int] = {
    "a": 1,
    "an": 1,
    "another": 1,
    "one": 1,
    "two": 2,
    "three": 3,
    "four": 4,
    "five": 5,
    "six": 6,
    "seven": 7,
    "eight": 8,
    "nine": 9,
    "ten": 10,
}
# The words Oracle text spells a card type with, singular and plural, and "historic" (CR 700.6).
NOUNS: dict[str, tuple[str, ...]] = {
    "Artifact": ("artifact", "artifacts"),
    "Creature": ("creature", "creatures"),
    "Enchantment": ("enchantment", "enchantments"),
    "Land": ("land", "lands"),
    "Permanent": ("permanent", "permanents"),
    "Planeswalker": ("planeswalker", "planeswalkers"),
    "Battle": ("battle", "battles"),
    "Card": ("card", "cards"),
    "Token": ("token", "tokens"),
    "Historic": ("historic",),
}
SUBTYPE: re.Pattern[str] = re.compile(r"^[A-Z][a-z]+$")


def plurals(word: str) -> tuple[str, ...]:
    """The lower-case spellings of a subtype: "Elf" is also "elves"."""
    low = word.lower()
    forms = [low, low + "s", low + "es"]
    if low.endswith("f"):
        forms.append(low[:-1] + "ves")
    return tuple(forms)


def phrases(build: Build, verb: str) -> list[str]:
    """The words after `verb` in each cost of an activated ability of the face's Oracle text,
    where a cost is a part of the text before the first colon of a line, split at commas.
    """
    lines = build.oracle_lines or [build.description]
    found: list[str] = []
    for line in lines:
        head, colon, _ = line.partition(":")
        if line.startswith("Equip\N{EM DASH}"):
            # "Equip—Discard a card." is all cost, with no colon (CR 702.6a).
            head = line.removeprefix("Equip\N{EM DASH}").partition(".")[0]
        elif not colon:
            continue
        for part in head.split(", "):
            if part.lower().startswith(verb.lower() + " "):
                found.append(part[len(verb) + 1 :].strip())
    return found


def accepts(
    phrase: str,
    count: int,
    nouns: set[str],
    extra: set[str],
    subtypes: set[str],
    other: bool,
) -> bool:
    """Whether `phrase` says `count` of the objects named by `nouns` and nothing besides
    `extra` words: a count word ("another" exactly when `other`), then every word spelled by the filter.
    """
    words = re.findall(r"[A-Za-z']+", phrase)
    if not words:
        return False
    first = words[0].lower()
    if COUNT_WORDS.get(first) != count or (first == "another") != other:
        return False
    rest = {word.lower() for word in words[1:]}
    allowed = set(extra)
    required: list[set[str]] = []
    for noun in nouns:
        required.append(set(NOUNS[noun]))
        allowed |= set(NOUNS[noun])
    for subtype in subtypes:
        required.append(set(plurals(subtype)))
        allowed |= set(plurals(subtype))
    if not rest <= allowed:
        return False
    return all(rest & options for options in required)


def confirm(
    build: Build,
    verb: str,
    count: int,
    nouns: set[str],
    extra: set[str],
    subtypes: set[str],
    other: bool,
    what: str,
) -> None:
    """Raises `Unsupported` unless some `verb` cost of the Oracle text says exactly this."""
    if any(
        accepts(phrase, count, nouns, extra, subtypes, other)
        for phrase in phrases(build, verb)
    ):
        return
    raise Unsupported(
        f"{what}: the Oracle text does not say the cost Phase gives",
        f"{what.replace(' ', '_')}@wording",
    )


def accepts_either(
    phrase: str,
    count: int,
    members: list[tuple[set[str], set[str], set[str]]],
    other: bool,
) -> bool:
    """Whether `phrase` says `count` of "A or B", with one (nouns, extra, subtypes) member
    for each alternative in the order Phase lists them: a count word ("another" exactly when
    `other`), then each alternative's words, the alternatives joined by "or".
    """
    words = re.findall(r"[A-Za-z']+", phrase)
    if not words:
        return False
    first = words[0].lower()
    if COUNT_WORDS.get(first) != count or (first == "another") != other:
        return False
    segments: list[list[str]] = [[]]
    for word in words[1:]:
        if word.lower() == "or":
            segments.append([])
        else:
            segments[-1].append(word.lower())
    if len(segments) != len(members):
        return False
    for segment, (nouns, extra, subtypes) in zip(segments, members, strict=True):
        allowed = set(extra)
        required: list[set[str]] = []
        for noun in nouns:
            required.append(set(NOUNS[noun]))
            allowed |= set(NOUNS[noun])
        for subtype in subtypes:
            required.append(set(plurals(subtype)))
            allowed |= set(plurals(subtype))
        if not set(segment) <= allowed:
            return False
        if not all(set(segment) & options for options in required):
            return False
    return True


def confirm_either(
    build: Build,
    verb: str,
    count: int,
    members: list[tuple[set[str], set[str], set[str]]],
    other: bool,
    what: str,
) -> None:
    """Raises `Unsupported` unless some `verb` cost of the Oracle text says "A or B" for
    exactly these alternatives."""
    if any(
        accepts_either(phrase, count, members, other) for phrase in phrases(build, verb)
    ):
        return
    raise Unsupported(
        f"{what}: the Oracle text does not say the cost Phase gives",
        f"{what.replace(' ', '_')}@wording",
    )
