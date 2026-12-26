"""Counts of what happened this turn or last turn that the older tally readers refuse.

Each is an `Amount::Tally`, chosen by the Oracle text (`build.description`) as well as by
Phase's node, because Phase drops words. A tally that counts other things than the text says
is refused:

- `SpellsCast` of every player or of opponents, and of one kind of spell
  (`Tally::SpellsCastMatching`). "Another" and "from anywhere other than your hand" are not
  counted by any tally.
- `CardsDrawnThisTurn` and `LifeLost`, of you, of an opponent (the most any one did) or of
  every player.
- `DamageDealtThisTurn` only as "an opponent has been dealt damage this turn"
  (`Tally::DealtDamage` is kept as yes or no).
- `ZoneChangeCountThisTurn` wordings that `b13_tallies` does not list.
"""

from __future__ import annotations

import re

from ..amounts import object_filter
from ..build import Build
from ..node import Node, Unsupported, items, tag
from ..registry import QUANTITIES

# Phrasings of "creatures that died this turn" that count every player's creatures. A
# qualified creature ("nontoken creature") does not match.
DIED_WORDINGS: re.Pattern[str] = re.compile(
    r"\b(?:for each|number of) creatures? that died this turn\b"
    r"|\b(?:two|three|four|five|six|seven) or more creatures died this turn\b"
    r"|\ba creature died this turn\b",
    re.IGNORECASE,
)
ON_BATTLEFIELD = {"type": "InZone", "zone": "Battlefield"}


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def said(pattern: str, build: Build, kind: str) -> None:
    if not re.search(pattern, build.description, re.IGNORECASE):
        raise reject(f"qty:{kind}@description", "unexpected wording")


def tally(players: str, kind: str, span: str = "ThisTurn") -> str:
    return f"Amount::Tally(Players::{players}, Tally::{kind}, Span::{span})"


def most(players: str, kind: str, span: str = "ThisTurn") -> str:
    """The most any one of `players` did."""
    return f"Amount::Most(Players::{players}, &{tally('You', kind, span)})"


def spells_cast(node: Node, build: Build) -> str | None:
    """A `SpellsCast` that is not your unfiltered count of this turn, which `b13_tallies`
    reads, or None for that one."""
    kind = "SpellsCast"
    scope, window = node.fields.get("scope"), node.fields.get("window")
    value = node.fields.get("filter")
    if scope == "Controller" and window is None and value is None:
        return None
    node.take("scope")
    node.take("window")
    node.take("filter")
    if value is not None and is_any_card(value):
        value = None
    if scope == "All" and window == "LastTurn" and value is None:
        said(r"\bno spells were cast last turn\b", build, kind)
        return tally("EachPlayer", "SpellsCast", "LastTurn")
    if window is not None:
        raise reject(f"qty:{kind}.window", f"unsupported window {window!r}")
    if scope == "Opponents" and value is None:
        said(
            r"\ban opponent (?:has )?cast (?:a spell|(?:two|three) or more spells) this turn\b",
            build,
            kind,
        )
        return most("EachOpponent", "SpellsCast")
    if scope != "Controller" or value is None:
        raise reject(f"qty:{kind}.scope", f"unsupported {scope!r}")
    if re.search(r"\b(?:another|other|from)\b[^,.]*\bspells?\b", build.description):
        raise reject(f"qty:{kind}.filter", "another spell, or one from a zone")
    said(r"\bspells? (?:you've cast )?this turn\b", build, kind)
    said(r"\byou(?:'ve)? cast\b", build, kind)
    others: list[bool] = []
    spell = object_filter(value, build, others)
    if any(others) or "Filter::InZone" in spell:
        raise reject(f"qty:{kind}.filter", "another spell, or one from a zone")
    return tally("You", f"SpellsCastMatching(&{spell})")


def is_any_card(value: object) -> bool:
    """Phase's filter that restricts nothing."""
    return value == {
        "type": "Typed",
        "type_filters": ["Card"],
        "controller": None,
        "properties": [],
    }


def cards_drawn(node: Node, build: Build) -> str:
    kind = "CardsDrawnThisTurn"
    player = node.take("player")
    if player == {"type": "Controller"}:
        said(r"\b(?:you've drawn|you drew)\b", build, kind)
        return tally("You", "CardsDrawn")
    if player == {"type": "Opponent", "aggregate": "Max"}:
        said(r"\ban opponent has drawn\b", build, kind)
        return most("EachOpponent", "CardsDrawn")
    raise reject(f"qty:{kind}.player", "expected you or an opponent")


