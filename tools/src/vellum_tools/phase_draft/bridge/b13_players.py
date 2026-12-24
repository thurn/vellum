"""The one player an effect names: "that player", "target player" again, "defending player"
and "its controller".

In a game of six each of these is one player, so a reader here accepts a Phase node only when
the Oracle text (`Build.description`) and the ability's shape leave no other player it could
mean.

- `ScopedPlayer`, and `TriggeringPlayer` of a cast, a discard or a step: `that_player()`.
  Phase's `TriggeringPlayer` of the other triggers stays with `b1_that_player`, whose
  openings this module also accepts when the effect says "you" besides ("that player
  discards a card and you draw a card"), as "that player" never means "you".
- `DeclaredPlayer`: the player an earlier instruction of the ability targeted.
- `DefendingPlayer`: in a trigger on the attack of the permanent with the ability, or of the
  one it is attached to, the only triggers for which Vellum records a defending player.
- `ParentTargetController`: the controller of the ability's one target, a permanent or a
  spell; or, in a trigger without a target, of the object that triggered it ("that land's
  controller").
- The `player` field of `GainLife` and `LoseLife`, which names the player that the `target`
  field of every other instruction names.

Everything else is rejected as `target:<Tag>@<why>`.
"""

from __future__ import annotations

import re
from dataclasses import replace

from .. import effects_players as _  # noqa: F401  (registers the effects wrapped here)
from ..amounts import amount
from ..build import Build, Target
from ..node import Node, Unsupported, tag
from ..registry import EFFECTS, TARGETS, Reader, TargetReader
from ..targets import target
from ..target_counts import TargetCounts
from . import b1_that_player
from .b1_that_player import CONTROLLED, DAMAGE_TO_PLAYER, DRAW, PLAYER_ATTACKS, STEP

# A player no target names has the kind "Parent", which damage may be dealt to.
THAT_PLAYER: Target = Target(players="that_player()", kind="Parent")
ITS_PLAYER: Target = Target(players="controller_of(that_card())", kind="Parent")
ABILITY_WORD: re.Pattern[str] = re.compile(r"^[A-Z][^.—]*? — ")
# A cast or a discard, whose player is the one the trigger records.
CAST: re.Pattern[str] = re.compile(
    r"Whenever (?:a player|an opponent|another player) casts [^,]+, "
)
DISCARD: re.Pattern[str] = re.compile(
    r"Whenever (?:a player|an opponent) discards [^,]+, "
)
# Words that bring in a player whom a later "that player" or "they" could mean.
ANOTHER_PLAYER: re.Pattern[str] = re.compile(
    r"\btarget\b|\beach (?:other )?player\b|\beach opponent\b|\bcontroller\b|\bowner\b"
    r"|\bdefending\b|\bchooses?\b"
)
# The openings of each trigger mode whose player is "that player".
OPENINGS: dict[str, tuple[re.Pattern[str], ...]] = {
    "Phase": (STEP,),
    "SpellCast": (CAST,),
    "Discarded": (DISCARD,),
    "Drawn": (DRAW,),
    "Attacks": (PLAYER_ATTACKS,),
    "YouAttack": (PLAYER_ATTACKS,),
    "DamageDone": (DAMAGE_TO_PLAYER,),
}
CONTROLLED_MODES = ("ChangesZone", "Sacrificed")
# The permanent with the ability, or the one it is attached to, attacking or being blocked.
ATTACKER: re.Pattern[str] = re.compile(
    r"Whenever (?:~|this creature|equipped creature|enchanted creature)"
    r" (?:attacks(?: alone)?|becomes blocked), "
)
PLAYER_SPECS = ("TargetSpec::player()", "TargetSpec::opponent()")
# A target that may be a player, so a later "that player" is not certain to be it.
MAY_BE_PLAYER = ("TargetSpec::any_target", "TargetSpec::player_or")
CONTROLLED_TARGETS = (
    "TargetSpec::creature",
    "TargetSpec::one(TargetKind::Permanent",
    "TargetSpec::spell()",
    "TargetSpec::one(TargetKind::Spell,",
)
# The trigger events after which "its controller" is the triggering object's.
OBJECT_MODES = ("ChangesZone", "Taps", "Untaps", "DamageReceived", "Attacks")
OBJECT_TRIGGER: re.Pattern[str] = re.compile(
    r"(?:When|Whenever) (?:a|an|another|enchanted|equipped) (?P<subject>[^,]+), "
    r"(?P<effect>.+)",
    re.DOTALL,
)
# "Its" or "that land's" controller; a second object in the condition would make it unclear.
ITS_CONTROLLER: re.Pattern[str] = re.compile(
    r"\b(?:its|that (?:creature|land|artifact|enchantment|permanent)'s|the creature's)"
    r" controller\b"
)
SECOND_OBJECT: re.Pattern[str] = re.compile(r"\bblocks?\b|\bblocked\b|\btargets?\b|~")
# Damage whose source is the triggering object, which the drafted effect would not say.
IT_DEALS: re.Pattern[str] = re.compile(r"\b(?:it|that creature) deals\b", re.IGNORECASE)
PLAYER_WORDS: dict[str, re.Pattern[str]] = {
    "TargetSpec::player()": re.compile(r"\btarget player\b", re.IGNORECASE),
    "TargetSpec::opponent()": re.compile(r"\btarget opponent\b", re.IGNORECASE),
}


