"""Costs that remove X, any number of or all the counters of a kind from the permanent they
are on, and what the ability's effect counts of them.

- `CostPart::remove_x`, `remove_any_number` and `remove_all`: Phase writes "X", "any number
  of" and "all" as a count of 4294967295, 4294967293 and 4294967294 (`b13_counters`).
- "−X", a loyalty ability's cost, which Phase writes as X loyalty counters removed:
  `CostPart::LoyaltyX`.
- X in the effect is `Amount::X`. "For each storage counter removed this way", which Phase
  writes as `PreviousEffectAmount`, and "that much" and "that many", which it writes as
  `EventContextAmount`, are `Amount::Paid(PaidAmount::CountersPaid)` of an ability with such a cost.
- "Add X mana in any combination of {B} and/or {R}", and "Add {B}, then add an additional {B}
  for each charge counter removed this way", whose second part Phase writes as an instruction
  of its own.

The Oracle text must say the cost in these words of this object, since Phase gives the cost no
target.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount as read_amount
from ..build import Build
from ..compose_mana import counted_ability, is_counted
from ..cost_words import phrases
from ..node import COLORS, Json, Node, Unsupported, color_list, tag
from ..registry import COSTS, PRODUCED, QUANTITIES, CostReader, ProducedReader, Reader
from . import b4_trigger_limits_discards  # noqa: F401  (registers EventContextAmount)
from .b13_counters import UNCOUNTED
from .b14_counters import counter_type, own_object, printed, refused, variant
from .b7_filters_mana import color_mask

NOTE = "counters the cost removes"
WORDS: dict[str, tuple[str, str]] = {
    "X": ("X", "remove_x"),
    "any-number": ("any number of", "remove_any_number"),
    "all": ("all", "remove_all"),
}
THIS_WAY: re.Pattern[str] = re.compile(
    r"\bcounters? removed this way\b|\bfor each counter removed\b", re.IGNORECASE
)
THAT_MANY: re.Pattern[str] = re.compile(r"\bthat (?:much|many)\b", re.IGNORECASE)
LOYALTY = "\u2212X"


def removal_cost(previous: CostReader) -> CostReader:
    def read(node: Node, build: Build) -> tuple[str, list[str]]:
        count = node.fields.get("count")
        which = UNCOUNTED.get(count) if type(count) is int else None
        if which is None:
            return previous(node, build)
        if node.take("selection", "SingleObject") != "SingleObject":
            raise refused("cost", "selection")
        node.expect("target", None)
        node.take("count")
        kind = counter_type(node.take("counter_type"), "cost")
        if not kind:
            raise refused("RemoveCounter", "counter_type")
        if which == "X":
            build.cost_has_x = True
        if kind == "loyalty":
            if which != "X" or not build.description.startswith(f"[{LOYALTY}]"):
                raise refused("RemoveCounter", "loyalty")
            build.non_graveyard_cost = True
            return "ManaCost::NONE", ["CostPart::LoyaltyX"]
        word, constructor = WORDS[which]
        said = re.compile(
            rf"{word} {re.escape(printed(kind))} counters from {own_object(build)}",
            re.IGNORECASE,
        )
        if not any(said.fullmatch(found) for found in phrases(build, "Remove")):
            raise Unsupported(
                "cost: the Oracle text does not remove these counters from this object",
                "RemoveCounter.target",
            )
        build.non_graveyard_cost = True
        build.noted[NOTE] = (which, build.description)
        counter = variant(kind, "RemoveCounter")
        return "ManaCost::NONE", [f"CostPart::{constructor}({counter})"]

    return read


def removed(build: Build) -> bool:
    """Whether the ability being read has a cost that removes any number or all of the
    counters of a kind. An X is read as the X it is."""
    noted = build.noted.get(NOTE)
    return noted in (
        ("any-number", build.description),
        ("all", build.description),
    )


def counts_removed(previous: Reader, wording: re.Pattern[str]) -> Reader:
    """How many counters the cost removed, where the ability's `wording` says so."""

    def read(node: Node, build: Build) -> str:
        if removed(build) and wording.search(build.description):
            return "Amount::Paid(PaidAmount::CountersPaid)"
        return previous(node, build)

    return read


