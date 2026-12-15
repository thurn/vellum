"""Triggered abilities, keyed by the trigger's `mode`."""

from __future__ import annotations

from dataclasses import replace

from .build import Ability, Build
from .compose import ability, gate, gated
from .node import Node, Unsupported, tag
from .registry import CONSTRAINTS, TRIGGER_QUALIFIERS, TRIGGERS, TriggerReader

__all__ = ["TRIGGERS", "TriggerReader", "abilities", "triggered"]

# The exact wording of each kind of `OncePerTurn` constraint, and its key.
ONCE_PER_TURN = (
    ("This ability triggers only once each turn", "OncePerTurn:only-once"),
    ("for the first time each turn", "OncePerTurn:first-time"),
    ("Do this only once each turn", "OncePerTurn:do-once"),
)


def triggered(value: object, build: Build | None = None) -> Ability:
    """The one ability a trigger node becomes."""
    result = abilities(value, build)
    if len(result) != 1:
        raise Unsupported("trigger: expected one ability")
    return result[0]


def abilities(value: object, build: Build | None = None) -> list[Ability]:
    """The abilities a trigger node becomes, in Oracle order."""
    build = build if build is not None else Build()
    node = Node(value, "trigger")
    mode = node.take("mode")
    TRIGGERS.validate(mode, node)
    description = node.fields.get("description")
    build.description = description if isinstance(description, str) else ""
    condition = node.fields.get("condition")
    qualifier = f"{mode}+{tag(condition)}"
    if condition is not None and qualifier in TRIGGER_QUALIFIERS:
        result = TRIGGER_QUALIFIERS.reader(qualifier)(node, build)
        node.finish()
        return result
    reader = TRIGGERS.reader(mode)
    node.take("description")
    constraint = node.take("constraint")
    if constraint is not None:
        constraint_key(constraint, build.description)
    condition = node.take("condition")
    if condition is not None:
        gate(condition, "trigger")
    result = reader(node, build)
    node.finish()
    return [
        replace(
            drafted,
            builder=gated(
                condition, build, limited(constraint, build, drafted.builder)
            ),
        )
        for drafted in result
    ]


def constraint_key(constraint: object, description: str) -> str:
    """The `CONSTRAINTS` key of a trigger's constraint, or a rejection of the field."""
    key = tag(constraint)
    if key == "OncePerTurn":
        key = next((k for words, k in ONCE_PER_TURN if words in description), None)
        if key is None and any(k in CONSTRAINTS for _, k in ONCE_PER_TURN):
            raise Unsupported(
                "trigger.constraint: unknown OncePerTurn wording",
                "constraint:OncePerTurn",
            )
    if key not in CONSTRAINTS:
        raise Unsupported(
            f"trigger.constraint: unsupported value {constraint!r}",
            "trigger.constraint",
        )
    return str(key)


def limited(constraint: object, build: Build, expression: str) -> str:
    if constraint is None:
        return expression
    reader = CONSTRAINTS.reader(constraint_key(constraint, build.description))
    return reader(Node(constraint, "constraint"), build, expression)


def zone_trigger(
    builders: dict[tuple[str | None, str | None], str],
) -> TriggerReader:
    """A reader of a trigger on the permanent with the ability, by its origin and
    destination zones."""

    def read(node: Node, build: Build) -> list[Ability]:
        valid_card = node.take("valid_card")
        origin = node.take("origin")
        destination = node.take("destination")
        node.expect("trigger_zones", ["Battlefield"])
        node.expect("phase", None)
        node.expect("optional", False)
        node.expect("damage_kind", "Any")
        node.expect("secondary", False)
        node.expect("valid_target", None)
        node.expect("valid_source", None)
        node.expect("batched", False)
        builder = ""
        if valid_card == {"type": "SelfRef"}:
            builder = builders.get(
                (
                    str(origin) if origin is not None else None,
                    str(destination) if destination is not None else None,
                ),
                "",
            )
        if not builder:
            raise Unsupported("trigger.mode: unsupported for this subject and zones")
        return [
            ability(
                node.take("execute"), build, f"Ability::triggered(&Trigger::{builder})"
            )
        ]

    return read


ZONE_TRIGGERS: dict[str, dict[tuple[str | None, str | None], str]] = {
    "ChangesZone": {
        (None, "Battlefield"): "ENTERS",
        ("Battlefield", "Graveyard"): "DIES",
    },
    "LeavesBattlefield": {(None, None): "LEAVES"},
    "Attacks": {(None, None): "ATTACKS"},
}
for _mode, _builders in ZONE_TRIGGERS.items():
    TRIGGERS.register(_mode, zone_trigger(_builders))