def reject(key: str, why: str) -> Unsupported:
    return Unsupported(f"target: {key}, {why}", f"target:{key}@{why}")


def said(build: Build) -> str:
    """The description without its ability word."""
    return ABILITY_WORD.sub("", build.description)


def that_player(build: Build) -> Target | None:
    """ "That player" of the trigger being read, or None for a shape this does not read."""
    text = said(build)
    for opening in OPENINGS.get(build.trigger_mode, ()):
        found = opening.match(text)
        if found is not None and not ANOTHER_PLAYER.search(text[found.end() :]):
            return THAT_PLAYER
    if build.trigger_mode in CONTROLLED_MODES:
        found = CONTROLLED.match(text)
        if found is not None and not ANOTHER_PLAYER.search(text[found.end() :]):
            return replace(b1_that_player.CONTROLLER, kind="Parent")
    return None


def scoped_player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    result = that_player(build)
    if up_to or result is None:
        raise reject("ScopedPlayer", build.trigger_mode or "NoTrigger")
    return result


_triggering: TargetReader = TARGETS.reader("TriggeringPlayer")


def triggering_player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    result = that_player(build)
    if up_to or result is None:
        return _triggering(node, build, up_to)
    return result


def declared_player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    group = node.take("group")
    players = [
        index
        for index, spec in enumerate(build.targets)
        if spec.startswith(PLAYER_SPECS)
    ]
    if (
        up_to
        or type(group) is not int
        or len(players) != 1
        or any(spec.startswith(MAY_BE_PLAYER) for spec in build.targets)
        or any("TargetKind::Any" in spec for spec in build.targets)
    ):
        raise reject("DeclaredPlayer", "NotOneTargetedPlayer")
    index = players[0]
    name = "target_player()" if index == 0 else f"nth_target_player({index})"
    return Target(players=name, kind="Parent")


