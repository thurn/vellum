"""Target counts that depend on a quantity, one for each player, or limited together.

- "For each opponent, ... up to one target ... that player controls", and "for each
  player": `multi_target` counts the players, and the target's controller is
  `TargetPlayer`. CR 601.2c: "If the spell has a variable number of targets, the player
  announces how many targets they will choose before they announce those targets."
- "Up to that many target ..." of a combat damage trigger: `TargetSpec::up_to_carried`.
- "Damage equal to [amount] divided as you choose among any number of target ...":
  `multi_target` is bounded by the amount itself, which only says that each target gets
  at least 1 (CR 601.2d: "Each of these targets must receive at least one of whatever is
  being divided"). It is `DividedTotal::Of` the amount.
- "From a single graveyard" and "with total mana value [or power] N or less", Phase's
  `target_constraints`.

A count of anything else, such as counters on the source, has no `TargetSpec`
constructor and stays refused.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import replace
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, fixed, tag
from ..registry import (
    ABILITY_FIELDS,
    CONTROLLERS,
    EFFECT_CHOICES,
    EFFECTS,
    TARGET_COUNTS,
    TARGET_SETS,
    ControllerReader,
    Link,
    Reader,
    Wrapper,
)
from ..amounts import amount
from ..target_counts import TargetCounts

# Imported first, so that the readers wrapped here are registered.
from . import b13_controllers as b13_controllers
from . import b15_match
from . import b13_multi as b13_multi

PLAYERS = {"Opponent": "opponent", "All": "player"}
PER_PLAYER: re.Pattern[str] = re.compile(
    r"\bfor each (?P<who>opponent|player), (?:[^.]*? )??up to one (?:other )?target "
    r"[^.]*?\bthat (?:player|opponent) controls\b",
    re.IGNORECASE,
)
ANY_NUMBER = "divided as you choose among any number of "
# The amount field of each effect that can be divided.
DIVIDED = {"DealDamage": "amount", "PutCounter": "count"}
STATS = {"ManaValue": "mana value", "Power": "power"}


def refused(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


CountsReader = Callable[[object, bool], TargetCounts]
SetReader = Callable[[Build, int, TargetCounts], None]


def counts_of(reader: CountsReader) -> CountsReader:
    def read(multi_target: object, optional: bool) -> TargetCounts:
        if not optional and isinstance(multi_target, dict):
            raw = cast(Json, multi_target)
            if set(raw) == {"min", "max"} and raw["min"] == 0:
                if raw["max"] == {"type": "Ref", "qty": {"type": "EventContextAmount"}}:
                    return TargetCounts(0, None, x="up_to_carried")
                for players, word in PLAYERS.items():
                    count = {"type": "PlayerCount", "filter": {"type": players}}
                    if raw["max"] == {"type": "Ref", "qty": count}:
                        return TargetCounts(0, None, x=f"for_each_{word}")
        return reader(multi_target, optional)

    return read


def per_player_word(build: Build) -> str:
    found = PER_PLAYER.search(build.description)
    return found["who"].lower() if found else ""


def target_players_permanents(previous: ControllerReader) -> ControllerReader:
    """ "That player controls" after "for each opponent": the `TargetSpec` says whose."""

    def read(build: Build, targeted: bool) -> str:
        if targeted and build.scope.counted and per_player_word(build):
            build.per_player = per_player_word(build)
            return ""
        return previous(build, targeted)

    return read


def counted(reader: SetReader) -> SetReader:
    def give(build: Build, before: int, counts: TargetCounts) -> None:
        per_player, build.per_player = build.per_player, ""
        each = counts.x.removeprefix("for_each_") if "for_each_" in counts.x else ""
        if per_player != each:
            raise refused("ability.multi_target@per-player", "not for each player")
        if not each and counts.x != "up_to_carried":
            reader(build, before, counts)
            return
        if len(build.targets) != before + 1:
            raise refused("ability.multi_target@target", "no target of its own")
        spec = build.targets[-1]
        if each:
            if "TargetKind::Player" in spec or "GraveyardCard" in spec:
                raise refused("ability.multi_target@target", "not permanents")
            build.targets[-1] = f"{spec}.for_each_{each}()"
            return
        if (
            build.trigger_mode != "DamageDone"
            or "up to that many target " not in build.description.lower()
        ):
            raise refused("ability.multi_target@range", "no carried number")
        build.targets[-1] = carried_spec(spec)

    return give


def carried_spec(spec: str) -> str:
    """The `TargetSpec` of one target, `spec`, taken up to the carried number of times."""
    suffix = ""
    for end in (".that_player_controls()", ".other()"):
        if spec.endswith(end):
            spec, suffix = spec.removesuffix(end), end + suffix
    one = b13_multi.ONE.fullmatch(spec)
    parts = (one[1], one[2]) if one else b13_multi.CONSTRUCTORS.get(spec)
    if parts is None:
        raise b13_multi.refused_spec()
    return f"TargetSpec::up_to_carried(TargetKind::{parts[0]}, {parts[1]}){suffix}"


def bounded_divide(kind: str, code: Node, build: Build) -> Reader | None:
    """The reader of a divided `DealDamage` or `PutCounter` whose targets the amount itself
    bounds, or None."""
    del code
    counts = build.scope.up_to
    if counts is None or counts.bound is None or kind not in DIVIDED:
        return None
    return divided(DIVIDED[kind])


def divided(field: str) -> Reader:
    def read(code: Node, build: Build) -> str:
        # Imported here: an import at the top would register `b5_divide`'s readers before
        # those of the modules it wraps.
        from .b5_divide import COUNTER_KINDS, divided_target, is_x, read_distribute

        counts = build.scope.up_to
        assert counts is not None
        if build.scope.duration is not None or build.scope.all_players:
            raise refused(f"distribute:{field}", "a duration or each player")
        if code.fields.get(field) != counts.bound:
            raise refused("ability.multi_target@range", "not the divided amount")
        if ANY_NUMBER not in build.description.lower():
            raise refused("ability.multi_target@range", 'not "any number"')
        if is_x(code.fields.get(field)):
            build.scope = replace(
                build.scope,
                up_to=TargetCounts(1, None, distribute=counts.distribute),
            )
            return EFFECTS.reader(str(build.consumer))(code, build)
        read_distribute(
            counts.distribute, "Damage" if field == "amount" else "Counters"
        )
        counter = ""
        if field == "count":
            counter = str(code.take("counter_type"))
            if counter not in COUNTER_KINDS:
                raise refused("distribute:Counters", "an unknown counter")
        total = amount(code.take(field), build)
        spec = divided_target(code.take("target"), build, up_to_x=False)
        build.add_target(f"{spec}.range(0, u8::MAX)")
        index = len(build.targets) - 1
        build.uses.add("use vellum_card::{DividedTotal, SpecIx};")
        value = (
            f"Amount::Divided {{ spec: SpecIx::new({index}), "
            f"total: DividedTotal::Of(&{total}) }}"
        )
        if field == "amount":
            return (
                "Effect::DealDamage { to: Recipients::target("
                f"SpecIx::new({index})), amount: {value} }}"
            )
        return (
            f"Effect::AddCounters {{ objects: Objects::Target(SpecIx::new({index})), "
            f"kind: CounterKind::{COUNTER_KINDS[counter]}, count: {value} }}"
        )

    return read


def constraint_of(value: object, build: Build) -> tuple[str, str]:
    """The `TargetSpec` method of one `target_constraints` entry, and the kind of target
    it must be on, or "" for any."""
    node = Node(value, "ability.target_constraints")
    kind = node.take("type")
    text = build.description.lower()
    if kind == "SameZoneOwner":
        node.expect("zone", "Graveyard", required=True)
        node.finish()
        if "from a single graveyard" not in text:
            raise refused(
                "ability.target_constraints@wording", "not a single graveyard"
            )
        return ".same_owner()", "GraveyardCard"
    if kind == "ObjectControllers":
        return b15_match.different_controllers(node, build), ""
    if kind != "Total":
        raise refused(f"ability.target_constraints:{kind}", "no `TargetSpec` method")
    stat = node.take("property")
    node.expect("comparator", "LE", required=True)
    raw = node.take("value")
    node.finish()
    if stat not in STATS or tag(raw) != "Fixed":
        raise refused("ability.target_constraints@total", "not a fixed total")
    total = fixed(raw, 0, 255)
    if f"with total {STATS[stat]} {total} or less" not in text:
        raise refused("ability.target_constraints@wording", "the total differs")
    return f".total_at_most(Stat::{stat}, &Amount::Fixed({total}))", ""


def constraints(value: object, build: Build, link: Link) -> Wrapper | None:
    if value == []:
        return None
    if not isinstance(value, list) or len(cast(list[object], value)) != 1 or link.later:
        raise refused("ability.target_constraints", "expected one, on the first link")
    method, kind = constraint_of(cast(list[object], value)[0], build)

    def limit(expression: str, required: str = kind, suffix: str = method) -> str:
        if len(build.targets) != 1 or required not in build.targets[0]:
            raise refused("ability.target_constraints@target", "not on one such target")
        # A single target has no total or second owner to limit.
        if not re.search(r"up_to|exactly|\.range\(|for_each", build.targets[0]):
            raise refused("ability.target_constraints@target", "one target only")
        # The engine limits targets to one graveyard only where none is required, so
        # "exile X target cards from a single graveyard" cannot be said.
        if suffix == ".same_owner()" and not re.search(
            r"up_to|\.range\(0,", build.targets[0]
        ):
            raise refused(
                "ability.target_constraints@required", "a required number of them"
            )
        build.targets[0] += suffix
        return expression

    return limit


TARGET_COUNTS.readers["multi_target"] = counts_of(TARGET_COUNTS.reader("multi_target"))
for _kind in b13_multi.SET_EFFECTS:
    TARGET_SETS.readers[_kind] = counted(TARGET_SETS.reader(_kind))
CONTROLLERS.readers["TargetPlayer"] = target_players_permanents(
    CONTROLLERS.reader("TargetPlayer")
)
EFFECT_CHOICES.add(bounded_divide)
ABILITY_FIELDS.register("target_constraints", constraints)
