"""Turn tallies: how much of something happened this turn or last turn, for some players.

Vellum says each as `Amount::Tally(<players>, Tally::<kind>, Span::<span>)`, summed over the
players. Phase's tally quantities carry no player, so each reader takes the player from the
ability's Oracle text (`build.description`) with a whitelist of exact phrasings and rejects
any other wording with `qty:<Tag>`:

- `LifeGainedThisTurn`: "you gained", "you've gained" or "life you gained":
  `Tally(You, LifeGained, ThisTurn)`.
- `SpellsCastLastTurn`: "no spells were cast last turn" is the sum over every player,
  `Tally(EachPlayer, SpellsCast, LastTurn)`; "a player cast two or more spells last turn" is
  the most any one player cast, `Most(EachPlayer, &Tally(You, SpellsCast, LastTurn))`.
- `CreaturesDiedThisTurn`: "a creature died this turn": `Tally(EachPlayer, CreaturesDied,
  ThisTurn)`. "A creature you controlled died" and "died under your control" are rejected:
  Phase drops the controller (Bontu the Glorified).
- `DescendedThisTurn`: "you descended": `Tally(You, Descended, ThisTurn)`.
- `CrimesCommittedThisTurn`: "you've committed a crime": `Tally(You, Crimes, ThisTurn)`.
- `LifeLostThisTurn`: "you've lost life" or "life you've lost": `Tally(You, LifeLost,
  ThisTurn)`; `OpponentLifeLostThisTurn`: "an opponent lost life": `Tally(EachOpponent,
  LifeLost, ThisTurn)`.
- `PermanentsLeftBattlefieldThisTurn`: "left the battlefield under your control":
  `Tally(You, PermanentsLeft, ThisTurn)`.
- `SpellsCastThisTurn` with no `filter`: "you've cast this turn": `Tally(You, SpellsCast,
  ThisTurn)`. A filtered count is not a tally and is rejected.

The comparison around a quantity, Phase's `QuantityComparison`, had no reader, so this module
adds the general one: `Condition::Compare(<lhs>, Comparison::<comparator>, <rhs>)` with each
side read by its own quantity reader. It reads the condition of an ability (`CONDITIONS`) and
a trigger's intervening "if" (`GATES`, as `.only_if(&...)`). The conditions
`CreatureDiedThisTurn` ("a creature died this turn") and `YouAttackedThisTurn` ("you attacked
this turn") are the tally compared with 1.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported
from ..registry import CONDITIONS, GATES, QUANTITIES, Modifier, Reader
from . import b13_amounts, b13_kicked, b13_tallies, b14_turncounts

# Phase's comparators, as `Comparison` variants.
COMPARATORS: dict[str, str] = {
    "GE": "AtLeast",
    "GT": "MoreThan",
    "EQ": "Equal",
    "LE": "AtMost",
    "LT": "LessThan",
}


def tally(players: str, kind: str, span: str) -> str:
    """The `Amount::Tally` expression."""
    return f"Amount::Tally(Players::{players}, Tally::{kind}, Span::{span})"


def at_least_one(players: str, kind: str) -> str:
    """ "[Players] [did it] this turn": the tally compared with 1."""
    return (
        f"Condition::Compare({tally(players, kind, 'ThisTurn')}, Comparison::AtLeast,"
        " Amount::Fixed(1))"
    )


def worded(tag: str, build: Build, phrasings: tuple[str, ...]) -> None:
    """Rejects the quantity unless the description says one of `phrasings`."""
    if not any(words in build.description for words in phrasings):
        raise Unsupported(
            f"qty: {tag} with unexpected wording {build.description!r}", f"qty:{tag}"
        )


def life_gained(node: Node, build: Build) -> str:
    worded(
        "LifeGainedThisTurn", build, ("you gained", "you've gained", "life you gained")
    )
    return tally("You", "LifeGained", "ThisTurn")


def spells_cast_last_turn(node: Node, build: Build) -> str:
    if "no spells were cast last turn" in build.description:
        return tally("EachPlayer", "SpellsCast", "LastTurn")
    if "a player cast two or more spells last turn" in build.description:
        return f"Amount::Most(Players::EachPlayer, &{tally('You', 'SpellsCast', 'LastTurn')})"
    raise Unsupported(
        f"qty: SpellsCastLastTurn with unexpected wording {build.description!r}",
        "qty:SpellsCastLastTurn",
    )


def creatures_died(node: Node, build: Build) -> str:
    """ "A creature died this turn", every player's creatures. Phase drops "you controlled"
    and "under your control", so those are rejected."""
    if (
        "you controlled" in build.description
        or "under your control" in build.description
    ):
        raise Unsupported(
            "qty: CreaturesDiedThisTurn of one controller", "qty:CreaturesDiedThisTurn"
        )
    if not b14_turncounts.DIED_WORDINGS.search(build.description):
        raise Unsupported(
            "qty: CreaturesDiedThisTurn with unexpected wording",
            "qty:CreaturesDiedThisTurn",
        )
    return tally("EachPlayer", "CreaturesDied", "ThisTurn")


def descended(node: Node, build: Build) -> str:
    worded("DescendedThisTurn", build, ("you descended",))
    return tally("You", "Descended", "ThisTurn")


def crimes(node: Node, build: Build) -> str:
    worded("CrimesCommittedThisTurn", build, ("you've committed a crime",))
    return tally("You", "Crimes", "ThisTurn")


def life_lost(node: Node, build: Build) -> str:
    worded("LifeLostThisTurn", build, ("you've lost life", "life you've lost"))
    return tally("You", "LifeLost", "ThisTurn")


def opponent_life_lost(node: Node, build: Build) -> str:
    worded("OpponentLifeLostThisTurn", build, ("an opponent lost life",))
    return tally("EachOpponent", "LifeLost", "ThisTurn")


def permanents_left(node: Node, build: Build) -> str:
    worded(
        "PermanentsLeftBattlefieldThisTurn",
        build,
        ("left the battlefield under your control",),
    )
    return tally("You", "PermanentsLeft", "ThisTurn")


def spells_cast_this_turn(node: Node, build: Build) -> str:
    """ "The spells you've cast this turn" with no filter: a filtered count is not a tally."""
    if node.take("filter") is not None:
        raise Unsupported(
            "qty: SpellsCastThisTurn of a kind of spell", "qty:SpellsCastThisTurn"
        )
    worded("SpellsCastThisTurn", build, ("you've cast this turn",))
    return tally("You", "SpellsCast", "ThisTurn")


ONE_OPPONENT_HOLDS: re.Pattern[str] = re.compile(
    r"\ban opponent controls (?:\w+ or more|at least|no |\w+ or fewer)", re.IGNORECASE
)


def compared(node: Node, build: Build) -> str:
    """`QuantityComparison`: one amount held against another."""
    colored = b13_kicked.colored_threshold(node, build)
    if colored is not None:
        return colored
    cast = b13_tallies.cast_of_kind(node, build)
    if cast is not None:
        return cast
    exists = b13_amounts.player_exists(node, build)
    if exists is not None:
        return exists
    comparator = node.take("comparator")
    if not isinstance(comparator, str) or comparator not in COMPARATORS:
        raise Unsupported(
            f"condition.comparator: unsupported value {comparator!r}",
            "condition.comparator",
        )
    lhs = b13_amounts.side(node.take("lhs"), build)
    rhs = b13_amounts.side(node.take("rhs"), build)
    # "An opponent controls four or more lands" asks it of one opponent, and a count of
    # every opponent's lands adds them up.
    if lhs.startswith("Amount::Count(") and "Players::EachOpponent" in lhs:
        if ONE_OPPONENT_HOLDS.search(build.description):
            raise Unsupported(
                "QuantityComparison: what one opponent controls",
                "condition.lhs:an_opponent_controls",
            )
    return f"Condition::Compare({lhs}, Comparison::{COMPARATORS[comparator]}, {rhs})"


def creature_died(node: Node, build: Build) -> str:
    """`CreatureDiedThisTurn`: "a creature died this turn", of every player's creatures."""
    creatures_died(node, build)
    return at_least_one("EachPlayer", "CreaturesDied")


