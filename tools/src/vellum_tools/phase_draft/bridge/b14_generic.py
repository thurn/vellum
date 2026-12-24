"""`GenericEffect`s that Vellum says as several instructions, or under a condition, and
more sentences that mean this permanent.

- Several static abilities in one effect ("can't attack or block") are one instruction
  each, in order. A target is chosen once.
- A static's own condition ("creatures you control gain indestructible until end of turn
  if ..") is checked as the effect resolves: `if_then(..)`.
- "It gains first strike." with no stated duration lasts for good (CR 611.2a).
- "Can attack this turn as though it didn't have defender", "can block any number of
  creatures this turn" and "doesn't untap for as long as you control this" are rule
  changes for a while.

A shape with no vocabulary, or a rule the engine asks of only one creature ("creatures
can't block this turn"), is refused as `GenericEffect:<mode>` or by the reader of its
mode.
"""

from __future__ import annotations

import copy
import re
from dataclasses import replace

from ..amounts import condition as read_condition
from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items
from ..registry import (
    DURATIONS,
    EFFECTS,
    FACE_FINISHERS,
    GENERIC_EFFECT_MODES,
    SELF_SUBJECTS,
    Reader,
)
from ..statics import generic_effect
from ..statics_rules import rule

THIS = r"(?:~|[Tt]his creature)"
# Sentences in which "it", or the subject, is this permanent, whatever other object they
# name.
NAMES_THIS: tuple[re.Pattern[str], ...] = tuple(
    re.compile(pattern)
    for pattern in (
        rf"\bhave {THIS}'s base\b",
        rf"(?:^|[,:.] ){THIS} has base\b",
        rf"(?:^|[,:.] ){THIS}'s base power\b",
        rf"\b[Ii]f {THIS} (?:is an? [\w ]+|isn't a creature), (?:it|he|she) becomes\b",
        rf"\bcounters are put on {THIS}, (?:it|he|she) gains\b",
    )
)
IF: re.Pattern[str] = re.compile(r"\bif\b", re.I)
AS_LONG_AS: re.Pattern[str] = re.compile(r"\bas long as\b", re.I)
# Modifications that change which objects a later static of the same effect would name.
TYPE_CHANGES: frozenset[str] = frozenset(
    {"AddType", "RemoveType", "SetBasicLandType", "AddSubtype"}
)


def names_this(description: str) -> bool:
    return any(pattern.search(description) for pattern in NAMES_THIS)


def mode_tag(grant: object) -> str:
    mode = grant.get("mode") if isinstance(grant, dict) else None
    if isinstance(mode, dict) and len(mode) == 1:
        return str(next(iter(mode)))
    return str(mode)


def copied(code: Node, **changes: object) -> Node:
    """The effect node with `changes`, to be read and checked on its own."""
    return Node({**copy.deepcopy(code.fields), **changes}, code.path)


def read_part(part: Node, build: Build, read: Reader) -> str:
    result = read(part, build)
    part.finish()
    return result


def several(code: Node, build: Build, statics: list[object], read: Reader) -> str:
    """One instruction for each static ability."""
    grants = [g for g in statics if isinstance(g, dict)]
    affected = [g.get("affected") for g in grants]
    changed = {
        m.get("type")
        for g in grants
        for m in items(g.get("modifications", []))
        if isinstance(m, dict)
    }
    if len(grants) != len(statics) or (
        changed & TYPE_CHANGES and any(a != affected[0] for a in affected)
    ):
        raise Unsupported(
            "GenericEffect: statics that depend on each other",
            "GenericEffect.static_abilities",
        )
    parts: list[str] = []
    for index, grant in enumerate(grants):
        changes: dict[str, object] = {"static_abilities": [grant]}
        # The target is chosen once: later statics are about the same one.
        if index and code.fields.get("target") not in (None, {"type": "SelfRef"}):
            changes["target"] = {"type": "ParentTarget"}
        parts.append(read_part(copied(code, **changes), build, read))
    for key in list(code.fields):
        code.take(key)
    return f"sequence(&[{', '.join(parts)}])"


def conditioned(
    code: Node, build: Build, grant: dict[str, object], read: Reader
) -> str:
    description = build.description
    if not IF.search(description) or AS_LONG_AS.search(description):
        raise Unsupported(
            'generic static.condition: not an "if" checked as it resolves',
            "generic_static.condition@text",
        )
    part = copied(code, static_abilities=[{**grant, "condition": None}])
    then = read_part(part, build, read)
    condition = read_condition(grant["condition"], build)
    for key in list(code.fields):
        code.take(key)
    return f"if_then({condition}, &{then})"


