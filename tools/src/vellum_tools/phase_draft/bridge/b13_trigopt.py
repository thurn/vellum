"""Readers of the limits on when a trigger counts, and of an optional trigger's effect.

`NthSpellThisTurn` is "Whenever you cast your second spell each turn": a `CastNumber` of
the cast trigger, `ByCaster` for any spell and `ByCasterMatching` for "your first
noncreature spell". `OnlyDuringYourTurn` is "during your turn", said by
`Ability::triggers_while`. A cast trigger's wording holds its limit, so
`b2_targets_filter.spell_cast` hands the whole trigger to `limited_cast`; other modes read
`OnlyDuringYourTurn` through `CONSTRAINTS`.

The vocabulary has no "during an opponent's turn" and no count of the spells of one
player's turns, so those wordings are refused.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported, node_kind, tag
from ..registry import CONSTRAINTS
from .b2_targets_filter import cast_who, listed_spell, plain_cast, plain_spell
from .b7_triggers_events import BATTLEFIELD
from .b8_trigger_objects import ORDINALS

DURING_YOURS = " during your turn"
WHILE_YOURS = ".triggers_while(&Condition::TurnOf(Players::You))"
NTH_SPELL: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (you cast|a player casts|an opponent casts) (your|their) "
    rf"({'|'.join(ORDINALS)}) (?:(.+?) )?spell each turn$"
)


def refuse(limit: str, why: str) -> Unsupported:
    return Unsupported(
        f"trigger.constraint: {limit}: {why}",
        node_kind("constraint", f"{limit}.{why}"),
    )


def during_yours(node: Node, build: Build, expression: str) -> str:
    node.expect("type", "OnlyDuringYourTurn", required=True)
    node.finish()
    clause = build.description.split(", ")[0]
    if not clause.endswith(DURING_YOURS) or ".triggers_while(" in expression:
        raise refuse("OnlyDuringYourTurn", "wording")
    return f"{expression}{WHILE_YOURS}"


def nth_spell(node: Node, build: Build, constraint: Node) -> str:
    """The `Trigger` of "your [ordinal] [words] spell each turn"."""
    count = constraint.take("n")
    spell_filter = constraint.take("filter")
    if constraint.take("comparator") is not None:
        raise refuse("NthSpellThisTurn", "comparator")
    constraint.finish()
    found = NTH_SPELL.match(build.description.split(", ")[0])
    if found is None:
        raise refuse("NthSpellThisTurn", "wording")
    who, possessive, ordinal, words = found.groups()
    if ORDINALS[ordinal] != count or (possessive == "your") != (who == "you cast"):
        raise refuse("NthSpellThisTurn", "count")
    valid_target = node.take("valid_target")
    if who == "you cast" and valid_target == {
        "type": "Typed",
        "type_filters": [],
        "controller": "You",
        "properties": [],
    }:
        valid_target = {"type": "Controller"}
    whose = cast_who(who, valid_target)
    valid_card = node.take("valid_card")
    if whose is None or valid_card not in (None, spell_filter):
        raise refuse("NthSpellThisTurn", "disagrees")
    if words is None:
        if spell_filter is not None:
            raise refuse("NthSpellThisTurn", "filter")
        return f"Trigger::casts({whose}, Filter::Any).numbered(CastNumber::ByCaster({count}))"
    code = plain_spell(words, spell_filter) if spell_filter is not None else None
    if code is None and spell_filter is not None:
        code = listed_spell(words, spell_filter, build)
    if code is None:
        raise refuse("NthSpellThisTurn", "filter")
    return f"Trigger::casts({whose}, {code}).numbered(CastNumber::ByCasterMatching({count}))"


def limited_cast(node: Node, build: Build) -> list[Ability]:
    """A `SpellCast` trigger with a limit on which casts count."""
    constraint = Node(node.take("constraint"), "constraint")
    kind = tag(constraint.fields)
    for key, expected in (
        ("origin", None),
        ("destination", None),
        ("trigger_zones", BATTLEFIELD),
        ("phase", None),
        ("optional", False),
        ("damage_kind", "Any"),
        ("secondary", False),
        ("valid_source", None),
        ("batched", False),
        ("condition", None),
    ):
        node.expect(key, expected)
    after = ""
    if kind == "NthSpellThisTurn":
        constraint.take("type")
        trigger = nth_spell(node, build, constraint)
    elif kind == "OnlyDuringYourTurn":
        constraint.expect("type", "OnlyDuringYourTurn")
        constraint.finish()
        text = build.description
        clause = text.split(", ")[0]
        if not clause.endswith(DURING_YOURS):
            raise refuse("OnlyDuringYourTurn", "wording")
        build.description = text.replace(DURING_YOURS, "", 1)
        try:
            trigger = plain_cast(node, build)
        finally:
            build.description = text
        after = WHILE_YOURS
    else:
        raise refuse(str(kind), "no-vocabulary")
    builder = f"Ability::triggered(&{trigger}){after}"
    return [ability(node.take("execute"), build, builder)]


CONSTRAINTS.register("OnlyDuringYourTurn", during_yours)
