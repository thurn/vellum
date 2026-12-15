"""How creatures assign combat damage: Phase's `AssignDamageFromToughness`,
`AssignDamageAsThoughUnblocked` and `AssignNoCombatDamage` as
`Governed::AssignsCombatDamage` rule changes, through `assigns_combat_damage`.

Phase writes Doran, the Siege Tower's "Each creature assigns combat damage equal to its
toughness rather than its power." and Rhox's "You may have ~ assign its combat damage as
though it weren't blocked." as a `Continuous` static ability with one modification, which
the `Continuous` reader hands here (`RULE_MODIFICATIONS`). Ophidian's "this creature
assigns no combat damage this turn" is a `GenericEffect` whose one static ability has the
mode `AssignNoCombatDamage`. Toughness assignment is read of this creature, each creature,
or the creatures a filter accepts; "as though it weren't blocked" of this creature only.
Every other shape, as toughness assignment for "target creature", is rejected.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Node, Unsupported, items
from ..registry import (
    DURATIONS,
    GENERIC_EFFECT_MODES,
    RULE_MODIFICATIONS,
    AbilityReader,
    duration_key,
)
from ..targets import filter_of

CREATURE = "Filter::Types(Types::CREATURE)"
# The Oracle phrasings each modification is read for, from the static ability's
# description: Phase folds conditions and other clauses into the same node, so any other
# sentence is refused.
SAID: dict[str, frozenset[str]] = {
    "AssignDamageFromToughness": frozenset(
        {
            "Each creature assigns combat damage equal to its toughness rather than its power.",
            "Each creature you control assigns combat damage equal to its toughness rather "
            "than its power.",
        }
    ),
    "AssignDamageAsThoughUnblocked": frozenset(
        {
            "You may have ~ assign its combat damage as though it weren't blocked.",
            "You may have this creature assign its combat damage as though it weren't "
            "blocked.",
        }
    ),
}


def creatures(value: object, build: Build, kind: str, *, others: bool) -> str:
    """The `Objects` the rule is about: this creature, or with `others` the creatures a
    filter accepts on the battlefield."""
    node = Node(value, "affected")
    tag = node.take("type")
    if tag == "SelfRef":
        node.finish()
        return "Objects::This"
    if tag == "Typed" and others:
        expression = filter_of(node, build)
        node.finish()
        if CREATURE not in expression:
            raise Unsupported(
                f"{kind}: affected other than creatures", f"{kind}:affected"
            )
        return f"Objects::All {{ zone: Zone::Battlefield, filter: {expression} }}"
    raise Unsupported(f"{kind}: affected {tag!r}", f"{kind}:affected")


def take_rest(node: Node) -> None:
    """The fields of a static ability a rule change leaves empty."""
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)


def rule(kind: str, assigns: str, *, others: bool) -> AbilityReader:
    """The reader of a `Continuous` static ability whose one modification is `kind`."""

    def reader(node: Node, build: Build) -> Ability:
        if build.description.strip() not in SAID[kind]:
            raise Unsupported(
                f"{kind}: description {build.description!r}", f"{kind}:description"
            )
        about = creatures(node.take("affected"), build, kind, others=others)
        take_rest(node)
        values = items(node.take("modifications"))
        modification = Node(values[0], "modification")
        modification.expect("type", kind, required=True)
        modification.finish()
        return Ability(
            f"Ability::rule_change(&assigns_combat_damage({about}, Assigns::{assigns}))"
        )

    return reader


def generic(node: Node, build: Build) -> str:
    """Phase's `GenericEffect` that says "this creature assigns no combat damage this
    turn". Any other is refused as before this reader, with no node kind of its own."""
    duration = build.scope.duration
    statics = node.fields.get("static_abilities")
    if not (
        isinstance(statics, list)
        and len(statics) == 1
        and isinstance(statics[0], dict)
        and statics[0].get("mode") == "AssignNoCombatDamage"
    ):
        raise Unsupported("effect: unsupported GenericEffect")
    node.expect("target", None)
    effect_duration = node.take("duration")
    if effect_duration not in (None, duration):
        raise Unsupported(
            f"AssignNoCombatDamage: duration {effect_duration!r}",
            "AssignNoCombatDamage:duration",
        )
    grant = Node(items(node.take("static_abilities"))[0], "generic static")
    grant.expect("mode", "AssignNoCombatDamage", required=True)
    about = creatures(
        grant.take("affected"), build, "AssignNoCombatDamage", others=False
    )
    grant.expect("condition", None)
    take_rest(grant)
    grant.take("description")
    values = items(grant.take("modifications"))
    if len(values) != 1:
        raise Unsupported("AssignNoCombatDamage: expected one modification")
    modification = Node(values[0], "modification")
    modification.expect("type", "AssignNoCombatDamage", required=True)
    modification.finish()
    grant.finish()
    if duration_key(duration) != "UntilEndOfTurn":
        raise Unsupported(
            f"AssignNoCombatDamage: duration {duration!r}",
            "AssignNoCombatDamage:duration",
        )
    until = DURATIONS.reader(duration_key(duration))(duration, build)
    return "change_rule(&assigns_combat_damage(" f"{about}, Assigns::Nothing), {until})"


RULE_MODIFICATIONS.register(
    "AssignDamageFromToughness",
    rule("AssignDamageFromToughness", "Toughness", others=True),
)
RULE_MODIFICATIONS.register(
    "AssignDamageAsThoughUnblocked",
    rule("AssignDamageAsThoughUnblocked", "AsThoughUnblocked", others=False),
)
GENERIC_EFFECT_MODES.register("AssignNoCombatDamage", generic)
