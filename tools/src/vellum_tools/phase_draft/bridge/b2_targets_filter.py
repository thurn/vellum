"""Spells that target a given object: "Whenever you cast a spell that targets this
creature" (heroic, `Filter::Targets`).

Phase reads such a trigger as mode `SpellCast` with `valid_target` `Controller` (the
caster, "you") and a `valid_card` `Typed` filter whose properties hold `Targets` (or
`TargetsOnly`) with the filter of what the spell targets. This module reads:

- the `Targets` property: an inner `SelfRef` is `targets_this()`, a `Typed` inner filter is
  `Filter::Targets` of the permanents it accepts, and any other inner filter is refused
  (`properties:Targets`);
- the `TargetsOnly` property, the same with `only: true`, accepted only where the Oracle
  text says "targets only", and Phase's `HasSingleTarget` beside it, which says the same
  thing again and is accepted only where the text says "targets only a single";
- a `SpellCast` trigger whose spell filter has one of those properties, for "you". Every
  other `SpellCast` trigger stays unsupported with the node kind it had before
  (`trigger:SpellCast`). The face's Oracle line starting "Heroic — " adds `.heroic()`.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported, node_kind
from ..registry import PROPERTIES, TRIGGERS
from ..targets import STACK, filter_of

# The properties that ask what a spell targets.
TARGETS_KEYS = ("Targets", "TargetsOnly")


def targets_filter(node: Node, build: Build, only: bool) -> str:
    """`Filter::Targets` of the property's inner `filter`."""
    key = "TargetsOnly" if only else "Targets"
    inner = node.take("filter")
    kind = inner.get("type") if isinstance(inner, dict) else None
    if inner == {"type": "SelfRef"}:
        if only:
            raise Unsupported(
                "target property.filter: 'targets only' this object",
                f"properties:{key}",
            )
        return "targets_this()"
    if kind != "Typed" or not isinstance(inner, dict):
        raise Unsupported(
            f"target property.filter: unsupported value {kind!r}", f"properties:{key}"
        )
    permanents = filter_of(Node(dict(inner), "target property filter"), build)
    return (
        "Filter::Targets { what: &Recipients::Permanents(Objects::All { "
        f"zone: Zone::Battlefield, filter: {permanents} }}), "
        f"only: {'true' if only else 'false'} }}"
    )


def targets(node: Node, build: Build) -> str:
    return targets_filter(node, build, False)


def targets_only(node: Node, build: Build) -> str:
    if "targets only" not in build.description:
        raise Unsupported(
            "target property: TargetsOnly without 'targets only'",
            "properties:TargetsOnly",
        )
    return targets_filter(node, build, True)


def has_single_target(node: Node, build: Build) -> str:
    """Phase's second word for "targets only a single", which `TargetsOnly` already says."""
    if "targets only a single" not in build.description:
        raise Unsupported(
            "target property.type: unsupported value 'HasSingleTarget'",
            node_kind("target_property", "HasSingleTarget"),
        )
    return ""


def asks_what_it_targets(valid_card: object) -> bool:
    """Whether a `Typed` spell filter has a `Targets` or `TargetsOnly` property."""
    if not isinstance(valid_card, dict) or valid_card.get("type") != "Typed":
        return False
    properties = valid_card.get("properties")
    return isinstance(properties, list) and any(
        isinstance(p, dict) and p.get("type") in TARGETS_KEYS for p in properties
    )


def is_heroic(build: Build) -> bool:
    """Whether the face's Oracle line of this trigger starts with the heroic word."""
    return f"Heroic — {build.description}" in build.oracle_lines


def spell_cast(node: Node, build: Build) -> list[Ability]:
    """`SpellCast`: "Whenever you cast a spell that targets [something]"."""
    valid_card = node.take("valid_card")
    if not asks_what_it_targets(valid_card) or node.fields.get("valid_target") != {
        "type": "Controller"
    }:
        raise Unsupported(
            "trigger: unsupported SpellCast", node_kind("trigger", "SpellCast")
        )
    node.take("valid_target")
    for key, expected in (
        ("origin", None),
        ("destination", None),
        ("trigger_zones", ["Battlefield"]),
        ("phase", None),
        ("optional", False),
        ("damage_kind", "Any"),
        ("secondary", False),
        ("valid_source", None),
        ("batched", False),
    ):
        node.expect(key, expected)
    assert isinstance(valid_card, dict)
    spell = dict(valid_card)
    # The filter is of a spell: Phase's "Card" type names any spell.
    spell["properties"] = [*spell.get("properties", []), STACK]
    words = build.description
    if not words.startswith("Whenever you cast "):
        raise Unsupported(
            "trigger.description: unexpected wording", "description@SpellCast"
        )
    trigger = f"Trigger::casts(Players::You, {filter_of(Node(spell, 'trigger valid_card'), build)})"
    builder = f"Ability::triggered(&{trigger})"
    if is_heroic(build):
        builder += ".heroic()"
    return [ability(node.take("execute"), build, builder)]


PROPERTIES.register("Targets", targets)
PROPERTIES.register("TargetsOnly", targets_only)
PROPERTIES.register("HasSingleTarget", has_single_target)
TRIGGERS.register("SpellCast", spell_cast)
