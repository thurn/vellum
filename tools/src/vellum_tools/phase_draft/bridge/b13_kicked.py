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
from ..node import Json, Node, Unsupported
from ..registry import QUANTITIES
from . import b1_cost_slots
from .b1_cost_slots import drop_repeated_targets, instruction_fields, kicked

KIND = "condition:AdditionalCostPaidInstead"
QTY = "qty:ManaSpentToCast"
PARENT: re.Pattern[str] = re.compile(r'"(?:ParentTarget\w*|Tracked\w*)"')
SPENT: dict[tuple[str, str], str] = {
    ("SelfObject", "Total"): "Amount::ManaSpent(Objects::This)",
    ("SelfObject", "DistinctColors"): "Amount::ColorsSpent",
    ("TriggeringSpell", "Total"): "Amount::ManaSpent(Objects::TriggeredOn)",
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


def spent(node: Node, build: Build) -> str:
    scope = node.take("scope")
    metric = Node(node.take("metric"), f"{QTY}.metric")
    measure = metric.take("type")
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
