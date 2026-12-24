"""The Oracle lines a modal ability says: a header and one "•" line for each mode."""

from __future__ import annotations

import re
from typing import cast

from .node import Json

# An activated ability's header: its cost, then the choice. A restriction after the choice
# ("Choose one. Activate only as a sorcery.") is not read.
ACTIVATED: re.Pattern[str] = re.compile(r"[^:]+: (?P<choice>Choose [^:]+ —)")


def header(
    lines: list[str], texts: list[str], trigger: str | None
) -> tuple[str, str] | None:
    """The one line of `lines` before the "•" lines of exactly the modes `texts`, and the
    choice it says. `trigger` is a triggered ability's own words, which the line must start
    with, or None for an activated ability."""
    bullets = [f"• {text}" for text in texts]
    found: set[tuple[str, str]] = set()
    for at in range(1, len(lines) - len(bullets) + 1):
        end = at + len(bullets)
        if lines[at:end] != bullets or "".join(lines[end : end + 1]).startswith("•"):
            continue
        line = lines[at - 1]
        if trigger is None:
            match = ACTIVATED.fullmatch(line)
            if match:
                found.add((line, match["choice"]))
            continue
        said, comma, choice = line.rpartition(", choose ")
        _, dash, plain = said.partition(" — ")
        if comma and trigger and trigger in (said, dash and plain):
            found.add((line, f"choose {choice}"))
    return found.pop() if len(found) == 1 else None


def missing_description(raw: object, description: object, field: str) -> str | None:
    """`field`, if its node `raw` needs a description and has none. An activated ability
    with modes has none: its reader finds its lines."""
    if isinstance(description, str) and description:
        return None
    modal = cast(Json, raw).get("modal") if isinstance(raw, dict) else None
    return field if modal is None else None


def paragraph(heading: str, texts: list[str]) -> str:
    return "\n".join([heading, *(f"• {text}" for text in texts)])
