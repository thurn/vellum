"""Phase's `Fight` and `Transform` effects: `fight(first, second)` and `transform(this())`.

`Fight` has a `subject` (the creature that fights) and a `target` (the creature it fights).
CR 701.14a: "Each of those creatures deals damage equal to its power to the other
creature", so the two are symmetric and the order of the arguments does not matter. The
specs are numbered in the order the Oracle text names them, so each side is read in the
order its target would be chosen. The reader decides that order from `ParentTarget`: that
side names an earlier target of the ability, so it is read first, while the ability still has
exactly the one target it names.

- A side that is a new target ("target creature you control") becomes the next `TargetSpec`,
  and its expression is renumbered to `nth_target(n)`, because the target reader always
  writes `target()`.
- "Another target creature" in a spell, beside a first target, is `TargetSpec::distinct()`.
  CR 115.3: "If the spell or ability uses the word "target" in multiple places, the same
  object or player can be chosen once for each instance of the word "target" (as long as it
  fits the targeting criteria)." The word "another" takes that freedom away. In a
  permanent's ability beside the permanent itself the target reader already writes `.other()`.
- `SelfRef`, `EnchantedBy` and `ParentTarget` sides name an object no target chooses.

Rejected, each as `effect:Fight.<field>`, because Phase has lost words from the Oracle text:

- A subject that is a bare `Typed` creature, with no controller and no property, in a
  trigger whose text says "that creature" (Phase dropped the triggering object).
- A new `Typed` side with no controller where the text says who controls the creature ("target
  creature you don't control").
- `SelfRef` as a side of a spell, which no permanent's text can mean.
- A side that is a player or a card in a zone, and `ParentTarget` beside no earlier target
  (`ParentTarget` itself decides that).

`Transform` is read only of `SelfRef`: "transform this creature", the face's own permanent.
A `ParentTarget` (what an earlier link chose) and a `Typed` target (Vellum has no transforming
token) stay rejected as `effect:Transform.target`.
"""

from __future__ import annotations

import re

from ..build import Build, Target
from ..node import Node, Unsupported
from ..registry import EFFECTS
from ..targets import target
from .b1_distinct_targets import is_spell, marks_another, without_another

TRIGGER_THAT_CREATURE: re.Pattern[str] = re.compile(r"\bthat creature\b", re.I)
# Who controls a creature, as an Oracle text says it of the creature before the verb
# ("Target creature you control fights ...") and of the one after it.
WHO: str = r"(?:you control|you don't control|an opponent controls)"
CONTROLLER_BEFORE: re.Pattern[str] = re.compile(
    rf"\btarget [\w ]*?\b{WHO}\b[\w ]*? fights?\b", re.I
)
CONTROLLER_AFTER: re.Pattern[str] = re.compile(
    rf"\bfights? (?:another )?target [\w ]*?\b{WHO}\b", re.I
)
OBJECT_KINDS = ("Permanent", "Parent", "")


def reject(field: str, why: str) -> Unsupported:
    label = f"effect:Fight.{field}"
    return Unsupported(f"{label}: {why}", label)


def is_parent(value: object) -> bool:
    return isinstance(value, dict) and value.get("type") == "ParentTarget"


def bare_typed(value: object) -> bool:
    """A `Typed` node with no type, controller or property beyond one creature type."""
    return (
        isinstance(value, dict)
        and value.get("type") == "Typed"
        and value.get("controller") is None
        and not value.get("properties")
    )


def side(
    value: object, field: str, build: Build, words: re.Pattern[str], *, distinct: bool
) -> str:
    """The `Objects` one side of a fight names. A new target is added to `build`."""
    if not isinstance(value, dict):
        raise reject(field, "expected a Phase object")
    node_value = value
    if distinct and marks_another(value):
        node_value = without_another(value)
    if (
        node_value.get("type") == "Typed"
        and node_value.get("controller") is None
        and not node_value.get("properties")
    ):
        if words.search(build.description):
            raise reject(field, "the text says who controls the creature")
    if node_value.get("type") == "SelfRef" and is_spell(build):
        raise reject(field, "a spell has no permanent of its own to fight")
    before = len(build.targets)
    read: Target = target(node_value, build)
    if not read.objects or read.kind not in OBJECT_KINDS:
        raise reject(field, "expected a permanent")
    if read.spec:
        if "TargetSpec::one(TargetKind::Permanent" not in read.spec and (
            not read.spec.startswith("TargetSpec::creature")
        ):
            raise reject(field, "expected a permanent target")
        build.add_target(read.spec)
        if distinct and node_value is not value:
            build.targets[-1] += ".distinct()"
        return "target()" if before == 0 else f"nth_target({before})"
    return read.objects


def fight(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.up_to or scope.all_players:
        raise reject("scope", "unsupported scope")
    subject, other = code.take("subject"), code.take("target")
    if is_parent(subject) and is_parent(other):
        raise reject("subject", "both sides are the parent target")
    if (
        bare_typed(subject)
        and build.trigger_mode
        and TRIGGER_THAT_CREATURE.search(build.description)
    ):
        raise reject("subject", "the triggering creature was dropped")
    # "Another" is `.distinct()` when the first side is itself a target of the spell.
    distinct = is_spell(build) and marks_another(other)
    if is_parent(other):
        first = side(other, "target", build, CONTROLLER_AFTER, distinct=False)
        second = side(subject, "subject", build, CONTROLLER_BEFORE, distinct=False)
        return f"fight({second}, {first})"
    first = side(subject, "subject", build, CONTROLLER_BEFORE, distinct=False)
    second = side(other, "target", build, CONTROLLER_AFTER, distinct=distinct)
    return f"fight({first}, {second})"


def transform(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.up_to or scope.all_players:
        raise Unsupported(
            "effect:Transform.scope: unsupported scope", "effect:Transform.scope"
        )
    if code.take("target") != {"type": "SelfRef"}:
        raise Unsupported(
            "effect:Transform.target: only the permanent itself",
            "effect:Transform.target",
        )
    return "transform(this())"


EFFECTS.register("Fight", fight)
EFFECTS.register("Transform", transform)
