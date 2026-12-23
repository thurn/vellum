""" "[Instruction]. If [condition], [alternative] instead." as
`if_else(<condition>, &<alternative>, &<instruction>)`.

Phase writes the alternative as the instruction's `sub_ability`, with the condition
`ConditionInstead` around an `inner` condition. "Instead" replaces only the instruction
directly before it, so the chain must be exactly the instruction and its alternative: after
two instructions, or before a third, Phase does not say which of them the condition covers
(`condition:ConditionInstead@chain`). A `ParentTarget` of the alternative is the
instruction's target, and the two instructions must declare the same targets
(`condition:ConditionInstead@target`).

`inner` is read through the condition registry, with the alternative's own sentence as the
text where Phase gives one. Two inner shapes mean something only beside this wording and are
read here: "if equipped creature is a [subtype]", which Phase writes as a count of equipped
creatures of the subtype, and "if that land is a [subtype]" of an enters trigger, which it
writes as `ZoneChangeObjectMatchesFilter`.
"""

from __future__ import annotations

import copy
import json
import re
from typing import cast

from ..amounts import condition as read_condition
from ..build import Build
from ..effects import effect
from ..node import Json, Node, Unsupported, tag
from ..registry import FOLDS
from ..subtypes import subtype_variants
from .b1_cost_slots import drop_repeated_targets, instruction_fields

KIND = "condition:ConditionInstead"
PARENT: re.Pattern[str] = re.compile(r'"(?:ParentTarget\w*|Tracked\w*)"')


def reject(why: str) -> Unsupported:
    return Unsupported(f"ConditionInstead: {why}", f"{KIND}@{why}")


def only_subtype(value: object, head: list[object], properties: list[object]) -> str:
    """The subtype of a `Typed` filter of `head`, one subtype and `properties`, with no
    controller, or ""."""
    if not isinstance(value, dict):
        return ""
    found = cast(Json, value)
    types = found.get("type_filters")
    if (
        set(found) != {"type", "type_filters", "controller", "properties"}
        or found["type"] != "Typed"
        or found["controller"] is not None
        or found["properties"] != properties
        or not isinstance(types, list)
        or len(cast(list[object], types)) != len(head) + 1
        or cast(list[object], types)[:-1] != head
    ):
        return ""
    last = cast(list[object], types)[-1]
    if not isinstance(last, dict) or set(cast(Json, last)) != {"Subtype"}:
        return ""
    subtype = cast(Json, last)["Subtype"]
    return subtype if isinstance(subtype, str) and subtype in subtype_variants() else ""


def says(build: Build, words: str, subtype: str) -> bool:
    return bool(subtype) and (
        re.search(rf"\bIf {words} is an? {subtype}\b", build.description) is not None
    )


def equipped_is(inner: Json) -> str:
    """The subtype of `QuantityCheck` "one or more equipped [subtype] creatures", or ""."""
    lhs = inner.get("lhs")
    if (
        set(inner) != {"type", "lhs", "comparator", "rhs"}
        or inner["type"] != "QuantityCheck"
        or inner["comparator"] != "GE"
        or inner["rhs"] != {"type": "Fixed", "value": 1}
        or not isinstance(lhs, dict)
        or set(cast(Json, lhs)) != {"type", "qty"}
        or cast(Json, lhs)["type"] != "Ref"
    ):
        return ""
    qty = cast(Json, lhs)["qty"]
    if not isinstance(qty, dict) or set(cast(Json, qty)) != {"type", "filter"}:
        return ""
    if cast(Json, qty)["type"] != "ObjectCount":
        return ""
    return only_subtype(
        cast(Json, qty)["filter"], ["Creature"], [{"type": "EquippedBy"}]
    )


def entered_is(inner: Json, build: Build) -> str:
    """The subtype the land that just entered is tested for, or ""."""
    card = build.trigger_card
    if (
        set(inner) != {"type", "destination", "filter"}
        or inner["type"] != "ZoneChangeObjectMatchesFilter"
        or inner["destination"] != "Battlefield"
        or build.trigger_mode != "ChangesZone"
        or not isinstance(card, dict)
        or "Land" not in cast(list[object], cast(Json, card).get("type_filters") or [])
    ):
        return ""
    return only_subtype(inner["filter"], [], [])


def inner_condition(inner: object, build: Build) -> str:
    if isinstance(inner, dict):
        found = cast(Json, inner)
        for subtype, words, objects in (
            (equipped_is(found), "equipped creature", "Objects::AttachedTo"),
            (entered_is(found, build), "that land", "that_card()"),
        ):
            if says(build, words, subtype):
                return f"Condition::Is({objects}, Filter::Subtype(Subtype::{subtype}))"
    return read_condition(copy.deepcopy(inner), build)


def condition_instead(chain: list[Node], build: Build) -> str | None:
    at = [
        index
        for index, link in enumerate(chain)
        if link.fields.get("condition") is not None
        and tag(link.fields["condition"]) == "ConditionInstead"
    ]
    if not at:
        return None
    if at != [1] or len(chain) != 2:
        raise reject("chain")
    base, alternative = chain
    instruction = cast(Json, base.take("effect"))
    duration = base.take("duration")
    base.finish()

    condition, other, other_duration, sentence = instruction_fields(alternative)
    wrapper = Node(condition, "condition")
    wrapper.expect("type", "ConditionInstead", required=True)
    inner = wrapper.take("inner")
    wrapper.finish()
    description = build.description
    text = sentence if isinstance(sentence, str) and sentence else description
    if "instead" not in text:
        raise reject("wording")
    other = copy.deepcopy(other)
    if other.get("target") == {"type": "ParentTarget"} and "target" in instruction:
        other["target"] = copy.deepcopy(instruction["target"])
    if PARENT.search(json.dumps(other)):
        raise reject("reference")

    start = len(build.targets)
    first = effect(Node(copy.deepcopy(instruction), "effect"), build, duration)
    middle = len(build.targets)
    build.description = text
    second = effect(Node(other, "effect"), build, other_duration)
    drop_repeated_targets(build, start, middle, f"{KIND}@target")
    test = inner_condition(inner, build)
    build.description = description
    return f"if_else({test}, &{second}, &{first})"


FOLDS.add(condition_instead)
