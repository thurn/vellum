"""Delayed triggered abilities: Phase's `CreateDelayedTrigger` effect, and the timing a
parse dropped from a sentence such as "Draw a card at the beginning of the next turn's
upkeep."

A delayed ability is one of the face's abilities, listed after the card's own, and the
effect that makes it is `delay(<its index>)` (`effect/build/flow.rs`). Its index is not
known while one ability is read, so the reader appends the ability to `Build.delayed` and
writes `delay($DELAYED<k>)` for the `k`th of them; `draft.definition` replaces each
placeholder with the index the ability gets.
"""

from __future__ import annotations

import json
import re
from collections.abc import Callable

from . import engine_forms, refused
from .build import Ability, Build
from .node import Node, Unsupported, node_kind

# The placeholder for the index of the `k`th ability of `Build.delayed`.
PLACEHOLDER = "$DELAYED"
PLACED: re.Pattern[str] = re.compile(r"\$DELAYED(\d+)")

# Each wording of a delayed trigger's timing: the Phase condition it is (its `type` and
# `phase`) and the Vellum trigger. Phase writes "the next turn's upkeep" and "the next
# upkeep" alike, so the wording decides between them.
TIMINGS: dict[str, tuple[str, str, str]] = {
    "at the beginning of the next turn's upkeep": (
        "AtNextPhase",
        "Upkeep",
        "Trigger::next_turn_step(TurnStep::Upkeep)",
    ),
    "at the beginning of the next upkeep": (
        "AtNextPhase",
        "Upkeep",
        "Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next()",
    ),
    "at the beginning of the next end step": (
        "AtNextPhase",
        "End",
        "Trigger::step(TurnStep::End, Players::EachPlayer).next()",
    ),
    "at end of combat": (
        "AtNextPhase",
        "EndCombat",
        "Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next()",
    ),
    "at the beginning of your next upkeep": (
        "AtNextPhaseForPlayer",
        "Upkeep",
        "Trigger::step(TurnStep::Upkeep, Players::You).next()",
    ),
    "at the beginning of your next end step": (
        "AtNextPhaseForPlayer",
        "End",
        "Trigger::step(TurnStep::End, Players::You).next()",
    ),
}
# Any wording of a delayed timing in the middle of an ability's text, including ones
# `TIMINGS` does not list, so that a dropped one is never missed.
LATER: re.Pattern[str] = re.compile(
    r"\bat (?:the beginning of [^,.;]*?\bnext\b[^,.;]*?(?:upkeep|step|phase|turn)(?![\w'])"
    r"|the beginning of the end step|end of combat)",
    re.IGNORECASE,
)
# An ability word or a trigger's own timing opens the text, and is not a delayed one.
OPENING: re.Pattern[str] = re.compile(r"^(?:[^.—]*? — )?")
# A Phase reference to an object or player of the ability that makes the delayed one,
# which a delayed ability would have to carry (`delay_with`).
CARRIED: re.Pattern[str] = re.compile(
    r'"(?:ParentTarget\w*|Triggering\w*|Tracked\w*|Remembered\w*)"'
)

Read = Callable[..., str]
AbilityReader = Callable[..., Ability]


def later_timings(description: str) -> list[str]:
    """The delayed timings an ability's Oracle text says, lowercased, other than one that
    opens it ("At the beginning of the next end step, ..." on a trigger is its own)."""
    start = OPENING.match(description)
    opening = start.end() if start else 0
    return [
        found[0].lower()
        for found in LATER.finditer(description)
        if found.start() != opening
    ]


def hoist(trigger: str, drafted: Ability, build: Build) -> str:
    """Lists `drafted`'s effects as a delayed ability with `trigger`, and returns the
    effect that makes it."""
    build.delayed.append(
        Ability(
            f"Ability::triggered(&{trigger})", drafted.effects, drafted.targets
        ).expression()
    )
    return f"delay({PLACEHOLDER}{len(build.delayed) - 1})"


