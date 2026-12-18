"""Characteristic-defining power and toughness: Phase's `SetDynamicPower` and
`SetDynamicToughness` as `Modification::DefinePt`, through `power_is`, `toughness_is`
and `pt_are`.

Phase writes "[This]'s toughness is equal to [amount]" as a `Continuous` static ability
whose `characteristic_defining` is true, whose `affected` is `SelfRef` and whose
modifications are one `SetDynamicPower`, one `SetDynamicToughness`, or one of each
(Tarmogoyf). Vellum says both halves in one `DefinePt`, which renders as one sentence.
The same modification in any other static ability or effect ("until end of turn") sets a
number in layer 7b, which Vellum has only as a base power and toughness together, so it
is refused as `SetDynamicToughness:not-cda`.

The `Continuous` mode reads every other static ability by its modifications, each read by
the `MODIFICATIONS` registry, so later readers add modification kinds without another
static mode reader.
"""

from __future__ import annotations

from ..amounts import amount
from ..build import Ability, Build
from ..node import Node, Unsupported, items
from ..registry import MODIFICATIONS, RULE_MODIFICATIONS, STATIC_MODES, Reader
from ..statics import layer_condition, static_objects
from ..statics import modifications as folded

# The Phase modification for each side of a definition.
SIDES: dict[str, str] = {"SetDynamicPower": "power", "SetDynamicToughness": "toughness"}


def not_defining(kind: str) -> Reader:
    """A side said anywhere but a characteristic-defining ability of the object itself."""

    def reader(node: Node, build: Build) -> str:
        raise Unsupported(f"{kind}: not characteristic-defining", f"{kind}:not-cda")

    return reader


def definition(values: list[object], build: Build) -> str:
    """The `DefinePt` of a characteristic-defining ability's modifications."""
    sides: dict[str, str] = {}
    for value in values:
        node = Node(value, "modification")
        kind = node.take("type")
        side = SIDES.get(kind) if isinstance(kind, str) else None
        if side is None:
            raise Unsupported(
                f"characteristic-defining: unsupported {kind}",
                f"characteristic-defining:{kind}",
            )
        if side in sides:
            raise Unsupported(
                f"characteristic-defining: two {kind}",
                f"characteristic-defining:{kind}",
            )
        sides[side] = amount(node.take("value"), build)
        node.finish()
    match sides:
        case {"power": power, "toughness": toughness}:
            return f"pt_are(&{power}, &{toughness})"
        case {"power": power}:
            return f"power_is(&{power})"
        case {"toughness": toughness}:
            return f"toughness_is(&{toughness})"
    raise Unsupported("characteristic-defining: no modification")


def continuous(node: Node, build: Build) -> Ability:
    """A `Continuous` static ability: a characteristic-defining one of the object itself,
    the rule change one modification says (`RULE_MODIFICATIONS`), or the modifications any
    other applies to the objects it affects."""
    ruled = node.fields.get("modifications")
    if (
        isinstance(ruled, list)
        and len(ruled) == 1
        and isinstance(ruled[0], dict)
        and ruled[0].get("type") in RULE_MODIFICATIONS
    ):
        return RULE_MODIFICATIONS.reader(ruled[0]["type"])(node, build)
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    values = items(node.take("modifications"))
    if node.take("characteristic_defining") is True:
        node.expect("affected", {"type": "SelfRef"}, required=True)
        # A characteristic-defining ability applies in every zone with no condition.
        node.expect("condition", None)
        modifications = [definition(values, build)]
        objects = "Objects::This"
    else:
        objects = static_objects(node.take("affected"), build)
        modifications = folded(values, build, build.description)
    if not modifications:
        raise Unsupported("static.modifications: expected one")
    condition = layer_condition(node, build)
    return Ability(
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: {condition}, "
        f"modifications: &[{', '.join(modifications)}] }})"
    )


for _kind in SIDES:
    MODIFICATIONS.register(_kind, not_defining(_kind))
STATIC_MODES.register("Continuous", continuous)
