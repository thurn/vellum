"""Instructions that several players, or a player a trigger names, follow.

- `ScopedPlayer` in the `controller` of a filter and in a `HandSize` or `LifeTotal`: the player of a trigger ("that player"), or each recipient of damage dealt to
  several players ("to each player equal to the number of lands they control").
- A `player_scope` of one player ("its controller", "that player", "defending player") or of
  "each other player".
- `GivePlayerCounter`, `Mana` and `Investigate` under a scope.
"""

from __future__ import annotations

import json
import re
from collections.abc import Iterator
from contextlib import contextmanager
from contextvars import ContextVar

from ..build import Build
from ..node import Json, Node, Unsupported, color_list, fixed, tag
from ..registry import (
    CONTROLLERS,
    EFFECTS,
    PLAYER_SCOPES,
    QUANTITIES,
    SCOPE_PLAYERS,
    Reader,
)
from . import b13_scope
from .b13_controllers import OTHER_PLAYER
from .b13_players import ATTACKER, CONTROLLED_TARGETS, said, that_player

THEM: dict[str, str] = {"type": "ScopedPlayer"}
THEY: re.Pattern[str] = re.compile(r"\b(?:they|their|that player)\b", re.I)
EACH_OTHER = "Players::EachOther(&Players::You)"
MAIN_PHASE: re.Pattern[str] = re.compile(
    r"At the beginning of each player's (?:first|precombat) main phase, that player "
)
COLORS = ("White", "Blue", "Black", "Red", "Green")
# Set while an instruction is read once for each of several players.
EACH: ContextVar[bool] = ContextVar[bool]("each_recipient", default=False)


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


@contextmanager
def each_recipient() -> Iterator[None]:
    token = EACH.set(True)
    try:
        yield
    finally:
        EACH.reset(token)


def theirs(value: object) -> bool:
    return '"ScopedPlayer"' in json.dumps(value)


def scoped(build: Build, kind: str) -> str:
    """The `Players` expression of `ScopedPlayer`."""
    if not THEY.search(build.description):
        raise reject(f"{kind}@wording", "the text does not say they")
    if EACH.get():
        return "that_player()"
    subject = that_player(build)
    if build.scope.all_players or subject is None or not subject.players:
        raise reject(f"{kind}@{build.trigger_mode or 'NoTrigger'}", "no one player")
    named = THEY.search(said(build).partition(", ")[2])
    if named and OTHER_PLAYER.search(said(build).partition(", ")[2][: named.start()]):
        raise reject(f"{kind}@ambiguous", "another player before them")
    return subject.players


def controller(build: Build, targeted: bool) -> str:
    players = scoped(build, "target.controller:ScopedPlayer")
    if targeted:
        if EACH.get() or players != "that_player()":
            raise reject("target.controller:ScopedPlayer@target", "a target of theirs")
        build.carried_targets += 1
        return ""
    return f"Filter::Whose(&{players.replace('that_player()', 'Players::ThatPlayer')})"


def their(name: str, reader: Reader) -> Reader:
    """A `HandSize` or `LifeTotal` of "that player"."""

    def read(node: Node, build: Build) -> str:
        if node.fields.get("player") != THEM:
            return reader(node, build)
        try:
            players = scoped(build, "qty.player:ScopedPlayer")
        except Unsupported:
            # Another reader may know this player from the shape of the instruction.
            return reader(node, build)
        node.take("player")
        players = players.replace("that_player()", "Players::ThatPlayer")
        if name == "LifeTotal":
            return f"Amount::Life({players})"
        return f"Amount::Count(&hand_of(&{players}))"

    return read


def damage_each(fallback: Reader) -> Reader:
    """Damage to several players, sized separately for each of them."""

    def read(code: Node, build: Build) -> str:
        if not theirs(code.fields.get("amount")):
            return fallback(code, build)
        with each_recipient():
            drafted = fallback(code, build)
        made = re.fullmatch(
            r"Effect::DealDamage \{ to: (Recipients::Players\(.*?\)), amount: (.*) \}",
            drafted,
        )
        if made is None:
            raise reject("effect:DamageEachPlayer@theirs", "not one damage effect")
        return (
            "Effect::Damage(DamageInstruction::DealDamageSplit { from: this(), "
            f"parts: &[({made[1]}, {made[2]})] }})"
        )

    return read


def each_other(value: object, build: Build) -> str:
    if value != {"type": "AllExcept", "exclude": {"type": "Controller"}}:
        raise reject("ability.player_scope:AllExcept", "not all but you")
    return EACH_OTHER


def its_controller(value: object, build: Build) -> str:
    kind = "ability.player_scope:ParentObjectTargetController"
    if value != {"type": "ParentObjectTargetController"}:
        raise reject(kind, "unexpected fields")
    if (
        len(build.targets) != 1
        or not build.targets[0].startswith(CONTROLLED_TARGETS)
        or "its controller" not in build.description.lower()
    ):
        raise reject(f"{kind}@target", "no one target with a controller")
    return "controller_of(target())"


def triggering(value: object, build: Build) -> str:
    kind = "ability.player_scope:TriggeringPlayer"
    if value == {"type": "TriggeringPlayer"} and build.trigger_mode == "Phase":
        if MAIN_PHASE.match(said(build)):
            return "that_player()"
    subject = that_player(build)
    if value != {"type": "TriggeringPlayer"} or subject is None:
        raise reject(f"{kind}@{build.trigger_mode or 'NoTrigger'}", "no such player")
    if subject.players != "that_player()" or "that player" not in said(build):
        raise reject(f"{kind}@wording", "the text does not say that player")
    return "that_player()"


