"""Phase's stat properties: an object's mana value, power or toughness compared with a number.

Phase writes "with mana value 4 or greater" as a target or card property
`{"type": "CmcGE", "value": {"type": "Fixed", "value": 4}}`, and likewise `CmcLE`, `CmcEQ`,
`PowerLE`, `PowerGE`, `PowerEQ`, `ToughnessLE`, `ToughnessGE` and `ToughnessEQ`. Vellum states each as a
`Filter::Stat`, through the prelude constructors where one exists.

- `Fixed n`, 0 <= n <= 127: `StatValue::Number(n)` ("with mana value 2", Spell Snare).
- `Ref` of the `Variable` X: `StatValue::X` ("with mana value X", Repeal), only where X is the
  X of the ability's own cost. The ability's Oracle text (`Build.description`) must not define
  X another way ("where X is ..."), and must compare only one stat with X, since the filter's
  reader passes one number (`properties:stat@two-values`).
- Any other `Ref` (Phase's `EventContextSourceManaValue`, `ChosenNumber`): rejected as
  `properties:<Kind>@target-amount`. Vellum evaluates an amount only in a cast trigger's subject,
  an interpreter filter, a casting prohibition and a spell cost, and a property reader is not
  told which of those, if any, it is reading. Every such node in the pinned data is in a target
  or in a trigger Vellum states otherwise.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, number
from ..registry import PROPERTIES, Reader

# Each Phase kind: the Vellum stat, the comparison, and the prelude constructor of a number.
KINDS: dict[str, tuple[str, str, str]] = {
    "CmcLE": ("ManaValue", "AtMost", "mana_value_at_most"),
    "CmcGE": ("ManaValue", "AtLeast", "mana_value_at_least"),
    "CmcEQ": ("ManaValue", "Equal", "mana_value_is"),
    "PowerLE": ("Power", "AtMost", "power_at_most"),
    "PowerGE": ("Power", "AtLeast", "power_at_least"),
    "ToughnessLE": ("Toughness", "AtMost", "toughness_at_most"),
    "ToughnessGE": ("Toughness", "AtLeast", "toughness_at_least"),
    # The prelude has no constructor for these: "a creature with power 2".
    "PowerEQ": ("Power", "Equal", ""),
    "ToughnessEQ": ("Toughness", "Equal", ""),
}
# The prelude constructors of a comparison with X.
X_CONSTRUCTORS: dict[tuple[str, str], str] = {
    ("ManaValue", "AtMost"): "mana_value_at_most_x()",
    ("ManaValue", "Equal"): "mana_value_is_x()",
}
# Oracle text that gives X a meaning other than the announced X of the ability's cost.
DEFINED_X: re.Pattern[str] = re.compile(r"\bX is\b|\bX equal to\b|\bX, where\b")
# A stat compared with X in Oracle text.
STAT_WITH_X: re.Pattern[str] = re.compile(r"\b(?:mana value|power|toughness) X\b")


def stat_property(kind: str) -> Reader:
    stat: str = KINDS[kind][0]
    comparison: str = KINDS[kind][1]
    constructor: str = KINDS[kind][2]

    def read(node: Node, build: Build) -> str:
        # `b14_objamount` imports modules that need these properties registered.
        from .b14_objamount import stat_limit

        raw = node.take("value")
        value = Node(raw, "target property.value")
        tag = value.take("type")
        if tag == "Fixed":
            n = number(value.take("value"), 0, 127)
            value.finish()
            if not constructor:
                number_value = f"StatValue::Number({n})"
                return f"Filter::stat(Stat::{stat}, Comparison::{comparison}, {number_value})"
            return f"{constructor}({n})"
        if tag == "Offset":
            return stat_limit(kind, stat, comparison, raw, build)
        if tag != "Ref":
            raise Unsupported(
                f"target property.value: unsupported {tag!r}",
                f"properties:{kind}@value",
            )
        quantity = value.take("qty")
        value.finish()
        if quantity != {"type": "Variable", "name": "X"}:
            return stat_limit(kind, stat, comparison, raw, build)
        text = build.description
        if DEFINED_X.search(text):
            raise Unsupported(
                f"target property: {kind} compares with a defined X",
                f"properties:{kind}@defined-x",
            )
        if len(STAT_WITH_X.findall(text)) > 1:
            raise Unsupported(
                "target property: two stats compared with X",
                "properties:stat@two-values",
            )
        if (stat, comparison) in X_CONSTRUCTORS:
            return X_CONSTRUCTORS[(stat, comparison)]
        return f"Filter::stat(Stat::{stat}, Comparison::{comparison}, StatValue::X)"

    return read


for _kind in KINDS:
    PROPERTIES.register(_kind, stat_property(_kind))
