"""When an ability may be activated, when a trigger counts, and "can't cast" for a turn.

- "Activate only once." is `.activate_only_once()`, and a mana ability's "Activate only as
  an instant." is `.as_an_instant()`. A count of activations in a turn above one has no
  vocabulary (`restriction:MaxTimesEachTurn`), nor has "only before the combat damage step".
- "Whenever [event] during your turn" (or "during each opponent's turn") is the event's
  own reader without those words, then `.triggers_while(..)`, checked as the event happens
  (CR 603.2). "If it's your turn" and "if it's not their turn" are intervening "if"s
  (CR 603.4), read as `condition:DuringPlayersTurn`. "During their turn" as part of an event
  is refused: no event-time condition is known to read the event's player.
- "[Players] can't cast [quality] spells this turn" is `Governed::CastSpells` with
  `When::Never` until end of turn. "Can't activate abilities" covers abilities of cards in
  every zone, which no rule change bans (`Governed::ActivateAbilities` reads permanents).
"""

from __future__ import annotations

import re
from dataclasses import replace

from .. import triggers
from ..build import Ability, Build
from ..node import Node, Unsupported, node_kind, tag
from ..registry import (
    CONDITIONS,
    EFFECTS,
    RESTRICTIONS,
    TRIGGER_QUALIFIERS,
    TRIGGER_WRAPPERS,
    TRIGGERS,
    Reader,
    TriggerReader,
)
from . import b7_effects_actions

MANA_HEADS = ("Ability::mana", "Ability::tap_for_mana")


def is_mana(expression: str) -> bool:
    return expression.startswith(MANA_HEADS)


def only_once(node: Node, expression: str) -> str:
    """ "Activate only once." (CR 602.5b)."""
    if is_mana(expression):
        raise Unsupported(
            "restriction: a mana ability activated once", "restriction.OnlyOnce@Mana"
        )
    return f"{expression}.activate_only_once()"


def as_instant(node: Node, expression: str) -> str:
    """A mana ability's "Activate only as an instant." (CR 605.3a)."""
    if not is_mana(expression):
        raise Unsupported(
            "restriction: not a mana ability", "restriction.AsInstant@nonmana"
        )
    return f"{expression}.as_an_instant()"


RESTRICTIONS.register("OnlyOnce", only_once)
RESTRICTIONS.register("AsInstant", as_instant)


# The player of `DuringPlayersTurn`: the `Players` expression, and the words of the
# intervening "if" that must say it.
IF_TURN: dict[str, tuple[str, re.Pattern[str]]] = {
    "Controller": ("You", re.compile(r"\bif it's your turn\b")),
    "TriggeringPlayer": (
        "ThatPlayer",
        re.compile(
            r"\bif (?:it's not (?:their|that player's) turn"
            r"|it isn't that player's turn)\b"
        ),
    ),
}
# The words of the event that say whose turns it counts in, by the condition's player.
DURING: dict[str, tuple[str, tuple[str, ...]]] = {
    "Controller": ("You", (" during your turn", " during each of your turns")),
    "Opponent": ("EachOpponent", (" during each opponent's turn",)),
}
# The events whose readers are known to take the sentence without its turn.
DURING_MODES: tuple[str, ...] = ("Drawn", "LeavesBattlefield", "SpellCast")


def turn_player(value: object) -> str:
    """The tag of the player of a `DuringPlayersTurn` node."""
    node = Node(value, "condition:DuringPlayersTurn")
    node.expect("type", "DuringPlayersTurn", required=True)
    player = Node(node.take("player"), "condition:DuringPlayersTurn.player")
    node.finish()
    kind = player.take("type")
    player.finish()
    return str(kind)


def during_turn(node: Node, build: Build) -> str:
    node.expect("type", "DuringPlayersTurn")
    player = Node(node.take("player"), "condition:DuringPlayersTurn.player")
    kind = player.take("type")
    player.finish()
    if kind not in IF_TURN or not IF_TURN[str(kind)][1].search(build.description):
        raise Unsupported(
            f"DuringPlayersTurn: no words say {kind!r}",
            node_kind("condition:DuringPlayersTurn", kind),
        )
    return f"Condition::TurnOf(Players::{IF_TURN[str(kind)][0]})"


CONDITIONS.register("DuringPlayersTurn", during_turn)


def event_turn(mode: str) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        raw = node.fields.get("description")
        text = raw if isinstance(raw, str) else ""
        head = text.split(", ")[0]
        said = [
            (players, words)
            for players, phrases in DURING.values()
            for words in phrases
            if head.endswith(words)
        ]
        if not said:
            # An intervening "if": the mode's reader reads it as a condition.
            return read_mode(node, build, mode, text)
        players, words = said[0]
        kind = turn_player(node.take("condition"))
        if kind not in DURING or DURING[kind][0] != players:
            raise Unsupported(
                "DuringPlayersTurn: the text names another player",
                node_kind("condition:DuringPlayersTurn", kind),
            )
        # "Your first spell during each opponent's turn" is your first spell each turn,
        # counted in those turns only.
        counted = tag(node.fields.get("constraint")) == "NthSpellThisTurn"
        shortened = text.replace(words, " each turn" if counted else "", 1)
        node.fields["description"] = shortened
        drafted = read_mode(node, build, mode, shortened)
        # The ability's text is the whole line.
        build.description = text
        if len(drafted) != 1 or any(
            found in drafted[0].builder for found in (".only_if(", ".triggers_while(")
        ):
            raise Unsupported(
                "DuringPlayersTurn: a second condition",
                "condition:DuringPlayersTurn.second",
            )
        after = f".triggers_while(&Condition::TurnOf(Players::{players}))"
        return [replace(drafted[0], builder=f"{drafted[0].builder}{after}")]

    return read


