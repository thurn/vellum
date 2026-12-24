"""Counts of players, of different values, and another player's life total or hand size.

- `ObjectCountDistinct`: "[creatures you control] with different powers" or "lands with
  different names", `Amount::Distinct(Quality::<quality>, &permanents(..))`. Vellum has no
  quality for mana values.
- `PlayerCount`: "for each opponent who ...", `Amount::PlayersWho`, which reads its
  condition with each player as "you". "If an opponent ..." (the count compared with 1) is
  the most or fewest any one of them has, `Amount::Most` or `Amount::Fewest`
  (`player_exists`). "Who controls more lands than you" is said only that second way:
  inside `PlayersWho`, "than you" would mean the counted player.
- A comparison's `LifeTotal` or `HandSize` side that names a player (`side`): yours, or the
  most or fewest of your opponents'. A static amount of another player's is no layer
  amount, so only comparisons read these.
"""

from __future__ import annotations

from ..amounts import amount, object_filter
from ..build import Build
from ..node import Node, Unsupported, items, node_kind, number, tag
from ..registry import QUANTITIES

# Each quality's words for counting its different values.
QUALITIES: dict[str, tuple[str, ...]] = {
    "Power": ("different powers", "different power among"),
    "Name": ("different names", "differently named"),
}
IN_PLAY: dict[str, str] = {"type": "InZone", "zone": "Battlefield"}
YOU: dict[str, str] = {"type": "Controller"}
# Each opponent aggregate, and the amount over them.
AGGREGATES: dict[str, str] = {"Max": "Most", "Min": "Fewest"}
RELATIONS: dict[str, str] = {"Opponent": "EachOpponent", "All": "EachPlayer"}
THEM: dict[str, str] = {"type": "ScopedPlayer"}
# Phase's comparators, as `Comparison` variants, and whether one player passing is the
# most of them passing (else the fewest).
EXISTS: dict[str, tuple[str, str]] = {
    "GE": ("AtLeast", "Most"),
    "GT": ("MoreThan", "Most"),
    "EQ": ("Equal", "Fewest"),
    "LE": ("AtMost", "Fewest"),
    "LT": ("LessThan", "Fewest"),
}
ANY_LAND: dict[str, object] = {
    "type": "Typed",
    "type_filters": ["Land"],
    "controller": None,
    "properties": [],
}
YOUR_HAND: str = "Amount::Count(&hand_of(&Players::You))"


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def distinct(node: Node, build: Build) -> str:
    kind = "qty:ObjectCountDistinct"
    qualities = items(node.take("qualities"))
    if len(qualities) != 1 or qualities[0] not in QUALITIES:
        raise reject(f"{kind}.qualities", f"no quality for {qualities}")
    quality = str(qualities[0])
    if not any(words in build.description for words in QUALITIES[quality]):
        raise reject(f"{kind}@description", "unexpected wording")
    value = node.take("filter")
    fields = Node(value, f"{kind}.filter").fields
    properties = items(fields.get("properties", []))
    if fields.get("controller") != "You":
        raise reject(f"{kind}.filter.controller", "expected your permanents")
    fields["properties"] = [p for p in properties if p != IN_PLAY]
    others: list[bool] = []
    counted = object_filter(fields, build, others)
    if any(others) or "Filter::InZone" in counted:
        raise reject(f"{kind}.filter", "another object, or one outside the battlefield")
    return f"Amount::Distinct(Quality::{quality}, &permanents({counted}))"


def starting_life(node: Node, build: Build) -> str:
    node.expect("player", YOU)
    if "starting life total" not in build.description:
        raise reject("qty:StartingLifeTotal@description", "unexpected wording")
    return "Amount::StartingLife(Players::You)"


def their_amount(value: object) -> str:
    """A `PlayerAttribute`'s `attr`, read with the player it is asked of as "you"."""
    attr = Node(value, "qty:PlayerCount.attr")
    kind = attr.take("type")
    if kind == "PlayerCounter":
        counter = attr.take("kind")
        attr.expect("scope", "ScopedPlayer", required=True)
        attr.finish()
        if counter != "Poison":
            raise reject("qty:PlayerCount.attr.kind", f"unsupported {counter!r}")
        return "Amount::PlayerCounters(Players::You, CounterKind::Poison)"
    if kind == "SpellsCast":
        attr.expect("scope", "ScopedPlayer", required=True)
        attr.expect("window", "LastTurn", required=True)
        attr.finish()
        return "Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn)"
    attr.expect("player", THEM, required=True)
    if kind == "BattlefieldEntriesThisTurn":
        attr.expect("filter", ANY_LAND, required=True)
    attr.finish()
    amounts = {
        "LifeTotal": "Amount::Life(Players::You)",
        "HandSize": YOUR_HAND,
        "GraveyardSize": "Amount::Count(&graveyard_of(&Players::You))",
        "CardsDrawnThisTurn": "Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn)",
        "BattlefieldEntriesThisTurn": (
            "Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn)"
        ),
    }
    if not isinstance(kind, str) or kind not in amounts:
        raise reject(node_kind("qty:PlayerCount.attr", kind), "no amount")
    return amounts[kind]


def threshold(value: object, build: Build) -> str:
    """A `PlayerAttribute`'s `value`: a number, or half the starting life total."""
    half = {
        "type": "DivideRounded",
        "inner": {"type": "Ref", "qty": {"type": "StartingLifeTotal", "player": THEM}},
        "divisor": 2,
        "rounding": "Down",
    }
    if value == half:
        starting = "Amount::StartingLife(Players::You)"
        return f"Amount::Half {{ of: &{starting}, round_up: false }}"
    if tag(value) != "Fixed":
        raise reject("qty:PlayerCount.value", "expected a number")
    return amount(value, build)


