"""Conditions that count objects or test player state, and ability-level gates."""

from __future__ import annotations

import re
from functools import cache

from ... import catalogs, render_diff
from ..amounts import condition
from ..build import Build
from ..node import (
    BASIC_LAND_COLORS,
    COLORS,
    TYPES,
    Node,
    Unsupported,
    color_list,
    items,
    node_kind,
    number,
    tag,
)
from ..registry import CONDITIONS, GATES
from ..targets import filter_of
from . import b13_conds, b14_conds

MAX_SPEED_LINE: re.Pattern[str] = re.compile(r"Max speed — (.+)")
GRAVEYARD = "graveyard_of(&you())"


def compare(lhs: str, comparator: str, count: int) -> str:
    return (
        f"Condition::Compare({lhs}, Comparison::{comparator}, Amount::Fixed({count}))"
    )


def your_permanents(filter_expression: str) -> str:
    if filter_expression == "Filter::Any":
        return "permanents(yours())"
    return f"permanents(Filter::All(&[{filter_expression}, yours()]))"


@cache
def single_word_subtypes() -> dict[str, str]:
    """Use the same spelling as the Subtype variants generated from the catalog."""
    entries = Node(catalogs.load()["catalogs"], "catalogs")
    variants: dict[str, str] = {}
    for key in catalogs.SUBTYPES:
        for name in items(entries.take(key)):
            if isinstance(name, str) and len(name.split()) == 1:
                words = [re.sub(r"[^a-zA-Z0-9]", "", word) for word in name.split("-")]
                variants[name.casefold()] = "".join(
                    word[:1].upper() + word[1:] for word in words
                )
    return variants


def subtype_filter(value: object, kind: str) -> str:
    subtype = (
        single_word_subtypes().get(value.casefold()) if isinstance(value, str) else None
    )
    if subtype is None:
        raise Unsupported(f"{kind}: unsupported subtype {value!r}", kind)
    return f"Filter::Subtype(Subtype::{subtype})"


def color(value: object, kind: str) -> str:
    if not isinstance(value, str) or value not in COLORS or value == "Colorless":
        raise Unsupported(f"{kind}: unsupported color {value!r}", kind)
    return f"Colors::{value.upper()}"


def at_least(node: Node, amount: str) -> str:
    return compare(amount, "AtLeast", number(node.take("count")))


def count_permanents(node: Node, filter_expression: str) -> str:
    return at_least(node, f"Amount::Count(&{your_permanents(filter_expression)})")


def controls_none(node: Node, build: Build) -> str:
    kind = "condition:ControlsNone.filter"
    target = Node(node.take("filter"), kind)
    target.expect("type", "Typed", required=True)
    target.expect("controller", "You", required=True)
    properties = target.take("properties", [])
    if properties not in ([], [{"type": "Another"}]):
        raise Unsupported(
            "ControlsNone: expected no property or Another", f"{kind}.properties"
        )

    types = items(target.fields.get("type_filters"))
    entry = types[0] if len(types) == 1 else None
    if isinstance(entry, dict) and set(entry) == {"Subtype"}:
        # The generic Typed filter does not read subtype entries yet.
        target.take("type_filters")
        filter_expression = subtype_filter(entry["Subtype"], f"{kind}.type_filters")
    else:
        filter_expression = filter_of(target, build)
    target.finish()
    objects = your_permanents(filter_expression)
    if properties:
        objects = f"Objects::Other(&{objects})"
    return compare(f"Amount::Count(&{objects})", "Equal", 0)


