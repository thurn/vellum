"""Delayed triggered abilities with an event of their own (CR 603.7), ones about an earlier
object that are more than one plain instruction, and two more durations.

- "Until end of turn, whenever a creature you control deals combat damage to a player, ..."
  is `grant_trigger` of the ability with `.until(..)`, and "When you next cast ... this
  turn" is `delay` of the ability with `.next_this_turn()`. The event and its effect are
  read as any triggered ability is, from the sentence that says them.
- "You may return that card ... at the beginning of the next end step" is `delay_with`: the
  delayed ability is read as any ability, with Phase's "it" as `carried_object()`.
- "Until your next turn", and "for as long as it has a [kind] counter on it".

`b13_delayed` reads the shapes it knows first.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ..build import Ability, Build, Target
from ..delayed import CARRIED, PLACEHOLDER, TIMINGS, later_timings
from ..node import Json, Node, Unsupported, tag
from ..registry import DURATIONS, EFFECTS, TARGETS, DurationReader, Reader
from ..target_counts import TargetCounts
from ..triggers import abilities
from .b13_delayed import listed, read_later, referent
from .b13_events import counter_kind

# It registers the reader of `ForAsLongAs` that this module reads around, and sorts after it.
from . import b3_durations  # noqa: F401  # isort: skip

KIND = "CreateDelayedTrigger"
# A target that stands for the object the delayed ability carries. No Phase data spells it.
CARRIED_TARGET = "$CarriedObject"
BUILDER = "Ability::triggered(&"
# The events whose trigger reader reads an "it" or "that spell" of the event itself.
# The start of the sentence that says the event: its last one, after the maker's own.
EVENT_HEAD: re.Pattern[str] = re.compile(
    r"\b(?P<head>whenever|when you next) ", re.IGNORECASE
)
UNTIL_NEXT_TURN = "UntilControllersNextTurn"
# What reading a whole trigger changes on the `Build` of the ability that makes it.
SAVED = (
    "description",
    "targets",
    "links",
    "chain",
    "chain_after",
    "moved",
    "trigger_mode",
    "trigger_card",
    "trigger_once",
    "optional",
    "chose_itself",
    "scope",
    "consumer",
    "subject",
)


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def read_trigger(raw: Json, build: Build) -> Ability:
    """The one triggered ability of the trigger `raw`, leaving `build` about the ability
    that makes it."""
    saved = {name: getattr(build, name) for name in SAVED}
    try:
        drafted = abilities(raw, build)
    finally:
        for name, value in saved.items():
            setattr(build, name, value)
    if len(drafted) != 1 or not drafted[0].builder.startswith(BUILDER):
        raise reject(f"{KIND}.condition.trigger", "not one plain triggered ability")
    return drafted[0]


def on_event(node: Node, condition: Json, build: Build) -> str:
    """ "Whenever ... this turn" and "When you next ... this turn"."""
    once = condition.get("type") == "WhenNextEvent"
    allowed = {"type", "trigger", "lifetime" if once else "expiry"}
    if not {key for key, value in condition.items() if value is not None} <= allowed:
        raise reject(f"{KIND}.condition", "a field of the event")
    if once and condition.get("lifetime") not in (None, "ThisTurn"):
        raise reject(f"{KIND}.condition.lifetime", "not this turn")
    expiry = condition.get("expiry")
    node.expect("uses_tracked_set", False)
    node.take("condition")
    nested = node.take("effect")
    trigger = condition.get("trigger")
    if not isinstance(trigger, dict) or not isinstance(nested, dict):
        raise reject(f"{KIND}.condition.trigger", "no event")
    if build.targets and re.search(
        r'"(?:ParentTarget\w*|TrackedSet)"', json.dumps(nested)
    ):
        raise reject(f"{KIND}.effect@carried", "names a target of the maker")
    heads = list(EVENT_HEAD.finditer(build.description))
    found = heads[-1] if heads else None
    if found is None or (found["head"].lower() == "when you next") != once:
        raise reject(f"{KIND}.condition@wording", "the text does not say the event")
    text = build.description[found.end() :]
    if once:
        text = f"you {text}"
    this_turn = re.search(r" this turn\b", text.split(",")[0]) is not None
    said = build.description[: found.start()].lower()
    duration = build.scope.duration
    if expiry is not None:
        if not isinstance(expiry, dict) or set(cast(Json, expiry)) != {UNTIL_NEXT_TURN}:
            raise reject(f"{KIND}.condition.expiry", "another expiry")
        if "until your next turn" not in said:
            raise reject(f"{KIND}.condition@wording", "the text does not say when")
        until = "Duration::UntilYourNextTurn"
    elif this_turn or (duration == "UntilEndOfTurn" and "until end of turn" in said):
        until = "Duration::EndOfTurn"
    else:
        raise reject(f"{KIND}.duration", "the text does not say until when")
    if once and until != "Duration::EndOfTurn":
        raise reject(f"{KIND}.duration", "the next event of another period")
    clause, comma, after = text.partition(",")
    clause = re.sub(r" this turn\b", "", clause)
    if re.search(r"\bthat\b|\bchosen\b", clause, re.IGNORECASE):
        raise reject(
            f"{KIND}.condition@that", "the event names an earlier object or choice"
        )
    event_node = dict(cast(Json, trigger))
    if event_node.get("trigger_zones") == []:
        event_node["trigger_zones"] = ["Battlefield"]
    drafted = read_trigger(
        {
            **event_node,
            "execute": nested,
            "optional": cast(Json, nested).get("optional", False),
            "description": f"Whenever {clause}{comma}{after}",
        },
        build,
    )
    event = drafted.builder.removeprefix(BUILDER).removesuffix(")")
    if not drafted.builder.endswith(")") or ".only_if(" in drafted.builder:
        raise reject(f"{KIND}.condition.trigger", "a modified trigger")
    ending = ".next_this_turn()" if once else f".until({until})"
    build.delayed.append(
        Ability(
            f"{BUILDER}{event}{ending})", drafted.effects, drafted.targets
        ).expression()
    )
    index = f"{PLACEHOLDER}{len(build.delayed) - 1}"
    return f"delay({index})" if once else f"grant_trigger({index})"


def renamed(value: object) -> object:
    """`value` with every "it" of the maker naming what the delayed ability carries."""
    if isinstance(value, dict):
        node = cast(Json, value)
        if tag(node) in ("ParentTarget", "TrackedSet") and set(node) == {"type"}:
            return {"type": CARRIED_TARGET}
        return {key: renamed(item) for key, item in node.items()}
    if isinstance(value, list):
        return [renamed(item) for item in cast(list[object], value)]
    return value


def with_object(node: Node, condition: Json, build: Build) -> str | None:
    """A delayed ability at a step whose effect is about one earlier object."""
    kind, phase = condition.get("type"), condition.get("phase")
    expected: Json = {"type": kind, "phase": phase}
    if kind == "AtNextPhaseForPlayer":
        expected["player"] = 0
    worded = {
        TIMINGS[phrase][2]
        for phrase in later_timings(build.description)
        if TIMINGS.get(phrase, ("", "", ""))[:2] == (kind, phase)
    }
    nested = node.fields.get("effect")
    if condition != expected or len(worded) != 1 or not isinstance(nested, dict):
        return None
    effect = cast(Json, nested).get("effect")
    if not isinstance(effect, dict) or tag(cast(Json, effect).get("target")) not in (
        "ParentTarget",
        "TrackedSet",
    ):
        return None
    changed = renamed(nested)
    if CARRIED.search(json.dumps(changed)):
        return None
    what = referent(cast(Json, effect), build)
    if what is None:
        return None
    node.take("condition")
    node.take("effect")
    node.take("uses_tracked_set")
    drafted = read_later(changed, build)
    if drafted.targets or not any("carried_object()" in e for e in drafted.effects):
        raise reject(f"{KIND}.effect@carried", "the object is not acted on")
    return listed(worded.pop(), drafted, build, f"delay_with({{}}, {what})")


before: Reader = EFFECTS.reader(KIND)


def create_delayed(node: Node, build: Build) -> str:
    """What the readers before this one read, and then what this module adds."""
    raw = node.fields.get("condition")
    condition = cast(Json, raw) if isinstance(raw, dict) else {}
    mark, uses = build.mark(), set(build.uses)
    fields = dict(node.fields)
    try:
        return before(node, build)
    except Unsupported:
        build.rollback(mark, uses)
        node.fields.clear()
        node.fields.update(fields)
        if condition.get("type") in ("WheneverEvent", "WhenNextEvent"):
            return on_event(node, condition, build)
        if build.scope.duration is None:
            drafted = with_object(node, condition, build)
            if drafted is not None:
                return drafted
        raise


def until_next_turn(value: object, build: Build) -> str:
    wanted = {"UntilNextTurnOf": {"player": {"type": "Controller"}}}
    if value != wanted or "until your next turn" not in build.description.lower():
        raise reject("duration:UntilNextTurnOf", "not your next turn")
    return "Duration::UntilYourNextTurn"


lasting_before: DurationReader = DURATIONS.reader("ForAsLongAs")


def while_countered(value: object, build: Build) -> str:
    body = cast(Json, value).get("ForAsLongAs") if isinstance(value, dict) else None
    condition = cast(Json, body).get("condition") if isinstance(body, dict) else None
    if tag(condition) != "RecipientHasCounters":
        return lasting_before(value, build)
    node = Node(condition, "duration.condition")
    node.take("type")
    node.expect("minimum", 1, required=True)
    node.expect("maximum", None)
    counters = Node(node.take("counters"), "duration.condition.counters")
    counters.expect("type", "OfType", required=True)
    printed, variant = counter_kind(str(counters.take("data")))
    counters.finish()
    node.finish()
    words = (
        rf"for as long as (?:it|that (?:creature|land|permanent)) has an? "
        rf"{re.escape(printed)} counter on it"
    )
    if not re.search(words, build.description, re.IGNORECASE):
        raise reject("duration:ForAsLongAs:RecipientHasCounters", "another wording")
    return f"Duration::WhileAffectedHas(CounterKind::{variant})"


def carried_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    if up_to is not None:
        raise reject(f"{KIND}.effect@carried", "a count of what is carried")
    return Target(objects="carried_object()", kind="Permanent")


TARGETS.register(CARRIED_TARGET, carried_target)
DURATIONS.register("UntilNextTurnOf", until_next_turn)
DURATIONS.readers["ForAsLongAs"] = while_countered
EFFECTS.readers[KIND] = create_delayed
