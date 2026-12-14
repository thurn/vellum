"""Static abilities, and the effects that grant one for a while."""

from __future__ import annotations

from .build import Ability, Build
from .compose import gate, gated
from .node import Node, Unsupported, items, node_kind
from .registry import DURATIONS, MODIFICATIONS, STATIC_MODES, duration_key
from .targets import objects_of

__all__ = ["MODIFICATIONS", "STATIC_MODES", "generic_effect", "modification", "static"]


def static(value: object, build: Build) -> Ability:
    """The ability a `static_abilities` entry becomes, by its `mode`."""
    node = Node(value, "static")
    mode = node.fields.get("mode")
    # A mode with fields is a one-key object, `{"CantBeBlockedBy": {...}}`: its reader is
    # registered under the tag and takes `mode` itself to read the fields.
    tag = next(iter(mode)) if isinstance(mode, dict) and len(mode) == 1 else mode
    if tag not in STATIC_MODES:
        raise Unsupported(
            f"static_abilities: unsupported {mode!r}", node_kind("static", mode)
        )
    if tag == mode:
        node.take("mode")
    description = node.take("description")
    build.description = description if isinstance(description, str) else ""
    condition = node.take("condition")
    if condition is not None:
        gate(condition, "static")
    result = STATIC_MODES.reader(tag)(node, build)
    node.finish()
    return Ability(
        gated(condition, build, result.builder), result.effects, result.targets
    )


def modification(value: object, build: Build) -> str:
    """The `Modification` expression of a static ability's modification."""
    node = Node(value, "modification")
    result = MODIFICATIONS.reader(node.take("type"))(node, build)
    node.finish()
    return result


def generic_effect(node: Node, build: Build, duration: object) -> str:
    """The effect of Phase's `GenericEffect`: continuous static abilities that apply
    to the objects each names for `duration`."""
    effects: list[str] = []
    for value in items(node.take("static_abilities")):
        grant = Node(value, "generic static")
        grant.expect("mode", "Continuous", required=True)
        objects = objects_of(grant.take("affected"), build)
        for key in ("condition", "affected_zone", "effect_zone"):
            grant.expect(key, None)
        grant.expect("active_zones", [])
        grant.expect("characteristic_defining", False)
        grant.take("description")
        modifications = [
            modification(entry, build) for entry in items(grant.take("modifications"))
        ]
        grant.finish()
        if not modifications:
            raise Unsupported("generic static.modifications: expected one")
        until = DURATIONS.reader(duration_key(duration))(duration, build)
        effects.append(f"modify({objects}, &[{', '.join(modifications)}], {until})")
    if len(effects) != 1:
        raise Unsupported("effect.static_abilities: expected one static ability")
    return effects[0]
