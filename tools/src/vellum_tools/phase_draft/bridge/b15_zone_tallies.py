"""What changed zones this turn, counted by a filter or found where it went.

- `ZoneChangeCountThisTurn` that no tally of its own counts (`b13_tallies`) is
  `Tally::ZoneMoves`: "creatures that died [under your control]", "put into [your] graveyard
  from [a zone]" and "put into your hand from the battlefield". Phase writes the controller
  "you" both for "died under your control" and for "put into your graveyard", whose player
  is the card's owner, so the Oracle text (`build.description`) says which it is.
- `ZoneChangedThisTurn` is the property of a card in a graveyard "that was put there from
  [a zone] this turn": `Filter::PutIntoGraveyardThisTurn`.

A move to any other zone, and one from a zone the text does not name, is refused.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import object_filter
from ..build import Build
from ..node import Json, Node, Unsupported, items
from ..registry import CONTROLLERS, PROPERTIES

COUNT = "qty:ZoneChangeCountThisTurn"
PROPERTY = "target_property:ZoneChangedThisTurn"
ON_BATTLEFIELD: dict[str, object] = {"type": "InZone", "zone": "Battlefield"}
# Where a card came from, as the Oracle text says it, with its `Option<Zone>`.
ORIGINS: dict[object, tuple[str, str]] = {
    None: ("anywhere", "None"),
    "Battlefield": ("the battlefield", "Some(Zone::Battlefield)"),
    "Library": ("(?:a|their|your|that player's) library", "Some(Zone::Library)"),
}


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def said(pattern: str, build: Build) -> bool:
    return re.search(rf"\b{pattern} this turn\b", build.description, re.I) is not None


def branches(value: object) -> list[Json]:
    """The `Typed` filters of `value`: itself, or each alternative of an `Or`."""
    if not isinstance(value, dict):
        raise reject(f"{COUNT}.filter", "expected a filter")
    if value.get("type") == "Or":
        return [cast(Json, b) for b in items(value.get("filters"))]
    return [cast(Json, value)]


def players_named(value: object) -> tuple[object, object]:
    """Whose permanents every branch of the filter names, and who owns them."""
    found: list[tuple[object, object]] = []
    for branch in branches(value):
        owners = [
            p.get("controller")
            for p in items(branch.get("properties"))
            if isinstance(p, dict) and p.get("type") == "Owned"
        ]
        if len(owners) > 1:
            raise reject(f"{COUNT}.filter", "two owners")
        found.append((branch.get("controller"), owners[0] if owners else None))
    if not found or any(each != found[0] for each in found):
        raise reject(f"{COUNT}.filter:Or", "different players")
    return found[0]


def without_players(value: object) -> object:
    """The filter less its controller, its owner and the battlefield it was judged on, all of
    which the tally says itself."""
    if isinstance(value, dict) and value.get("type") == "Or":
        parts = [without_players(b) for b in items(value.get("filters"))]
        return {**value, "filters": parts}
    typed = dict(cast(Json, value))
    typed["controller"] = None
    typed["properties"] = [
        p
        for p in items(typed.get("properties"))
        if p != ON_BATTLEFIELD
        and not (isinstance(p, dict) and p.get("type") == "Owned")
    ]
    return typed


def counted(value: object, build: Build) -> str:
    others: list[bool] = []
    matching = object_filter(without_players(value), build, others)
    if any(others) or "Filter::InZone" in matching:
        raise reject(f"{COUNT}.filter", "no tally leaves out the source")
    return matching


def whose(owner: object, build: Build) -> str:
    """The `Players` whose graveyard or hand it is."""
    if owner == "You":
        return "Players::You"
    found = CONTROLLERS.reader(owner)(build, False)
    prefix = "Filter::Whose(&"
    if not found.startswith(prefix):
        raise reject(f"{COUNT}.filter.controller", f"unsupported {owner!r}")
    return found.removeprefix(prefix).removesuffix(")")


def tally(players: str, moves: str) -> str:
    return f"Amount::Tally({players}, Tally::ZoneMoves(ZoneMoves::{moves}), Span::ThisTurn)"


def zone_change(
    origin: object, destination: object, value: object, build: Build
) -> str:
    """The `Amount` of a `ZoneChangeCountThisTurn` with this filter."""
    controller, owner = players_named(value)
    if (origin, destination) == ("Battlefield", None):
        plain = {"type_filters": ["Creature"], "controller": None, "properties": []}
        if (
            (controller, owner) == ("You", None)
            and without_players(value) == {"type": "Typed", **plain}
            and said("left the battlefield under your control", build)
        ):
            return "Amount::Tally(Players::You, Tally::CreaturesLeft, Span::ThisTurn)"
        raise reject(f"{COUNT}.to", "no tally counts these")
    if (origin, destination) == ("Battlefield", "Hand"):
        if (controller, owner) != (None, "You") or not said(
            "(?:put into|returned to) your hand from the battlefield", build
        ):
            raise reject(f"{COUNT}@description", "unexpected wording")
        return tally("Players::You", f"put_into_hand(&{counted(value, build)})")
    if destination != "Graveyard" or origin not in ORIGINS:
        raise reject(f"{COUNT}.from", f"unsupported move from {origin!r}")
    if origin == "Battlefield" and owner is None:
        if controller == "You" and said("died under your control", build):
            return tally("Players::You", f"died(&{counted(value, build)})")
        if controller is None and said("died", build):
            return tally("Players::EachPlayer", f"died(&{counted(value, build)})")
    words, zone = ORIGINS[origin]
    if controller is None and owner is None:
        if not said(f"put into (?:a graveyard|graveyards) from {words}", build):
            raise reject(f"{COUNT}@description", "unexpected wording")
        players = "Players::EachPlayer"
    else:
        # "Put into your graveyard from the battlefield" has the controller "you" where the
        # card's owner is meant.
        player = owner if controller is None else controller
        if owner is not None and controller is not None:
            raise reject(f"{COUNT}.filter", "a controller and an owner")
        theirs = "your" if player == "You" else "(?:target|that) player's"
        if not said(f"put into {theirs} graveyard from {words}", build):
            raise reject(f"{COUNT}@description", "unexpected wording")
        players = whose(player, build)
    return tally(players, f"put_into_graveyard(&{counted(value, build)}, {zone})")


def put_there(node: Node, build: Build) -> str:
    """The `Filter` of a card "put there [from a zone] this turn"."""
    origin = node.take("from")
    if node.take("to") != "Graveyard" or origin not in ORIGINS:
        raise reject(f"{PROPERTY}.to", "expected a graveyard")
    words, zone = ORIGINS[origin]
    if not said(f"put there from {words}", build):
        raise reject(f"{PROPERTY}@description", "unexpected wording")
    return f"Filter::PutIntoGraveyardThisTurn {{ from: {zone} }}"


PROPERTIES.register("ZoneChangedThisTurn", put_there)
