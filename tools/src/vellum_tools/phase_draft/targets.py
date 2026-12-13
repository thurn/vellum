"""Target nodes, and the filters of Phase's `Typed` targets."""

from __future__ import annotations

from .build import Build, Target
from .node import COLORS, TYPES, Node, Unsupported, items, node_kind
from .registry import PROPERTIES, TARGETS

STACK = {"type": "InZone", "zone": "Stack"}


def target(value: object, build: Build, up_to: int = 0) -> Target:
    """What a `target` field names. The caller adds `spec` to `build` once the effect
    that uses it is read."""
    if value is None and not up_to:
        return Target(players="you()")
    node = Node(value, "target")
    kind = node.take("type")
    if up_to and kind != "Typed":
        raise Unsupported("ability.multi_target: expected a typed permanent target")
    if kind not in TARGETS:
        raise Unsupported(
            f"target.type: unsupported value {kind!r}", node_kind("target", kind)
        )
    result = TARGETS.reader(kind)(node, build, up_to)
    node.finish()
    return result


def objects_of(value: object, build: Build) -> str:
    """The `Objects` expression of a target field that names objects, adding its
    TargetSpec to the ability when it is targeted."""
    result = target(value, build)
    if not result.objects:
        raise Unsupported("target: expected objects")
    if result.spec:
        build.add_target(result.spec)
    return result.objects


def you(node: Node, build: Build, up_to: int) -> Target:
    return Target(players="you()")


def player(node: Node, build: Build, up_to: int) -> Target:
    return Target("TargetSpec::player()", players="target_player()", kind="Player")


def opponent(node: Node, build: Build, up_to: int) -> Target:
    return Target("TargetSpec::opponent()", players="target_player()", kind="Player")


def any_target(node: Node, build: Build, up_to: int) -> Target:
    return Target("TargetSpec::any_target()", kind="Any")


def this(node: Node, build: Build, up_to: int) -> Target:
    return Target(objects="this()")


def typed_target(node: Node, build: Build, up_to: int) -> Target:
    types = items(node.fields.get("type_filters"))
    properties = items(node.fields.get("properties", []))
    controller = node.fields.get("controller")
    if not up_to and not types and not properties and controller == "Opponent":
        for key in ("type_filters", "properties", "controller"):
            node.take(key)
        return Target(
            "TargetSpec::opponent()", players="target_player()", kind="Player"
        )
    if not up_to and types == ["Creature"] and not properties and controller is None:
        for key in ("type_filters", "properties", "controller"):
            node.take(key)
        return Target("TargetSpec::creature()", "target()", kind="Permanent")
    kind, filters = typed_filters(node, build)
    filter_code = ", ".join(filters)
    if len(filters) > 1:
        filter_code = f"Filter::All(&[{filter_code}])"
    if kind == "Permanent" and not types:
        raise Unsupported("target.type_filters: no permanent type")
    filter_code = filter_code or "Filter::Any"
    if up_to:
        if kind != "Permanent":
            raise Unsupported("ability.multi_target: expected a permanent target")
        spec = f"TargetSpec::up_to({up_to}, TargetKind::Permanent, {filter_code})"
    elif kind == "Spell" and not filters:
        spec = "TargetSpec::spell()"
    else:
        spec = f"TargetSpec::one(TargetKind::{kind}, {filter_code})"
    return Target(spec, "target()", kind=kind)


def typed_filters(node: Node, build: Build) -> tuple[str, list[str]]:
    """The target kind (`Spell` or `Permanent`) and the filters of a `Typed` node's
    `type_filters`, `controller` and `properties`."""
    types = items(node.take("type_filters"))
    properties = items(node.take("properties", []))
    controller = node.take("controller")
    filters: list[str] = []
    kind = "Spell" if STACK in properties else "Permanent"
    for card_type in types:
        if isinstance(card_type, str) and card_type in TYPES:
            filters.append(f"Filter::Types({TYPES[card_type]})")
        elif card_type == {"Non": "Land"}:
            filters.append("Filter::Not(&Filter::Types(Types::LAND))")
        elif (kind, card_type) not in (("Spell", "Card"), ("Permanent", "Permanent")):
            raise Unsupported(f"target.type_filters: unsupported type {card_type!r}")
    if controller == "You":
        filters.append("Filter::Whose(&Players::You)")
    elif controller == "Opponent":
        filters.append("Filter::Whose(&Players::EachOpponent)")
    elif controller is not None:
        raise Unsupported(f"target.controller: unsupported value {controller!r}")
    for prop in properties:
        property_node = Node(prop, "target property")
        key = property_node.take("type")
        if key not in PROPERTIES:
            raise Unsupported(
                f"target property.type: unsupported value {key!r}",
                node_kind("target_property", key),
            )
        expression = PROPERTIES.reader(key)(property_node, build)
        property_node.finish()
        if expression:
            filters.append(expression)
    return kind, filters


def filter_of(node: Node, build: Build) -> str:
    """The `Filter` expression of a `Typed` node's `type_filters`, `controller` and
    `properties`."""
    _, filters = typed_filters(node, build)
    if len(filters) > 1:
        return f"Filter::All(&[{', '.join(filters)}])"
    return filters[0] if filters else "Filter::Any"


def tapped(node: Node, build: Build) -> str:
    return "Filter::Tapped"


def token(node: Node, build: Build) -> str:
    return "Filter::Token"


def in_zone(node: Node, build: Build) -> str:
    """A spell on the stack, which `typed_filters` reads as the target kind."""
    if node.take("zone") != "Stack":
        raise Unsupported(
            "target property.type: unsupported value 'InZone'",
            node_kind("target_property", "InZone"),
        )
    return ""


def not_color(node: Node, build: Build) -> str:
    color = node.take("color")
    if not isinstance(color, str) or color not in COLORS or color == "Colorless":
        raise Unsupported(f"target property.color: unsupported value {color!r}")
    return f"Filter::Not(&Filter::Colors(Colors::{color.upper()}))"


for _key, _reader in (
    ("Controller", you),
    ("Player", player),
    ("Opponent", opponent),
    ("Any", any_target),
    ("SelfRef", this),
    ("Typed", typed_target),
):
    TARGETS.register(_key, _reader)
for _key, _property in (
    ("Tapped", tapped),
    ("Token", token),
    ("InZone", in_zone),
    ("NotColor", not_color),
):
    PROPERTIES.register(_key, _property)
