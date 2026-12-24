"""The conditions of an ability or of one link of its chain: a gate on the ability, or
`if_then`, `if_else` and "if you do" around its effect."""

from __future__ import annotations

import re
from dataclasses import dataclass

from .amounts import condition as read_condition
from .build import Ability, Build
from .node import Node, Unsupported, tag
from .registry import GATES

# Conditions of a sub-ability that make it follow the instruction before.
SUB_CONDITIONS = ("IfYouDo", "WhenYouDo")
# The condition that a cost of the spell was paid, "if this spell was kicked".
PAID_TEST: re.Pattern[str] = re.compile(
    r"Condition::Paid\(CastingKind::(?P<kind>\w+)\)"
)


@dataclass(frozen=True)
class Conditions:
    """How an ability's `condition` and `else_ability` change it."""

    # The raw condition that changes the ability's builder through `GATES`, or None.
    gate: object = None
    # The `Condition` expression around the effect, or "".
    test: str = ""
    # "IfYouDo" or "WhenYouDo" when the link follows the instruction before, or "".
    follows: str = ""
    # The raw `condition` field.
    raw: object = None


def read_conditions(
    condition: object, otherwise: object, child: object, parent: bool, build: Build
) -> Conditions:
    """Reads an ability's `condition` beside its `else_ability`. A gate changes the
    ability's builder, which a sub-ability (`parent`) does not have; a link's condition and
    an "Otherwise" become `if_then` and `if_else` around its effect."""
    follows = tag(condition) if parent else None
    if follows in SUB_CONDITIONS:
        test = link_condition(None, otherwise, child, build)
        return Conditions(test=test, follows=str(follows), raw=condition)
    if parent or otherwise is not None:
        test = link_condition(condition, otherwise, child, build)
        return Conditions(test=test, raw=condition)
    if condition is not None:
        gate(condition, "ability")
    return Conditions(gate=condition, raw=condition)


def gate(condition: object, path: str) -> str:
    """The `GATES` key of a non-null condition, or a rejection of the field."""
    key = tag(condition)
    if key not in GATES:
        raise Unsupported(
            f"{path}.condition: unsupported value {condition!r}", f"{path}.condition"
        )
    return str(key)


def gated(condition: object, build: Build, expression: str) -> str:
    if condition is None:
        return expression
    reader = GATES.reader(tag(condition))
    return reader(Node(condition, "condition"), build, expression)


def link_condition(
    condition: object,
    otherwise: object,
    child: object,
    build: Build,
) -> str:
    """The `Condition` expression of a link's `condition` or of an ability with an
    `else_ability`, or "" for none. A conditional link with more links after it is
    rejected, because Phase does not say whether the condition covers them."""
    if condition is None:
        if otherwise is not None:
            raise Unsupported(
                "ability.else_ability: an Otherwise without a condition",
                "ability.else_ability",
            )
        return ""
    if child is not None:
        raise Unsupported(
            "sub_ability.condition: a condition over a chain",
            "sub_ability.condition@chain",
        )
    return read_condition(condition, build)


def tested(test: str, expression: str, otherwise: Ability | None) -> str:
    """`if_then` of a conditional link, or `if_else` with its drafted `else_ability`."""
    if otherwise is None:
        return f"if_then({test}, &{expression})"
    return f"if_else({test}, &{expression}, &{otherwise.effect_expression()})"


def follow(
    conditions: Conditions,
    drafted: Ability,
    build: Build,
    outer: list[str],
) -> Ability:
    """A sub-ability that runs only when the instruction before did what it says: "if you
    do" is `if_then(if_you_do(), ..)`, and "when you do" is a reflexive triggered ability
    placed after the card's own (CR 603.12)."""
    if conditions.follows == "IfYouDo":
        did = read_condition(conditions.raw, build)
        result = f"if_then({did}, &{drafted.effect_expression()})"
        return Ability(drafted.builder, (result,), drafted.targets)
    reflexive = Ability(
        "Ability::triggered(&Trigger::REFLEXIVE)", drafted.effects, tuple(build.targets)
    )
    build.targets = outer
    build.following.append(reflexive.expression())
    index = build.next_index()
    return Ability(drafted.builder, (f"reflexive(Condition::Did, {index})",), ())
