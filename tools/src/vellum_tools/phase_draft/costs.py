"""Activation costs and restrictions."""

from __future__ import annotations

from .build import Build
from .node import COLORS, Node, Unsupported, items, node_kind, number
from .registry import COSTS, RESTRICTIONS


def mana_cost(value: object) -> str:
    node = Node(value, "mana cost")
    node.expect("type", "Cost")
    generic = number(node.take("generic", 0))
    shards = items(node.take("shards", []))
    node.finish()
    symbols = f"{{{generic}}}" if generic else ""
    for shard in shards:
        if not isinstance(shard, str) or shard not in COLORS:
            raise Unsupported(f"mana cost.shards: unsupported shard {shard!r}")
        symbols += f"{{{COLORS[shard]}}}"
    return f'mana("{symbols}")' if symbols else "ManaCost::NONE"


def cost_parts(value: object, build: Build) -> tuple[str, list[str]]:
    node = Node(value, "cost")
    kind = node.take("type")
    if kind not in COSTS:
        raise Unsupported(
            f"cost.type: unsupported value {kind!r}", node_kind("cost", kind)
        )
    result = COSTS.reader(kind)(node, build)
    node.finish()
    return result


def cost(value: object, build: Build) -> str:
    mana, parts = cost_parts(value, build)
    if not parts:
        return f"Cost::mana({mana})"
    if mana != "ManaCost::NONE":
        return f"Cost::of({mana}, &[{', '.join(parts)}])"
    if parts == ["CostPart::TAP"]:
        return "Cost::TAP"
    if parts == ["CostPart::TAP", "CostPart::SACRIFICE"]:
        return "tap_and_sacrifice()"
    return f"Cost::of_parts(&[{', '.join(parts)}])"


def restrictions(values: object, ability_expr: str) -> str:
    """The ability expression limited by each activation or casting restriction."""
    for value in items(values):
        node = Node(value, "restriction")
        ability_expr = RESTRICTIONS.reader(node.take("type"))(node, ability_expr)
        node.finish()
    return ability_expr


def mana_part(node: Node, build: Build) -> tuple[str, list[str]]:
    return mana_cost(node.take("cost")), []


def tap(node: Node, build: Build) -> tuple[str, list[str]]:
    return "ManaCost::NONE", ["CostPart::TAP"]


def sacrifice(node: Node, build: Build) -> tuple[str, list[str]]:
    node.expect("target", {"type": "SelfRef"})
    node.expect("count", 1)
    return "ManaCost::NONE", ["CostPart::SACRIFICE"]


def composite(node: Node, build: Build) -> tuple[str, list[str]]:
    mana = "ManaCost::NONE"
    parts: list[str] = []
    for entry in items(node.take("costs")):
        child_mana, child_parts = cost_parts(entry, build)
        if child_mana != "ManaCost::NONE":
            if mana != "ManaCost::NONE":
                raise Unsupported("cost: multiple mana components")
            mana = child_mana
        parts.extend(child_parts)
    return mana, parts


for _key, _reader in (
    ("Mana", mana_part),
    ("Tap", tap),
    ("Sacrifice", sacrifice),
    ("Composite", composite),
):
    COSTS.register(_key, _reader)
