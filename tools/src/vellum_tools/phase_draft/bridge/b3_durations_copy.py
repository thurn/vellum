"""Readers for copy effects with a duration (`Effect::BecomeCopy` with `duration`).

Phase parses Shapesharer, Mirrorweave and Mizzium Transreliquat's first ability as a single
`BecomeCopy` effect carrying its duration (`UntilYourNextTurn` or `UntilEndOfTurn`) and only
the target being copied (`of`); it omits which permanent becomes the copy and drops any
`, except ...` clause. This module registers `UntilYourNextTurn` in `DURATIONS`,
`NotSupertype` in `PROPERTIES`, and `BecomeCopy` in `EFFECTS`, deciding the subject strictly
from whitelisted exact phrasings of `Build.description` and rejecting everything else
(including permanent copies, exceptions, and Cytoshape's `choose` form).
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, node_kind
from ..registry import DURATIONS, EFFECTS, PROPERTIES, duration_key
from ..targets import target

SUPERTYPES: dict[str, str] = {
    "Basic": "Supertypes::BASIC",
    "Legendary": "Supertypes::LEGENDARY",
    "Snow": "Supertypes::SNOW",
}

DURATION_PHRASES: dict[str, str] = {
    "Duration::EndOfTurn": "until end of turn",
    "Duration::UntilYourNextTurn": "until your next turn",
    "Duration::EndOfCombat": "until end of combat",
}

SELF_BECOMES: re.Pattern[str] = re.compile(
    r"^This (?:artifact|creature|enchantment|land|permanent) becomes a copy of "
    r"(target [^.,;]+?) (until [a-z ]+)\.$"
)
EACH_OTHER_CREATURE: re.Pattern[str] = re.compile(
    r"^Each other creature becomes a copy of (target [^.,;]+?) (until [a-z ]+)\.$"
)
TARGET_SHAPESHIFTER: re.Pattern[str] = re.compile(
    r"^Target Shapeshifter becomes a copy of (target [^.,;]+?) (until [a-z ]+)\.$"
)


def until_your_next_turn(value: object, build: Build) -> str:
    return "Duration::UntilYourNextTurn"


def not_supertype(node: Node, build: Build) -> str:
    value = node.take("value")
    if not isinstance(value, str) or value not in SUPERTYPES:
        raise Unsupported(
            f"target property.value: unsupported supertype {value!r}",
            node_kind("target_property", "NotSupertype"),
        )
    return f"Filter::Not(&Filter::Supertypes({SUPERTYPES[value]}))"


def _effect_sentence(description: str) -> str:
    """The single effect sentence after any activated-ability cost prefix."""
    text = description.strip()
    if ": " in text:
        text = text.split(": ", 1)[1].strip()
    return text


def become_copy(code: Node, build: Build) -> str:
    """`BecomeCopy` with a finite duration: `become_copy(objects, of, duration)`."""
    effect_duration = code.take("duration")
    scope_duration = build.scope.duration
    if scope_duration is not None and effect_duration != scope_duration:
        raise Unsupported(
            "effect: BecomeCopy duration disagrees with ability duration",
            "effect:BecomeCopy",
        )
    key = duration_key(effect_duration)
    if key not in DURATIONS:
        raise Unsupported(
            f"effect: BecomeCopy with unsupported duration {effect_duration!r}",
            "effect:BecomeCopy",
        )
    until = DURATIONS.reader(key)(effect_duration, build)
    expected_phrase = DURATION_PHRASES.get(until)
    sentence = _effect_sentence(build.description or "")
    if expected_phrase is None or not sentence or ", except" in sentence.lower():
        raise Unsupported(
            "effect: BecomeCopy wording not in whitelist",
            "effect:BecomeCopy",
        )

    raw_target = code.take("target")
    if isinstance(raw_target, dict) and raw_target.get("type") == "ParentTarget":
        raise Unsupported(
            "effect: BecomeCopy with ParentTarget",
            "effect:BecomeCopy",
        )
    copied = target(raw_target, build)
    if not copied.spec or copied.objects != "target()":
        raise Unsupported(
            "effect: BecomeCopy expected a single target permanent to copy",
            "effect:BecomeCopy",
        )

    if match := SELF_BECOMES.match(sentence):
        if match.group(2) != expected_phrase:
            raise Unsupported(
                "effect: BecomeCopy duration phrase mismatch",
                "effect:BecomeCopy",
            )
        build.add_target(copied.spec)
        return f"become_copy(this(), target(), {until})"

    if match := EACH_OTHER_CREATURE.match(sentence):
        if match.group(2) != expected_phrase:
            raise Unsupported(
                "effect: BecomeCopy duration phrase mismatch",
                "effect:BecomeCopy",
            )
        build.add_target(copied.spec)
        others = (
            "Objects::Other(&Objects::All { zone: Zone::Battlefield, "
            "filter: Filter::Types(Types::CREATURE) })"
        )
        return f"become_copy({others}, target(), {until})"

    if match := TARGET_SHAPESHIFTER.match(sentence):
        if match.group(2) != expected_phrase:
            raise Unsupported(
                "effect: BecomeCopy duration phrase mismatch",
                "effect:BecomeCopy",
            )
        build.add_target(
            "TargetSpec::one(TargetKind::Permanent, "
            "Filter::Subtype(Subtype::Shapeshifter))"
        )
        build.add_target(copied.spec)
        return f"become_copy(nth_target(0), nth_target(1), {until})"

    raise Unsupported(
        "effect: BecomeCopy wording not in whitelist",
        "effect:BecomeCopy",
    )


DURATIONS.register("UntilYourNextTurn", until_your_next_turn)
PROPERTIES.register("NotSupertype", not_supertype)
EFFECTS.register("BecomeCopy", become_copy)
