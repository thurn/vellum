"""Permanents that another player controls: the `controller` of a `Typed` filter when it is
`DefendingPlayer`, `TriggeringPlayer` or `TargetPlayer`.

In a game of six each of these is one player, so a reader accepts one only where the trigger
or the Oracle text (`Build.description`) leaves no other player it could mean.

- `DefendingPlayer` ("target creature defending player controls"): only in a trigger on the
  attack, or the being blocked, of the permanent with the ability or of the one it is
  attached to. `b15_defending` replaces it with a reader of any one creature's attack.
- `TriggeringPlayer` ("target artifact that player controls"): the player of a step, cast,
  discard, draw, player's attack or damage to a player, where the text says no other player
  before "that player controls".
- A target of either is `TargetSpec::that_player_controls()`, the player the trigger
  carries. Any other group is `Filter::Whose` of `Players::DefendingPlayer` or
  `Players::ThatPlayer`.
- `TargetPlayer` ("all lands target player controls"): `Filter::Whose` of the ability's one
  player target, which this adds when no instruction has added it. A target of it is refused
  (`target.controller:TargetPlayer@target`): Vellum's `TargetSpec` cannot name an earlier
  target's permanents.
"""

from __future__ import annotations

import re
from dataclasses import replace

from ..build import Build, Target
from ..node import Node, Unsupported, items, tag
from ..registry import CONTROLLERS, TARGETS, TargetReader
from ..target_counts import TargetCounts
from .b13_players import OPENINGS, said

# The players a `TargetSpec` names with `.that_player_controls()`.
CARRIED = ("DefendingPlayer", "TriggeringPlayer")
THEY_CONTROL: re.Pattern[str] = re.compile(
    r"\b(?:that player|that opponent|they) controls?\b"
)
# Words before "that player" that bring in a player it could mean instead.
OTHER_PLAYER: re.Pattern[str] = re.compile(
    r"\btarget (?:player|opponent)\b|\bany target\b|\beach (?:other )?player\b"
    r"|\beach opponent\b|\bcontroller\b|\bowner\b|\bdefending\b|\bchooses?\b"
)
# The modes of the triggers on this permanent for which a defending player is recorded.
DEFENDED_MODES = ("Attacks", "BecomesBlocked")
# The words for a card in the graveyard of the player a trigger carries. Phase gives such a
# target no controller at all.
THEIR_GRAVEYARD = "that player's graveyard"
# The openings after which "that player's graveyard" is the damaged player's too.
GRAVEYARD_OPENINGS: dict[str, tuple[re.Pattern[str], ...]] = {
    **OPENINGS,
    "DamageDoneOnceByController": (
        re.compile(r"Whenever one or more [^,.]* deals? combat damage to a player, "),
    ),
}
PLAYER_TARGETS: tuple[tuple[str, str], ...] = (
    ("TargetSpec::player()", "target player"),
    ("TargetSpec::opponent()", "target opponent"),
)


def reject(who: str, why: str) -> Unsupported:
    return Unsupported(
        f"target.controller: {who}, {why}", f"target.controller:{who}@{why}"
    )


def carried(build: Build, targeted: bool, who: str, players: str) -> str:
    if targeted:
        build.carried_targets += 1
        return ""
    return f"Filter::Whose(&{players})"


def defending_player(build: Build, targeted: bool) -> str:
    if (
        build.trigger_mode not in DEFENDED_MODES
        or tag(build.trigger_card) not in ("SelfRef", "AttachedTo")
        or "defending player" not in build.description.lower()
    ):
        raise reject("DefendingPlayer", "trigger")
    return carried(build, targeted, "DefendingPlayer", "Players::DefendingPlayer")


def triggering_player(build: Build, targeted: bool) -> str:
    text = said(build)
    for opening in OPENINGS.get(build.trigger_mode, ()):
        found = opening.match(text)
        if found is None:
            continue
        effect = text[found.end() :]
        named = THEY_CONTROL.search(effect)
        if named and not OTHER_PLAYER.search(effect[: named.start()]):
            return carried(build, targeted, "TriggeringPlayer", "Players::ThatPlayer")
    raise reject("TriggeringPlayer", "trigger")


def of_that_players_graveyard(members: list[object], build: Build) -> bool:
    """Whether the targets `members` are cards in the graveyard of the trigger's player: the
    text says "that player's graveyard" and no member says whose. The words must mean the
    player the trigger carries, or the target is refused."""
    unowned = all(
        isinstance(member, dict)
        and member.get("controller") is None
        and any(
            isinstance(prop, dict)
            and prop.get("type") == "InZone"
            and prop.get("zone") == "Graveyard"
            for prop in items(member.get("properties", []))
        )
        and not any(
            isinstance(prop, dict) and prop.get("type") == "Owned"
            for prop in items(member.get("properties", []))
        )
        for member in members
    )
    text = said(build)
    if not unowned or THEIR_GRAVEYARD not in text:
        return False
    for opening in GRAVEYARD_OPENINGS.get(build.trigger_mode, ()):
        found = opening.match(text)
        if found is None:
            continue
        effect = text[found.end() :]
        at = effect.find(THEIR_GRAVEYARD)
        if at >= 0 and not OTHER_PLAYER.search(effect[:at]):
            return True
    raise reject("None", "graveyard-player")


def target_player(build: Build, targeted: bool) -> str:
    if targeted:
        raise reject("TargetPlayer", "target")
    text = build.description.lower()
    players = [
        index
        for index, spec in enumerate(build.targets)
        if spec.startswith(tuple(spec for spec, _ in PLAYER_TARGETS))
    ]
    if not players:
        said_words = [
            (spec, words)
            for spec, words in PLAYER_TARGETS
            for _ in range(text.count(words))
        ]
        if len(said_words) != 1:
            raise reject("TargetPlayer", "player")
        build.add_target(said_words[0][0])
        # The first target's form, which a later link's targets are renumbered from.
        return "Filter::Whose(&target_player())"
    if len(players) != 1:
        raise reject("TargetPlayer", "player")
    index = players[0]
    name = "target_player()" if index == 0 else f"nth_target_player({index})"
    return f"Filter::Whose(&{name})"


def that_players(reader: TargetReader) -> TargetReader:
    """`reader` of a `Typed` or `Or` target, with `.that_player_controls()` on the spec of
    one whose every filter is a carried player's."""

    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        members = items(node.fields.get("filters", [node.fields]))
        controllers = [
            member.get("controller") if isinstance(member, dict) else None
            for member in members
        ]
        graveyard = of_that_players_graveyard(members, build)
        before = build.carried_targets
        result = reader(node, build, up_to)
        if graveyard:
            return replace(result, spec=f"{result.spec}.that_player_controls()")
        marked = build.carried_targets - before
        if not marked:
            return result
        if marked != len(controllers) or len(set(map(str, controllers))) != 1:
            raise reject(str(controllers[0]), "some-members")
        return replace(result, spec=f"{result.spec}.that_player_controls()")

    return read


CONTROLLERS.register("DefendingPlayer", defending_player)
CONTROLLERS.register("TriggeringPlayer", triggering_player)
CONTROLLERS.register("TargetPlayer", target_player)
for _kind in ("Typed", "Or"):
    TARGETS.readers[_kind] = that_players(TARGETS.reader(_kind))
