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