def defending(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    card = build.trigger_card
    if (
        up_to
        or build.trigger_mode not in ("Attacks", "BecomesBlocked")
        or tag(card) not in ("SelfRef", "AttachedTo")
        or ATTACKER.match(said(build)) is None
        # "Attacks alone" is another trigger head, which records no defending player.
        or "attacks alone" in said(build).lower()
    ):
        raise reject("DefendingPlayer", "NotThisAttacking")
    return Target(players="defending_player()", kind="Parent")


_parent_controller: TargetReader = TARGETS.reader("ParentTargetController")


def parent_controller(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    text = said(build)
    if up_to or "controller" not in text:
        return _parent_controller(node, build, up_to)
    if build.targets:
        if len(build.targets) != 1 or not build.targets[0].startswith(
            CONTROLLED_TARGETS
        ):
            return _parent_controller(node, build, up_to)
        return Target(players="controller_of(target())", kind="Parent")
    if not build.trigger_mode:
        return _parent_controller(node, build, up_to)
    found = OBJECT_TRIGGER.match(text)
    if (
        found is None
        or build.trigger_mode not in OBJECT_MODES
        # After an earlier instruction, "it" may be what that instruction moved or made.
        or build.links
        or SECOND_OBJECT.search(found["subject"])
        or not ITS_CONTROLLER.search(found["effect"])
        or IT_DEALS.search(found["effect"])
        or "target" in found["effect"]
    ):
        raise reject("ParentTargetController", "NoCertainObject")
    return ITS_PLAYER


# The `player` values that name one player, beside a `target` that names them.
PLAYER_FIELD = (
    "Player",
    "Typed",
    "ParentTargetController",
    "DeclaredPlayer",
    "TriggeringPlayer",
    "ScopedPlayer",
    "DefendingPlayer",
)
OPPONENT: dict[str, object] = {
    "type": "Typed",
    "type_filters": [],
    "controller": "Opponent",
    "properties": [],
}


def life(kind: str, fallback: Reader) -> Reader:
    """`GainLife` or `LoseLife` of one named player. The player is read here and given to the
    family reader: as its target when the instruction targets them, and otherwise as the
    player the instruction follows."""

    def read(code: Node, build: Build) -> str:
        name = tag(code.fields.get("target")) or tag(code.fields.get("player"))
        field = "target" if "target" in code.fields else "player"
        value = code.fields.get(field)
        if (
            build.scope.all_players
            or name not in PLAYER_FIELD
            or {"target", "player"} <= set(code.fields)
        ):
            return fallback(code, build)
        if name in ("Player", "Typed"):
            if field == "target":
                return fallback(code, build)
            spec = PLAYER_SPECS[0] if name == "Player" else PLAYER_SPECS[1]
            if (name == "Typed" and value != OPPONENT) or not PLAYER_WORDS[spec].search(
                build.description
            ):
                raise reject("player", name)
            code.fields["target"] = code.take("player")
            return fallback(code, build)
        subject = target(code.take(field), build, build.scope.up_to)
        if not subject.players or subject.spec:
            raise Unsupported(
                f"effect.player: unsupported {name} on {kind}", "effect.player"
            )
        scope = build.scope
        build.scope = replace(scope, all_players=subject.players)
        try:
            return fallback(code, build)
        finally:
            build.scope = scope

    return read


# The tags of a damage recipient that may name one player without targeting them.
NAMED_PLAYERS: tuple[str, ...] = PLAYER_FIELD[2:]


def damage(fallback: Reader) -> Reader:
    """`DealDamage` of a computed amount to a named player. The family reader takes a
    computed amount only to a target."""

    def read(code: Node, build: Build) -> str:
        value = code.fields.get("target")
        if (
            tag(value) not in NAMED_PLAYERS
            or tag(code.fields.get("amount")) == "Fixed"
            or build.scope.all_players
            or build.scope.duration is not None
            or build.scope.distribute is not None
        ):
            return fallback(code, build)
        subject = target(code.take("target"), build, build.scope.up_to)
        if not subject.players or subject.spec:
            raise Unsupported(
                "effect.target: expected a named player", "effect:DealDamage.target"
            )
        # The recipient never sizes the damage, so "its power" is not read from it.
        build.subject = None
        size = amount(code.take("amount"), build)
        return (
            f"Effect::DealDamage {{ to: Recipients::Players({subject.players}), "
            f"amount: {size} }}"
        )

    return read


TARGETS.register("ScopedPlayer", scoped_player)
TARGETS.register("DeclaredPlayer", declared_player)
TARGETS.register("DefendingPlayer", defending)
TARGETS.readers["TriggeringPlayer"] = triggering_player
TARGETS.readers["ParentTargetController"] = parent_controller
for _kind in ("GainLife", "LoseLife"):
    EFFECTS.readers[_kind] = life(_kind, EFFECTS.reader(_kind))
EFFECTS.readers["DealDamage"] = damage(EFFECTS.reader("DealDamage"))