def attribute(node: Node, build: Build) -> tuple[str, str, str, str]:
    """A `PlayerAttribute`: the players, their amount, the comparator and the threshold."""
    relation = Node(node.take("relation"), "qty:PlayerCount.relation")
    who = relation.take("type")
    relation.finish()
    if not isinstance(who, str) or who not in RELATIONS:
        raise reject("qty:PlayerCount.relation", f"unsupported {who!r}")
    theirs = their_amount(node.take("attr"))
    comparator = node.take("comparator")
    if not isinstance(comparator, str) or comparator not in EXISTS:
        raise reject("qty:PlayerCount.comparator", f"unsupported {comparator!r}")
    return RELATIONS[who], theirs, comparator, threshold(node.take("value"), build)


def player_count(node: Node, build: Build) -> str:
    """ "The number of opponents who ...": `Amount::PlayersWho`."""
    who = Node(node.take("filter"), "qty:PlayerCount.filter")
    kind = who.take("type")
    if kind == "PlayerAttribute":
        players, theirs, comparator, limit = attribute(who, build)
        compared = EXISTS[comparator][0]
    elif kind == "OpponentDealtDamage":
        who.expect("kind", "Any", required=True)
        players, compared, limit = "EachOpponent", "AtLeast", "Amount::Fixed(1)"
        theirs = "Amount::Tally(Players::You, Tally::DealtDamage, Span::ThisTurn)"
    else:
        raise reject(node_kind("qty:PlayerCount.filter", kind), "no such players")
    who.finish()
    return (
        f"Amount::PlayersWho(Players::{players}, &Condition::Compare({theirs},"
        f" Comparison::{compared}, {limit}))"
    )


def controls_more(node: Node, build: Build) -> str:
    """ "An opponent controls more [lands] than you"."""
    kind = "qty:PlayerCount.filter:ControlsCount"
    node.expect("relation", {"type": "Opponent"}, required=True)
    node.expect("comparator", "GT", required=True)
    theirs = Node(node.take("filter"), kind)
    count = Node(node.take("count"), kind)
    node.finish()
    count.expect("type", "Ref", required=True)
    yours = Node(count.take("qty"), kind)
    count.finish()
    yours.expect("type", "ObjectCount", required=True)
    mine = Node(yours.take("filter"), kind)
    yours.finish()
    types = theirs.fields.get("type_filters")
    properties = items(mine.fields.get("properties", []))
    if (
        theirs.fields.get("controller") is not None
        or theirs.fields.get("properties") != []
        or mine.fields.get("controller") != "You"
        or mine.fields.get("type_filters") != types
        or properties not in ([], [IN_PLAY])
    ):
        raise reject(kind, "the two counts differ")
    mine.fields["properties"] = []
    counted = object_filter(mine.fields, build, [])
    amount_of = f"Amount::Count(&permanents({counted}))"
    return (
        f"Condition::Compare(Amount::Most(Players::EachOpponent, &{amount_of}),"
        f" Comparison::MoreThan, {amount_of})"
    )


def player_exists(comparison: Node, build: Build) -> str | None:
    """The condition of a `QuantityComparison` asking whether any player is counted by a
    `PlayerCount`, or None for any other comparison."""
    lhs = comparison.fields.get("lhs")
    if not isinstance(lhs, dict) or tag(lhs) != "Ref":
        return None
    quantity = lhs.get("qty")
    if not isinstance(quantity, dict) or tag(quantity) != "PlayerCount":
        return None
    test = (comparison.fields.get("comparator"), comparison.fields.get("rhs"))
    if test != ("GE", {"type": "Fixed", "value": 1}):
        return None
    node = Node(quantity, "qty:PlayerCount")
    node.take("type")
    who = Node(node.take("filter"), "qty:PlayerCount.filter")
    node.finish()
    kind = who.take("type")
    if kind == "ControlsCount":
        condition = controls_more(who, build)
    elif kind == "PlayerAttribute":
        players, theirs, comparator, limit = attribute(who, build)
        who.finish()
        compared, over = EXISTS[comparator]
        if comparator == "EQ" and limit != "Amount::Fixed(0)":
            raise reject("qty:PlayerCount.comparator", "an exact number of some player")
        condition = (
            f"Condition::Compare(Amount::{over}(Players::{players}, &{theirs}),"
            f" Comparison::{compared}, {limit})"
        )
    else:
        return None
    for key in ("lhs", "comparator", "rhs"):
        comparison.take(key)
    return condition


def side(value: object, build: Build) -> str:
    """One side of a comparison: a `LifeTotal` or `HandSize` that names a player, or any
    other amount."""
    quantity = value.get("qty") if isinstance(value, dict) else None
    if (
        not isinstance(value, dict)
        or tag(value) != "Ref"
        or not isinstance(quantity, dict)
        or tag(quantity) not in ("LifeTotal", "HandSize")
        or "player" not in quantity
    ):
        return amount(value, build)
    node = Node(quantity, "qty")
    kind = node.take("type")
    player = node.take("player")
    node.finish()
    yours = "Amount::Life(Players::You)" if kind == "LifeTotal" else YOUR_HAND
    if player == YOU:
        return yours
    if player == THEM:
        return amount(value, build)
    theirs = Node(player, "qty.player")
    theirs.expect("type", "Opponent", required=True)
    over = theirs.take("aggregate")
    theirs.finish()
    if not isinstance(over, str) or over not in AGGREGATES:
        raise reject("qty.player.aggregate", f"unsupported {over!r}")
    return f"Amount::{AGGREGATES[over]}(Players::EachOpponent, &{yours})"


QUANTITIES.register("ObjectCountDistinct", distinct)
QUANTITIES.register("PlayerCount", player_count)
QUANTITIES.register("StartingLifeTotal", starting_life)
