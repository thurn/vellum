"""Counts of what happened this turn: spells cast, attacks, and permanents that entered or left.

Each is `Amount::Tally(<players>, Tally::<kind>, Span::ThisTurn)`. Phase's nodes say less
than the Oracle text does, so each reader also asks the ability's wording
(`build.description`) and refuses any other:

- `AttackedThisTurn`: "you attacked this turn" (`Tally::AttackersDeclared`).
- `SpellsCast` with no `filter`: "you've cast [two or more] spells this turn"
  (`Tally::SpellsCast`). A filtered count is no tally; only "you've cast a [noncreature]
  spell this turn" and its negation are said, as `Condition::CastSpellThisTurn`
  (`cast_of_kind`, which the comparison reader asks first).
- `ZoneChangeCountThisTurn`: "a permanent left the battlefield under your control"
  (`PermanentsLeft`), "creatures that died [under your control]" (`CreaturesDied`) and
  "cards left your graveyard" (`CardsLeftGraveyard`). `b15_zone_tallies` reads every other,
  such as "put into your graveyard", which names the owner.
- `BattlefieldEntriesThisTurn`: "entered the battlefield under your control"
  (`CreaturesEntered`, `ArtifactsEntered`, `LandsEntered`, or `EnteredMatching` of another
  filter). "Another [creature]" is refused: no tally leaves out the ability's own source.
"""

from __future__ import annotations

import re

from ..amounts import object_filter
from ..build import Build
from ..node import Node, Unsupported, items, tag
from ..registry import QUANTITIES
from ..targets import ANOTHER
from . import b14_turncounts, b15_zone_tallies

ATTACKED: re.Pattern[str] = re.compile(
    r"\byou (?:attacked|didn't attack with a creature|haven't attacked) this turn\b",
    re.IGNORECASE,
)
SPELLS_CAST: re.Pattern[str] = re.compile(
    r"\bspells? you've cast this turn\b"
    r"|\byou've cast (?:another spell|(?:two|three|four) or more spells) this turn\b"
    r"|\byou (?:didn't|haven't) cast a spell this turn\b",
    re.IGNORECASE,
)
# A filtered "you've cast a ... spell this turn". "Another" and "from your hand" are not
# said by `CastSpellThisTurn`.
CAST_OF_KIND: re.Pattern[str] = re.compile(
    r"\byou(?:'ve| have|'ve not|) cast an? (?:[\w-]+ (?:or [\w-]+ )?)?spell this turn\b",
    re.IGNORECASE,
)
LEFT: re.Pattern[str] = re.compile(
    r"\ba permanent left the battlefield under your control this turn\b", re.IGNORECASE
)
DIED_YOURS: re.Pattern[str] = re.compile(
    r"\bdied under your control this turn\b", re.IGNORECASE
)
DIED: re.Pattern[str] = re.compile(
    r"\b(?:creatures? that died|a creature died) this turn\b", re.IGNORECASE
)
LEFT_GRAVEYARD: re.Pattern[str] = re.compile(
    r"\bcards? (?:have )?left your graveyard this turn\b", re.IGNORECASE
)
ENTERED: re.Pattern[str] = re.compile(
    r"\benter(?:ed)? the battlefield under your control this turn\b", re.IGNORECASE
)
ENTERED_THEIRS: re.Pattern[str] = re.compile(
    r"\bentered the battlefield under an opponent's control this turn\b",
    re.IGNORECASE,
)
# The card types whose entries are tallied under a kind of their own.
ENTRY_KINDS: dict[str, str] = {
    "Creature": "CreaturesEntered",
    "Artifact": "ArtifactsEntered",
    "Land": "LandsEntered",
}
CONTROLLER: dict[str, str] = {"type": "Controller"}
# The filter of a `ZoneChangeCountThisTurn`, as (type filters, controller, properties).
ANY_CREATURE: tuple[object, ...] = (["Creature"], None, [])
YOUR_CREATURE: tuple[object, ...] = (["Creature"], "You", [])
YOUR_PERMANENT: tuple[object, ...] = (["Permanent"], "You", [])
YOUR_CARD: tuple[object, ...] = (
    [],
    None,
    [{"type": "Owned", "controller": "You"}, {"type": "NonToken"}],
)


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def this_turn(players: str, kind: str) -> str:
    return f"Amount::Tally(Players::{players}, Tally::{kind}, Span::ThisTurn)"


def worded(pattern: re.Pattern[str], build: Build, kind: str) -> None:
    if not pattern.search(build.description):
        raise reject(f"qty:{kind}@description", "unexpected wording")


def attacked(node: Node, build: Build) -> str:
    if node.take("scope") != "Controller":
        raise reject("qty:AttackedThisTurn.scope", "expected you")
    worded(ATTACKED, build, "AttackedThisTurn")
    return this_turn("You", "AttackersDeclared")


def spells_cast(node: Node, build: Build) -> str:
    other = b14_turncounts.spells_cast(node, build)
    if other is not None:
        return other
    if node.take("scope") != "Controller":
        raise reject("qty:SpellsCast.scope", "expected you")
    if node.take("filter") is not None:
        raise reject("qty:SpellsCast.filter", "no tally counts one kind of spell")
    worded(SPELLS_CAST, build, "SpellsCast")
    return this_turn("You", "SpellsCast")


