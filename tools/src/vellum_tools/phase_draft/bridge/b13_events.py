"""The discard, becomes-target, counters-put and exploit triggers.

- `Discarded` is `Trigger::discards(whose)`: "you discard a card", "an opponent discards a
  card" or "a player discards a card", once for each card. A filtered card ("a creature
  card") is rejected: the renderer says "a card" for every subject. "When a spell or ability
  an opponent controls causes you to discard this card" and "when you discard this card"
  have no vocabulary.
- `BecomesTarget` of the permanent with the ability: "of a spell or ability", with or
  without "for the first time each turn". `b4_trigger_limits` calls `targeted_self`.
- `CounterAdded` with a counter's name is `Trigger::counters_put`: "one or more +1/+1
  counters are put on", "a -1/-1 counter is put on", or "you put one or more ... on".
  `b7_triggers_counters` calls `counters_put`. A threshold ("when the third plan counter is
  put on") has no vocabulary, and nor does "on one or more other Heroes".
- `Exploited` is `TriggerEvent::Exploits`, whose subject is the creature that exploits. The
  event cannot say which creature was exploited, so only "exploits a creature" is read.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Json, Node, Unsupported
from ..registry import TRIGGERS
from ..trigger_events import expect_plain, finish, subject
from .b4_trigger_limits import FIRST_TIME_HEADS

SELF: Json = {"type": "SelfRef"}
CONTROLLER: Json = {"type": "Controller"}
# Phase's `valid_target` on a trigger whose words name no player: an effect's "target
# opponent" leaves it there.
ANY_PLAYER: Json = {"type": "Player"}
BATTLEFIELD: list[str] = ["Battlefield"]
ANY_CARD: Json = {
    "type": "Typed",
    "type_filters": ["Card"],
    "controller": None,
    "properties": [],
}
CREATURE: Json = {
    "type": "Typed",
    "type_filters": ["Creature"],
    "controller": None,
    "properties": [],
}

# Phase's player of a discard: the `Players` expression and the words.
DISCARDERS: tuple[tuple[object, str, str], ...] = (
    (CONTROLLER, "Players::You", "you discard"),
    (
        {
            "type": "Typed",
            "type_filters": [],
            "controller": "Opponent",
            "properties": [],
        },
        "each_opponent()",
        "an opponent discards",
    ),
    (None, "Players::EachPlayer", "a player discards"),
)

TARGETED = "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)"
TARGETED_CONDITION = r"Whenever [^,]+ becomes the target of a spell or ability"
TARGETED_WORDING: re.Pattern[str] = re.compile(
    r"(?:Whenever|When) [^,]+? becomes the target of a spell or ability"
    r"(?: for the first time each turn)?, "
)
# The first-time constraint's reader adds `.first_time_each_turn()` to this head.
FIRST_TIME_HEADS[TARGETED] = re.compile(TARGETED_CONDITION)

# Phase's counter names, and the `CounterKind` of each printed with a sign.
SIGNED: dict[str, tuple[str, str]] = {
    "P1P1": ("+1/+1", "PlusOne"),
    "M1M1": ("-1/-1", "MinusOne"),
}
PLACED: re.Pattern[str] = re.compile(
    r"(?:Whenever|When) (?:(?P<many>one or more (?P<plural>\S+) counters are)"
    r"|an? (?P<single>\S+) counter is) put on (?P<subject>[^,]+), "
)
YOU_PUT: re.Pattern[str] = re.compile(
    r"(?:Whenever|When) you put (?P<many>one or more (?P<plural>\S+) counters"
    r"|an? (?P<single>\S+) counter) on (?P<subject>[^,]+), "
)
QUALIFIER: re.Pattern[str] = re.compile(
    r"\b(?:and|or|if|while|during|for the first time|one or more)\b"
)
EXPLOITS: re.Pattern[str] = re.compile(
    r"(?:Whenever|When) (?P<who>[^,]+?) exploits a creature, "
)


def refuse(kind: str, why: str) -> Unsupported:
    return Unsupported(f"trigger.{kind}: {why}", kind)


def discarded(node: Node, build: Build) -> list[Ability]:
    """ "Whenever [player] discards a card": each card discarded."""
    card = node.take("valid_card")
    if card != ANY_CARD:
        raise refuse(
            "trigger:Discarded.valid_card:"
            + ("SelfRef" if card == SELF else "filtered"),
            "a discarded card the event cannot say",
        )
    player = node.take("valid_target")
    said = [(whose, words) for value, whose, words in DISCARDERS if value == player]
    if not said:
        raise refuse("trigger:Discarded.valid_target", f"the player {player!r}")
    ((whose, words),) = said
    if not re.match(rf"Whenever {words} a card, ", build.description):
        raise refuse("trigger:Discarded.wording", "wording the event does not say")
    node.expect("batched", False)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("origin", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    node.expect("trigger_zones", BATTLEFIELD)
    return finish(node, build, f"Ability::triggered(&Trigger::discards({whose}))")


def targeted_self(node: Node, build: Build) -> list[Ability]:
    """ "Whenever this creature becomes the target of a spell or ability"."""
    if not TARGETED_WORDING.match(build.description):
        raise refuse("trigger:BecomesTarget.wording", "unsupported wording")
    node.expect("valid_card", SELF, required=True)
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    return finish(node, build, TARGETED)


def is_named_counter(counter_filter: object) -> bool:
    """Whether a `counter_filter` names a counter other than a Saga's lore counters."""
    return (
        isinstance(counter_filter, dict)
        and counter_filter.get("counter_type") != "lore"
    )