def lasts_for_good(code: Node, build: Build, grant: dict[str, object]) -> bool:
    return (
        code.fields.get("duration") is None
        and build.scope.duration is None
        and grant.get("mode") == "Continuous"
        and grant.get("affected") == {"type": "ParentTarget"}
        and grant.get("condition") is None
    )


def lasting(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        statics = items(code.fields.get("static_abilities", []))
        if len(statics) > 1 and not build.scope.all_players:
            return several(code, build, statics, read)
        grant = statics[0] if len(statics) == 1 else None
        if not isinstance(grant, dict):
            return previous(code, build)
        if grant.get("condition") is not None and not build.scope.all_players:
            return conditioned(code, build, grant, read)
        if lasts_for_good(code, build, grant):
            code.take("duration")
            return generic_effect(code, build, "Permanent")
        mode = mode_tag(grant)
        # The waiver's reader expects no modification beside the mode that says it.
        if mode == "CanAttackWithDefender" and grant.get("modifications") == [
            {"type": "AddStaticMode", "mode": mode}
        ]:
            code.fields["static_abilities"] = [{**grant, "modifications": []}]
        try:
            return previous(code, build)
        except Unsupported as error:
            if str(error) != "effect: unsupported GenericEffect":
                raise
            kind = f"GenericEffect:{mode}"
            raise Unsupported(f"{kind}: no reader", kind) from error

    return read


def closing(text: str, start: int) -> int:
    """The index of the parenthesis that closes the call whose arguments start at
    `start`."""
    depth = 0
    for index in range(start, len(text)):
        if text[index] in "([{":
            depth += 1
        elif text[index] in ")]}":
            if depth == 0:
                return index
            depth -= 1
    return len(text)


def checked_once(expression: str) -> str:
    """`if_then(c, &if_then(c, &effect))` with one check. Phase writes a condition both
    on a link of a chain and on the static ability the link grants."""
    start = expression.find("if_then(")
    while start >= 0:
        arguments = start + len("if_then(")
        end = closing(expression, arguments)
        body = expression[arguments:end]
        condition, found, then = body.partition(", &if_then(")
        twice = f"{condition}, &"
        if found and then.startswith(twice):
            inner = then.removeprefix(twice).removesuffix(")")
            expression = (
                f"{expression[:arguments]}{condition}, &{inner}{expression[end:]}"
            )
        start = expression.find("if_then(", arguments)
    return expression


def conditions_once(
    face: Json, abilities: list[Ability], build: Build
) -> list[Ability]:
    # An unchanged ability stays the same object, which the audits compare.
    finished: list[Ability] = []
    for ability in abilities:
        effects = tuple(checked_once(e) for e in ability.effects)
        changed = effects != tuple(ability.effects)
        finished.append(replace(ability, effects=effects) if changed else ability)
    return finished


def block_any_number(code: Node, build: Build) -> str:
    """ "Target creature can block any number of creatures this turn."."""
    from . import b13_generic

    kind = "ExtraBlockers"
    objects, mode, until = b13_generic.objects_grant(code, build, kind)
    fields = b13_generic.fields_of(mode, kind)
    if fields.take("count") is not None:
        raise Unsupported(
            f"{kind}: a number of extra blockers", "GenericEffect:ExtraBlockers.count"
        )
    fields.finish()
    what = f"Governed::BlockAnyNumber({objects})"
    return f"change_rule(&{rule(what, 'AsUsual')}, {until})"


def held_untap(previous: Reader) -> Reader:
    """ "Doesn't untap .. for as long as you control [this]"."""

    def read(code: Node, build: Build) -> str:
        if code.fields.get("duration") != "WhileControllingHost":
            return previous(code, build)
        from . import b13_generic

        kind = "CantUntap"
        objects, mode, until = b13_generic.objects_grant(code, build, kind)
        if mode != kind:
            raise Unsupported(f"{kind}: mode {mode!r}", f"{kind}.mode")
        what = f"Governed::UntapInUntapStep({objects})"
        return f"change_rule(&{rule(what, 'Never')}, {until})"

    return read


def while_you_control(value: object, build: Build) -> str:
    if not re.search(r"\bfor as long as you control\b", build.description):
        raise Unsupported(
            "duration: WhileControllingHost with another wording",
            "duration:WhileControllingHost",
        )
    return "Duration::WhileSource(SourceBound::YOU_CONTROL)"


FACE_FINISHERS.add(conditions_once)
SELF_SUBJECTS.add(names_this)
DURATIONS.register("WhileControllingHost", while_you_control)
GENERIC_EFFECT_MODES.register("ExtraBlockers", block_any_number)
