"""Amounts that read the game state, and exchanges between two permanents."""

from __future__ import annotations

import re
from functools import cache

from ... import catalogs, render_diff
from ..amounts import amount
from ..build import Build, Scope
from ..node import COLORS, TYPES, Node, Unsupported, color_list, items, node_kind, tag
from ..registry import EFFECTS, QUANTITIES
from ..targets import filter_of, target
from .b1_stat_filter import KINDS as STAT_PROPERTIES
from .b2_attackers_count import NUMBERS

ROUNDING: re.Pattern[str] = re.compile(r"\bround(?:ed)? (up|down)\b")
CARD_TYPES: dict[str, str] = {
    **TYPES,
    "Instant": "Types::INSTANT",
    "Sorcery": "Types::SORCERY",
    "Kindred": "Types::KINDRED",
    "Permanent": "Types::PERMANENT",
}
ZONE_PLAYERS: dict[str, str] = {
    "Controller": "You",
    "All": "EachPlayer",
    "Opponents": "EachOpponent",
}
CONTROLLERS: dict[str, str] = {"You": "You", "Opponent": "EachOpponent"}


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def union(terms: list[str]) -> str:
    return terms[0] + "".join(f".union({term})" for term in terms[1:])


def devotion(node: Node, build: Build) -> str:
    colors = color_list(node.take("colors"))
    if len(colors) not in (1, 2) or len(colors) == 2 and colors[0] == colors[1]:
        raise reject("qty:Devotion.colors", "expected one or two different colors")
    terms: list[str] = []
    for color in colors:
        if not isinstance(color, str) or color not in COLORS or color == "Colorless":
            raise reject("qty:Devotion.colors", f"unsupported color {color!r}")
        terms.append(f"Colors::{color.upper()}")
    return f"Amount::Devotion {{ players: Players::You, colors: {union(terms)} }}"


def offset(node: Node, build: Build) -> str:
    value = node.take("offset")
    if type(value) is not int or not 1 <= value <= 3:
        raise reject(f"{node.path}:Offset.offset", f"unsupported offset {value!r}")
    return f"Amount::Plus({value}, &{amount(node.take('inner'), build)})"


def multiply(node: Node, build: Build) -> str:
    value = node.take("factor")
    if type(value) is not int or not 2 <= value <= 4:
        raise reject(f"{node.path}:Multiply.factor", f"unsupported factor {value!r}")
    return f"Amount::Times({value}, &{amount(node.take('inner'), build)})"


def half(node: Node, build: Build) -> str:
    rounding = node.take("rounding")
    text = render_diff.strip_reminder_text(build.description, render_diff.Context(()))
    directions = set(ROUNDING.findall(text.lower()))
    if (
        not isinstance(rounding, str)
        or rounding not in ("Up", "Down")
        or directions != {rounding.lower()}
    ):
        raise reject(
            f"{node.path}:HalfRounded.rounding",
            "Oracle rounding differs or is ambiguous",
        )
    inner = amount(node.take("inner"), build)
    round_up = "true" if rounding == "Up" else "false"
    return f"Amount::Half {{ of: &{inner}, round_up: {round_up} }}"


def self_toughness(node: Node, build: Build) -> str:
    return "Amount::Toughness(Objects::This)"


def variant(name: str) -> str:
    """Spell a catalog name as vellum_card_build spells a Rust variant."""
    words = re.split(r"[ -]", name)
    cleaned = (re.sub(r"[^a-zA-Z0-9]", "", word) for word in words)
    return "".join(word[:1].upper() + word[1:] for word in cleaned)


@cache
def subtype_variants() -> dict[str, str]:
    entries = Node(catalogs.load()["catalogs"], "catalogs")
    return {
        name: variant(name)
        for category in catalogs.SUBTYPES
        for name in items(entries.take(category))
        if isinstance(name, str)
    }


