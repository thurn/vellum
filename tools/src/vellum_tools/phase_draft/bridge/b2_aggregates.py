"""Amounts read over a set of objects: the greatest value and the number of distinct values.

- `Aggregate { function: "Max", property, filter }` with `property` `Power`, `Toughness` or
  `ManaValue` and a `Typed` filter: "the greatest power among creatures you control",
  `Amount::Greatest(Stat::<property>, &permanents(<filter>))`. Any other `function` (`Sum`,
  `Min`) is rejected.
- `BasicLandTypeCount`, which has no fields: domain's "the number of basic land types among
  lands you control", `Amount::Distinct(Quality::BasicLandType, &permanents(<your lands>))`.
  Phase names no lands or controller, so the reader accepts it only when the ability's
  description says exactly that.
- `DistinctCardTypesInZone { zone: "Graveyard", scope }`: "the number of card types among
  cards in your graveyard" (`scope` `Controller`) or "among cards in all graveyards" (`All`),
  `Amount::Distinct(Quality::CardType, ..)`. Any other zone or scope is rejected.
"""

from __future__ import annotations

from ..build import Build
from ..node import Node, Unsupported
from ..registry import QUANTITIES
from ..targets import filter_of

STATS: dict[str, str] = {
    "Power": "Stat::Power",
    "Toughness": "Stat::Toughness",
    "ManaValue": "Stat::ManaValue",
}

# The only wording `BasicLandTypeCount` is accepted with.
DOMAIN = "basic land types among lands you control"
YOUR_LANDS = "permanents(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]))"

GRAVEYARDS: dict[str, str] = {
    "Controller": "graveyard_of(&Players::You)",
    "All": "Objects::All { zone: Zone::Graveyard, filter: Filter::Any }",
}


def greatest(node: Node, build: Build) -> str:
    """`Aggregate`: "the greatest [power] among [objects]"."""
    function = node.take("function")
    if function != "Max":
        raise Unsupported(
            f"qty.function: unsupported value {function!r}", "qty:Aggregate.function"
        )
    prop = node.take("property")
    if not isinstance(prop, str) or prop not in STATS:
        raise Unsupported(
            f"qty.property: unsupported value {prop!r}", "qty:Aggregate.property"
        )
    target = Node(node.take("filter"), "qty filter")
    if target.take("type") != "Typed":
        raise Unsupported("qty.filter: expected a Typed filter", "qty:Aggregate.filter")
    objects = f"permanents({filter_of(target, build)})"
    target.finish()
    return f"Amount::Greatest({STATS[prop]}, &{objects})"


def basic_land_types(node: Node, build: Build) -> str:
    """`BasicLandTypeCount`: domain's count, only with its exact wording."""
    if DOMAIN not in build.description:
        raise Unsupported(
            "qty: basic land types among other objects",
            "qty:BasicLandTypeCount@description",
        )
    return f"Amount::Distinct(Quality::BasicLandType, &{YOUR_LANDS})"


def graveyard_card_types(node: Node, build: Build) -> str:
    """`DistinctCardTypesInZone`: "the number of card types among cards in [graveyards]"."""
    zone = node.take("zone")
    if zone != "Graveyard":
        raise Unsupported(
            f"qty.zone: unsupported value {zone!r}", "qty:DistinctCardTypesInZone.zone"
        )
    scope = node.take("scope")
    if not isinstance(scope, str) or scope not in GRAVEYARDS:
        raise Unsupported(
            f"qty.scope: unsupported value {scope!r}",
            "qty:DistinctCardTypesInZone.scope",
        )
    return f"Amount::Distinct(Quality::CardType, &{GRAVEYARDS[scope]})"


QUANTITIES.register("Aggregate", greatest)
QUANTITIES.register("BasicLandTypeCount", basic_land_types)
QUANTITIES.register("DistinctCardTypesInZone", graveyard_card_types)