def validate_counters(node: Node) -> None:
    """Phase can omit the intervening "if" of a counter trigger."""
    text = str(node.fields.get("description"))
    found = PLACED.match(text) or YOU_PUT.match(text)
    if (
        found
        and text[found.end() :].startswith("if ")
        and node.fields.get("condition") is None
    ):
        raise refuse(
            "triggers:CounterAdded.description", "the intervening if is missing"
        )


def counter_kind(name: str) -> tuple[str, str]:
    """The printed name of Phase's counter and its `CounterKind` variant."""
    if name in SIGNED:
        return SIGNED[name]
    # Imported here: the bridge modules import in name order.
    from .b7_triggers_counters import counter_names

    if name not in counter_names():
        raise refuse("triggers:CounterAdded.counter_filter.counter_type", name)
    return name, name[0].upper() + name[1:]


def counters_put(node: Node, build: Build, counter_filter: object) -> list[Ability]:
    """ "Whenever one or more [kind] counters are put on [subject]"."""
    counter = Node(counter_filter, "triggers:CounterAdded.counter_filter")
    name = counter.take("counter_type")
    counter.finish()
    printed, variant = counter_kind(str(name))
    yours = YOU_PUT.match(build.description)
    found = yours or PLACED.match(build.description)
    if found is None or QUALIFIER.search(found["subject"]):
        raise refuse("triggers:CounterAdded.wording", "unsupported wording")
    if (found["plural"] or found["single"]) != printed:
        raise refuse("triggers:CounterAdded.wording", "another counter's name")
    batched = found["many"] is not None
    node.expect("batched", False)
    player = node.take("valid_target")
    if player != (CONTROLLER if yours else None) and (yours or player != ANY_PLAYER):
        raise refuse("triggers:CounterAdded.valid_target", f"the player {player!r}")
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("origin", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    node.expect("trigger_zones", BATTLEFIELD)
    who = subject(node.take("valid_card"), build)
    trigger = f"Trigger::counters_put(Some(CounterKind::{variant}), {who})"
    if batched:
        trigger += ".batched()"
    if yours:
        trigger += ".whose(Players::You)"
    return finish(node, build, f"Ability::triggered(&const {{ {trigger} }})")


def exploited(node: Node, build: Build) -> list[Ability]:
    """ "When [subject] exploits a creature"."""
    if node.take("valid_card") != CREATURE:
        raise refuse("trigger:Exploited.valid_card", "a restricted exploited creature")
    found = EXPLOITS.match(build.description)
    if found is None:
        raise refuse("trigger:Exploited.wording", "unsupported wording")
    source = node.take("valid_source")
    if source == SELF:
        who = "vellum_card::Subject::This"
    elif found["who"] == "a creature you control" and source == {
        **CREATURE,
        "controller": "You",
    }:
        who = subject(source, build)
    else:
        raise refuse("trigger:Exploited.valid_source", f"the source {source!r}")
    player = node.take("valid_target")
    if player not in (None, ANY_PLAYER):
        raise refuse("trigger:Exploited.valid_target", f"the player {player!r}")
    node.expect("batched", False)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("origin", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("trigger_zones", BATTLEFIELD)
    trigger = f"Trigger::of(vellum_card::TriggerEvent::Exploits, {who})"
    return finish(node, build, f"Ability::triggered(&const {{ {trigger} }})")


TRIGGERS.register("Discarded", discarded)
TRIGGERS.register("Exploited", exploited)
