"""Counts of opponents and of players' counters.

- `PlayerCount` of every opponent: "the number of opponents you have", an
  `Amount::PlayersWho` with a condition that always holds. A player who has left the game
  is not an opponent, so the count falls.
- `PlayerCount` of the players who lost life this turn: `Amount::PlayersWho` of
  `Condition::LostLifeThisTurn`.
- `PlayerCounter`: "experience counters you have" and "poison counters your opponents
  have", `Amount::PlayerCounters`.
- A replacement's `UnlessMultipleOpponents`: "enters tapped unless you have two or more
  opponents".

"Opponents you attacked this turn" stays refused: `Amount::PlayersAttacked` counts one
combat, not the turn.
"""

from __future__ import annotations

import re
from typing import cast

from ... import render_diff
from ..build import Ability, Build
from ..node import Json, Node, Unsupported, tag
from ..registry import QUANTITIES, REPLACEMENTS, Reader
from . import b13_later
from .b13_events import counter_kind
from .b14_replcond import condition_type, said, tapped_self

# Imported for their registrations, whose readers this module wraps.
from . import b13_amounts as _players  # noqa: F401

OPPONENTS = "Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]))"
# "For each opponent who ..." counts fewer players, and "for each opponent, ... that
# player" gives each opponent something of their own, which a plain count loses.
EVERY_OPPONENT: re.Pattern[str] = re.compile(
    r"\bnumber of opponents you have\b|\bfor each opponent\b(?! (?:who|you|of)\b)",
    re.IGNORECASE,
)
ONE_EACH: re.Pattern[str] = re.compile(r"\bthat (?:player|opponent)\b", re.IGNORECASE)
LOST_LIFE: dict[str, tuple[str, str]] = {
    "Opponent": (
        "EachOpponent",
        r"\bfor each opponent who (?:has )?lost life this turn\b",
    ),
    "All": ("EachPlayer", r"\bfor each player who (?:has )?lost life this turn\b"),
}
PLAYER_COUNTERS: dict[str, str] = {
    "Experience": "experience",
    "Poison": "poison",
    "Rad": "rad",
}
# Phase's scope of a counter count, the players and the words that name them.
HOLDERS: dict[str, tuple[str, str]] = {
    "Controller": ("You", r"you have"),
    "Opponents": ("EachOpponent", r"your opponents have"),
}
THEM: Json = {"type": "ScopedPlayer"}


def words(build: Build) -> str:
    """The text being read. A later link of a chain has no text of its own, so it reads
    its ability's, which `b13_later` noted. That note outlives its ability, so the text of
    the node at hand comes first."""
    text = build.description or str(build.noted.get(b13_later.TEXT, ""))
    return render_diff.strip_reminder_text(text, render_diff.Context(()))


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def every_opponent(node: Node, build: Build) -> str:
    kind = "qty:PlayerCount.filter:Opponent"
    who = Node(node.take("filter"), "qty:PlayerCount.filter")
    who.expect("type", "Opponent", required=True)
    who.finish()
    text = words(build)
    if not EVERY_OPPONENT.search(text) or ONE_EACH.search(text):
        raise reject(f"{kind}@wording", "not a plain count of your opponents")
    return OPPONENTS


def lost_life(node: Node, build: Build, relation: str) -> str:
    kind = "qty:PlayerCount.attr:LifeLost"
    players, wording = LOST_LIFE[relation]
    who = Node(node.take("filter"), "qty:PlayerCount.filter")
    who.expect("type", "PlayerAttribute", required=True)
    who.expect("relation", {"type": relation}, required=True)
    who.expect("attr", {"type": "LifeLost", "player": THEM}, required=True)
    who.expect("comparator", "GE", required=True)
    who.expect("value", {"type": "Fixed", "value": 1}, required=True)
    who.finish()
    if not re.search(wording, words(build), re.IGNORECASE):
        raise reject(f"{kind}@wording", "the text differs")
    return (
        f"Amount::PlayersWho(Players::{players}, "
        "&Condition::LostLifeThisTurn(Players::You))"
    )


def relation_of_lost_life(value: object) -> str | None:
    """The relation of a count of players by the life they lost, or None."""
    if not isinstance(value, dict) or tag(cast(Json, value)) != "PlayerAttribute":
        return None
    attr, relation = cast(Json, value).get("attr"), cast(Json, value).get("relation")
    if not isinstance(attr, dict) or tag(cast(Json, attr)) != "LifeLost":
        return None
    kind = cast(Json, relation).get("type") if isinstance(relation, dict) else None
    return kind if isinstance(kind, str) and kind in LOST_LIFE else None


def player_count(previous: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        value = node.fields.get("filter")
        if value == {"type": "Opponent"}:
            return every_opponent(node, build)
        relation = relation_of_lost_life(value)
        if relation is not None:
            return lost_life(node, build, relation)
        return previous(node, build)

    return read


def player_counters(node: Node, build: Build) -> str:
    """`qty:PlayerCounter`: the counters of one kind that you or your opponents have."""
    kind = node.take("kind")
    if not isinstance(kind, str) or kind not in PLAYER_COUNTERS:
        raise reject("qty:PlayerCounter.kind", f"unsupported {kind!r}")
    scope = node.take("scope")
    if not isinstance(scope, str) or scope not in HOLDERS:
        raise reject("qty:PlayerCounter.scope", f"unsupported {scope!r}")
    players, holder = HOLDERS[scope]
    name = PLAYER_COUNTERS[kind]
    wording = rf"\b{name} counters? {holder}\b"
    if not re.search(wording, words(build), re.IGNORECASE):
        raise reject("qty:PlayerCounter@wording", "the text differs")
    _, variant = counter_kind(name)
    return f"Amount::PlayerCounters(Players::{players}, CounterKind::{variant})"


def unless_opponents(node: Node, build: Build) -> Ability:
    """ "This land enters tapped unless you have two or more opponents"."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    node.expect("condition", {"type": "UnlessMultipleOpponents"}, required=True)
    tapped_self(node)
    if not text.endswith(" enters tapped unless you have two or more opponents."):
        raise reject("replacement.description", "not 'two or more opponents'")
    build.description = ""
    condition = (
        f"Condition::Compare({OPPONENTS}, Comparison::LessThan, Amount::Fixed(2))"
    )
    return Ability(
        f"Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&{condition})"
    )


def moved(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        if condition_type(node) == "UnlessMultipleOpponents":
            return unless_opponents(node, build)
        return previous(node, build)  # type: ignore[operator]

    return read


QUANTITIES.readers["PlayerCount"] = player_count(QUANTITIES.reader("PlayerCount"))
QUANTITIES.register("PlayerCounter", player_counters)
REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]