def zone_card_filter(types: list[object]) -> str:
    if not types:
        return "Filter::Any"
    kind = "qty:ZoneCardCount.card_types"
    entry = types[0]
    if len(types) == 1 and isinstance(entry, dict):
        subtype = Node(entry, kind)
        name = subtype.take("Subtype")
        subtype.finish()
        if not isinstance(name, str) or name not in subtype_variants():
            raise reject(kind, f"unsupported subtype {name!r}")
        return f"Filter::Subtype(Subtype::{subtype_variants()[name]})"
    terms: list[str] = []
    for entry in types:
        if not isinstance(entry, str) or entry not in CARD_TYPES:
            raise reject(kind, f"unsupported type {entry!r}")
        terms.append(CARD_TYPES[entry])
    return f"Filter::Types({union(terms)})"


def zone_card_count(node: Node, build: Build) -> str:
    zone = node.take("zone")
    if zone not in ("Graveyard", "Hand", "Library", "Exile"):
        raise reject("qty:ZoneCardCount.zone", f"unsupported zone {zone!r}")
    scope = node.take("scope")
    if not isinstance(scope, str) or scope not in ZONE_PLAYERS:
        raise reject("qty:ZoneCardCount.scope", f"unsupported scope {scope!r}")
    players = ZONE_PLAYERS[scope]
    filtered = zone_card_filter(items(node.take("card_types")))
    return f"Amount::Count(&cards_in(Zone::{zone}, &Players::{players}, {filtered}))"


@cache
def counter_variants() -> dict[str, str]:
    variants = {}
    for name in items(catalogs.load()["counter_kinds"]):
        if not isinstance(name, str):
            continue
        if "/" in name:
            signs = {"+": "Plus", "-": "Minus"}
            variants[name] = "".join(
                signs[part[0]] + NUMBERS[int(part[1:])].capitalize()
                for part in name.split("/")
            )
        else:
            variants[name] = variant(name)
    variants.update(
        {"+1/+1": "PlusOne", "-1/-1": "MinusOne", "P1P1": "PlusOne", "M1M1": "MinusOne"}
    )
    return variants


def counter_type(node: Node, kind: str) -> str:
    value = node.take("counter_type")
    if not isinstance(value, str) or value not in counter_variants():
        raise reject(f"qty:{kind}.counter_type", f"unsupported counter {value!r}")
    return f"CounterKind::{counter_variants()[value]}"


def counters_on_self(node: Node, build: Build) -> str:
    kind = counter_type(node, "CountersOnSelf")
    return f"Amount::Counters(Objects::This, {kind})"


def counters_on_objects(node: Node, build: Build) -> str:
    kind = counter_type(node, "CountersOnObjects")
    subject = Node(node.take("filter"), "qty:CountersOnObjects.filter")
    subject.expect("type", "Typed", required=True)
    controller = subject.take("controller")
    players = "EachPlayer"
    if controller is not None:
        if not isinstance(controller, str) or controller not in CONTROLLERS:
            raise reject(
                subject.field_kind("controller"),
                f"unsupported controller {controller!r}",
            )
        players = CONTROLLERS[controller]
    if {"type": "InZone", "zone": "Stack"} in items(
        subject.fields.get("properties", [])
    ):
        raise reject(subject.field_kind("properties"), "expected a permanent filter")
    filtered = filter_of(subject, build)
    subject.finish()
    objects = f"permanents_controlled_by(&Players::{players}, {filtered})"
    return f"Amount::Counters({objects}, {kind})"


def counters_on_target(node: Node, build: Build) -> str:
    kind = counter_type(node, "CountersOnTarget")
    return f"Amount::Counters(nth_target({build.parent_target()}), {kind})"


def speed(node: Node, build: Build) -> str:
    return "Amount::Speed(Players::You)"


