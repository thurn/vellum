"""The object and player that set a trigger off.

- `EventTarget`: "that creature" or "it" that became a target or was dealt damage, which the
  event records as `that_card()`. A trigger on "a spell or ability" records the spell or
  ability instead, so where the effect names the creature the trigger is
  `TriggerEvent::BecomesTarget`, and where it counters "that spell or ability" it is not.
- `TriggeringPlayer` as a controller: the controller of the spell that targeted, and the
  player dealt damage where a target is chosen among what they control.
- `TriggeringSource` of "a spell that targets this creature, put a counter on it": the
  creature, since a spell takes no counter.
- "Attacks one of your opponents", "attacks the player with the most life" and "an opponent
  gains life".

A defending player is recorded only for the attack of the permanent with the ability or the
one it is attached to, so "defending player" of another creature's attack stays refused.
"""

from __future__ import annotations

import json
import re
from dataclasses import replace

from ..build import Ability, Build, Target
from ..node import Node, Unsupported, tag
from ..registry import CONTROLLERS, TARGETS, TRIGGERS, ControllerReader
from ..registry import TargetReader, TriggerReader
from ..target_counts import TargetCounts
from . import b4_trigger_limits, b8_triggering_source
from . import b14_damagetrig as _  # noqa: F401  (registers `DamageReceived` first)
from .b7_triggers_events import finish
from .b13_controllers import carried
from .b13_players import OPENINGS, said
from .b13_trigsubj import CONTROLLER

OF_SPELL_OR_ABILITY = "BECOMES_TARGET_OF_SPELL_OR_ABILITY"
ANY_SPELL_OR_ABILITY = f"Ability::triggered(&Trigger::{OF_SPELL_OR_ABILITY})"
OF_A_SPELL: re.Pattern[str] = re.compile(r"BecomesTargetOfSpell\b|TARGET_OF_SPELL\b")
OF_AN_OBJECT: re.Pattern[str] = re.compile(r"BecomesTarget\b|BECOMES_TARGET\b")
ITS: re.Pattern[str] = re.compile(r"\b(?:that (?:creature|permanent)|it)\b")
COUNTERS_IT: re.Pattern[str] = re.compile(
    r"Whenever (?:~|this creature) becomes the target of a spell or ability"
    r" for the first time each turn,"
    r" counter that spell or ability\."
)
CHOOSES_THEIRS: re.Pattern[str] = re.compile(
    r"Whenever [^,]+ deals combat damage to a player, choose target creature that player"
    r" controls\."
)
TARGETING_CAST: re.Pattern[str] = re.compile(
    r"Whenever you cast a spell that targets (?:~|this creature),"
    r" (?:put (?:a|two|three) \+1/\+1 counters? on it|it (?:gets|gains) )"
)
ATTACKS_WHOM: re.Pattern[str] = re.compile(
    r"(?:When|Whenever) [^,]+? attacks (?P<whom>one of your opponents"
    r"|the player with the most life or tied for most life), "
)
OPPONENT_GAINS: re.Pattern[str] = re.compile(r"Whenever an opponent gains life, ")
OPPONENT: dict[str, object] = {
    "type": "Typed",
    "type_filters": [],
    "controller": "Opponent",
}


def reject(key: str, why: str) -> Unsupported:
    return Unsupported(f"target: {key}, {why}", f"target:{key}@{why}")


def event_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """The object of a "becomes the target" or "is dealt damage" trigger. The damaged
    creature of a damage trigger is `b13_dealdamage`'s."""
    mode = build.trigger_mode
    about_object = mode == "BecomesTarget" or (
        mode == "DamageReceived" and isinstance(build.trigger_card, dict)
    )
    if up_to or not about_object or not ITS.search(said(build)):
        return _event_target(node, build, up_to)
    return Target(objects="that_card()", kind="Parent")


