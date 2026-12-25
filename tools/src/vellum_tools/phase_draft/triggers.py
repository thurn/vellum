"""Triggered abilities, keyed by the trigger's `mode`."""

from __future__ import annotations

from dataclasses import replace
from typing import cast

from .ability_conditions import gate, gated
from .build import Ability, Build
from .modal_words import header, paragraph
from .node import Json, Node, Unsupported, tag
from . import amounts
from .registry import (
    CONDITIONS,
    CONSTRAINTS,
    GATES,
    TRIGGER_QUALIFIERS,
    TRIGGER_WRAPPERS,
    TRIGGERS,
    TriggerReader,
)

__all__ = ["TRIGGERS", "TriggerReader", "abilities", "triggered"]

# Modes whose reader takes the constraint itself.
READS_CONSTRAINT: frozenset[str] = frozenset({"Phase", "Drawn"})

# Limits of a cast trigger that its wording holds, so its reader takes them.
CAST_LIMITS: frozenset[str] = frozenset(
    {"NthSpellThisTurn", "OnlyDuringYourTurn", "OnlyDuringOpponentsTurn"}
)

# The exact wording of each kind of `OncePerTurn` constraint, and its key.
ONCE_PER_TURN = (
    ("This ability triggers only once each turn", "OncePerTurn:only-once"),
    ("for the first time each turn", "OncePerTurn:first-time"),
    ("Do this only once each turn", "OncePerTurn:do-once"),
)


def triggered(value: object, build: Build | None = None) -> Ability:
    """The one ability a trigger node becomes."""
    result = abilities(value, build)
    if len(result) != 1:
        raise Unsupported("trigger: expected one ability")
    return result[0]


def abilities(value: object, build: Build | None = None) -> list[Ability]:
    """The abilities a trigger node becomes, in Oracle order.

    Phase marks an optional effect twice, on the trigger and on its `execute`. A trigger
    reader that reads the trigger's `optional` itself wraps the effect in `may`; for one
    that rejects it, the trigger is read again with only the `execute`'s mark, which
    `compose.ability` reads, so that the effect is never wrapped twice."""
    build = build if build is not None else Build()
    if has_modes(value):
        return modal(value, build)
    mark, uses = build.mark(), set(build.uses)
    try:
        return read(value, build)
    except Unsupported as error:
        once = optional_once(value)
        if once is None or not error.node_kind.endswith(".optional"):
            raise
        build.rollback(mark, uses)
        return read(once, build)


def has_modes(value: object) -> bool:
    execute = cast(Json, value).get("execute") if isinstance(value, dict) else None
    return isinstance(execute, dict) and cast(Json, execute).get("modal") is not None


def modal(value: object, build: Build) -> list[Ability]:
    """A trigger with modes. Its effects are its modes', so a reader that adds one, or
    wraps the effect it expects, would lose what it adds."""
    if cast(Json, value).get("optional", False) is not False:
        raise Unsupported("trigger: optional modes", "modal.optional")
    # Matched by its lines even when rejected, so the rejection names them.
    trigger = cast(Json, value)
    listed = cast(Json, cast(Json, trigger["execute"])["modal"]).get(
        "mode_descriptions"
    )
    words = trigger.get("description")
    if isinstance(listed, list) and isinstance(words, str):
        texts = [str(text) for text in cast(list[object], listed)]
        # Imported here: the bridge modules import this one.
        from .bridge import b14_words

        if found := header(build.oracle_lines, texts, words) or b14_words.mode_header(
            build.oracle_lines, texts, words, build.card_name
        ):
            said = b14_words.mode_texts(build.oracle_lines, found[0], texts)
            build.said = paragraph(found[0], said)
    result = read(value, build)
    if any(a.effects or ".choosing(&" not in a.builder for a in result):
        raise Unsupported("trigger: modes this event does not take", "modal.trigger")
    return result


