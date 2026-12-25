"""Mana abilities and effects that make several mana: a fixed list of mana symbols, two to
four colorless, or an amount of one color counted from the game.

The family readers of `Fixed`, `Colorless`, `AnyOneColor` and the `Mana` effect read the
simpler shapes. Each reader here takes the shapes they refuse and hands the rest on."""

from __future__ import annotations

from itertools import groupby

from .. import compose_mana, effects_players  # noqa: F401  (registers the readers)
from ..amounts import amount as read_amount
from ..build import Build
from ..node import COLORS, Node, Unsupported, color_list, fixed, items, node_kind
from ..registry import EFFECTS, PRODUCED, ProducedReader, Reader

# `Ability::tap_for_mana` makes at most this many mana of one kind, and `Ability::mana_of`
# at most this many terms.
MOST_MANA = 4
MOST_TERMS = 5


def fixed_list(node: Node, build: Build, payment: str) -> str:
    """ "Add {C}{C}", "Add {W}{B}": each run of one symbol is a term."""
    colors = color_list(node.take("colors"))
    names = [c for c in colors if isinstance(c, str) and c in COLORS]
    if not names or len(names) != len(colors):
        raise Unsupported(
            "mana produced.colors: unknown mana symbol", "mana_produced.colors"
        )
    runs = [(color, len(list(group))) for color, group in groupby(names)]
    if len(runs) == 1:
        color, count = runs[0]
        if count > MOST_MANA:
            raise Unsupported(
                "mana produced.colors: more mana of one kind than a `ManaSet` makes",
                "mana_produced.colors@amount",
            )
        produced = (
            f"ManaSet::one(ManaColor::{color})"
            if count == 1
            else f"ManaSet::of(ManaColor::{color}, {count})"
        )
        return compose_mana.mana_ability(payment, produced)
    if len(runs) > MOST_TERMS or any(count > 255 for _, count in runs):
        raise Unsupported(
            "mana produced.colors: more terms than `Ability::mana_of` holds",
            "mana_produced.colors@terms",
        )
    terms = ", ".join(
        (
            f"Term::one(ManaColor::{color})"
            if count == 1
            else f"Term::of(ManaColor::{color}, {count})"
        )
        for color, count in runs
    )
    return f"Ability::mana_of({payment}, &[{terms}])"


def colorless(reader: ProducedReader) -> ProducedReader:
    """ "Add {C}{C}" to "Add {C}{C}{C}{C}"."""

    def read(node: Node, build: Build, payment: str) -> str:
        count = node.fields.get("count")
        if not compose_mana.is_counted(count):
            number = fixed(count, 1, 255)
            if 1 < number <= MOST_MANA:
                node.take("count")
                return compose_mana.mana_ability(
                    payment, f"ManaSet::of(ManaColor::Colorless, {number})"
                )
        return reader(node, build, payment)

    return read


def one_color(value: object) -> str | None:
    """The color of a `color_options` that offers no choice."""
    options = items(value) if value is not None else []
    if len(options) == 1 and isinstance(options[0], str) and options[0] in COLORS:
        return options[0]
    return None


def any_one_color(reader: ProducedReader) -> ProducedReader:
    """ "Add {G} for each creature you control": an `AnyOneColor` of one option."""

    def read(node: Node, build: Build, payment: str) -> str:
        color = one_color(node.fields.get("color_options"))
        count = node.fields.get("count")
        if color is None:
            return reader(node, build, payment)
        if not compose_mana.is_counted(count):
            if fixed(count, 1, 255) > MOST_MANA:
                raise Unsupported(
                    "mana produced.count: more mana than a `ManaSet` makes",
                    node_kind("mana_produced", "AnyOneColor") + "@amount",
                )
            return reader(node, build, payment)
        node.take("color_options")
        amount = read_amount(node.take("count"), build)
        term = f"Term::counted(ManaColor::{color}, {amount})"
        return compose_mana.counted_ability(payment, term)

    return read


def mana_effect(reader: Reader) -> Reader:
    """ "Add {R} for each Goblin on the battlefield." as an effect of a spell or a
    triggered ability."""

    def read(code: Node, build: Build) -> str:
        produced = code.fields.get("produced")
        if (
            build.scope.duration is None
            and not build.scope.all_players
            and isinstance(produced, dict)
            and produced.get("type") == "AnyOneColor"
        ):
            color = one_color(produced.get("color_options"))
            if color is not None:
                node = Node(code.take("produced"), "Mana.produced")
                node.take("type")
                node.take("color_options")
                amount = read_amount(node.take("count"), build)
                node.finish()
                return f"add_mana_of_kind(you(), ManaColor::{color}, {amount})"
        return reader(code, build)

    return read


# The family modules registered these keys, so each is replaced rather than registered.
PRODUCED.readers["Fixed"] = fixed_list
PRODUCED.readers["Colorless"] = colorless(PRODUCED.reader("Colorless"))
PRODUCED.readers["AnyOneColor"] = any_one_color(PRODUCED.reader("AnyOneColor"))
EFFECTS.readers["Mana"] = mana_effect(EFFECTS.reader("Mana"))