def typed_parts(node: Node, key: str, kind: str) -> tuple[object, ...]:
    """A `Typed` filter's type filters, controller and properties."""
    typed = Node(node.take(key), f"qty:{kind}.filter")
    typed.expect("type", "Typed", required=True)
    parts = (
        typed.take("type_filters"),
        typed.take("controller"),
        typed.take("properties"),
    )
    typed.finish()
    return parts


def zone_change(node: Node, build: Build) -> str:
    kind = "ZoneChangeCountThisTurn"
    origin, destination = node.take("from"), node.take("to")
    value = node.fields.get("filter")
    if not isinstance(value, dict) or tag(value) != "Typed":
        node.take("filter")
        return b15_zone_tallies.zone_change(origin, destination, value, build)
    parts = typed_parts(node, "filter", kind)
    moved = (origin, destination)
    worded_otherwise = b14_turncounts.zone_change(moved, parts, build)
    if worded_otherwise is not None:
        return worded_otherwise
    if moved == ("Battlefield", None) and parts == YOUR_PERMANENT:
        worded(LEFT, build, kind)
        return this_turn("You", "PermanentsLeft")
    if (
        moved == ("Battlefield", "Graveyard")
        and parts == YOUR_CREATURE
        and DIED_YOURS.search(build.description)
    ):
        return this_turn("You", "CreaturesDied")
    if moved == ("Battlefield", "Graveyard") and parts == ANY_CREATURE:
        worded(DIED, build, kind)
        return this_turn("EachPlayer", "CreaturesDied")
    if moved == ("Graveyard", None) and parts == YOUR_CARD:
        worded(LEFT_GRAVEYARD, build, kind)
        return this_turn("You", "CardsLeftGraveyard")
    return b15_zone_tallies.zone_change(origin, destination, value, build)


def entry_kind(value: object, build: Build) -> str:
    """The `Tally` of the entries a `Typed` filter, or an `Or` of them, names."""
    kind = "qty:BattlefieldEntriesThisTurn.filter"
    branches = [value]
    if isinstance(value, dict) and tag(value) == "Or":
        branches = items(Node(value, kind).fields.get("filters") or [])
    for branch in branches:
        fields = Node(branch, kind).fields
        if fields.get("controller") is not None:
            raise reject(f"{kind}.controller", "the player already names one")
        if ANOTHER in items(fields.get("properties") or []):
            raise reject(f"{kind}.Another", "no tally leaves out the source")
    if len(branches) == 1:
        fields = Node(value, kind).fields
        types = fields.get("type_filters")
        if fields.get("properties") == [] and isinstance(types, list):
            if len(types) == 1 and isinstance(types[0], str):
                if types[0] in ENTRY_KINDS:
                    return ENTRY_KINDS[types[0]]
    return f"EnteredMatching(&{object_filter(value, build, [])})"


def entries(node: Node, build: Build) -> str:
    kind = "BattlefieldEntriesThisTurn"
    player = node.take("player")
    counted = entry_kind(node.take("filter"), build)
    if player == CONTROLLER:
        worded(ENTERED, build, kind)
        return this_turn("You", counted)
    if player == {"type": "Opponent", "aggregate": "Max"}:
        worded(ENTERED_THEIRS, build, kind)
        most = this_turn("You", counted)
        return f"Amount::Most(Players::EachOpponent, &{most})"
    raise reject(f"qty:{kind}.player", "expected you or an opponent")


def cast_of_kind(comparison: Node, build: Build) -> str | None:
    """The condition of a `QuantityComparison` that asks whether you cast a spell of some
    kind this turn, or None for any other comparison."""
    lhs = comparison.fields.get("lhs")
    if not isinstance(lhs, dict) or tag(lhs) != "Ref":
        return None
    quantity = lhs.get("qty")
    if not isinstance(quantity, dict) or tag(quantity) != "SpellsCast":
        return None
    if quantity.get("filter") is None:
        return None
    test = (comparison.fields.get("comparator"), comparison.fields.get("rhs"))
    if test == ("GE", {"type": "Fixed", "value": 1}):
        negated = False
    elif test == ("EQ", {"type": "Fixed", "value": 0}):
        negated = True
    else:
        return None
    node = Node(quantity, "qty:SpellsCast")
    node.take("type")
    if node.take("scope") != "Controller":
        raise reject("qty:SpellsCast.scope", "expected you")
    value = node.take("filter")
    node.finish()
    others: list[bool] = []
    spell = object_filter(value, build, others)
    if any(others) or "Filter::InZone" in spell:
        raise reject("qty:SpellsCast.filter", "another spell, or one from a zone")
    worded(CAST_OF_KIND, build, "SpellsCast")
    for key in ("lhs", "comparator", "rhs"):
        comparison.take(key)
    condition = f"Condition::CastSpellThisTurn(Players::You, &{spell})"
    return f"Condition::Not(&{condition})" if negated else condition


QUANTITIES.register("AttackedThisTurn", attacked)
QUANTITIES.register("SpellsCast", spells_cast)
QUANTITIES.register("ZoneChangeCountThisTurn", zone_change)
QUANTITIES.register("BattlefieldEntriesThisTurn", entries)
