"""A `condition` on a top-level ability that is not a gate on the ability: "destroy target
creature if it's white", "draw a card if you control a Wizard". It is checked as the ability
resolves, so the instruction is wrapped in `Effect::If`.

The condition is read after the instruction, whose target it may name, but it is checked
before the instruction runs, so it cannot refer back to it.
"""

from __future__ import annotations

import copy
import re

from ..amounts import condition as read_condition
from ..build import Build
from ..node import Node, Unsupported, items
from ..registry import CONDITIONS, INTERVENING_IFS, LATE_CONDITIONS

# "When this enters, if ..." is an intervening "if" (CR 603.4), checked when the ability
# triggers as well as when it resolves.
INTERVENING: re.Pattern[str] = re.compile(
    r"(?:^|[.\n] )(?:When|Whenever|At)\b[^.\n]*?, if\b"
)
# Expressions that name what an earlier instruction did.
LOOKS_BACK: re.Pattern[str] = re.compile(
    r"those\(\)|Objects::Those|ThatMany|Condition::Did\b"
)


def intervening(trigger: str, build: Build) -> bool:
    """Whether the condition is the intervening "if" of a triggered ability, which gates
    the whole ability (`.only_if`) instead of wrapping one instruction."""
    return bool(trigger) and INTERVENING.search(build.description) is not None


def late_condition(value: object, build: Build, earlier: list[str]) -> str:
    """The `Condition` expression of a top-level ability's `condition`. `earlier` is the
    chain of instructions before this ability's own."""
    chain, build.chain = build.chain, list(earlier)
    moved, build.moved = build.moved, ""
    test = read_condition(copy.deepcopy(value), build)
    build.chain, build.moved = chain, moved
    if LOOKS_BACK.search(test):
        raise Unsupported(
            "ability.condition: refers to an instruction before the first",
            "ability.condition@reference",
        )
    return test


def every(node: Node, build: Build) -> str:
    """`condition:And`, "if {W}{U} was spent": every one of them holds."""
    parts = [read_condition(value, build) for value in items(node.take("conditions"))]
    if len(parts) < 2:
        raise Unsupported("And: expected two or more conditions", "condition:And")
    return f"Condition::All(&[{', '.join(parts)}])"


CONDITIONS.register("And", every)
LATE_CONDITIONS.register("ability", late_condition)
INTERVENING_IFS.register("ability", intervening)
