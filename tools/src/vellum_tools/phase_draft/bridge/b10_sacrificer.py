"""Who sacrifices, when Phase names them in a `Sacrifice` filter's `controller`.

Phase writes "Target player sacrifices an enchantment of their choice" as a filter of that
player's enchantments, not as a target or a subject of its own, so this is the only record
of who chooses. Each value is accepted only when the Oracle text names the same player
sacrificing the same number of permanents:

- `You`: "sacrifice a Swamp" as an instruction, or "you may sacrifice a Swamp".
- `TargetPlayer`, `TargetOpponent`: "target player sacrifices" or "target opponent
  sacrifices", which adds that target. A sacrifice after "then" or "and" is by the player
  the ability already targeted. "Target opponent" is one player, never each opponent.
- `ScopedPlayer`: "that player sacrifices", where "that player" is one that
  `b1_that_player` reads as the trigger's player.

"Each player" and "each opponent" come with `player_scope`, which is rejected here.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported
from ..registry import SACRIFICERS
from .b1_that_player import THAT_PLAYER, triggering_player

# The article or number word before the permanents, by how many are sacrificed. "Another"
# is not here: Phase states it as a property of the filter.
COUNTS = {1: r"(?:a|an)", 2: "two", 3: "three", 4: "four", 5: "five"}
TARGETS = {
    "TargetPlayer": ("player", "TargetSpec::player()"),
    "TargetOpponent": ("opponent", "TargetSpec::opponent()"),
}


def refused(value: str, why: str) -> Unsupported:
    return Unsupported(
        f"target.controller: {value} {why}", f"effect:Sacrifice.controller:{value}"
    )


def counted(value: str, count: int) -> str:
    if count not in COUNTS:
        raise refused(value, f"with a count of {count}")
    return rf"{COUNTS[count]}\b"


def you(build: Build, count: int) -> str:
    instruction = (
        r"(?:(?:^|[.:—] |, (?:then )?)(?:you (?:may )?)?|\byou may )"
        rf"sacrifice {counted('You', count)}"
    )
    if not re.search(instruction, build.description, re.IGNORECASE):
        raise refused("You", "where the text does not say you sacrifice")
    return "you()"


def targeted(value: str) -> None:
    word: str = TARGETS[value][0]
    spec: str = TARGETS[value][1]

    def read(build: Build, count: int) -> str:
        verb = rf"sacrifices {counted(value, count)}"
        text = build.description
        # A word before "target" would be "up to one", "another" or "any number of".
        # An earlier target that is not a player is another target, so this one is new.
        chosen = {other for _, other in TARGETS.values()} & set(build.targets)
        if not chosen and re.search(
            rf"(?<![a-z] )\btarget {word} {verb}", text, re.IGNORECASE
        ):
            build.add_target(spec)
        elif not (
            build.targets == [spec]
            and re.search(
                rf"(?<![a-z] )\btarget {word} (?:(?!\beach\b|\byou\b)[^.])*?"
                rf"\b(?:then|and) {verb}",
                text,
                re.IGNORECASE,
            )
        ):
            raise refused(
                value, f"where the text does not say target {word} sacrifices"
            )
        return "target_player()"

    SACRIFICERS.register(value, read)


def scoped(build: Build, count: int) -> str:
    verb = rf"\bthat player sacrifices {counted('ScopedPlayer', count)}"
    if not re.search(verb, build.description, re.IGNORECASE):
        raise refused("ScopedPlayer", "where the text does not say that player")
    try:
        subject = triggering_player(Node({}, "target"), build, None)
    except Unsupported as error:
        raise refused("ScopedPlayer", "of an unknown trigger") from error
    if subject != THAT_PLAYER:
        raise refused("ScopedPlayer", "that is not the trigger's player")
    return subject.players


SACRIFICERS.register("You", you)
SACRIFICERS.register("ScopedPlayer", scoped)
for _value in TARGETS:
    targeted(_value)
