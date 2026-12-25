"""The defending player beyond the attack of the permanent with the ability.

Vellum records the player a creature attacks (CR 508.5) for every attack and block trigger
that names one creature, and reads that player in the condition of a static ability about
its own creature's attack or block. In a game of six this is one player, so a reader here
accepts `DefendingPlayer` only where the Oracle text (`Build.description`) opens with such a
trigger or is such a static ability.

- `DefendingPlayer` as a target, a `controller` or a `player_scope`: in "Whenever [one
  creature] attacks", "attacks alone", "becomes blocked" or "attacks and isn't blocked".
  With `reading: AsDeclared` it is "that player" of "attacks one of your opponents".
- `controller: DefendingPlayer` of a `Sacrifice` filter: "defending player sacrifices".
- `DefendingPlayerControls`: "can't be blocked as long as defending player controls an
  artifact" and "can't attack if defending player controls an untapped land", where the
  permanent with the ability is the one that attacks.
- `DefendingPlayerControlsNone`: "if defending player controls no Walls" in such a trigger.

`IsDefendingPlayer` ("if you're the defending player") stays rejected.
"""

from __future__ import annotations

import re

from ..build import Build, Target
from ..node import Node, Unsupported
from ..registry import (
    CONDITIONS,
    CONTROLLERS,
    SACRIFICERS,
    SCOPE_PLAYERS,
    TARGETS,
    TargetReader,
)
from ..statics import permanent_filter
from ..target_counts import TargetCounts
from .b10_sacrificer import COUNTS
from .b13_controllers import carried
from .b13_players import THAT_PLAYER, said

# Every trigger mode that can record the player one creature attacks.
MODES = ("Attacks", "BecomesBlocked", "AttackerUnblocked")
# "Whenever [one creature] attacks", never "one or more creatures", a player's attack, or
# another event beside the attack ("enters or attacks"), which records no such player.
ONE_ATTACKER: re.Pattern[str] = re.compile(
    r"Whenever (?!one or more\b|you\b|a player\b|an opponent\b|another player\b)"
    r"(?:(?!\b(?:attacks?|blocks?|blocked|enters|dies|leaves|deals|becomes|casts?"
    r"|at least)\b)[^.:])*?"
    r" (?:attacks(?: alone| and isn't blocked)?|becomes blocked), "
)
# "That player" is the opponent attacked. `b14_eventtarget` takes "one of your opponents" out
# of the text and says it of the trigger, without which Vellum's card check refuses the
# player.
OPPONENT_ATTACKED: re.Pattern[str] = re.compile(
    r"Whenever an? [^,.]*? attacks, that player\b"
    r"(?!.*\btarget (?:player|opponent)\b)"
)
# A static ability of the attacking creature that asks about the player it attacks.
STATIC: re.Pattern[str] = re.compile(
    r"(?:~|(?!Each |All |Creatures |Enchanted |Equipped )[A-Z][^.:]*?) can't (?:be blocked(?: by [^,.]+)? as long as|attack if|be blocked unless|"
    r"attack unless) defending player controls "
)
CONTROLS = "condition:DefendingPlayerControls"
CONTROLS_NONE = "condition:DefendingPlayerControlsNone"


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def one_attacker(build: Build) -> bool:
    """Whether the ability being read is triggered by one creature's attack or block."""
    return (
        build.trigger_mode in MODES
        and build.trigger_card is not None
        and ONE_ATTACKER.match(said(build)) is not None
        and "defending player" in build.description.lower()
    )


def target_reader(narrow: TargetReader) -> TargetReader:
    """`narrow` reads this permanent's own attack; this adds every other creature's."""

    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if "reading" in node.fields:
            as_declared = node.take("reading") == "AsDeclared"
            attacked = OPPONENT_ATTACKED.match(said(build)) is not None
            if up_to or not (as_declared and attacked):
                raise reject("target:DefendingPlayer.reading", "no such player")
            return THAT_PLAYER
        if up_to is None and one_attacker(build):
            return Target(players="defending_player()", kind="Parent")
        return narrow(node, build, up_to)

    return read


def controller(build: Build, targeted: bool) -> str:
    static = not build.trigger_mode and not targeted and STATIC.match(build.description)
    if not static and not one_attacker(build):
        raise reject(
            "target.controller:DefendingPlayer@trigger", "no one attacking creature"
        )
    return carried(build, targeted, "DefendingPlayer", "Players::DefendingPlayer")


def scope(value: object, build: Build) -> str:
    if value != {"type": "DefendingPlayer"} or not one_attacker(build):
        raise reject(
            "ability.player_scope:DefendingPlayer@trigger", "no one attacking creature"
        )
    return "defending_player()"


def sacrificer(build: Build, count: int) -> str:
    kind = "effect:Sacrifice.controller:DefendingPlayer"
    if not one_attacker(build) or count not in COUNTS:
        raise reject(kind, "no one attacking creature")
    verb = rf"\bdefending player sacrifices {COUNTS[count]}\b"
    if not re.search(verb, build.description, re.IGNORECASE):
        raise reject(kind, "the text does not say defending player sacrifices")
    return "defending_player()"


def controlled(value: object, build: Build, kind: str) -> str:
    """The number of permanents the defending player controls that the filter accepts."""
    node = Node(value, f"{kind}.filter")
    node.expect("type", "Typed", required=True)
    node.expect("controller", None)
    expression = permanent_filter(node, build, f"{kind}.filter")
    node.finish()
    return (
        "Amount::Count(&permanents_controlled_by(&Players::DefendingPlayer, "
        f"{expression}))"
    )


def controls(node: Node, build: Build) -> str:
    if build.trigger_mode or not STATIC.match(build.description):
        raise reject(f"{CONTROLS}@text", "not this creature's attack or block")
    count = controlled(node.take("filter"), build, CONTROLS)
    return f"Condition::Compare({count}, Comparison::AtLeast, Amount::Fixed(1))"


def controls_none(node: Node, build: Build) -> str:
    text = said(build)
    if not one_attacker(build) or ", if defending player controls no " not in text:
        raise reject(f"{CONTROLS_NONE}@text", "not one creature's attack")
    count = controlled(node.take("filter"), build, CONTROLS_NONE)
    return f"Condition::Compare({count}, Comparison::Equal, Amount::Fixed(0))"


TARGETS.readers["DefendingPlayer"] = target_reader(TARGETS.reader("DefendingPlayer"))
CONTROLLERS.readers["DefendingPlayer"] = controller
SCOPE_PLAYERS.readers["DefendingPlayer"] = scope
SACRIFICERS.register("DefendingPlayer", sacrificer)
CONDITIONS.register("DefendingPlayerControls", controls)
CONDITIONS.register("DefendingPlayerControlsNone", controls_none)
