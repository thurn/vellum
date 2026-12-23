"""Trigger conditions Phase wraps in `EventTime`: part of the trigger event itself, checked
once when the event happens and never again on resolution (CR 603.2), unlike an intervening
"if" (CR 603.4). No reader here drafts `only_if`.

`TRIGGER_QUALIFIERS` keys them as `"<mode>+EventTime"`, and there are three shapes:

- `StateCondition`: the condition is the whole event of a state trigger (CR 603.8), "When you
  control no Islands", `Trigger::state(&<condition>)`.
- `AttackersDeclaredCount` on `YouAttack`, "Whenever you attack with three or more creatures":
  `Trigger::attack_with(Players::You, <attackers>, Declared::at_least(3))`, or `exactly`.
  A count of another player's attackers, or of those attacking a player, is rejected.
- "Whenever [event] while [condition]" and "... during [time]": the mode's own reader reads the
  event from the text without that clause, and `.triggers_while(&<condition>)` adds it.
"""

from __future__ import annotations

import re
from dataclasses import replace

from .. import triggers
from ..amounts import condition
from ..build import Ability, Build
from ..compose import ability
from ..effects_players import counter_name
from ..node import Node, Unsupported, items, number as whole, tag
from ..registry import TRIGGER_QUALIFIERS, TRIGGERS, TriggerReader
from ..targets import filter_of
from .b2_attackers_count import YOU_ATTACKING, common, number
from .b5_turn_points import during
from .b7_triggers_events import SELF, constant, finish

# The modes Phase wraps a condition of. `triggers` has a reader for `StateCondition` only
# through this module.
MODES: tuple[str, ...] = (
    "Attacks",
    "AttackersDeclared",
    "AttacksOrBlocks",
    "Blocks",
    "ChangesZone",
    "ChangesZoneAll",
    "Cycled",
    "DamageDone",
    "DamageDoneOnceByController",
    "DamageReceived",
    "Discarded",
    "Phase",
    "Sacrificed",
    "SpellCast",
    "StateCondition",
    "Taps",
    "TapsForMana",
    "Untaps",
    "YouAttack",
)

# The clause of the event that says the condition.
CLAUSE: re.Pattern[str] = re.compile(r" (?:while|during) [^,]+(?=,)")
# The "during ..." clauses, with the `EventTime` condition each must come with.
DURING: dict[str, tuple[object, str]] = {
    " during your turn": (
        {"type": "DuringPlayersTurn", "player": {"type": "Controller"}},
        "Condition::TurnOf(Players::You)",
    ),
    " during combat": (
        {
            "type": "CurrentPhaseIs",
            "phases": [
                "BeginCombat",
                "DeclareAttackers",
                "DeclareBlockers",
                "CombatDamage",
                "EndCombat",
            ],
        },
        during(None, "Phase(TurnPhase::Combat)"),
    ),
    " during the declare attackers step": (
        {"type": "CurrentPhaseIs", "phases": ["DeclareAttackers"]},
        during(None, "Step(TurnStep::DeclareAttackers)"),
    ),
}
# The conditions a "while" clause can carry.
WHILE: frozenset[str] = frozenset(
    {"ControlsNone", "ControlsType", "HasCounters", "IsMonarch", "QuantityComparison"}
)
# Phase's comparison of a stat, as the property the stat readers take.
STAT_PROPERTIES: frozenset[str] = frozenset(
    {"PowerGE", "PowerLE", "ToughnessGE", "ToughnessLE"}
)


def stat_properties(value: object) -> object:
    """`value` with each `PtComparison` of a current power or toughness written as the
    `PowerGE`-style property. Any other comparison stays, for the filter reader to reject.
    """
    if isinstance(value, list):
        return [stat_properties(item) for item in items(value)]
    if not isinstance(value, dict):
        return value
    node = {str(key): stat_properties(child) for key, child in value.items()}
    kind = f"{node.get('stat')}{node.get('comparator')}"
    if (
        set(node) == {"type", "stat", "scope", "comparator", "value"}
        and node["type"] == "PtComparison"
        and node["scope"] == "Current"
        and kind in STAT_PROPERTIES
    ):
        return {"type": kind, "value": node["value"]}
    return node


def has_counters(value: object) -> str:
    """`HasCounters`: the source has at least `minimum` counters of one kind, or none."""
    node = Node(value, "condition:EventTime.HasCounters")
    node.expect("type", "HasCounters", required=True)
    counters = Node(node.take("counters"), "condition:EventTime.HasCounters.counters")
    counters.expect("type", "OfType", required=True)
    kind = counter_name(counters.take("data"))
    counters.finish()
    least = whole(node.take("minimum"), 0, 10_000)
    most = node.take("maximum")
    node.finish()
    if least == 0 and most == 0:
        comparison = "Equal"
    elif least > 0 and most is None:
        comparison = "AtLeast"
    else:
        raise Unsupported(
            "HasCounters: neither a least number nor none",
            "condition:EventTime.HasCounters.maximum",
        )
    return (
        f"Condition::Compare(Amount::Counters(Objects::This, {kind}), "
        f"Comparison::{comparison}, Amount::Fixed({least}))"
    )


