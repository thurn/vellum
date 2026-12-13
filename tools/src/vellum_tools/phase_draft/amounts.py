"""Quantities and conditions."""

from __future__ import annotations

from .build import Build
from .node import Node, number
from .registry import CONDITIONS, QUANTITIES


def amount(value: object, build: Build) -> str:
    """The `Amount` expression of an amount field (`amount`, `count`, `value`, `inner`,
    `lhs`, `rhs`). A `Ref` node is unwrapped to its `qty`; any other node, such as
    `Fixed` or the wrappers `Offset`, `Multiply` and `HalfRounded`, is looked up by its
    own `type`."""
    node = Node(value, "amount")
    kind = node.take("type")
    if kind == "Ref":
        quantity = Node(node.take("qty"), "qty")
        node.finish()
        node = quantity
        kind = node.take("type")
    result = QUANTITIES.reader(kind)(node, build)
    node.finish()
    return result


def condition(value: object, build: Build) -> str:
    """The `Condition` expression of a `condition` node."""
    node = Node(value, "condition")
    result = CONDITIONS.reader(node.take("type"))(node, build)
    node.finish()
    return result


def fixed_amount(node: Node, build: Build) -> str:
    return f"Amount::Fixed({number(node.take('value'))})"


QUANTITIES.register("Fixed", fixed_amount)
