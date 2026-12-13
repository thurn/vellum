"""Blocking restrictions: Phase's `CantBeBlockedBy` and `CantBeBlockedExceptBy` static modes
as `Governed::BlockedBy` rule changes, with `BlockedBy::Matching`, `OnlyMatching`, `AtLeast`
and `AtMost`.

Phase parses "can't be blocked by more than one creature" (Charging Rhino) as
`CantBeBlockedBy` with an empty filter, and gives `CantBeBlockedExceptBy` its filter as free
text, so those shapes are read from the ability's description, by an exact whitelist of
phrasings, and every other shape is rejected.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported
from ..registry import PROPERTIES, STATIC_MODES
from ..targets import filter_of

COUNTS = {"one": 1, "two": 2, "three": 3}
CREATURE = "Filter::Types(Types::CREATURE)"
CREATURE_TAG = "Creature"
# "~ can't be blocked by more than one creature." in Phase's description.
AT_MOST: re.Pattern[str] = re.compile(
    r"(?:~|this creature) can't be blocked by more than (one|two|three) creatures?\.?",
    re.IGNORECASE,
)
# `CantBeBlockedExceptBy`'s free-text filters Vellum reads, and what each says.
EXCEPT_BY: dict[str, str] = {
    "creatures with flying": "BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING))",
    "two or more creatures": "BlockedBy::AtLeast(2)",
    "three or more creatures": "BlockedBy::AtLeast(3)",
}


def attackers(value: object, build: Build) -> str:
    """The `Objects` the restriction is about: this creature, or the creatures a filter
    accepts on the battlefield."""
    node = Node(value, "affected")
    kind = node.take("type")
    if kind == "SelfRef":
        node.finish()
        return "Objects::This"
    if kind == "Typed":
        filter_expression = filter_of(node, build)
        node.finish()
        if CREATURE not in filter_expression:
            raise Unsupported("CantBeBlockedBy: affected other than creatures")
        return (
            f"Objects::All {{ zone: Zone::Battlefield, filter: {filter_expression} }}"
        )
    raise Unsupported(f"CantBeBlockedBy: affected {kind!r}", f"affected:{kind}")


def blockers(value: object, build: Build) -> str | None:
    """The `Filter` of the blockers a `Typed` filter names, or None for an empty one. A
    blocker is always a creature, so a bare creature type adds nothing; a creature type
    alone ("Walls") is its subtype."""
    node = Node(value, "filter")
    node.expect("type", "Typed", required=True)
    types = node.fields.get("type_filters")
    if (
        isinstance(types, list)
        and len(types) == 1
        and isinstance(types[0], dict)
        and set(types[0]) == {"Subtype"}
        and not node.fields.get("properties")
        and node.fields.get("controller") is None
    ):
        subtype = types[0]["Subtype"]
        for key in ("type_filters", "properties", "controller"):
            node.take(key)
        node.finish()
        return f"Filter::Subtype(Subtype::{subtype})"
    if isinstance(types, list) and CREATURE_TAG in types:
        node.fields["type_filters"] = [t for t in types if t != CREATURE_TAG]
    expression = filter_of(node, build)
    node.finish()
    return None if expression == "Filter::Any" else expression


def rule(about: str, by: str) -> Ability:
    return Ability(f"Ability::rule_change(&blocked_by({about}, {by}))")


def take_mode(node: Node, tag: str) -> Node:
    """The fields of the one-key `mode` object `{tag: {...}}`."""
    mode = node.take("mode")
    if not isinstance(mode, dict) or set(mode) != {tag}:
        raise Unsupported(f"{tag}: mode {mode!r}")
    return Node(mode[tag], tag)


def take_rest(node: Node) -> None:
    """The fields of a static ability a blocking restriction leaves empty."""
    node.expect("modifications", [])
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)


def cant_be_blocked_by(node: Node, build: Build) -> Ability:
    """ "Can't be blocked by Walls", "by creatures with power 2 or less", and "by more than
    one creature", which Phase gives an empty filter."""
    mode = take_mode(node, "CantBeBlockedBy")
    about = attackers(node.take("affected"), build)
    take_rest(node)
    by = blockers(mode.take("filter"), build)
    mode.finish()
    if by is not None:
        return rule(about, f"BlockedBy::Matching(&{by})")
    counted = AT_MOST.fullmatch(build.description.strip())
    if counted is None:
        raise Unsupported(
            "CantBeBlockedBy: an empty filter", "CantBeBlockedBy:empty-filter"
        )
    return rule(about, f"BlockedBy::AtMost({COUNTS[counted.group(1).lower()]})")


def cant_be_blocked_except_by(node: Node, build: Build) -> Ability:
    """ "Can't be blocked except by creatures with flying" and "except by three or more
    creatures", from Phase's free-text filter."""
    mode = take_mode(node, "CantBeBlockedExceptBy")
    about = attackers(node.take("affected"), build)
    take_rest(node)
    text = mode.take("filter")
    mode.finish()
    if not isinstance(text, str) or text not in EXCEPT_BY:
        raise Unsupported(
            f"CantBeBlockedExceptBy: {text!r}", "CantBeBlockedExceptBy:free-text"
        )
    return rule(about, EXCEPT_BY[text])


def power_at_most(node: Node, build: Build) -> str:
    """ "With power N or less": a fixed N."""
    value = Node(node.take("value"), "PowerLE value")
    value.expect("type", "Fixed", required=True)
    n = value.take("value")
    value.finish()
    if not isinstance(n, int):
        raise Unsupported(f"PowerLE: value {n!r}")
    return f"Filter::PowerAtMost({n})"


STATIC_MODES.register("CantBeBlockedBy", cant_be_blocked_by)
STATIC_MODES.register("CantBeBlockedExceptBy", cant_be_blocked_except_by)
PROPERTIES.register("PowerLE", power_at_most)
