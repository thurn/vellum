"""Trigger heads that hold a slice, moved into a card-local `const`."""

from __future__ import annotations

import re

from .build import Build
from .node import Unsupported

CONST_TRIGGER = "Ability::triggered(&const { "


TRIGGER_CONST: re.Pattern[str] = re.compile(r"^const (TRIGGER_\d+):")


def referenced(statics: list[str], expression: str | None) -> list[str]:
    """`statics` without the hoisted triggers that neither `expression` nor another of them
    names: a reader that rewrote a trigger's head leaves its const unused, which the card's
    crate refuses to compile. With no expression, every static stays."""
    if expression is None:
        return statics
    kept: list[str] = []
    for line in statics:
        found = TRIGGER_CONST.match(line)
        if found is None or re.search(
            rf"\b{found[1]}\b",
            "\n".join([expression, *(s for s in statics if s != line)]),
        ):
            kept.append(line)
    return kept


# The names a draft may spell without a path that the card crates' prelude does not hold.
IMPORTS = {
    "ColorWords": "use vellum_card::ColorWords;",
    "SpecIx": "use vellum_card::SpecIx;",
}
USE: re.Pattern[str] = re.compile(r"^use ([\w:]+)::(?:\{([^}]*)\}|(\w+));$")


def spelled(name: str, code: str) -> bool:
    """Whether `code` names `name` other than as part of a longer path."""
    return re.search(rf"(?<![:\w]){name}\b", code) is not None


def imports(uses: set[str], code: str) -> list[str]:
    """The `use` lines of a card file whose code is `code`: those of `uses` cut to the names
    the code spells, since the card crate refuses an unused import, and one for each name of
    `IMPORTS` it spells. The names of one path share a line, since the card crate refuses a
    name imported twice. Any other line of `uses`, such as a comment, stays."""
    lines: set[str] = set()
    paths: dict[str, set[str]] = {}
    imported = [line for name, line in IMPORTS.items() if spelled(name, code)]
    for line in [*uses, *imported]:
        found = USE.match(line)
        if found is None:
            lines.add(line)
            continue
        path, group, single = found.groups()
        named = [n.strip() for n in (group or single).split(",")]
        paths.setdefault(path, set()).update(
            n for n in named if n and spelled(n, code)
        )
    for path, names in paths.items():
        if len(names) > 1:
            lines.add(f"use {path}::{{{', '.join(sorted(names))}}};")
        elif names:
            lines.add(f"use {path}::{min(names)};")
    return sorted(lines)


def preamble(uses: set[str], statics: list[str], expression: str | None) -> str:
    """The `use` lines and card-local statics above a card file's `pub static CARD`, whose
    value is `expression`. With no expression, every line stays."""
    kept = referenced(statics, expression)
    lines = (
        sorted(uses)
        if expression is None
        else imports(uses, "\n".join([expression, *kept]))
    )
    return "".join(f"{line}\n" for line in [*lines, *kept])


def hoisted_trigger(head: str, build: Build) -> str:
    """The trigger head `head`, with a `&const { Trigger::.. }` block that holds a slice
    (`&[..]`) moved into a card-local `const`. A reference to a slice nested in a call's
    arguments is not promoted to a static, so it would not outlive the block (E0716);
    a `const` item's initializer is promoted whole."""
    if not head.startswith(CONST_TRIGGER) or "&[" not in head:
        return head
    depth = 1
    end = -1
    for index in range(len(CONST_TRIGGER), len(head)):
        depth += {"{": 1, "}": -1}.get(head[index], 0)
        if depth == 0:
            end = index
            break
    if end < 0:
        raise Unsupported("trigger: unbalanced const block")
    inner = head[len(CONST_TRIGGER) : end].strip()
    name = f"TRIGGER_{len(build.statics)}"
    build.statics.append(f"const {name}: Trigger = {inner};")
    return f"Ability::triggered(&{name}{head[end + 1 :]}"