def any_combination(previous: ProducedReader) -> ProducedReader:
    """ "Add X mana in any combination of {W} and/or {U}", for the X of the cost."""

    def read(node: Node, build: Build, payment: str) -> str:
        if not is_counted(node.fields.get("count")):
            return previous(node, build, payment)
        named = color_list(node.take("color_options"))
        options = {c for c in named if isinstance(c, str) and c in COLORS}
        if len(options) < 2 or len(options) != len(named):
            raise Unsupported(
                "AnyCombination.color_options: expected at least two distinct colors",
                "produced:AnyCombination.color_options",
            )
        amount = read_amount(node.take("count"), build)
        if amount != "Amount::X":
            raise Unsupported(
                "AnyCombination.count: not the X of the cost",
                "produced:AnyCombination.count",
            )
        mask = "0b1_1111" if len(options) == 5 else color_mask(options)
        return counted_ability(payment, f"Term::counted_each_of({mask}, {amount})")

    return read


def with_additional(produced: Json, child: object, build: Build) -> str | None:
    """The terms of "Add {B}, then add an additional {B} for each charge counter removed this
    way", or None where `child` is no such instruction."""
    if not removed(build) or not isinstance(child, dict):
        return None
    body = cast(Json, child).get("effect")
    added = cast(Json, body).get("produced") if isinstance(body, dict) else None
    if not isinstance(added, dict) or added.get("contribution") != "Additional":
        return None
    first = Node(produced, "mana produced")
    first.expect("type", "Fixed", required=True)
    colors = color_list(first.take("colors"))
    first.expect("contribution", "Base")
    first.finish()
    link = Node(child, "mana sub_ability")
    link.expect("kind", "Spell", required=True)
    link.expect("is_mana_ability", True)
    effect = Node(link.take("effect"), "mana sub_ability.effect")
    empty(link)
    effect.expect("type", "Mana", required=True)
    more = Node(effect.take("produced"), "mana sub_ability.produced")
    empty(effect)
    more.expect("type", "AnyOneColor", required=True)
    more.expect("contribution", "Additional", required=True)
    options = color_list(more.take("color_options"))
    amount = read_amount(more.take("count"), build)
    more.finish()
    color = colors[0] if len(colors) == 1 else None
    if not isinstance(color, str) or color not in COLORS or options != [color]:
        raise Unsupported(
            "mana sub_ability: additional mana of another color",
            "ability.sub_ability@Mana:Additional",
        )
    symbol = COLORS[color]
    if f"Add {{{symbol}}}, then add an additional {{{symbol}}} for each" not in (
        build.description
    ):
        raise Unsupported(
            "mana sub_ability: the Oracle text adds no additional mana",
            "ability.sub_ability@Mana:Additional",
        )
    return (
        f"&[Term::one(ManaColor::{color}), Term::counted(ManaColor::{color}, {amount})]"
    )


def empty(node: Node) -> None:
    """Reads the fields left in `node`, each of which must say nothing."""
    for field, value in list(node.fields.items()):
        if value not in (None, [], False):
            raise Unsupported(
                f"mana sub_ability.{field}: unsupported",
                f"ability.sub_ability@Mana.{field}",
            )
        node.take(field)
    node.finish()


def is_loyalty_x(cost: object) -> bool:
    """Whether `cost` is Phase's cost of a "−X" loyalty ability."""
    if tag(cost) != "RemoveCounter":
        return False
    fields = cast(Json, cost)
    kind = fields.get("counter_type")
    if isinstance(kind, dict):
        kind = cast(Json, kind).get("data")
    count = fields.get("count")
    return kind == "loyalty" and type(count) is int and UNCOUNTED.get(count) == "X"


COSTS.readers["RemoveCounter"] = removal_cost(COSTS.reader("RemoveCounter"))
QUANTITIES.readers["PreviousEffectAmount"] = counts_removed(
    QUANTITIES.reader("PreviousEffectAmount"), THIS_WAY
)
QUANTITIES.readers["EventContextAmount"] = counts_removed(
    QUANTITIES.reader("EventContextAmount"), THAT_MANY
)
PRODUCED.readers["AnyCombination"] = any_combination(PRODUCED.reader("AnyCombination"))