def read_mode(node: Node, build: Build, mode: str, text: str) -> list[Ability]:
    """What `triggers.read` does for a mode with no qualifier."""
    outer = build.trigger_mode, build.trigger_card
    build.trigger_mode, build.trigger_card = mode, node.fields.get("valid_card")
    build.description = text
    try:
        reader = TRIGGERS.reader(mode)
        for around in TRIGGER_WRAPPERS:
            reader = around(reader)
        return triggers.read_trigger(node, build, reader, mode)
    finally:
        build.trigger_mode, build.trigger_card = outer
        build.trigger_once = False


for _mode in DURING_MODES:
    TRIGGER_QUALIFIERS.register(f"{_mode}+DuringPlayersTurn", event_turn(_mode))


SPELLS: re.Pattern[str] = re.compile(
    r"(?P<who>[Yy]our opponents|[Pp]layers|[Tt]arget player|[Ii]ts controller"
    r"|[Dd]efending player) can't cast (?P<what>(?:[\w]+ )*?)spells\b"
)
# The words for each spell filter, the `Filter` and Phase's `spell_filter`.
QUALITIES: dict[str, tuple[str, object]] = {
    "": ("Filter::Any", None),
    "creature ": (
        "creature()",
        {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [],
        },
    ),
    "noncreature ": (
        "Filter::Not(&Filter::Types(Types::CREATURE))",
        {
            "type": "Typed",
            "type_filters": [{"Non": "Creature"}],
            "controller": None,
            "properties": [],
        },
    ),
}
previous_restriction: Reader = b7_effects_actions.restriction


def banned_players(value: object, build: Build) -> tuple[str, str]:
    """The `Players` expression of `affected_players`, and the words that must name it."""
    node = Node(value, "restriction.affected_players")
    kind = node.take("type")
    if kind == "OpponentsOfSourceController":
        found = "Players::EachOpponent", "your opponents"
    elif kind == "AllPlayers":
        found = "Players::EachPlayer", "players"
    elif kind == "TargetedPlayer" and not build.targets:
        build.add_target("TargetSpec::player()")
        found = "target_player()", "target player"
    elif (
        kind == "ParentObjectTarget"
        and node.take("data") == {"possession": "Controller"}
        and len(build.targets) == 1
    ):
        found = "Players::ControllerOf(target())", "its controller"
    elif kind == "DefendingPlayer" and build.trigger_mode == "Attacks":
        found = "Players::DefendingPlayer", "defending player"
    else:
        raise Unsupported(
            f"restriction: unsupported players {kind!r}",
            node_kind("restriction.affected_players", kind),
        )
    node.finish()
    return found


def prohibit(node: Node, build: Build) -> str:
    rule = Node(node.fields.get("restriction"), "restriction")
    if rule.fields.get("type") != "ProhibitActivity":
        return previous_restriction(node, build)
    node.take("restriction")
    rule.take("type")
    rule.expect("source", 0, required=True)
    rule.expect("expiry", {"type": "EndOfTurn"}, required=True)
    activity = Node(rule.take("activity"), "restriction.activity")
    kind = activity.take("type")
    if kind != "CastSpells":
        raise Unsupported(
            f"restriction: unsupported activity {kind!r}",
            node_kind("restriction.activity", kind),
        )
    spell_filter = activity.take("spell_filter")
    activity.finish()
    text = b7_effects_actions.description(build)
    said = SPELLS.search(text)
    quality = QUALITIES.get(said["what"]) if said else None
    if said is None or quality is None or quality[1] != spell_filter:
        raise Unsupported(
            "restriction: the words and the spells differ",
            "restriction.activity.spell_filter",
        )
    if "this turn" not in text and "Until end of turn" not in text:
        raise Unsupported(
            "restriction: no words say how long", "restriction.activity.duration"
        )
    players, words = banned_players(rule.take("affected_players"), build)
    rule.finish()
    if said["who"].lower() != words:
        raise Unsupported(
            "restriction: the words and the players differ",
            "restriction.affected_players@wording",
        )
    if (
        node.take("scope") is not None
        or build.scope.duration not in (None, "UntilEndOfTurn")
        or build.scope.all_players
    ):
        raise Unsupported("restriction: a scope", "AddRestriction.scope")
    return (
        f"change_rule(&RuleChange {{ players: {players}, what: "
        f"Governed::CastSpells({quality[0]}), when: When::Never }}, Duration::EndOfTurn)"
    )


EFFECTS.readers["AddRestriction"] = prohibit