def controls_type(node: Node, build: Build) -> str:
    """ "You control a [filter]" and "you control another [filter]": at least one matching
    permanent on the battlefield, as `IsPresent` reads it.

    The filter is a `Typed` node whose controller is You, or an `Or` of `Typed` nodes whose
    controllers Phase leaves null. The `Or` has no controller of its own, so the Oracle
    text must say "you control" for the branches to be yours."""
    kind = "condition:ControlsType.filter"
    target = Node(node.take("filter"), kind)
    if b14_conds.yours_either(target):
        if "you control" not in build.description.casefold():
            raise Unsupported("ControlsType: Or without 'you control'", f"{kind}:Or")
        return b13_conds.present_either(target, build)
    shape = target.take("type")
    if shape == "Typed":
        expression, other = controlled_typed(target, build, kind)
    elif shape == "Or":
        if "you control" not in build.description.casefold():
            raise Unsupported("ControlsType: Or without 'you control'", f"{kind}:Or")
        branches = items(target.take("filters"))
        if len(branches) < 2:
            raise Unsupported("ControlsType: Or of one filter", f"{kind}:Or")
        parts: list[str] = []
        for branch in branches:
            member = Node(branch, f"{kind}.filters")
            member.expect("type", "Typed", required=True)
            member.expect("controller", None)
            member.fields["controller"] = "You"
            part, member_other = controlled_typed(member, build, f"{kind}.filters")
            if member_other:
                raise Unsupported("ControlsType: Another in an Or", f"{kind}.filters")
            parts.append(part)
        expression, other = f"Filter::AnyOf(&[{', '.join(parts)}])", False
    else:
        raise Unsupported(f"ControlsType: filter {shape!r}", f"{kind}:{shape}")
    target.finish()
    objects = f"Objects::All {{ zone: Zone::Battlefield, filter: {expression} }}"
    if other:
        objects = f"Objects::Other(&{objects})"
    return compare(f"Amount::Count(&{objects})", "AtLeast", 1)


def controlled_typed(target: Node, build: Build, kind: str) -> tuple[str, bool]:
    """The filter of a `Typed` node whose controller is You, and whether it said "another"."""
    if target.fields.get("controller") != "You":
        raise Unsupported("ControlsType: expected controller You", f"{kind}.controller")
    properties = items(target.take("properties", []))
    other = {"type": "Another"} in properties
    target.fields["properties"] = [p for p in properties if p != {"type": "Another"}]
    # "Any" is no type restriction; on the battlefield every object is a permanent.
    if target.fields.get("type_filters") == ["Any"]:
        target.fields["type_filters"] = []
    result = filter_of(target, build)
    target.finish()
    return result, other


def subtype_count(node: Node, build: Build) -> str:
    subtype = node.take("subtype")
    if subtype == "creatures with different power" and node.fields.get("count") == 3:
        objects = your_permanents("creature()")
        return at_least(node, f"Amount::DifferentPowers(&{objects})")
    return count_permanents(
        node, subtype_filter(subtype, "condition:YouControlSubtypeCountAtLeast.subtype")
    )


def core_type_count(node: Node, build: Build) -> str:
    core_type = node.take("core_type")
    if not isinstance(core_type, str) or core_type not in TYPES:
        raise Unsupported(
            f"unsupported permanent type {core_type!r}",
            "condition:YouControlCoreTypeCountAtLeast.core_type",
        )
    return count_permanents(node, f"Filter::Types({TYPES[core_type]})")


def color_count(node: Node, build: Build) -> str:
    colors = color(
        node.take("color"), "condition:YouControlColorPermanentCountAtLeast.color"
    )
    return count_permanents(node, f"Filter::Colors({colors})")


def snow_count(node: Node, build: Build) -> str:
    return count_permanents(node, "Filter::Supertypes(Supertypes::SNOW)")


def graveyard_count(node: Node, build: Build) -> str:
    return at_least(node, f"Amount::Count(&{GRAVEYARD})")


def graveyard_types(node: Node, build: Build) -> str:
    return at_least(node, f"Amount::CardTypesAmong(&{GRAVEYARD})")


def hand_size(node: Node, build: Build) -> str:
    return compare(
        "Amount::Count(&hand_of(&you()))", "Equal", number(node.take("count"))
    )


def your_turn(node: Node, build: Build) -> str:
    if node.take("negated", False) is not False:
        raise Unsupported(
            "IsYourTurn: expected the player's turn", "condition:IsYourTurn.negated"
        )
    return "Condition::TurnOf(Players::You)"


def city_blessing(node: Node, build: Build) -> str:
    return "Condition::Holds(Players::You, PlayerDesignation::CitysBlessing)"


def monarch(node: Node, build: Build) -> str:
    return "Condition::Holds(Players::You, PlayerDesignation::Monarch)"


def devotion(node: Node, build: Build) -> str:
    kind = "condition:DevotionGE.colors"
    colors = [color(value, kind) for value in color_list(node.take("colors"))]
    if len(colors) == 1:
        mask = colors[0]
    elif len(colors) == 2 and colors[0] != colors[1]:
        mask = f"{colors[0]}.union({colors[1]})"
    else:
        raise Unsupported("devotion: expected one color or two distinct colors", kind)
    amount = f"Amount::Devotion {{ players: Players::You, colors: {mask} }}"
    return compare(amount, "AtLeast", number(node.take("threshold")))


