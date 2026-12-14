"""The untap symbol and milling as costs: `CostPart::UNTAP` and `CostPart::Mill(n)`.

`{type: Untap}` is "{Q}" (CR 107.6). `{type: Mill, count: n}` is "Mill a card" or "Mill N
cards" for a fixed N; any other count is rejected. An ability whose cost mills is no mana
ability (CR 605.1a: "its cost and effect don't move any card to or from a library"), though
Phase parses it as one with a `Mana` effect: such an ability is drafted as
`Ability::activated` whose effect adds the mana, as Dark Ritual's does.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, number
from ..registry import COSTS, PRODUCED, ProducedReader

MILL = "CostPart::Mill("
# The mana ability a `PRODUCED` reader drafts for a cost: its payment and its mana.
MANA_ABILITY: re.Pattern[str] = re.compile(r"\AAbility::mana\((.*), (ManaSet::.*)\)\Z")
ONE_KIND: re.Pattern[str] = re.compile(r"\AManaSet::one\((ManaColor::\w+)\)\Z")


def untap(node: Node, build: Build) -> tuple[str, list[str]]:
    return "ManaCost::NONE", ["CostPart::UNTAP"]


def mill(node: Node, build: Build) -> tuple[str, list[str]]:
    count = node.take("count")
    if isinstance(count, dict):
        amount = Node(count, "cost.count")
        amount.expect("type", "Fixed")
        count = amount.take("value")
        amount.finish()
    if type(count) is not int:
        raise Unsupported(f"cost.count: unsupported Mill count {count!r}", "cost.count")
    return "ManaCost::NONE", [f"CostPart::Mill({number(count, 1)})"]


def activated_if_mills(reader: ProducedReader) -> ProducedReader:
    """`reader`, drafting `Ability::activated` with an effect that adds the mana where the
    cost mills (CR 605.1a), and the mana ability otherwise."""

    def read(node: Node, build: Build, payment: str) -> str:
        drafted = reader(node, build, payment)
        if MILL not in payment:
            return drafted
        found = MANA_ABILITY.match(drafted)
        if found is None or found.group(1) != payment:
            raise Unsupported(
                "effect: a cost that mills with mana drafted another way", "cost:Mill"
            )
        produced = found.group(2)
        one = ONE_KIND.match(produced)
        adds = (
            f"add_mana_of_kind(you(), {one.group(1)}, Amount::Fixed(1))"
            if one
            else f"add_mana(you(), {produced})"
        )
        return f"Ability::activated({payment}).effect(&{adds})"

    return read


COSTS.register("Untap", untap)
COSTS.register("Mill", mill)
for _key, _reader in list(PRODUCED.readers.items()):
    PRODUCED.readers[_key] = activated_if_mills(_reader)
