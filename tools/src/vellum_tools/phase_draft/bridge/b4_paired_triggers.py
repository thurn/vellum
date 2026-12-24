"""One printed trigger with two events, represented by two abilities sharing an effect."""

from __future__ import annotations

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported, node_kind, tag
from ..registry import TRIGGERS, TriggerReader

PAIRS: dict[str, tuple[str, str, str | None]] = {
    "EntersOrAttacks": ("ENTERS", "ATTACKS", "Battlefield"),
    "AttacksOrBlocks": ("ATTACKS", "BLOCKS", None),
}


def validate(mode: str, node: Node) -> None:
    """Neither half can have a separate gate or spend a shared use of the ability."""
    constraint = node.fields.get("constraint")
    if constraint is not None:
        path = f"{mode}.constraint"
        raise Unsupported(
            f"{path}: the events would each have their own limit",
            node_kind(path, tag(constraint) or constraint) or path,
        )
    if node.fields.get("condition") is not None:
        path = f"{mode}.condition"
        raise Unsupported(f"{path}: conditional triggers do not merge", path)


def paired(mode: str) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        first, second, destination = PAIRS[mode]
        event = f" {first.lower()} or {second.lower()}, "
        node.path = mode
        subject = node.take("valid_card")
        if subject != {"type": "SelfRef"}:
            path = f"{mode}.valid_card"
            raise Unsupported(
                f"{path}: expected SelfRef, got {subject!r}",
                node_kind(path, tag(subject)) or path,
            )
        node.expect("origin", None)
        node.expect("destination", destination)
        node.expect("trigger_zones", ["Battlefield"], required=True)
        node.expect("phase", None)
        node.expect("damage_kind", "Any")
        node.expect("secondary", False)
        node.expect("valid_target", None)
        node.expect("valid_source", None)
        node.expect("batched", False)

        optional = node.take("optional", False)
        execute = Node(node.take("execute"), f"{mode}.execute")
        execute_optional = execute.take("optional", False)
        if (
            type(optional) is not bool
            or type(execute_optional) is not bool
            or (execute_optional and not optional)
            or (
                optional
                and not build.description.partition(event)[2].startswith("you may ")
            )
        ):
            path = f"{mode}.optional"
            raise Unsupported(f"{path}: expected one optional effect", path)
        if execute.fields.get("condition") is not None:
            path = f"{mode}.execute.condition"
            raise Unsupported(f"{path}: conditional triggers do not merge", path)
        node.finish()

        if execute.fields.get("modal") is not None:
            # The two abilities would share the modes, not an effect.
            raise Unsupported(
                f"{mode}.execute.modal: modes on a paired trigger", "modal.trigger"
            )
        first_builder = f"Ability::triggered(&Trigger::{first})"
        drafted = ability(execute.fields, build, first_builder)
        effect = drafted.effect_expression()
        if optional:
            effect = f"may(you(), &{effect})"
        shared = f"PAIRED_EFFECT_{len(build.statics)}"
        build.statics.append(f"static {shared}: Effect = {effect};")
        # Translate once so both events use identical target indexes, and the effect
        # does not register a token, grant or other card-level definition twice.
        first_half = Ability(first_builder, (shared,), drafted.targets)
        second_half = Ability(
            f"Ability::triggered(&Trigger::{second})", (shared,), drafted.targets
        )
        return [
            first_half,
            Ability(f"{second_half.expression()}.in_paragraph_before()"),
        ]

    return read


def register(mode: str) -> None:
    TRIGGERS.register(mode, paired(mode), validate=lambda node: validate(mode, node))


for _mode in PAIRS:
    register(_mode)
