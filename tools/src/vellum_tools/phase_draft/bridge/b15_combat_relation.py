"""The creatures in combat with another one: "blocking it", "blocked by it", or either.

Phase writes `BlockingSource` for "a creature blocking this creature", and `CombatRelation`
for the rest, with a `subject` that says who "it" is. Both are `Filter::InCombatWith`, of
the side of the block that the filtered creature is on (`CombatSide`) and of "it":

- `Source` is the object with the ability;
- `EventParentTarget` is the creature that became blocked, in a trigger on that;
- `ParentTarget` is "target creature" of a spell that targets nothing else. Phase drops that
  target, so its `TargetSpec` is written here, from the Oracle text.

A relation with a `scope` ("each creature it blocked this combat") asks what blocked
earlier, whether or not it still does. No vocabulary says that, so it stays refused.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, node_kind
from ..registry import PROPERTIES

IT = r"(?:it|~|this creature|[A-Z][\w',-]*(?: [\w',-]+)*?)"
SOURCE = "this()"
# Phase's directions, each with the creature's side of the block and the words that say it.
SIDES: dict[object, tuple[str, str]] = {
    "CandidateIsBlocker": ("Blocking", rf"\bblocking {IT}(?!\w)"),
    "SubjectIsBlocker": (
        "BlockedBy",
        rf"\bblocked by {IT}(?!\w)|(?:\bit's|{IT} is) blocking\b",
    ),
    "Either": ("Either", rf"\bblocking or blocked by {IT}(?!\w)"),
}
BLOCKER_WORDS: re.Pattern[str] = re.compile(
    # "As long as two or more creatures are blocking it" has the same relation.
    r"\bblocking (?:~|it\b|this creature\b|[A-Z])"
)
OF_TARGET: re.Pattern[str] = re.compile(r"\bblocking or blocked by target creature\b")


def refused(kind: str, why: str) -> Unsupported:
    return Unsupported(f"target property: {why}", f"target_property:{kind}")


def in_combat_with(side: str, objects: str) -> str:
    return f"Filter::InCombatWith(CombatSide::{side}, &{objects})"


def blocking_source(node: Node, build: Build) -> str:
    if not BLOCKER_WORDS.search(build.description):
        raise refused("BlockingSource@text", "the text names another creature")
    return in_combat_with("Blocking", SOURCE)


def subject_of(value: object, build: Build) -> str:
    """The `Objects` that a relation's `subject` names."""
    if value == "Source":
        return SOURCE
    if value == "EventParentTarget" and build.trigger_mode == "BecomesBlocked":
        return "that_card()"
    if value == "ParentTarget" and not build.targets:
        if OF_TARGET.search(build.description):
            build.add_target("TargetSpec::creature()")
            return "target()"
    raise refused(f"CombatRelation.subject:{value}", f"subject {value!r}")


def combat_relation(node: Node, build: Build) -> str:
    relation = node.take("relation")
    if not isinstance(relation, dict) or set(relation) != {"BlockPairing"}:
        raise refused("CombatRelation.relation", f"relation {relation!r}")
    pairing = Node(relation["BlockPairing"], "target_property:CombatRelation")
    direction = pairing.take("direction")
    scope = pairing.take("scope")
    pairing.finish()
    if scope is not None:
        raise refused(f"CombatRelation.scope:{scope}", "a block that may have ended")
    if direction not in SIDES:
        raise Unsupported(
            f"target property: direction {direction!r}",
            node_kind("target_property:CombatRelation.direction", direction),
        )
    side, words = SIDES[direction]
    subject = node.take("subject")
    objects = subject_of(subject, build)
    if objects != "target()" and not re.search(words, build.description):
        raise refused("CombatRelation@text", "the text names another relation")
    return in_combat_with(side, objects)


PROPERTIES.register("BlockingSource", blocking_source)
PROPERTIES.register("CombatRelation", combat_relation)
