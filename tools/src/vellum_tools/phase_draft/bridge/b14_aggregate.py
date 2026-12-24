"""Totals, sums and counts of a player's cards.

- `Aggregate { function: "Sum", .. }`: "the total power of creatures you control",
  `Amount::Power(permanents(..))`, and the same of toughness and mana value.
- `Sum { exprs }`: "for each creature you control and each creature card in your
  graveyard", `Amount::Sum`. A fixed term is `Amount::Plus`, and a term times -1 is
  `Amount::Difference`.
- `Offset` and `Multiply`: an amount plus, minus or times a number.
- `TargetZoneCardCount`, and `HandSize` and `GraveyardSize` of a player who is not you: the
  cards of a player the ability names.
- `DistinctColorsAmong` objects, and `ObjectCountBySharedQuality` of creature types.

A shape the card vocabulary cannot say is refused: names or colors in common, the colors
of spells cast this turn, and a total of anything but power, toughness or mana value.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import PLAYER_SPECS, amount, object_filter
from ..build import Build
from ..node import Json, Node, Unsupported, items, number, tag
from ..registry import QUANTITIES
from .b1_that_player import DRAW, STEP
from .b13_controllers import PLAYER_TARGETS

STATS: tuple[str, ...] = ("Power", "Toughness", "ManaValue")
ZONES: dict[str, str] = {
    "Hand": "hand_of",
    "Library": "library_of",
    "Graveyard": "graveyard_of",
}
MOST_OF: dict[str, str] = {"Opponent": "EachOpponent", "AllPlayers": "EachPlayer"}
BATTLEFIELD: Json = {"type": "InZone", "zone": "Battlefield"}


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def on_battlefield(value: object, kind: str) -> object:
    """A filter of permanents without its "on the battlefield" properties. A filter that
    names another zone is refused, since `permanents(..)` would look in the wrong one."""
    if isinstance(value, list):
        return [on_battlefield(item, kind) for item in cast(list[object], value)]
    if not isinstance(value, dict):
        return value
    fields = cast(Json, value)
    result = {key: on_battlefield(item, kind) for key, item in fields.items()}
    properties = result.get("properties")
    if isinstance(properties, list):
        kept = [p for p in cast(list[object], properties) if p != BATTLEFIELD]
        if any(tag(p) == "InZone" for p in kept):
            raise reject(kind, "objects outside the battlefield")
        result["properties"] = kept
    return result


def permanents_of(value: object, build: Build, kind: str) -> str:
    """The `Objects` of a filter of permanents, with "other" as `Objects::Other`."""
    others: list[bool] = []
    objects = (
        f"permanents({object_filter(on_battlefield(value, kind), build, others)})"
    )
    if any(others):
        if not all(others):
            raise reject(kind, "Another on some alternatives")
        return f"Objects::Other(&{objects})"
    return objects


def total(node: Node, build: Build) -> str:
    """`Aggregate` of `Sum`: "the total [stat] of [permanents]"."""
    stat = node.take("property")
    if not isinstance(stat, str) or stat not in STATS:
        raise reject("qty:Aggregate.property", f"unsupported property {stat!r}")
    if not re.search(r"\btotal\b", build.description, re.I):
        raise reject("qty:Aggregate.function", "the text does not say total")
    objects = permanents_of(node.take("filter"), build, "qty:Aggregate.filter")
    return f"Amount::{stat}({objects})"


def negated(value: object) -> object | None:
    """The amount that a `Multiply` by -1 takes away, or None for another node."""
    if not isinstance(value, dict):
        return None
    fields = cast(Json, value)
    if set(fields) != {"type", "factor", "inner"} or fields["type"] != "Multiply":
        return None
    return fields["inner"] if fields["factor"] == -1 else None


def fixed_value(value: object) -> int | None:
    if not isinstance(value, dict) or tag(cast(Json, value)) != "Fixed":
        return None
    node = Node(cast(Json, value), "amount")
    node.take("type")
    result = number(node.take("value"), 1)
    node.finish()
    return result


def difference(less_from: str, value: object, build: Build) -> str:
    return f"Amount::Difference(&{less_from}, &{amount(value, build)})"


def added(node: Node, build: Build) -> str:
    """`Sum`: two amounts added, or the first less the second."""
    terms = items(node.take("exprs"))
    if len(terms) != 2:
        raise reject("qty:Sum.exprs", "expected two terms")
    first, second = terms
    taken = negated(second)
    if taken is not None:
        return difference(amount(first, build), taken, build)
    for constant, other in ((first, second), (second, first)):
        value = fixed_value(constant)
        if value is not None:
            return f"Amount::Plus({value}, &{amount(other, build)})"
    return f"Amount::Sum(&{amount(first, build)}, &{amount(second, build)})"


def offset(node: Node, build: Build) -> str:
    """`Offset`: "[amount] plus [n]", "[amount] minus [n]" or "[n] minus [amount]"."""
    value = node.take("offset")
    if type(value) is not int or value == 0 or not -255 <= value <= 255:
        raise reject(f"{node.path}:Offset.offset", f"unsupported offset {value!r}")
    inner = node.take("inner")
    taken = negated(inner)
    if taken is not None:
        if value < 0:
            raise reject(f"{node.path}:Offset.offset", "both parts are taken away")
        return difference(f"Amount::Fixed({value})", taken, build)
    read = amount(inner, build)
    if value < 0:
        return f"Amount::Difference(&{read}, &Amount::Fixed({-value}))"
    return f"Amount::Plus({value}, &{read})"


def multiply(node: Node, build: Build) -> str:
    """`Multiply`: "[n] times [amount]", or "[n] for each"."""
    value = node.take("factor")
    if type(value) is not int or not 2 <= value <= 10:
        raise reject(f"{node.path}:Multiply.factor", f"unsupported factor {value!r}")
    return f"Amount::Times({value}, &{amount(node.take('inner'), build)})"


def named_player(build: Build, kind: str) -> str:
    """The `Players` the ability means by "their" or "that player's": its one target
    player, or the player of the step or draw that triggered it."""
    specs = list(build.targets)
    pending = build.subject
    if pending is not None and pending.spec and pending.spec not in specs:
        specs.append(pending.spec)
    found = [index for index, spec in enumerate(specs) if spec in PLAYER_SPECS]
    triggered = STEP.match(build.description) or DRAW.match(build.description)
    if len(found) + bool(triggered) > 1:
        raise reject(kind, "several players apply")
    if triggered:
        return "Players::ThatPlayer"
    if found:
        index = found[0]
    else:
        text = build.description.lower()
        said = [
            (spec, words)
            for spec, words in PLAYER_TARGETS
            for _ in range(text.count(words))
        ]
        if len(said) != 1:
            raise reject(kind, "no player is named")
        index = build.add_target(said[0][0])
    return "target_player()" if index == 0 else f"nth_target_player({index})"


def cards_of_named(zone: str, build: Build, kind: str) -> str:
    theirs = (
        rf"\b(?:their|that player's|that opponent's|target (?:player|opponent)'s) "
        rf"{zone.lower()}\b"
    )
    if not re.search(theirs, build.description, re.I):
        raise reject(kind, "the text does not say whose cards")
    return f"Amount::Count(&{ZONES[zone]}(&{named_player(build, kind)}))"


def target_zone_count(node: Node, build: Build) -> str:
    """`TargetZoneCardCount`: "the number of cards in their [zone]"."""
    zone = node.take("zone")
    if not isinstance(zone, str) or zone not in ZONES:
        raise reject("qty:TargetZoneCardCount.zone", f"unsupported zone {zone!r}")
    scope = node.take("scope", None)
    binding = node.take("binding", None)
    # Phase leaves both out on some cards; the wording check below still has to pass.
    if (scope, binding) not in (
        ("TargetPlayer", None),
        (None, "Explicit"),
        (None, None),
    ):
        raise reject("qty:TargetZoneCardCount.scope", f"unsupported scope {scope!r}")
    return cards_of_named(zone, build, "qty:TargetZoneCardCount")


def cards_of_player(node: Node, build: Build, zone: str, kind: str) -> str:
    """`HandSize` or `GraveyardSize` with a player: a named player's cards, or the most
    that any opponent or any player has."""
    player = Node(node.take("player"), f"{kind}.player")
    scope = player.take("type")
    if scope == "Target":
        player.finish()
        return cards_of_named(zone, build, kind)
    if not isinstance(scope, str) or scope not in MOST_OF:
        raise reject(f"{kind}.player", f"unsupported player {scope!r}")
    if player.take("aggregate") != "Max":
        raise reject(f"{kind}.player", "expected the most of any player")
    player.finish()
    whose = r"\ban opponent\b" if scope == "Opponent" else r"\ba (?:player|graveyard)\b"
    if not re.search(whose, build.description, re.I):
        raise reject(f"{kind}.player", "the text does not say whose cards")
    return (
        f"Amount::Most(Players::{MOST_OF[scope]}, "
        f"&Amount::Count(&{ZONES[zone]}(&Players::You)))"
    )


def colors_among(node: Node, build: Build) -> str:
    """`DistinctColorsAmong`: "the number of colors among [permanents]"."""
    kind = "qty:DistinctColorsAmong.source"
    source = Node(node.take("source"), kind)
    found = source.take("type")
    if found != "Objects":
        raise reject(f"{kind}:{found}", "expected permanents")
    objects = permanents_of(source.take("filter"), build, kind)
    source.finish()
    return f"Amount::Distinct(Quality::Color, &{objects})"


def shared_quality(node: Node, build: Build) -> str:
    """`ObjectCountBySharedQuality`: "the greatest number of [creatures] that have a
    creature type in common"."""
    quality = node.take("quality")
    if quality != "CreatureType":
        raise reject(
            f"qty:ObjectCountBySharedQuality.quality:{quality}", "no vocabulary"
        )
    if node.take("aggregate") != "Max":
        raise reject("qty:ObjectCountBySharedQuality.aggregate", "expected the most")
    objects = permanents_of(
        node.take("filter"), build, "qty:ObjectCountBySharedQuality.filter"
    )
    return f"Amount::GreatestSharingCreatureType(&{objects})"


QUANTITIES.register("Sum", added)
QUANTITIES.register("TargetZoneCardCount", target_zone_count)
QUANTITIES.register("DistinctColorsAmong", colors_among)
QUANTITIES.register("ObjectCountBySharedQuality", shared_quality)
