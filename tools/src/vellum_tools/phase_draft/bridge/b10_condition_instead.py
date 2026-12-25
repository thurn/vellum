""" "[Instruction]. If [condition], [alternative] instead." as
`if_else(<condition>, &<alternative>, &<instruction>)`.

Phase writes the alternative as the instruction's `sub_ability`, with the condition
`ConditionInstead` around an `inner` condition. "Instead" replaces only the instruction
directly before it. Links before that pair are read as they stand, when the alternative is
the same kind of instruction as the one it replaces. Links after it belong to the
alternative when its sentence is the last one and has several instructions ("instead counter
that spell, then scry 2"), and happen either way when its sentence has one instruction and
another sentence follows. Anything else does not say what the condition covers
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
from . import b14_words, b15_instead
from .b13_chain import one_instruction, sentences_of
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
    if len(at) != 1 or at[0] == 0:
        raise reject("chain")
    before, base = chain[: at[0] - 1], chain[at[0] - 1]
    alternative, after = chain[at[0]], chain[at[0] + 1 :]
    covered = 0
    if before or after:
        covered = covered_after(chain, at[0], build.description)
    prefix = [read_before(link, index, build) for index, link in enumerate(before)]
    if before:
        for key in ("kind", "sub_link", "cost", "condition"):
            base.take(key, None)
        base.take("sub_ability")
        base.take("description")
    instruction = cast(Json, base.take("effect"))
    duration = base.take("duration")
    base.finish()

    if after:
        alternative.take("sub_ability")
    activated = b15_instead.activated_link(alternative, build)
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
    second = b15_instead.same_targets(second, start, middle)
    test = b15_instead.inner_condition(inner, instruction, build) or inner_condition(
        inner, build
    )
    build.description = description
    following = [read_after(link, build) for link in after]
    if covered:
        second = sequence([second, *following[:covered]])
    result = f"if_else({test}, &{second}, &{first})"
    if not (before or after):
        build.said = b14_words.said_with_instead(description, text) or build.said
    b15_instead.note_wording(text, activated, bool(before or after), build)
    return sequence([*prefix, result, *following[covered:]])


def sequence(effects: list[str]) -> str:
    return effects[0] if len(effects) == 1 else f"sequence(&[{', '.join(effects)}])"


def covered_after(chain: list[Node], at: int, text: str) -> int:
    """How many links after the alternative at `at` belong to it. Raises where the
    wording, or the shape of the links around the pair, does not say."""
    base, alternative = chain[at - 1], chain[at]
    others = chain[: at - 1] + chain[at + 1 :]
    kind = tag(alternative.fields.get("effect"))
    if (
        any(link.fields.get("condition") is not None for link in others)
        or any(link.fields.get("else_ability") is not None for link in chain)
        or any(tag(link.fields.get("effect")) == "SearchLibrary" for link in chain)
        or (at > 1 and tag(base.fields.get("effect")) != kind)
    ):
        raise reject("chain")
    sentences = sentences_of(text)
    found = [index for index, s in enumerate(sentences) if "instead" in s]
    # Each link before the pair is a sentence of its own.
    if len(found) != 1 or (at > 1 and found[0] != at):
        raise reject("chain")
    after = len(chain) - at - 1
    if not after:
        return 0
    words = sentences[found[0]].split("instead")
    one = one_instruction(words[1]) if words[1].strip(" .") else True
    if found[0] + 1 == len(sentences) and not one:
        return after
    if found[0] + 1 < len(sentences) and one:
        return 0
    raise reject("chain")


def read_before(link: Node, index: int, build: Build) -> str:
    if index == 0:
        # `ability` has read every other field of the chain's first link.
        expression = effect(
            Node(link.take("effect"), "effect"), build, link.take("duration")
        )
        link.finish()
        return expression
    return read_after(link, build)


def read_after(link: Node, build: Build) -> str:
    # Imported here: `compose` imports the registries this module fills.
    from ..compose import ability

    fields = {**link.fields, "sub_ability": None}
    return ability(fields, build, parent=True).effect_expression()


FOLDS.add(condition_instead)
