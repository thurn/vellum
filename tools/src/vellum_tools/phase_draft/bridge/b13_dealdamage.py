"""Damage that names its recipient through another instruction or through the trigger.

The family reader takes damage to a target, so these recipients, which target nothing, are
read here:

- "... and 1 damage to you": Phase's `Controller`. Phase writes it for "you or this creature"
  too, so the text must say "to you" and name nobody else there.
- "... 2 damage to that creature's controller" and "to its controller": Phase's
  `ParentTargetController`, the controller of the ability's one target, which is read by last
  known information once that target has left (CR 608.2h).
- "... and 3 damage to itself": `SelfRef`, the permanent with the ability (CR 120.1).
- "destroy that creature" and the like after "deals damage to a creature": Phase's
  `EventTarget`, the damaged creature.
"""

from __future__ import annotations

import re

from ..amounts import amount
from ..build import Build, Target
from ..node import Node, Unsupported, fixed, tag
from ..registry import EFFECTS, TARGETS, Reader
from ..target_counts import TargetCounts
from ..targets import target
from .b1_damage_trigger import TO_A_CREATURE

# The words that must say who is dealt the damage, by Phase's recipient.
SAYS: dict[str, re.Pattern[str]] = {
    "Controller": re.compile(r"\bto you\b(?! or\b| and (?:each|all)\b)"),
    "ParentTargetController": re.compile(
        r"\bto (?:its|(?:that|the) [^.,]{0,40}?['\u2019]s) controller\b"
        r"(?! or\b| and (?:each|all)\b)"
    ),
    "SelfRef": re.compile(r"\bdamage to itself\b"),
}

# "If that land was nonbasic, ...": a condition on the target as it was. Only the one after a
# destroy is read (`b15_destroyed_kind`).
THAT_WAS: re.Pattern[str] = re.compile(r"\bif that \w+ was\b", re.I)


def untargeted(older: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        kind = tag(code.fields.get("target"))
        scope = build.scope
        if (
            kind not in SAYS
            or "damage_source" in code.fields
            or scope.duration is not None
            or scope.distribute is not None
            or scope.all_players
        ):
            return older(code, build)
        if THAT_WAS.search(build.description) and build.chain[-1:] != ["Destroy"]:
            label = "effect:DealDamage.target@WasThatKind"
            raise Unsupported(f"{label}: a condition on the target as it was", label)
        if SAYS[kind].search(build.description) is None:
            label = f"effect:DealDamage.target@{kind}"
            raise Unsupported(f"{label}: the text does not say so", label)
        before = len(build.targets)
        subject = target(code.take("target"), build)
        # As in the family reader: "its power" must not read the recipient.
        build.subject = None
        count = code.take("amount")
        if subject.players:
            if tag(count) == "Fixed":
                return f"deal_damage_to({subject.players}, {fixed(count)})"
            to = f"Recipients::Players({subject.players})"
        else:
            to = f"Recipients::Permanents({subject.objects})"
        size = amount(count, build)
        if len(build.targets) != before:
            label = "effect:DealDamage.amount@target"
            raise Unsupported(f"{label}: an amount that adds a target", label)
        return f"Effect::DealDamage {{ to: {to}, amount: {size} }}"

    return read


def event_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """`EventTarget`: the creature that the trigger's source damaged."""
    if (
        up_to
        or build.trigger_mode != "DamageDone"
        or TO_A_CREATURE.match(build.description) is None
    ):
        raise Unsupported(
            "target.type: unsupported value 'EventTarget'",
            "target:EventTarget@recipient",
        )
    # The "Parent" kind is an object no target names, which damage may be dealt to.
    return Target(objects="that_card()", kind="Parent")


EFFECTS.readers["DealDamage"] = untargeted(EFFECTS.reader("DealDamage"))
TARGETS.register("EventTarget", event_target)