def dropped(
    raw: object,
    body: Node,
    duration: object,
    child: object,
    trigger: str,
    build: Build,
    read: Read,
) -> str | None:
    """The `delay(..)` of an ability whose Oracle text says a delayed timing that Phase
    left out, or None when Phase kept every one. Phase parses "Draw a card at the
    beginning of the next turn's upkeep." as a plain draw. Only that shape is read: a
    whole ability that is one instruction ending with a timing `TIMINGS` lists. Any other
    ability that says more timings than it has `CreateDelayedTrigger` nodes is rejected,
    so that no draft does later what its card says to do now."""
    # The bridge module is imported when a translation runs, as it imports this package.
    from .bridge.b15_delayed import unquoted

    description = unquoted(build.description, raw)
    timings = later_timings(description)
    made = json.dumps(raw).count('"CreateDelayedTrigger"')
    if len(timings) <= made:
        return None
    opening = OPENING.match(description)
    sentence = description[opening.end() if opening else 0 :]
    phrase = timings[0]
    if (
        trigger
        or made
        or child is not None
        or duration is not None
        or len(timings) != 1
        or phrase not in TIMINGS
        or sentence.count(".") != 1
        or not sentence.lower().endswith(f" {phrase}.")
    ):
        raise Unsupported(
            "ability.description: a delayed timing the parse dropped",
            "ability.description@dropped-delay",
        )
    # The delayed ability chooses its own targets when it triggers (CR 603.3d).
    outer = build.targets
    build.targets = []
    try:
        expression = read(body, build, None)
        targets = tuple(build.targets)
    finally:
        build.targets = outer
    return hoist(TIMINGS[phrase][2], Ability("", (expression,), targets), build)


def worded_timing(node: Node, build: Build) -> str:
    """The trigger of the step a `CreateDelayedTrigger` waits for, which the ability's text
    must say."""
    if build.scope.duration is not None:
        raise Unsupported(
            "CreateDelayedTrigger: a duration", "CreateDelayedTrigger.duration"
        )
    if node.take("uses_tracked_set") is not False:
        raise Unsupported(
            "CreateDelayedTrigger: the delayed ability acts on what was tracked",
            "CreateDelayedTrigger.uses_tracked_set",
        )
    condition = Node(node.take("condition"), "CreateDelayedTrigger.condition")
    kind = condition.take("type")
    if kind not in ("AtNextPhase", "AtNextPhaseForPlayer"):
        raise Unsupported(
            f"CreateDelayedTrigger.condition: unsupported {kind!r}",
            node_kind("CreateDelayedTrigger.condition", kind),
        )
    phase = condition.take("phase")
    if kind == "AtNextPhaseForPlayer":
        # Player 0 is the controller: "your next upkeep".
        condition.expect("player", 0, required=True)
    condition.finish()
    worded = [
        TIMINGS[phrase][2]
        for phrase in later_timings(build.description)
        if TIMINGS.get(phrase, ("", "", ""))[:2] == (kind, phase)
    ]
    if len(set(worded)) != 1:
        raise Unsupported(
            "CreateDelayedTrigger.condition: the text does not say this timing",
            "CreateDelayedTrigger.condition@wording",
        )
    return worded[0]


def create(node: Node, build: Build, ability: AbilityReader) -> str:
    """Phase's `CreateDelayedTrigger` at a step: the delayed ability its `effect` is, with
    the trigger its `condition` and the ability's wording name. Delays on an event
    ("When that creature dies this turn"), and ones whose ability names what the ability
    that made it acted on, need the delayed ability to carry an object, and are rejected.
    """
    timing = worded_timing(node, build)
    nested = node.take("effect")
    if CARRIED.search(json.dumps(nested)):
        raise Unsupported(
            "CreateDelayedTrigger.effect: names what the ability acted on",
            "CreateDelayedTrigger.effect@carried",
        )
    # The delayed ability has its own targets, chosen when it triggers (CR 603.3d).
    outer = build.targets
    build.targets = []
    try:
        drafted = ability(nested, build, "Ability::triggered", parent=True)
    finally:
        build.targets = outer
    return hoist(timing, drafted, build)


