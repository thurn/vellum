"""The mana a mana ability adds, read from Phase's `produced` node: one mana of one color,
colorless mana, or mana of any one color, in a fixed or a counted amount."""

from __future__ import annotations

from .amounts import amount as read_amount
from .build import Build
from .node import COLORS, Node, Unsupported, color_list, fixed, node_kind, tag
from .registry import PRODUCED


def mana_ability(payment: str, produced: str) -> str:
    if payment == "Cost::TAP":
        return f"Ability::tap_for_mana({produced})"
    return f"Ability::mana({payment}, {produced})"


def counted_ability(payment: str, term: str) -> str:
    """A mana ability whose one term counts something, as "Add {G} for each creature you
    control." says."""
    return f"Ability::mana_of({payment}, &[{term}])"


def is_counted(value: object) -> bool:
    """Whether a mana `count` is a `Ref`, an amount that is read from the game, and not a
    `Fixed` number."""
    return tag(value) == "Ref"


def fixed_color(node: Node, build: Build, payment: str) -> str:
    colors = color_list(node.take("colors"))
    if len(colors) != 1 or not isinstance(colors[0], str) or colors[0] not in COLORS:
        raise Unsupported(
            "mana produced.colors: expected one mana of one color",
            "mana_produced.colors",
        )
    return mana_ability(payment, f"ManaSet::one(ManaColor::{colors[0]})")


def colorless(node: Node, build: Build, payment: str) -> str:
    count = node.take("count")
    if is_counted(count):
        amount = read_amount(count, build)
        return counted_ability(
            payment, f"Term::counted(ManaColor::Colorless, {amount})"
        )
    if fixed(count) != 1:
        raise Unsupported(
            "mana produced.type: unsupported value 'Colorless'",
            node_kind("mana_produced", "Colorless"),
        )
    return mana_ability(payment, "ManaSet::one(ManaColor::Colorless)")


def any_one_color(node: Node, build: Build, payment: str) -> str:
    raw = node.take("count")
    options = color_list(node.take("color_options"))
    if not options or any(not isinstance(c, str) or c not in COLORS for c in options):
        raise Unsupported(
            "mana produced.color_options: unknown mana symbol",
            "mana_produced.color_options",
        )
    mask = sum(1 << bit for bit, color in enumerate(COLORS) if color in options)
    if is_counted(raw):
        # The vocabulary counts only mana of any one of the five colors.
        if mask != 31:
            raise Unsupported(
                "mana produced.color_options: a counted amount of fewer than five colors",
                node_kind("mana_produced", "AnyOneColor"),
            )
        amount = read_amount(raw, build)
        return counted_ability(payment, f"Term::counted_of_one_color({amount})")
    count = fixed(raw)
    mask_bits = f"0b{mask >> 4:02b}_{mask & 0b1111:04b}"
    produced = (
        f"ManaSet::any_color({count})"
        if mask == 31
        else f"ManaSet {{ colors: {mask_bits}, amount: {count} }}"
    )
    return mana_ability(payment, produced)


for _key, _reader in (
    ("Fixed", fixed_color),
    ("Colorless", colorless),
    ("AnyOneColor", any_one_color),
):
    PRODUCED.register(_key, _reader)