def triggering_source(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    if (
        not up_to
        and build.trigger_mode == "SpellCast"
        and not build.links
        and TARGETING_CAST.match(said(build))
    ):
        return Target(objects="this()", kind="Parent")
    return _triggering_source(node, build, up_to)


def their_controller(build: Build, targeted: bool) -> str:
    """ "That player" of the player dealt damage, before the target is chosen."""
    if build.trigger_mode == "DamageDone" and CHOOSES_THEIRS.match(said(build)):
        return carried(build, targeted, "TriggeringPlayer", "Players::ThatPlayer")
    return _their_controller(build, targeted)


def becomes_target(node: Node, build: Build) -> list[Ability]:
    execute = json.dumps(node.fields.get("execute"))
    if COUNTERS_IT.fullmatch(build.description) and (
        node.fields.get("valid_card") == {"type": "SelfRef"}
        and node.fields.get("valid_source") is None
    ):
        return counters_that_spell(node, build)
    hoisted = len(build.statics)
    drafted = _becomes_target(node, build)
    if '"EventTarget"' not in execute:
        return drafted
    # The trigger is in the ability's builder, or in a static it was hoisted into.
    said_as = [a.builder for a in drafted] + build.statics[hoisted:]
    if '"Counter"' in execute or any(OF_A_SPELL.search(code) for code in said_as):
        raise reject("EventTarget", "SpellOrObject")
    if not any(OF_AN_OBJECT.search(recording_object(code)) for code in said_as):
        raise reject("EventTarget", "SpellOrObject")
    build.statics[hoisted:] = map(recording_object, build.statics[hoisted:])
    return [replace(a, builder=recording_object(a.builder)) for a in drafted]


def recording_object(code: str) -> str:
    """`code` with a trigger on "a spell or ability" recording the targeted object."""
    return code.replace(OF_SPELL_OR_ABILITY, "BECOMES_TARGET").replace(
        "BecomesTargetOfSpellOrAbility", "BecomesTarget"
    )


def counters_that_spell(node: Node, build: Build) -> list[Ability]:
    """ "Counter that spell or ability", whoever controls it. The trigger's once-a-turn
    constraint is added to the head by `b4_trigger_limits`."""
    for field, value in (
        ("valid_card", {"type": "SelfRef"}),
        ("valid_source", None),
        ("valid_target", None),
        ("origin", None),
        ("destination", None),
        ("phase", None),
        ("damage_kind", "Any"),
    ):
        node.expect(field, value)
    for flag in ("optional", "secondary", "batched"):
        node.expect(flag, False)
    node.expect("trigger_zones", ["Battlefield"])
    execute = Node(node.take("execute"), "trigger.execute")
    effect = Node(execute.take("effect"), "effect:Counter")
    effect.expect("type", "Counter")
    effect.expect("target", {"type": "EventTarget"}, required=True)
    effect.finish()
    execute.expect("kind", "Spell")
    for field in ("cost", "sub_ability", "duration", "condition"):
        execute.expect(field, None)
    for flag in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        execute.expect(flag, False)
    execute.take("description")
    execute.take("target_prompt")
    execute.finish()
    node.take("description")
    return [Ability(ANY_SPELL_OR_ABILITY, ("counter(that_card())",))]


def attacks(node: Node, build: Build) -> list[Ability]:
    found = ATTACKS_WHOM.match(build.description)
    target = node.fields.get("valid_target")
    if found is None or node.fields.get("attack_target_filter") not in (None, "Player"):
        return _attacks(node, build)
    most = found["whom"].startswith("the player")
    if not most and (
        not isinstance(target, dict) or {**target, "properties": []} != OPPONENT_ALL
    ):
        return _attacks(node, build)
    whom = "Players::MostLife" if most else "Players::EachOpponent"
    node.take("valid_target")
    node.take("attack_target_filter")
    # The rest of the trigger is the plain attack's.
    build.description = build.description.replace(f" {found['whom']}", "", 1)
    drafted = _attacks(node, build)
    return [
        replace(ability, builder=attacking(ability.builder, whom))
        for ability in drafted
    ]


def attacking(builder: str, whom: str) -> str:
    """`builder` with `.attacking(whom)` on its trigger."""
    head = "Ability::triggered(&"
    if not builder.startswith(head) or "whose(" in builder:
        raise Unsupported("trigger: an attack on a player", "trigger.valid_target")
    depth = 1
    for index in range(len("Ability::triggered("), len(builder)):
        depth += {"(": 1, ")": -1}.get(builder[index], 0)
        if depth == 0:
            return f"{builder[:index]}.attacking({whom}){builder[index:]}"
    raise Unsupported("trigger: an attack on a player", "trigger.valid_target")


def damage_received(node: Node, build: Build) -> list[Ability]:
    """One trigger for each recipient of a step's combat damage, which is how
    `TriggerEvent::IsDealtDamage` counts it."""
    if node.fields.get("damage_received_grouping") == "PerRecipient":
        node.take("damage_received_grouping")
    return _damage_received(node, build)


def life_gained(node: Node, build: Build) -> list[Ability]:
    if not OPPONENT_GAINS.match(build.description):
        return _life_gained(node, build)
    target = node.take("valid_target")
    if not isinstance(target, dict) or {**target, "properties": []} != OPPONENT_ALL:
        raise Unsupported("trigger.LifeGained: player", "trigger.valid_target")
    for field in (
        "valid_card",
        "valid_source",
        "origin",
        "destination",
        "phase",
        "constraint",
    ):
        node.expect(field, None)
    node.expect("damage_kind", "Any")
    for flag in ("optional", "secondary", "batched"):
        node.expect(flag, False)
    node.expect("trigger_zones", ["Battlefield"])
    head = "Ability::triggered(&Trigger::gains_life(Players::EachOpponent))"
    return finish(node, build, head)


OPPONENT_ALL: dict[str, object] = {**OPPONENT, "properties": []}
_event_target: TargetReader = TARGETS.reader("EventTarget")
_triggering_source: TargetReader = TARGETS.reader("TriggeringSource")
_their_controller: ControllerReader = CONTROLLERS.reader("TriggeringPlayer")
_becomes_target: TriggerReader = TRIGGERS.reader("BecomesTarget")
_attacks: TriggerReader = TRIGGERS.reader("Attacks")
_damage_received: TriggerReader = TRIGGERS.reader("DamageReceived")
_life_gained: TriggerReader = TRIGGERS.reader("LifeGained")

TARGETS.readers["EventTarget"] = event_target
TARGETS.readers["TriggeringSource"] = triggering_source
CONTROLLERS.readers["TriggeringPlayer"] = their_controller
TRIGGERS.readers["BecomesTarget"] = becomes_target
TRIGGERS.readers["Attacks"] = attacks
TRIGGERS.readers["DamageReceived"] = damage_received
TRIGGERS.readers["LifeGained"] = life_gained
# "Whenever a creature becomes the target of ...": the spell's controller is "that player".
OPENINGS["BecomesTarget"] = (
    re.compile(
        r"Whenever [^,]+ becomes the target of a spell or ability"
        r"(?: an opponent controls)?, "
    ),
)
b4_trigger_limits.FIRST_TIME_HEADS[ANY_SPELL_OR_ABILITY] = re.compile(
    r"Whenever (?:~|this creature) becomes the target of a spell or ability"
)
