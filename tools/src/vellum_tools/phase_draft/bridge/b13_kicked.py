"""Phase's kicker conditions and its amounts of mana spent to cast a spell.

"If it was kicked" comes as `AdditionalCostPaid` with `source: "Kicker"`, which
`b7_conditions_objects.additional_cost` hands to `kicked_by_source`. A "... If this spell
was kicked, [alternative] instead." that `b1_cost_slots.kicked_instead` does not read by its
own shapes is read here: an instruction and its alternative, on the same targets.
`ManaSpentToCast` is "the amount of mana spent to cast" the spell itself or the spell that
triggered the ability, or the colors of that mana (converge).
"""

from __future__ import annotations

import copy
import json
import re
from typing import cast

from ..build import Build
from ..effects import effect
from ..node import COLORS, Json, Node, Unsupported, items, number, tag
from ..registry import QUANTITIES
from . import b1_cost_slots
from .b1_cost_slots import drop_repeated_targets, instruction_fields, kicked

KIND = "condition:AdditionalCostPaidInstead"
QTY = "qty:ManaSpentToCast"
PARENT: re.Pattern[str] = re.compile(r'"(?:ParentTarget\w*|Tracked\w*)"')
SPENT: dict[tuple[str, str], str] = {
    ("SelfObject", "Total"): "Amount::Paid(PaidAmount::ManaSpent(Objects::This))",
    ("SelfObject", "DistinctColors"): "Amount::Paid(PaidAmount::ColorsSpent)",
    (
        "TriggeringSpell",
        "Total",
    ): "Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn))",
}


def kicked_by_source(node: Node, build: Build) -> str:
    """The `source` of an additional-cost condition, which names the kicker it means."""
    source = node.take("source")
    if source != "Kicker":
        raise Unsupported(
            f"additional cost: source {source!r}", f"condition.source:{source}"
        )
    return kicked(build)


def replaced(chain: list[Node], condition: str, build: Build) -> str | None:
    """`if_else(<kicked>, &<alternative>, &<instruction>)` of a chain of exactly the
    instruction and its alternative. After two instructions Phase does not say which the
    "instead" replaces, so a longer chain is declined."""
    if len(chain) != 2 or "instead" not in build.description:
        return None
    base, alternative = chain
    instruction = cast(Json, base.take("effect"))
    duration = base.take("duration")
    base.finish()
    _, other, other_duration, sentence = instruction_fields(alternative)
    description = build.description
    other = copy.deepcopy(other)
    if other.get("target") == {"type": "ParentTarget"} and "target" in instruction:
        if (instruction.get("type"), other.get("type")) == ("PumpAll", "Pump"):
            if "those creatures get " not in description:
                raise Unsupported("instead: not the same creatures", f"{KIND}@those")
            other["type"] = "PumpAll"
        other["target"] = copy.deepcopy(instruction["target"])
    if PARENT.search(json.dumps(other)):
        raise Unsupported("instead: a reference to the instruction", f"{KIND}@ref")
    start = len(build.targets)
    first = effect(Node(copy.deepcopy(instruction), "effect"), build, duration)
    middle = len(build.targets)
    if isinstance(sentence, str) and sentence:
        build.description = sentence
    second = effect(Node(other, "effect"), build, other_duration)
    drop_repeated_targets(build, start, middle, f"{KIND}@target")
    build.description = description
    return f"if_else({condition}, &{second}, &{first})"


def color_of(metric: Node) -> str:
    color = metric.take("color")
    metric.finish()
    if not isinstance(color, str) or color not in COLORS or color == "Colorless":
        raise Unsupported(f"mana spent: color {color!r}", f"{QTY}.metric.color")
    return color


def color_spent(metric: Node) -> str:
    return f"Amount::Paid(PaidAmount::ColorSpent(Objects::This, ManaColor::{color_of(metric)}))"


def spent_from(metric: Node) -> str:
    """Mana from a permanent with one subtype. A supertype such as snow has no
    vocabulary, so it is refused."""
    kind = f"{QTY}.metric:FromSource.source_filter"
    source = Node(metric.take("source_filter"), kind)
    metric.finish()
    source.expect("type", "Typed", required=True)
    source.expect("controller", None)
    source.expect("properties", [])
    types = items(source.take("type_filters"))
    source.finish()
    subtype = types[0] if len(types) == 1 else None
    name = subtype.get("Subtype") if isinstance(subtype, dict) else None
    if name not in ("Treasure", "Desert"):
        raise Unsupported(f"mana spent: source {types!r}", kind)
    return (
        "Amount::Paid(PaidAmount::ManaSpentFrom { objects: Objects::This, "
        f"from: Subtype::{name} }})"
    )


def colored_threshold(comparison: Node, build: Build) -> str | None:
    """ "If at least three white mana was spent to cast this spell" is
    `Condition::SpentMana`, or None for any other comparison."""
    lhs = comparison.fields.get("lhs")
    quantity = lhs.get("qty") if isinstance(lhs, dict) else None
    if not isinstance(quantity, dict) or tag(quantity) != "ManaSpentToCast":
        return None
    metric = quantity.get("metric")
    if not isinstance(metric, dict) or tag(metric) != "OfColor":
        return None
    rhs = comparison.fields.get("rhs")
    if comparison.fields.get("comparator") != "GE" or not isinstance(rhs, dict):
        return None
    if tag(rhs) != "Fixed" or "mana was spent" not in build.description:
        return None
    comparison.take("comparator")
    threshold = Node(comparison.take("rhs"), "condition.rhs")
    threshold.take("type")
    minimum = number(threshold.take("value"), 1)
    threshold.finish()
    wrapper = Node(comparison.take("lhs"), "condition.lhs")
    wrapper.expect("type", "Ref", required=True)
    spent_node = Node(wrapper.take("qty"), "qty")
    wrapper.finish()
    spent_node.take("type")
    spent_node.expect("scope", "SelfObject", required=True)
    color_node = Node(spent_node.take("metric"), f"{QTY}.metric")
    spent_node.finish()
    color_node.take("type")
    symbol = f"{{{COLORS[color_of(color_node)]}}}"
    return f'Condition::SpentMana(mana("{symbol * minimum}"))'


def spent(node: Node, build: Build) -> str:
    scope = node.take("scope")
    metric = Node(node.take("metric"), f"{QTY}.metric")
    measure = metric.take("type")
    if scope == "SelfObject" and measure == "OfColor":
        return color_spent(metric)
    if scope == "SelfObject" and measure == "FromSource":
        return spent_from(metric)
    expression = SPENT.get((str(scope), str(measure)))
    if expression is None:
        raise Unsupported(
            f"mana spent: {scope} {measure}", f"{QTY}.metric:{scope}:{measure}"
        )
    metric.finish()
    if scope == "TriggeringSpell" and build.trigger_mode != "SpellCast":
        raise Unsupported("mana spent: no triggering spell", f"{QTY}.scope")
    return expression


b1_cost_slots.OTHER_INSTEAD.append(replaced)
QUANTITIES.register("ManaSpentToCast", spent)
