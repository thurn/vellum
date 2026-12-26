"""Spellings the readers write that the engine's card table refuses, rewritten on the assembled
face into the ones it reads.

"All creatures target player controls" is a filter of whose permanents they are to the reader
that writes it. A filter is read outside a resolution, where no player is the target, so the
card table refuses the card (`TableError::Players`). `permanents_controlled_by` says the same of
a resolution's player. A `TargetSpec` holds a filter and no `permanents(..)`, so "target creature
that player controls" keeps its own form.
"""

from __future__ import annotations

import re
from collections.abc import Iterator

# A filter that names a player whom only a resolution knows.
WHOSE: re.Pattern[str] = re.compile(
    r"Filter::Whose\(&(target_player\(\)|nth_target_player\(\d+\)|Players::ThatPlayer"
    r"|that_player\(\))\)"
)
PERMANENTS: re.Pattern[str] = re.compile(r"(?<!\w)permanents\(")
ALL = "Filter::All(&["


def closing(text: str, start: int) -> int:
    """The index just past the bracket that closes the one opened right before `start`."""
    depth = 1
    for index in range(start, len(text)):
        depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(text[index], 0)
        if depth == 0:
            return index + 1
    raise ValueError(f"unbalanced expression: {text}")


def arguments(text: str) -> Iterator[str]:
    """The parts of `text` between the commas outside every bracket."""
    depth = start = 0
    for index, char in enumerate(text):
        depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(char, 0)
        if char == "," and depth == 0:
            yield text[start:index].strip()
            start = index + 1
    if last := text[start:].strip():
        yield last


def controlled(filters: str) -> str | None:
    """`permanents_controlled_by` for the permanents that `filters` accepts, if exactly one of
    the filters it joins names such a player. None for any other filter."""
    joined = filters.startswith(ALL) and closing(filters, len(ALL)) == len(filters) - 1
    parts = list(arguments(filters[len(ALL) : -2])) if joined else [filters]
    owners = [found for part in parts if (found := WHOSE.fullmatch(part))]
    if len(owners) != 1:
        return None
    rest = [part for part in parts if WHOSE.fullmatch(part) is None]
    if not rest:
        kept = "Filter::Any"
    elif len(rest) == 1:
        kept = rest[0]
    else:
        kept = f"{ALL}{', '.join(rest)}])"
    return f"permanents_controlled_by(&{owners[0][1]}, {kept})"


def respelled(expression: str) -> str:
    """`expression` with each `permanents(..)` of such a player's respelled."""
    out: list[str] = []
    at = 0
    for found in PERMANENTS.finditer(expression):
        if found.start() < at:
            continue
        end = closing(expression, found.end())
        inner = respelled(expression[found.end() : end - 1])
        out.append(expression[at : found.start()])
        out.append(controlled(inner) or f"permanents({inner})")
        at = end
    return "".join([*out, expression[at:]])
