"""The "It's still a land" rider that Phase writes as a sub-ability after an effect that
adds a type."""

from __future__ import annotations

import re

from .node import Node

# "It's still a land": the sentence that keeps a permanent's own type through a change.
STILL_A: re.Pattern[str] = re.compile(r"\bit's still an? ", re.I)


def drops_rider(body: Node, child: object, text: str) -> bool:
    """Whether `child` is Phase's "It's still a land" rider after a `GenericEffect` that
    adds a type: a `Permanent` `AddType` of the permanent itself. `Modification::AddTypes`
    keeps the types the permanent has (CR 205.1b: "In such cases, all the object's prior
    card types, supertypes, and subtypes are retained."), so the rider says nothing more
    and is dropped."""
    if not isinstance(child, dict) or body.fields.get("type") != "GenericEffect":
        return False
    if not STILL_A.search(text):
        return False
    effect = child.get("effect")
    if (
        not isinstance(effect, dict)
        or effect.get("type") != "GenericEffect"
        or effect.get("target") is not None
        or child.get("sub_ability") is not None
        or child.get("cost") is not None
        or child.get("condition") is not None
    ):
        return False
    statics = effect.get("static_abilities")
    if not isinstance(statics, list) or len(statics) != 1:
        return False
    rider = statics[0]
    mods = rider.get("modifications") if isinstance(rider, dict) else None
    if not (
        isinstance(rider, dict)
        and rider.get("affected") == {"type": "SelfRef"}
        and isinstance(mods, list)
        and len(mods) == 1
        and isinstance(mods[0], dict)
        and mods[0].get("type") == "AddType"
    ):
        return False
    before = body.fields.get("static_abilities")
    return isinstance(before, list) and any(
        isinstance(m, dict) and m.get("type") == "AddType"
        for each in before
        if isinstance(each, dict)
        for m in each.get("modifications", [])
    )
