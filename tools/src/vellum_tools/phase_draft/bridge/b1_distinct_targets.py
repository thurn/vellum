"""Phase's `Another` target property among a spell's targets: `TargetSpec::distinct()`.

Phase writes "another target" as `properties: [{"type": "Another"}]` on a `Typed` target. On a
spell with two target words, the second ("Another target creature gets -2/-2", "deals 2
damage to any other target") can't choose what the first chose: Vellum's
`TargetSpec::distinct()`. On a permanent's ability the same words usually mean "not this
permanent", Vellum's `TargetSpec::other()`, and sometimes both.

A spell's targets are spread along its `sub_ability` chain, one effect for each, so this
module reads the whole chain as one fold (`FOLDS`): each link's effect through the usual
effect readers, with the `Another` taken off its target, and the later target's spec marked
`.distinct()`. The later target's effect is renumbered to name that spec: `target()` becomes
`nth_target(1)`, and "any target" damage names `Recipients::target(SpecIx::new(1))`.

What is not read, and why:

- A triggered ability (its Oracle text opens with "When", "Whenever" or "At") and an
  activated one (its chain's `kind` is `Activated`) are a permanent's: `Another` there is
  rejected as `target_property:Another@multi-target-permanent` when an earlier target exists.
  Choosing between `.other()` and `.distinct()` needs the permanent's card types, which a
  reader is not given.
- `Another` on a spell's first target is rejected as `target_property:Another@first`: Phase drops
  an earlier target there (Fall of the Hammer's "Target creature you control deals damage
  ... to another target creature" parses as one target).
- `Another` on a permanent's only target stays `target_property:Another`, the kind it had.
- `Another` on a later target of the same effect (Blood Feud's "Target creature fights
  another target creature") is rejected as `target_property:Another@same-effect`.
"""

from __future__ import annotations

import copy
import re
from typing import cast

from ..build import Build
from ..effects import effect
from ..node import Json, Node, Unsupported
from ..registry import FOLDS, PROPERTIES

ANOTHER: Json = {"type": "Another"}
# A triggered ability's Oracle text, after an ability word if it has one.
TRIGGER_OPENING: re.Pattern[str] = re.compile(
    r"^(?:[A-Z][^.—]*? — )?(?:When|Whenever|At)\b"
)
# An object or player reference the effect readers write for the first target.
FIRST_OBJECTS: re.Pattern[str] = re.compile(r"(?<![\w])target\(\)")
FIRST_PLAYER: re.Pattern[str] = re.compile(r"(?<![\w])target_player\(\)")
ANY_TARGET_DAMAGE: re.Pattern[str] = re.compile(r"^deal_damage_to_any_target\((\d+)\)$")
# Fields of a sub-ability this module reads, and the value each must have.
EXPECTED: dict[str, object] = {
    "cost": None,
    "condition": None,
    "target_prompt": None,
    "sorcery_speed": False,
    "optional_targeting": False,
    "optional": False,
    "forward_result": False,
}


def is_spell(build: Build) -> bool:
    """Whether the ability being read is a spell's, from its Oracle text: a triggered
    ability opens with its trigger and an activated ability has a cost colon."""
    return (
        bool(build.description)
        and not TRIGGER_OPENING.match(build.description)
        and ":" not in build.description
    )


def another(build: Build) -> str:
    """`Another` read where no fold took it off: rejected with the shape it was found in."""
    spell = is_spell(build)
    if not build.targets:
        kind = "target_property:Another@first" if spell else "target_property:Another"
    elif spell:
        kind = "target_property:Another@same-effect"
    else:
        kind = "target_property:Another@multi-target-permanent"
    raise Unsupported(f"target property: unsupported Another ({kind})", kind)


def marks_another(value: object) -> bool:
    """Whether a target node has the `Another` property."""
    if not isinstance(value, dict):
        return False
    properties = value.get("properties")
    return isinstance(properties, list) and ANOTHER in properties


def without_another(value: Json) -> Json:
    """The target node without `Another`: "any other target" is a `Typed` target with no
    type, controller or other property, which is "any target"."""
    target = copy.deepcopy(value)
    listed = target.get("properties")
    properties = [p for p in listed if p != ANOTHER] if isinstance(listed, list) else []
    if (
        target.get("type") == "Typed"
        and not target.get("type_filters")
        and target.get("controller") is None
        and not properties
    ):
        return {"type": "Any"}
    target["properties"] = properties
    return target


def renumbered(expression: str, spec: int, build: Build) -> str:
    """The effect `expression` a reader wrote for the first target, naming the target
    `spec` instead. Only the shapes the effect readers write are renumbered."""
    damage = ANY_TARGET_DAMAGE.match(expression)
    if damage is not None:
        build.uses.add("use vellum_card::SpecIx;")
        return (
            f"Effect::DealDamage {{ to: Recipients::target(SpecIx::new({spec})), "
            f"amount: Amount::Fixed({damage.group(1)}) }}"
        )
    result = FIRST_OBJECTS.sub(f"nth_target({spec})", expression)
    result = FIRST_PLAYER.sub(f"nth_target_player({spec})", result)
    if result == expression or "SpecIx::new(0)" in result:
        raise Unsupported(
            "target property: Another on an effect that names no target",
            "target_property:Another@effect",
        )
    return result


def read_link(value: object, duration: object, build: Build) -> str:
    """One link's effect. A target marked `Another` becomes a later spec with
    `.distinct()`, and the effect names it."""
    if not isinstance(value, dict):
        raise Unsupported("effect: expected a Phase object")
    effect_value = cast(Json, value)
    distinct = marks_another(effect_value.get("target"))
    if distinct:
        effect_value = dict(effect_value)
        effect_value["target"] = without_another(cast(Json, effect_value["target"]))
    before = len(build.targets)
    expression = effect(Node(effect_value, "effect"), build, duration)
    added = len(build.targets) - before
    if not distinct:
        if added and before:
            raise Unsupported(
                "target property: a later target without Another",
                "target_property:Another@shape",
            )
        return expression
    if added != 1 or before == 0:
        raise Unsupported(
            "target property: Another on no later target",
            "target_property:Another@shape",
        )
    build.targets[-1] += ".distinct()"
    return renumbered(expression, before, build)


def link_target_marked(link: Node) -> bool:
    """Whether the target of a chain link's effect is marked `Another`."""
    value = link.fields.get("effect")
    return isinstance(value, dict) and marks_another(cast(Json, value).get("target"))


def distinct_chain(chain: list[Node], build: Build) -> str | None:
    """A spell's sub-ability chain whose later target is "another target", as one
    sequence. Declines, before reading anything, any other chain."""
    links = chain[1:]
    marked = [link_target_marked(link) for link in chain]
    if (
        not is_spell(build)
        or any(link.fields.get("kind") != "Spell" for link in links)
        or not any(marked)
        or marked[0]
    ):
        return None
    first = chain[0]
    expressions = [read_link(first.take("effect"), first.take("duration"), build)]
    first.finish()
    for link in links:
        link.expect("kind", "Spell")
        for key, value in EXPECTED.items():
            link.expect(key, value)
        link.take("sub_ability")
        link.take("description")
        expressions.append(read_link(link.take("effect"), link.take("duration"), build))
        link.finish()
    return f"sequence(&[{', '.join(expressions)}])"


PROPERTIES.register("Another", lambda node, build: another(build))
FOLDS.add(distinct_chain)
