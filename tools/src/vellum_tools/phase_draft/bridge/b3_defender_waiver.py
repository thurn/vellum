"""Defender waivers: Phase's `CanAttackWithDefender` static mode and `GenericEffect` form
as `Governed::AttackDespiteDefender` rule changes.

Handles static waivers on `SelfRef` ("this creature") or a `Typed` creature filter ("each
creature you control"), gated by an `IsPresent` condition ("as long as you control a ..."),
and one-shot `GenericEffect` waivers with `UntilEndOfTurn` ("this creature can attack this
turn as though it didn't have defender"). Other affected shapes and durations are rejected.
"""

from __future__ import annotations

from .. import amounts
from ..build import Ability, Build
from ..node import Node, Unsupported, items, node_kind
from ..registry import (
    CONDITIONS,
    EFFECTS,
    GATES,
    GENERIC_EFFECT_HEADS,
    GENERIC_EFFECT_MODES,
    STATIC_MODES,
)
from ..targets import filter_of, take_another
from . import b13_conds

CREATURE = "Filter::Types(Types::CREATURE)"


def affected(value: object, build: Build) -> str:
    """The `Objects` the waiver is about: this creature, or the creatures a filter accepts
    on the battlefield."""
    node = Node(value, "affected")
    kind = node.take("type")
    if kind == "SelfRef":
        node.finish()
        return "Objects::This"
    if kind == "Typed":
        filter_expression = filter_of(node, build)
        node.finish()
        if CREATURE not in filter_expression:
            raise Unsupported("CanAttackWithDefender: affected other than creatures")
        return (
            f"Objects::All {{ zone: Zone::Battlefield, filter: {filter_expression} }}"
        )
    raise Unsupported(f"CanAttackWithDefender: affected {kind!r}", f"affected:{kind}")


def take_rest(node: Node) -> None:
    """The fields of a static ability a defender waiver leaves empty."""
    node.expect("modifications", [])
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)


def can_attack_with_defender(node: Node, build: Build) -> Ability:
    """ "This creature can attack as though it didn't have defender." and "Each creature you
    control can attack as though it didn't have defender." """
    about = affected(node.take("affected"), build)
    take_rest(node)
    return Ability(f"Ability::rule_change(&attack_despite_defender({about}))")


def is_present(node: Node, build: Build) -> str:
    """ "You control a [permanent matching filter]": Phase's `IsPresent` condition."""
    raw = node.take("filter")
    filter_node = Node(raw, "condition.filter")
    if filter_node.fields.get("type") == "Or":
        return b13_conds.present_either(filter_node, build)
    filter_node.expect("type", "Typed", required=True)
    if filter_node.fields.get("controller") != "You":
        raise Unsupported(
            "condition.filter: expected controller You", "condition:IsPresent"
        )
    other = take_another(filter_node)
    filter_expression = filter_of(filter_node, build)
    filter_node.finish()
    objects = f"Objects::All {{ zone: Zone::Battlefield, filter: {filter_expression} }}"
    if other:
        objects = f"Objects::Other(&{objects})"
    return (
        f"Condition::Compare(Amount::Count(&{objects}), "
        "Comparison::AtLeast, Amount::Fixed(1))"
    )


def gate_is_present(node: Node, build: Build, expression: str) -> str:
    """Gate a static rule change with an `IsPresent` condition."""
    if not expression.startswith("Ability::rule_change("):
        raise Unsupported(
            "static.condition: IsPresent only supported on rule changes",
            "static.condition",
        )
    condition_expression = amounts.condition(dict(node.fields), build)
    for key in list(node.fields):
        node.take(key)
    node.finish()
    return f"{expression}.only_if(&{condition_expression})"


def generic_effect(code: Node, build: Build) -> str:
    """A one-shot `GenericEffect` granting a static ability until end of turn."""
    statics = items(code.fields.get("static_abilities"))
    first = statics[0] if len(statics) == 1 else None
    for head in GENERIC_EFFECT_HEADS:
        headed = head(code, build)
        if headed is not None:
            return headed
    mode = first.get("mode") if isinstance(first, dict) else None
    # A mode with fields is a one-key object, registered under its tag.
    if isinstance(mode, dict) and len(mode) == 1:
        mode = next(iter(mode))
    if mode in GENERIC_EFFECT_MODES:
        return GENERIC_EFFECT_MODES.reader(mode)(code, build)
    if not isinstance(first, dict) or first.get("mode") != "CanAttackWithDefender":
        raise Unsupported(
            "effect: unsupported GenericEffect",
            node_kind("effect", "GenericEffect"),
        )
    code.take("static_abilities")
    code.expect("target", None)
    duration = code.take("duration")
    if (
        duration != "UntilEndOfTurn"
        or build.scope.duration not in (None, "UntilEndOfTurn")
        or build.scope.all_players
    ):
        raise Unsupported(
            f"CanAttackWithDefender: unsupported duration {duration!r}",
            "effect.duration",
        )
    grant = Node(statics[0], "generic static")
    grant.expect("mode", "CanAttackWithDefender", required=True)
    about = affected(grant.take("affected"), build)
    grant.expect("condition", None)
    take_rest(grant)
    grant.take("description")
    grant.finish()
    return (
        "Effect::ChangeRule { "
        f"rule: &attack_despite_defender({about}), "
        "duration: Duration::EndOfTurn }"
    )


STATIC_MODES.register("CanAttackWithDefender", can_attack_with_defender)
CONDITIONS.register("IsPresent", is_present)
GATES.register("IsPresent", gate_is_present)
EFFECTS.register("GenericEffect", generic_effect)