def you_attacked(node: Node, build: Build) -> str:  # noqa: ARG001
    """`YouAttackedThisTurn`: "you attacked this turn"."""
    return at_least_one("You", "AttackersDeclared")


def gate(read: Reader) -> Modifier:
    """A condition reader as an intervening "if" of a trigger: `.only_if(&<condition>)`."""

    def only_if(node: Node, build: Build, expression: str) -> str:
        node.take("type")
        condition = read(node, build)
        node.finish()
        return f"{expression}.only_if(&{condition})"

    return only_if


QUANTITIES.register("LifeGainedThisTurn", life_gained)
QUANTITIES.register("SpellsCastLastTurn", spells_cast_last_turn)
QUANTITIES.register("CreaturesDiedThisTurn", creatures_died)
QUANTITIES.register("DescendedThisTurn", descended)
QUANTITIES.register("CrimesCommittedThisTurn", crimes)
QUANTITIES.register("LifeLostThisTurn", life_lost)
QUANTITIES.register("OpponentLifeLostThisTurn", opponent_life_lost)
QUANTITIES.register("PermanentsLeftBattlefieldThisTurn", permanents_left)
QUANTITIES.register("SpellsCastThisTurn", spells_cast_this_turn)
for _tag, _reader in (
    ("QuantityComparison", compared),
    ("CreatureDiedThisTurn", creature_died),
    ("YouAttackedThisTurn", you_attacked),
):
    CONDITIONS.register(_tag, _reader)
    GATES.register(_tag, gate(_reader))
