"""A `TargetOnly` head whose later links all name its one target.

Phase writes a target that only a later instruction uses as a head with no effect: "Search
your library for cards with the same name as target creature", or "target creature you
control has base power and toughness 4/4". CR 115.1: "Some spells and abilities require
their controller to choose one or more targets for them." The head adds the target, and the
links after it name it by `ParentTarget`.

Phase drops clauses from these chains, so the head is read only when the sentence has one
"target" word and no other player chooses, the links name no other object by reference, and
an instruction that is drafted uses the target.
"""

from __future__ import annotations

import json
import re

from ..build import Build
from ..compose import ability
from ..node import Node, Unsupported, tag
from ..registry import TARGET_HEADS
from ..target_counts import TargetCounts
from ..target_numbers import TARGET_WORD
from ..targets import target

# References to something other than the head's one target.
OTHER_REFERENCE: re.Pattern[str] = re.compile(
    r'"(?:ParentTarget\w+|Tracked\w*|Scoped\w*|Declared\w*|player_scope)"'
)
USES_TARGET: re.Pattern[str] = re.compile(r"(?<![\w:])target\(\)")


def only_target(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> tuple[str, ...] | None:
    """The effects of the chain, or None to leave the head to `heads.read_head`."""
    if not isinstance(child, dict) or duration is not None or up_to or test or optional:
        return None
    words = json.dumps(child)
    if (
        tag(body.fields.get("target")) != "Typed"
        or "ParentTarget" not in words
        or OTHER_REFERENCE.search(words)
        or len(TARGET_WORD.findall(build.description)) != 1
        or " chooses " in build.description
    ):
        return None
    body.take("type")
    chosen = target(body.take("target"), build)
    body.finish()
    if not chosen.spec or chosen.kind != "Permanent":
        raise refused("not a target permanent")
    build.add_target(chosen.spec)
    effects = ability(child, build, parent=True).effects
    if len(build.targets) != 1:
        raise refused("a later target")
    if not any(USES_TARGET.search(effect) for effect in effects):
        raise refused("no instruction uses the target")
    return effects


def refused(why: str) -> Unsupported:
    return Unsupported(f"effect:TargetOnly: {why}", "effect:TargetOnly")


TARGET_HEADS.add(only_target)