def optional_once(value: object) -> Json | None:
    """The trigger with its own `optional` cleared, when it and its `execute` are both
    optional, or None."""
    if not isinstance(value, dict) or cast(Json, value).get("optional") is not True:
        return None
    execute = cast(Json, value).get("execute")
    if not isinstance(execute, dict) or cast(Json, execute).get("optional") is not True:
        return None
    return {**cast(Json, value), "optional": False}


def read(value: object, build: Build) -> list[Ability]:
    node = Node(value, "trigger")
    mode = node.take("mode")
    TRIGGERS.validate(mode, node)
    description = node.fields.get("description")
    build.description = description if isinstance(description, str) else ""
    condition = node.fields.get("condition")
    qualifier = f"{mode}+{tag(condition)}"
    if condition is not None and qualifier in TRIGGER_QUALIFIERS:
        result = TRIGGER_QUALIFIERS.reader(qualifier)(node, build)
        node.finish()
        return result
    return dispatch(node, build, mode)


def dispatch(node: Node, build: Build, mode: object) -> list[Ability]:
    """Reads the trigger with its mode's reader. A `TRIGGER_QUALIFIERS` reader calls this
    for a trigger that its condition alone does not make its own."""
    outer = build.trigger_mode, build.trigger_card
    build.trigger_mode = mode if isinstance(mode, str) else ""
    build.trigger_card = node.fields.get("valid_card")
    try:
        reader = TRIGGERS.reader(mode)
        for around in TRIGGER_WRAPPERS:
            reader = around(reader)
        return read_trigger(node, build, reader, mode)
    finally:
        build.trigger_mode, build.trigger_card = outer
        build.trigger_once = False


def read_trigger(
    node: Node, build: Build, reader: TriggerReader, mode: object
) -> list[Ability]:
    node.take("description")
    # A step trigger's constraint says whose step it is, so its reader takes it.
    reads_it = mode in READS_CONSTRAINT or (
        mode == "SpellCast" and tag(node.fields.get("constraint")) in CAST_LIMITS
    )
    constraint = None if reads_it else node.take("constraint")
    if constraint is not None:
        constraint_key(constraint, build.description)
    build.trigger_once = tag(constraint) == "OncePerTurn"
    condition = node.take("condition")
    if condition is not None and tag(condition) not in GATES:
        # An intervening "if" is `Ability::only_if`.
        CONDITIONS.reader(tag(condition))
    elif condition is not None:
        gate(condition, "trigger")
    result = reader(node, build)
    node.finish()
    return [
        replace(
            drafted,
            builder=intervening(
                condition, build, limited(constraint, build, drafted.builder)
            ),
        )
        for drafted in result
    ]


def intervening(condition: object, build: Build, expression: str) -> str:
    """`expression` with the trigger's intervening "if": a modifier of `GATES`, or
    `.only_if(&<condition>)`."""
    if condition is None or tag(condition) in GATES:
        return gated(condition, build, expression)
    return f"{expression}.only_if(&{amounts.condition(condition, build)})"


def constraint_key(constraint: object, description: str) -> str:
    """The `CONSTRAINTS` key of a trigger's constraint, or a rejection of the field."""
    key = tag(constraint)
    if key == "OncePerTurn":
        key = next((k for words, k in ONCE_PER_TURN if words in description), None)
        if key is None and any(k in CONSTRAINTS for _, k in ONCE_PER_TURN):
            raise Unsupported(
                "trigger.constraint: unknown OncePerTurn wording",
                "constraint:OncePerTurn",
            )
    if key not in CONSTRAINTS:
        raise Unsupported(
            f"trigger.constraint: unsupported value {constraint!r}",
            "trigger.constraint",
        )
    return str(key)


def limited(constraint: object, build: Build, expression: str) -> str:
    if constraint is None:
        return expression
    reader = CONSTRAINTS.reader(constraint_key(constraint, build.description))
    return reader(Node(constraint, "constraint"), build, expression)


from . import trigger_events  # noqa: E402,F401  (registers the event readers)