def quantity_check(node: Node, build: Build) -> str:
    return CONDITIONS.reader("QuantityComparison")(node, build)


def has_spell_mana_amount(value: object) -> bool:
    if tag(value) not in ("QuantityCheck", "QuantityComparison"):
        return False
    comparison = Node(value, "condition")
    for side in ("lhs", "rhs"):
        operand = comparison.fields.get(side)
        if tag(operand) == "Ref":
            qty = Node(operand, "amount").fields.get("qty")
            if tag(qty) == "ManaSpentOnTriggeringSpell":
                return True
    return False


def either(node: Node, build: Build) -> str:
    branches = items(node.take("conditions"))
    if len(branches) != 2:
        raise Unsupported("Or: expected two conditions", "condition:Or.conditions")
    # Increment compares the same single mana total to two characteristics.
    if any(has_spell_mana_amount(branch) for branch in branches):
        raise Unsupported(
            "Or: unsupported increment condition", node_kind("condition", "Or")
        )
    left, right = (condition(branch, build) for branch in branches)
    return f"Condition::Any(&[{left}, {right}])"


def land_subtypes(node: Node, build: Build, expression: str) -> str:
    node.take("type")
    subtypes = items(node.take("subtypes"))
    node.finish()
    if (
        len(subtypes) != 2
        or subtypes[0] == subtypes[1]
        or any(
            not isinstance(value, str) or value.title() not in BASIC_LAND_COLORS
            for value in subtypes
        )
    ):
        raise Unsupported(
            "expected two different basic land types",
            "gate:YouControlLandSubtypeAny.subtypes",
        )
    filters = [
        subtype_filter(value, "gate:YouControlLandSubtypeAny.subtypes")
        for value in subtypes
    ]
    return f"{expression}.if_you_control(&Filter::AnyOf(&[{', '.join(filters)}]))"


def max_speed(node: Node, build: Build, expression: str) -> str:
    node.take("type")
    node.finish()
    description = render_diff.strip_reminder_text(
        build.description, render_diff.Context(())
    )
    wording = MAX_SPEED_LINE.fullmatch(description)
    if wording is None and not any(
        match is not None and match[1] == description
        for match in map(MAX_SPEED_LINE.fullmatch, build.oracle_lines)
    ):
        raise Unsupported("expected the Max speed ability word", "gate:HasMaxSpeed")
    return f"Ability::max_speed({expression})"


def class_level(node: Node, build: Build, expression: str) -> str:
    node.take("type")
    level = number(node.take("level"), 2)
    node.finish()
    return f"{expression}.at_class_level({level})"


def source_in_zone(node: Node, build: Build, expression: str) -> str:
    node.take("type")
    if node.take("zone") != "Graveyard":
        raise Unsupported(
            "expected the source in your graveyard", "gate:SourceInZone.zone"
        )
    node.finish()
    # A trigger whose zone is the graveyard already says so.
    if ".in_graveyard()" in expression:
        return expression
    return f"{expression}.in_graveyard()"


for _key, _reader in (
    ("ControlsNone", controls_none),
    ("ControlsType", controls_type),
    ("YouControlSubtypeCountAtLeast", subtype_count),
    ("YouControlCoreTypeCountAtLeast", core_type_count),
    ("YouControlColorPermanentCountAtLeast", color_count),
    ("YouControlSnowPermanentCountAtLeast", snow_count),
    ("GraveyardCardCountAtLeast", graveyard_count),
    ("GraveyardCardTypeCountAtLeast", graveyard_types),
    ("HandSizeExact", hand_size),
    ("IsYourTurn", your_turn),
    ("HasCityBlessing", city_blessing),
    ("IsMonarch", monarch),
    ("DevotionGE", devotion),
    ("QuantityCheck", quantity_check),
    ("Or", either),
):
    CONDITIONS.register(_key, _reader)

for _key, _modifier in (
    ("YouControlLandSubtypeAny", land_subtypes),
    ("HasMaxSpeed", max_speed),
    ("ClassLevelGE", class_level),
    ("SourceInZone", source_in_zone),
):
    GATES.register(_key, _modifier)
