"""Readers for "for the first time each turn" (`Limit::FirstTimeEachTurn`) and valiant.

Phase folds three different rules into `constraint: OncePerTurn`, which
`triggers.constraint_key` tells apart by the ability's wording. This module reads the one
that says "for the first time each turn", and the two trigger modes of its keystones:
`BecomesTarget` on the permanent with the ability, as Heartfire Hero's and Seedglaive
Mentor's valiant, and `LifeGained` for its controller, as Attended Healer's.

Phase drops two clauses these abilities print: the "you control" of "a spell or ability you
control" (`valid_source` is null) and the "Valiant —" ability word, which is only in the
face's Oracle text. Each is decided from an exact phrasing and anything else is rejected.
"""

from __future__ import annotations

import re
from dataclasses import replace

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported
from ..registry import CONSTRAINTS, TRIGGERS

# Each trigger head a first-time constraint may follow, with the words of its trigger
# condition: "Whenever [condition] for the first time each turn, ...". The subject of a
# `SelfRef` trigger is "this creature" or the card's name.
FIRST_TIME_HEADS: dict[str, re.Pattern[str]] = {
    "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))": (
        re.compile(
            r"Whenever [^,]+ becomes the target of a spell or ability you control"
        )
    ),
    "Ability::triggered(&Trigger::YOU_GAIN_LIFE)": re.compile("Whenever you gain life"),
    "Ability::triggered(&Trigger::ATTACKS)": re.compile(
        r"(?:Whenever|When) [^,]+? attacks"
    ),
}

VALIANT = "Valiant — "


def opens(
    description: str, condition: re.Pattern[str], first: bool | None = None
) -> bool:
    """Whether `description` is `condition` followed by its comma, or by "for the first time
    each turn" and the comma (only that when `first`, only the comma when `first` is
    false): no other words may qualify the trigger condition."""
    rests = {
        None: ("", " for the first time each turn"),
        True: (" for the first time each turn",),
        False: ("",),
    }[first]
    return any(
        re.match(f"{condition.pattern}{re.escape(rest)}, ", description)
        for rest in rests
    )


def first_time(node: Node, build: Build, expression: str) -> str:
    """`.first_time_each_turn()` on a trigger whose first time the engine records."""
    node.expect("type", "OncePerTurn")
    node.finish()
    for head, words in FIRST_TIME_HEADS.items():
        if expression.startswith(head) and opens(build.description, words, first=True):
            return f"{expression}.first_time_each_turn()"
    named = re.search(r"&Trigger::(\w+)", expression)
    raise Unsupported(
        'constraint: "for the first time each turn" on an unsupported trigger',
        "constraint:OncePerTurn:first-time." + (named.group(1) if named else "other"),
    )


def becomes_target(node: Node, build: Build) -> list[Ability]:
    """ "Whenever this creature becomes the target of a spell or ability you control", the
    only wording read; with "Valiant —" before it on its Oracle line, valiant."""
    if (
        node.fields.get("valid_card") != {"type": "SelfRef"}
        or node.fields.get("valid_source") is not None
    ):
        # Imported here: the bridge modules import in name order.
        from .b13_trigsubj import targeted

        return targeted(node, build)
    if " you control" not in build.description.split(", ")[0]:
        from .b13_events import targeted_self

        return targeted_self(node, build)
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_target", None)
    node.expect("valid_source", None)
    node.expect("batched", False)
    description = build.description
    head = "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))"
    if not opens(description, FIRST_TIME_HEADS[head]):
        raise Unsupported(
            "trigger.BecomesTarget: unsupported wording",
            "trigger:BecomesTarget.wording",
        )
    drafted = ability(node.take("execute"), build, head)
    if f"{VALIANT}{description}" in build.oracle_lines:
        return [replace(drafted, builder=f"{drafted.builder}.valiant()")]
    if any(
        line.startswith(VALIANT) and line.endswith(description)
        for line in build.oracle_lines
    ):
        raise Unsupported(
            "trigger.BecomesTarget: valiant on another line",
            "trigger:BecomesTarget.valiant",
        )
    return [drafted]


def life_gained(node: Node, build: Build) -> list[Ability]:
    """ "Whenever you gain life": the ability's controller, which Phase leaves unnamed."""
    node.expect("valid_card", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_target", None)
    node.expect("valid_source", None)
    node.expect("batched", False)
    head = "Ability::triggered(&Trigger::YOU_GAIN_LIFE)"
    if not opens(build.description, FIRST_TIME_HEADS[head]):
        raise Unsupported(
            "trigger.LifeGained: unsupported wording", "trigger:LifeGained.wording"
        )
    return [ability(node.take("execute"), build, head)]


CONSTRAINTS.register("OncePerTurn:first-time", first_time)
TRIGGERS.register("BecomesTarget", becomes_target)
TRIGGERS.register("LifeGained", life_gained)