def exchange_alternatives(sides: list[object], filters: list[str]) -> str:
    """Factor a shared controller out of simple alternatives, as Oracle does."""
    branches = [Node(side, "target alternative") for side in sides]
    controller = branches[0].fields.get("controller")
    terms: list[str] = []
    for branch in branches:
        types = items(branch.fields.get("type_filters", []))
        card_type = types[0] if len(types) == 1 else None
        if (
            tag(branch.fields) != "Typed"
            or branch.fields.get("properties")
            or branch.fields.get("controller") != controller
            or not isinstance(card_type, str)
            or card_type not in TYPES
        ):
            return f"Filter::AnyOf(&[{', '.join(filters)}])"
        terms.append(TYPES[card_type])
    combined = f"Filter::Types({union(terms)})"
    if controller is None:
        return combined
    assert isinstance(controller, str)
    who = f"Filter::Whose(&Players::{CONTROLLERS[controller]})"
    return f"Filter::All(&[{combined}, {who}])"


def exchange_filter(node: Node, build: Build) -> str:
    """Read a permanent filter without adding a target for each branch of an Or."""
    kind = node.take("type")
    if kind == "Or":
        sides = items(node.take("filters"))
        if len(sides) < 2:
            raise reject(node.field_kind("filters"), "expected alternatives")
        filters = [exchange_filter(Node(side, node.path), build) for side in sides]
        node.finish()
        return exchange_alternatives(sides, filters)
    if kind != "Typed":
        raise reject(node_kind(node.path, kind), "expected a permanent target")
    properties = items(node.fields.get("properties", []))
    for prop in properties:
        prop_kind = tag(prop)
        if prop_kind not in STAT_PROPERTIES:
            raise reject(
                node_kind("properties", prop_kind), "unsupported exchange property"
            )
    types = items(node.take("type_filters"))
    if not types:
        raise reject(node.field_kind("type_filters"), "expected a permanent type")
    normal: list[object] = []
    excluded: list[str] = []
    for entry in types:
        if isinstance(entry, str) and (entry in TYPES or entry == "Permanent"):
            normal.append(entry)
        elif isinstance(entry, dict) and set(entry) == {"Non"}:
            name = entry["Non"]
            if not isinstance(name, str) or name not in TYPES:
                raise reject(
                    node.field_kind("type_filters"), f"unsupported type {entry!r}"
                )
            excluded.append(f"Filter::Not(&Filter::Types({TYPES[name]}))")
        else:
            raise reject(node.field_kind("type_filters"), f"unsupported type {entry!r}")
    node.fields["type_filters"] = normal
    filtered = filter_of(node, build)
    node.finish()
    if not excluded:
        return filtered
    if filtered != "Filter::Any":
        excluded.append(filtered)
    return (
        excluded[0] if len(excluded) == 1 else f"Filter::All(&[{', '.join(excluded)}])"
    )


def exchange_control(node: Node, build: Build) -> str:
    if build.scope != Scope():
        raise reject("effect:ExchangeControl", "unsupported scope")
    left = node.take("target_a")
    right = node.take("target_b")
    specs: list[str | None] = []
    for field, value in (("target_a", left), ("target_b", right)):
        if tag(value) == "SelfRef":
            target(value, build)
            specs.append(None)
        else:
            filtered = exchange_filter(Node(value, field), build)
            specs.append(f"TargetSpec::permanent({filtered})")
    if left == right:
        raise reject(
            f"{node_kind('target_b', tag(right))}.same_as_target_a",
            "one target phrase requires distinct choices",
        )
    node.finish()
    first, second = [
        "this()" if spec is None else f"nth_target({build.add_target(spec)})"
        for spec in specs
    ]
    return f"exchange_control({first}, {second})"


for _kind, _reader in (
    ("Devotion", devotion),
    ("Offset", offset),
    ("Multiply", multiply),
    ("HalfRounded", half),
    ("SelfToughness", self_toughness),
    ("ZoneCardCount", zone_card_count),
    ("CountersOnSelf", counters_on_self),
    ("CountersOnObjects", counters_on_objects),
    ("CountersOnTarget", counters_on_target),
    ("Speed", speed),
):
    QUANTITIES.register(_kind, _reader)
EFFECTS.register("ExchangeControl", exchange_control)
