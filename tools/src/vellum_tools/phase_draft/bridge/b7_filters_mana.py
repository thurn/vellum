"""Read battlefield properties and products of activated mana abilities."""

from __future__ import annotations

from math import comb

from ..build import Build
from ..node import COLORS, Node, Unsupported, color_list, fixed, items, node_kind
from ..registry import PRODUCED, PROPERTIES, Reader


def simple_property(kind: str) -> Reader:
    def read(node: Node, build: Build) -> str:
        return f"Filter::{kind}"

    return read


def power_or_toughness(node: Node, build: Build) -> str:
    """Only equal fixed upper bounds render as one power-or-toughness filter."""
    try:
        props: dict[str, Node] = {}
        values = items(node.take("props"))
        if len(values) != 2:
            raise Unsupported("expected exactly two bounds")
        for value in values:
            prop = Node(value, "target property")
            kind = prop.take("type")
            if not isinstance(kind, str) or kind not in ("PowerLE", "ToughnessLE"):
                raise Unsupported("expected a power or toughness upper bound")
            props[kind] = prop
        if len(props) != 2:
            raise Unsupported("expected a power bound and a toughness bound")
        power = props["PowerLE"]
        toughness = props["ToughnessLE"]
        if fixed(power.fields.get("value"), 0, 127) != fixed(
            toughness.fields.get("value"), 0, 127
        ):
            raise Unsupported("expected equal upper bounds")
        p = PROPERTIES.reader("PowerLE")(power, build)
        t = PROPERTIES.reader("ToughnessLE")(toughness, build)
        power.finish()
        toughness.finish()
    except Unsupported as error:
        raise Unsupported(f"AnyOf.props: {error}", "properties:AnyOf.props") from error
    return f"Filter::AnyOf(&[{p}, {t}])"


def colors(value: object, *, colorless: bool = False) -> list[str]:
    result: list[str] = []
    for color in color_list(value):
        if (
            not isinstance(color, str)
            or color not in COLORS
            or (color == "Colorless" and not colorless)
        ):
            raise Unsupported(f"unknown mana color {color!r}")
        result.append(color)
    return result


def color_mask(chosen: set[str]) -> str:
    return " | ".join(
        f"(1 << ManaColor::{color}.index())" for color in COLORS if color in chosen
    )


def each_of(payment: str, chosen: set[str], count: int) -> str:
    return (
        f"Ability::mana_of({payment}, &[Term::each_of({color_mask(chosen)}, {count})])"
    )


def mana_field(kind: str, field: str, error: Unsupported) -> Unsupported:
    return Unsupported(
        f"{kind}.{field}: {error}", f"{node_kind('produced', kind)}.{field}"
    )


def any_combination(node: Node, build: Build, payment: str) -> str:
    try:
        count = fixed(node.take("count"), 2)
    except Unsupported as error:
        raise mana_field("AnyCombination", "count", error) from error
    try:
        options = colors(node.take("color_options"))
        if len(options) < 2 or len(set(options)) != len(options):
            raise Unsupported("expected at least two distinct colors")
    except Unsupported as error:
        raise mana_field("AnyCombination", "color_options", error) from error
    return each_of(payment, set(options), count)


def choice_among_combinations(node: Node, build: Build, payment: str) -> str:
    try:
        options = [
            colors(option, colorless=True) for option in items(node.take("options"))
        ]
        if len(options) < 2 or not 1 <= len(options[0]) <= 255:
            raise Unsupported("expected two or more nonempty choices")
        count = len(options[0])
        if any(len(option) != count for option in options):
            raise Unsupported("expected the same amount of mana from each choice")
        multisets = {tuple(sorted(option)) for option in options}
        if len(multisets) != len(options):
            raise Unsupported("expected distinct choices")
        chosen = {color for option in options for color in option}
        if all(len(set(option)) == 1 for option in options):
            return (
                f"Ability::mana({payment}, "
                f"ManaSet {{ colors: {color_mask(chosen)}, amount: {count} }})"
            )
        # Every distinct multiset has the right size and draws from chosen. The
        # total number of multisets tells us whether any combination is missing.
        if len(multisets) != comb(count + len(chosen) - 1, len(chosen) - 1):
            raise Unsupported("expected every combination of the offered colors")
    except Unsupported as error:
        raise mana_field("ChoiceAmongCombinations", "options", error) from error
    return each_of(payment, chosen, count)


def mixed(node: Node, build: Build, payment: str) -> str:
    count = node.take("colorless_count")
    try:
        colored = colors(node.take("colors"))
        if (
            type(count) is not int
            or not 1 <= count <= 255
            or not 1 <= len(colored) <= 2
        ):
            raise Unsupported("expected colorless and one or two colored terms")
    except Unsupported as error:
        raise mana_field("Mixed", "terms", error) from error
    terms = [f"Term::of(ManaColor::Colorless, {count})"]
    terms.extend(f"Term::one(ManaColor::{color})" for color in colored)
    return f"Ability::mana_of({payment}, &[{', '.join(terms)}])"


def commander_identity(node: Node, build: Build, payment: str) -> str:
    try:
        fixed(node.take("count"), 1, 1)
    except Unsupported as error:
        raise mana_field("AnyInCommandersColorIdentity", "count", error) from error
    return f"Ability::mana_of({payment}, &[Term::commander_identity(1)])"


for _kind in ("FaceDown", "EnteredThisTurn", "AttackedThisTurn", "Colorless"):
    PROPERTIES.register(_kind, simple_property(_kind))
PROPERTIES.register("AnyOf", power_or_toughness)

PRODUCED.register("AnyCombination", any_combination)
PRODUCED.register("ChoiceAmongCombinations", choice_among_combinations)
PRODUCED.register("Mixed", mixed)
PRODUCED.register("AnyInCommandersColorIdentity", commander_identity)