def held(value: object, build: Build) -> str:
    """The `Condition` of a state trigger or a "while" clause."""
    kind = tag(value)
    if kind not in WHILE:
        raise Unsupported(
            f"EventTime: unsupported condition {value!r}", f"condition:EventTime.{kind}"
        )
    if kind == "HasCounters":
        return has_counters(value)
    return condition(stat_properties(value), build)


def state(node: Node, inner: object, build: Build) -> list[Ability]:
    node.path = "triggers:StateCondition"
    node.take("description")
    node.expect("constraint", None)
    node.expect("valid_card", SELF, required=True)
    expression = held(inner, build)
    return finish(node, build, constant(f"state(&{expression})"))


def attackers(node: Node, build: Build) -> str:
    """The filter of the creatures the count is of, from `valid_card`."""
    subject = Node(node.take("subject"), "condition:EventTime.subject")
    subject.expect("type", "Controller", required=True)
    subject.expect("scope", "You", required=True)
    counted = subject.take("filter")
    subject.finish()
    return (
        "creature()"
        if counted is None
        else filter_of(Node(counted, "condition:EventTime.subject.filter"), build)
    )


def attacked_with(node: Node, inner: object, build: Build) -> list[Ability]:
    """`AttackersDeclaredCount`: "Whenever you attack with N or more creatures"."""
    count_node = Node(inner, "condition:EventTime")
    count_node.take("type")
    subject = count_node.fields.get("subject")
    if not isinstance(subject, dict) or subject.get("type") != "Controller":
        raise Unsupported(
            f"AttackersDeclaredCount: unsupported subject {subject!r}",
            f"condition:EventTime.{tag(subject)}",
        )
    counted = subject.get("filter")
    common(node, True)
    node.expect("valid_card", counted)
    node.expect("valid_target", YOU_ATTACKING, required=True)
    filtered = attackers(count_node, build)
    comparator = count_node.take("comparator")
    count = whole(count_node.take("count"), 1, 30)
    count_node.finish()
    spelled = number(count)
    if comparator == "GE":
        declared, words = f"Declared::at_least({count})", f"{spelled} or more "
    elif comparator == "EQ":
        declared, words = f"Declared::exactly({count})", f"exactly {spelled} "
    else:
        raise Unsupported(
            f"AttackersDeclaredCount: comparator {comparator!r}",
            "condition:EventTime.comparator",
        )
    if not re.match(f"When(?:ever)? you attack with {words}", build.description):
        raise Unsupported(
            "trigger.description: unexpected wording",
            "description@AttackersDeclaredCount",
        )
    trigger = f"Trigger::attack_with(Players::You, {filtered}, {declared})"
    return [ability(node.take("execute"), build, f"Ability::triggered(&{trigger})")]


def qualified(node: Node, inner: object, mode: str, build: Build) -> list[Ability]:
    """ "Whenever [event] while [condition]": the event's own reader, then the clause."""
    text = build.description
    found = CLAUSE.findall(text)
    if len(found) != 1:
        raise Unsupported(
            'EventTime: no one "while" or "during" clause',
            "description@EventTime",
        )
    clause = found[0]
    if clause.startswith(" while "):
        expression = held(inner, build)
    elif clause in DURING and DURING[clause][0] == inner:
        expression = DURING[clause][1]
    else:
        raise Unsupported(
            f"EventTime: unsupported clause {clause!r}",
            f"condition:EventTime.{tag(inner)}",
        )
    # A permanent that has left the battlefield is read as it last was, which no condition
    # on the source says it does.
    if ("Objects::This" in expression or "this()" in expression) and node.fields.get(
        "origin"
    ) == "Battlefield":
        raise Unsupported(
            "EventTime: a condition of a source that leaves",
            "condition:EventTime.departed-source",
        )
    build.description = text.replace(clause, "")
    node.fields["description"] = build.description
    node.fields["condition"] = None
    outer = build.trigger_mode, build.trigger_card
    build.trigger_mode, build.trigger_card = mode, node.fields.get("valid_card")
    try:
        drafted = triggers.read_trigger(node, build, TRIGGERS.reader(mode), mode)
    finally:
        build.trigger_mode, build.trigger_card = outer
        build.trigger_once = False
        # The ability's text is the whole line, clause and all.
        build.description = text
    builder = drafted[0].builder
    if len(drafted) != 1 or ".only_if(" in builder or ".triggers_while(" in builder:
        raise Unsupported(
            "EventTime: the ability already has a condition",
            "condition:EventTime.second",
        )
    return [replace(drafted[0], builder=f"{builder}.triggers_while(&{expression})")]


def event_time(mode: str) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        wrapper = Node(node.take("condition"), "condition:EventTime")
        wrapper.take("type")
        inner = wrapper.take("condition")
        wrapper.finish()
        if mode == "StateCondition":
            return state(node, inner, build)
        if tag(inner) == "AttackersDeclaredCount":
            if mode != "YouAttack":
                raise Unsupported(
                    "AttackersDeclaredCount: not on YouAttack",
                    f"condition:EventTime.{mode}",
                )
            return attacked_with(node, inner, build)
        return qualified(node, inner, mode, build)

    return read


for _mode in MODES:
    TRIGGER_QUALIFIERS.register(f"{_mode}+EventTime", event_time(_mode))