# The effect constructors whose first argument is the index of one of the face's abilities
# (`effect/build/flow.rs`), and `reflexive`, whose last argument is.
FIRST_INDEX: re.Pattern[str] = re.compile(
    r"\b(?:delay|delay_carrying|delay_with|grant_trigger|reflexive_always)\((\d+)\b"
)
LAST_INDEX: re.Pattern[str] = re.compile(r"\breflexive\((?:[^;]*?), (\d+)\)")


REFLEXIVE_ABILITY = "Ability::triggered(&Trigger::REFLEXIVE)"
STATIC_NAME: re.Pattern[str] = re.compile(r"static (\w+):")


def paired(listed: list[str]) -> list[str]:
    """Each `reflexive(..)` naming the reflexive ability listed right after its own. A
    reader counts that index in the order it reads Phase's lists, which the face's order
    can differ from."""
    for position, text in enumerate(listed):
        found = LAST_INDEX.search(text)
        after = position + 1
        if found is None or after >= len(listed):
            continue
        if not listed[after].startswith(REFLEXIVE_ABILITY):
            continue
        listed[position] = f"{text[: found.start(1)]}{after}{text[found.end(1) :]}"
    return listed


def paired_statics(statics: list[str], listed: list[str]) -> list[str]:
    """`paired` for a `reflexive(..)` in a static that several abilities share, as the two
    triggers of "whenever this enters and at the beginning of your end step" do: it names
    the reflexive ability listed after the last of them."""
    for position, text in enumerate(statics):
        found = LAST_INDEX.search(text)
        name = STATIC_NAME.match(text)
        if found is None or name is None:
            continue
        users = [
            at
            for at, ability in enumerate(listed)
            if re.search(rf"\b{name[1]}\b", ability)
        ]
        after = users[-1] + 1 if users else len(listed)
        if after < len(listed) and listed[after].startswith(REFLEXIVE_ABILITY):
            statics[position] = f"{text[: found.start(1)]}{after}{text[found.end(1) :]}"
    return statics


def placed(
    own: list[str], delayed: list[str], statics: list[str] | None = None
) -> list[str]:
    """The face's abilities: `own`, then the abilities of `delayed` in order, with every
    placeholder, there and in the card-local `statics` that abilities share, replaced by the
    index its ability gets. Raises `Unsupported` when an
    ability refers to an index the face does not have: the generated file would panic when
    the definition is evaluated at compile time."""

    def resolved(text: str) -> str:
        def index(found: re.Match[str]) -> str:
            if int(found[1]) >= len(delayed):
                raise Unsupported(
                    f"delayed ability {found[1]} was never hoisted", "ability:index"
                )
            return str(len(own) + int(found[1]))

        return PLACED.sub(index, text)

    listed = paired([resolved(text) for text in [*own, *delayed]])
    if statics is not None:
        statics[:] = paired_statics([resolved(text) for text in statics], listed)
        statics[:] = [engine_forms.respelled(text) for text in statics]
    listed = [engine_forms.respelled(text) for text in listed]
    for text in [*listed, *(statics or [])]:
        refused.check(text)
    # The definition check refuses a `reflexive(..)` of any other ability, but drafts are
    # rendered without it, and a trigger naming itself has no end.
    for text in [*listed, *(statics or [])]:
        for found in LAST_INDEX.finditer(text):
            at = int(found[1])
            if at >= len(listed) or "Trigger::REFLEXIVE" not in listed[at]:
                raise Unsupported(
                    f"ability index {at} is not a reflexive ability", "ability:index"
                )
    for text in listed:
        for pattern in (FIRST_INDEX, LAST_INDEX):
            for found in pattern.finditer(text):
                if int(found[1]) >= len(listed):
                    raise Unsupported(
                        f"ability index {found[1]} but the face has {len(listed)} abilities",
                        "ability:index",
                    )
    return listed
