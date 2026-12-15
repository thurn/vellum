"""Readers of durations that end on something other than a turn boundary: "until end of
combat" (`Duration::EndOfCombat`) and "for as long as [this permanent] ..."
(`Duration::WhileSource` with a `SourceBound`).

Phase tags a duration bound to the source in two ways. `UntilHostLeavesPlay` stands both for
"for as long as this creature remains on the battlefield" and, on Icefall Regent's trigger,
for "for as long as you control this creature", so the reader decides between them from the
ability's sentence (`Build.description`). `{"ForAsLongAs": {"condition": ...}}` names what the
source must keep doing: staying tapped, or staying under your control and tapped.

The fold reads "Tap target creature. That creature doesn't untap during its controller's
untap step for as long as ..." and "Tap all other artifacts. They don't untap ..." as a tap
followed by a rule change about the same objects, lasting while the source holds it.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, items
from ..registry import DURATIONS, FOLDS, duration_key
from ..targets import filter_of, target

# How a card names itself in its own sentence: "this creature", "~" or its name.
SELF = r"(?:this (?:creature|artifact|enchantment|permanent)|~|[A-Z][\w',-]*(?: [\w',-]+)*?)"
REMAINS: re.Pattern[str] = re.compile(
    rf"for as long as {SELF} remains on the battlefield", re.IGNORECASE
)
YOU_CONTROL: re.Pattern[str] = re.compile(
    rf"for as long as you control {SELF}(?![\w ]*(?: and | remains))"
)
YOU_CONTROL_TAPPED: re.Pattern[str] = re.compile(
    rf"for as long as you control ({SELF}) and (?:\1|it) remains tapped"
)

BOUND_DURATIONS = ("UntilHostLeavesPlay", "ForAsLongAs")


def end_of_combat(value: object, build: Build) -> str:
    return "Duration::EndOfCombat"


def host_leaves(value: object, build: Build) -> str:
    """ "For as long as [self] remains on the battlefield", or Icefall Regent's "for as long
    as you control [self]", which Phase tags the same way."""
    description = build.description or ""
    if REMAINS.search(description):
        return "Duration::WhileSource(SourceBound::REMAINS)"
    if YOU_CONTROL.search(description):
        return "Duration::WhileSource(SourceBound::YOU_CONTROL)"
    raise Unsupported(
        "duration: UntilHostLeavesPlay with another wording",
        "duration:UntilHostLeavesPlay",
    )


def for_as_long_as(value: object, build: Build) -> str:
    """ "For as long as [self] remains tapped", alone or after "you control [self] and"."""
    if not isinstance(value, dict):
        raise Unsupported("duration: expected ForAsLongAs with a condition")
    body = Node(value.get("ForAsLongAs"), "duration")
    condition = body.take("condition")
    body.finish()
    kind = condition.get("type") if isinstance(condition, dict) else None
    if condition == {"type": "SourceIsTapped"}:
        return "Duration::WhileSource(SourceBound::TAPPED)"
    if kind == "And" and isinstance(condition, dict):
        parts = items(condition.get("conditions"))
        present = {"type": "IsPresent", "filter": None}
        if (
            len(parts) == 2
            and present in parts
            and {"type": "SourceIsTapped"} in parts
            and YOU_CONTROL_TAPPED.search(build.description or "")
        ):
            return "Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED)"
    raise Unsupported(
        f"duration: ForAsLongAs with condition {kind!r}", f"duration:ForAsLongAs:{kind}"
    )


def tap_then_locked(chain: list[Node], build: Build) -> str | None:
    """A tap, then "[it or they] doesn't untap during its controller's untap step" for as
    long as the source holds it: the same objects, the tap's target or the set "tap all"
    names (not only those that became tapped: Kill Switch's lock also holds the artifacts
    that were tapped already)."""
    if len(chain) != 2:
        return None
    first, second = chain[0].fields, chain[1].fields
    tap = first.get("effect")
    lock = second.get("effect")
    if not isinstance(tap, dict) or not isinstance(lock, dict):
        return None
    if tap.get("type") not in ("Tap", "TapAll") or first.get("duration") is not None:
        return None
    statics = items(lock.get("static_abilities"))
    static = statics[0] if len(statics) == 1 else None
    if (
        lock.get("type") != "GenericEffect"
        or not isinstance(static, dict)
        or static.get("mode") != "CantUntap"
    ):
        return None
    duration = second.get("duration")
    if duration_key(duration) not in BOUND_DURATIONS:
        return None
    until = DURATIONS.reader(duration_key(duration))(duration, build)
    if tap.get("type") == "Tap":
        subject = target(tap.get("target"), build)
        if not subject.objects or not subject.spec:
            raise Unsupported("effect.target: expected a target permanent to tap")
        build.add_target(subject.spec)
        objects = subject.objects
    else:
        # "All other artifacts": the set less the source, whatever it becomes.
        tapped = dict(tap.get("target") or {})
        properties = items(tapped.get("properties", []))
        other = {"type": "Another"} in properties
        tapped["properties"] = [p for p in properties if p != {"type": "Another"}]
        filter_code = filter_of(Node(tapped, "target"), build)
        objects = f"Objects::All {{ zone: Zone::Battlefield, filter: {filter_code} }}"
        if other:
            objects = f"Objects::Other(&{objects})"
    rule = (
        "&RuleChange { players: Players::You, what: Governed::UntapInUntapStep("
        f"{objects}), when: When::Never }}"
    )
    return (
        f"sequence(&[Effect::Tap({objects}), "
        f"Effect::ChangeRule {{ rule: {rule}, duration: {until} }}])"
    )


DURATIONS.register("UntilEndOfCombat", end_of_combat)
DURATIONS.register("UntilHostLeavesPlay", host_leaves)
DURATIONS.register("ForAsLongAs", for_as_long_as)
FOLDS.add(tap_then_locked)