def life_lost(node: Node, build: Build) -> str:
    kind = "LifeLost"
    player, window = node.take("player"), node.take("window")
    if window not in (None, "LastTurn"):
        raise reject(f"qty:{kind}.window", f"unsupported window {window!r}")
    span, when = ("LastTurn", "last") if window else ("ThisTurn", "this")
    if player == {"type": "ScopedPlayer"} and window is None:
        from . import b14_scope

        if not b14_scope.EACH.get():
            raise reject(f"qty:{kind}.player", "no scoped player")
        said(rf"\blife (?:that player|they) lost {when} turn\b", build, kind)
        return tally("ThatPlayer", "LifeLost", span)
    if player == {"type": "Controller"}:
        said(
            rf"\b(?:you lost life {when} turn|you didn't lose life {when} turn"
            rf"|life you(?:'ve)? lost {when} turn)\b",
            build,
            kind,
        )
        return tally("You", "LifeLost", span)
    if player == {"type": "Opponent", "aggregate": "Max"}:
        said(rf"\ban opponent lost \d+ or more life {when} turn\b", build, kind)
        return most("EachOpponent", "LifeLost", span)
    if player == {"type": "AllPlayers", "aggregate": "Max"}:
        said(rf"\ba player lost \d+ or more life {when} turn\b", build, kind)
        return most("EachPlayer", "LifeLost", span)
    if player == {"type": "AllPlayers", "aggregate": "Sum"}:
        said(rf"\blife lost by all players {when} turn\b", build, kind)
        return tally("EachPlayer", "LifeLost", span)
    if player == {"type": "Opponent", "aggregate": "Sum"}:
        # "An opponent lost life": the sum is at least 1 when one of them did.
        said(rf"\ban opponent lost life {when} turn\b", build, kind)
        return tally("EachOpponent", "LifeLost", span)
    raise reject(f"qty:{kind}.player", "no tally counts this player's")


def damage_dealt(node: Node, build: Build) -> str:
    kind = "DamageDealtThisTurn"
    source, target = node.take("source"), node.take("target")
    opponent = {
        "type": "And",
        "filters": [
            {"type": "Player"},
            {
                "type": "Typed",
                "type_filters": [],
                "controller": "Opponent",
                "properties": [],
            },
        ],
    }
    if source != {"type": "Any"} or target != opponent:
        raise reject(f"qty:{kind}", "no tally counts this damage")
    said(r"\ban opponent (?:has been|was) dealt damage this turn\b", build, kind)
    return tally("EachOpponent", "DealtDamage")


def zone_change(
    moved: tuple[object, object], parts: tuple[object, ...], build: Build
) -> str | None:
    """The wordings of a `ZoneChangeCountThisTurn` that `b13_tallies` leaves, or None."""
    types, controller, properties = parts
    description = build.description.casefold()
    if (
        moved == ("Battlefield", None)
        and (types, controller, properties) == (["Permanent"], "You", [])
        and "a permanent you controlled left the battlefield this turn" in description
    ):
        return tally("You", "PermanentsLeft")
    if (
        moved == ("Battlefield", "Graveyard")
        and (types, controller) == (["Creature"], "You")
        and tag_list(properties) == [ON_BATTLEFIELD]
        and "a creature died under your control this turn" in description
    ):
        return tally("You", "CreaturesDied")
    # `shapes` rewrites Phase's `NonToken` property as the type filter `Non Token`.
    yours = [{"type": "Owned", "controller": "You"}]
    nontoken = {"Non": {"Subtype": "Token"}}
    if (
        moved == ("Graveyard", None)
        and (types, controller, properties) == ([nontoken], None, yours)
        and re.search(
            r"\bcards? (?:have )?left your graveyard this turn\b", description
        )
    ):
        return tally("You", "CardsLeftGraveyard")
    if (
        moved == (None, "Graveyard")
        and (types, controller, properties) == (["Permanent", nontoken], None, yours)
        and re.search(r"\byou(?:'ve)? descended\b.*\bthis turn\b", description)
    ):
        return tally("You", "Descended")
    return None


def tag_list(value: object) -> list[object]:
    return items(value) if isinstance(value, list) and all(map(tag, value)) else []


QUANTITIES.register("CardsDrawnThisTurn", cards_drawn)
QUANTITIES.register("LifeLost", life_lost)
QUANTITIES.register("DamageDealtThisTurn", damage_dealt)
