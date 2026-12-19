"""Trigger heads that hold a slice, moved into a card-local `const`."""

from __future__ import annotations

from .build import Build
from .node import Unsupported

CONST_TRIGGER = "Ability::triggered(&const { "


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