def defending(value: object, build: Build) -> str:
    kind = "ability.player_scope:DefendingPlayer"
    if (
        value != {"type": "DefendingPlayer"}
        or build.trigger_mode not in ("Attacks", "BecomesBlocked")
        or tag(build.trigger_card) not in ("SelfRef", "AttachedTo")
        or ATTACKER.match(said(build)) is None
    ):
        raise reject(f"{kind}@trigger", "not the attack of this")
    return "defending_player()"


# Phase's `counter_kind`s that players get, as `CounterKind` variants and Oracle's words.
PLAYER_COUNTERS = {"Poison": "poison", "Rad": "rad", "Experience": "experience"}
NUMBERS = {1: r"(?:a|an)", 2: "two", 3: "three", 4: "four", 5: "five"}


def give_player_counter(code: Node, build: Build) -> str:
    """ "Each opponent gets a poison counter", read only for the players of a scope."""
    players = build.scope.all_players
    if players is None or build.scope.duration is not None or build.scope.up_to:
        raise reject("effect:GivePlayerCounter@subject", "no scope")
    code.expect("target", None)
    kind = code.take("counter_kind")
    if not isinstance(kind, str) or kind not in PLAYER_COUNTERS:
        raise reject("effect:GivePlayerCounter.counter_kind", f"unsupported {kind!r}")
    count = fixed(code.take("count"), 1, 5)
    worded = rf"\bgets {NUMBERS[count]} {PLAYER_COUNTERS[kind]} counters?\b"
    if not re.search(worded, build.description):
        raise reject("effect:GivePlayerCounter@wording", "the text differs")
    return f"add_player_counters({players}, CounterKind::{kind}, {count})"


class Adding:
    """ "That player adds {G}{G}", and "Until end of turn, they don't lose this mana as
    steps and phases end." (CR 106.4)"""

    def check(self, link: Json, following: object, text: str) -> None:
        b13_scope.Scoped("Mana").check(link, following, text)

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        players = str(build.scope.all_players)
        if players != "that_player()":
            raise reject("effect:Mana@player_scope", "only that player is read")
        code.expect("target", {"role": "Recipient", "recipient": THEM}, required=True)
        kept = code.take("expiry")
        if kept not in (None, "EndOfTurn"):
            raise reject("effect:Mana.expiry", f"unsupported {kept!r}")
        produced = Node(code.take("produced"), "Mana.produced")
        produced.expect("type", "Fixed", required=True)
        colors = color_list(produced.take("colors"))
        produced.finish()
        if not colors or len(set(map(str, colors))) != 1 or colors[0] not in COLORS:
            raise reject("effect:Mana.produced@colors", "not one color")
        rider = (
            r" Until end of turn, they don't lose this mana as steps and phases end\."
        )
        worded = r"\bthat player adds (?:\{[WUBRG]\})+\." + (rider if kept else r"$")
        if not re.search(worded, build.description):
            raise reject("effect:Mana@wording", "the text differs")
        color, size = f"ManaColor::{colors[0]}", f"Amount::Fixed({len(colors)})"
        if kept is None:
            return f"add_mana_of_kind(that_player(), {color}, {size})"
        return (
            f"Effect::Mana(ManaGain::Kept {{ player: that_player(), color: {color}, "
            f"amount: {size}, until: Duration::EndOfTurn }})"
        )


class Investigating:
    """ "Its controller investigates": a Clue token for them (CR 701.16a)."""

    def check(self, link: Json, following: object, text: str) -> None:
        b13_scope.Scoped("Investigate").check(link, following, text)

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        players = str(build.scope.all_players)
        b13_scope.said(build, players)
        if re.search(r"\binvestigates (?:twice|\w+ times|for each)", build.description):
            raise reject("effect:Investigate.count", "a count Phase does not give")
        clue = "&crate::tokens::CLUE"
        if clue not in build.creating and "&CLUE" not in build.creating:
            build.creating.append(clue)
        return f"create_tokens({players}, {clue}, 1)"


b13_scope.SUBJECTS.update(
    {
        EACH_OTHER: "each other player",
        "controller_of(target())": "its controller",
        "that_player()": "that player",
        "defending_player()": "defending player",
    }
)
CONTROLLERS.register("ScopedPlayer", controller)
for _name in ("HandSize", "LifeTotal"):
    if _name in QUANTITIES:
        QUANTITIES.readers[_name] = their(_name, QUANTITIES.reader(_name))
EFFECTS.readers["DamageEachPlayer"] = damage_each(EFFECTS.reader("DamageEachPlayer"))
SCOPE_PLAYERS.register("AllExcept", each_other)
SCOPE_PLAYERS.register("ParentObjectTargetController", its_controller)
SCOPE_PLAYERS.register("TriggeringPlayer", triggering)
SCOPE_PLAYERS.register("DefendingPlayer", defending)
PLAYER_SCOPES.register("GivePlayerCounter", b13_scope.Scoped("GivePlayerCounter"))
EFFECTS.register("GivePlayerCounter", give_player_counter)
PLAYER_SCOPES.register("Mana", Adding())
PLAYER_SCOPES.register("Investigate", Investigating())
