"""Delayed triggered abilities about an earlier object (CR 603.7).

`delayed.create` reads a delayed ability that names nothing from the ability that makes it.
This module reads the others, when the object is certain:

- "Return that card to the battlefield at the beginning of the next end step", "sacrifice it
  at the beginning of the next end step" and the like: `delay_with` carries the object, and
  the delayed ability is one instruction on it.
- "When that creature dies this turn, ...": `delay_with` carries the target.
- "Whenever a creature you control dies this turn, ...", "whenever a creature blocks this
  turn, ...": `grant_trigger`, which carries nothing.

Every other shape is left to `delayed.create`, which rejects it.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build, Target
from ..compose import ability
from ..delayed import PLACEHOLDER, TIMINGS, later_timings
from ..effects_players import counter_name
from ..node import Json, Node, Unsupported, items, tag
from ..registry import EFFECTS, TARGETS, Reader
from ..target_counts import TargetCounts
from ..targets import filter_of

# It registers the reader of `CreateDelayedTrigger` that refuses `LastCreated`, which this
# module reads for the shapes it knows, and sorts after it.
from . import b13_tokens2

KIND = "CreateDelayedTrigger"
# A target that stands for "its controller", of the creature the delayed trigger's event is
# about. No Phase data spells it: this module writes it into the delayed ability it reads.
CONTROLLER = "$EventController"
ZONE_MOVES = ("ChangeZone", "ChangeZoneAll")
# The trigger modes whose first instruction's "it" is the object the event is about.
ABOUT_AN_OBJECT = ("ChangesZone", "Attacks")
# The instructions on one object, by Phase type.
ACTIONS: dict[str, str] = {
    "Sacrifice": "sacrifice(carried_objects_you_control())",
    "Destroy": "destroy(carried_object())",
    "Bounce": "return_to_hand(carried_object())",
    "PhaseOut": "phase_out(carried_object())",
}
# The words of an event of this turn: the Phase trigger mode, the Vellum event and the
# wording that says whose creature it is.
EVENTS: dict[str, tuple[str, re.Pattern[str]]] = {
    "ChangesZone": (
        "Dies",
        re.compile(
            r"\bwhenever an? (?:nontoken )?creature(?: you control)? dies this "
        ),
    ),
    "Blocks": ("Blocks", re.compile(r"\bwhenever a creature blocks this turn\b")),
}
THAT_DIES: re.Pattern[str] = re.compile(r"\bwhen (?:that creature|it) dies this turn\b")
# What a Phase trigger node says besides its mode, zones and `valid_card`, when it says
# nothing more.
PLAIN_TRIGGER: dict[str, tuple[object, ...]] = {
    "execute": (None,),
    "trigger_zones": ([], ["Battlefield"]),
    "phase": (None,),
    "optional": (False,),
    "damage_kind": ("Any",),
    "secondary": (False,),
    "valid_target": (None,),
    "valid_source": (None,),
    "description": (None,),
    "constraint": (None,),
    "condition": (None,),
    "batched": (False,),
}


def one_instruction(value: object) -> Json | None:
    """The effect of a delayed ability that is one instruction with nothing around it."""
    if not isinstance(value, dict):
        return None
    node = cast(Json, value)
    plain = all(
        node.get(key) in (None, False)
        for key in (
            "cost",
            "duration",
            "sub_ability",
            "condition",
            "optional",
            "optional_targeting",
            "forward_result",
            "multi_target",
            "player_scope",
            "else_ability",
        )
    )
    effect = node.get("effect")
    return cast(Json, effect) if plain and isinstance(effect, dict) else None


def returns(effect: Json) -> bool:
    return effect.get("type") == "ChangeZone" and effect.get("destination") != "Exile"


def referent(effect: Json, build: Build) -> str | None:
    """The `Objects` to carry for the object `effect` names, or None when the links before
    do not say which it is."""
    named = tag(effect.get("target"))
    if named == "LastCreated":
        # The tokens the instruction before made, or gave haste, are its outcome.
        last = build.links[-1][:2] if build.links else ("", "")
        made = last[0] in b13_tokens2.CREATING or last == (
            "GenericEffect",
            "LastCreated",
        )
        return "those()" if made and not returns(effect) else None
    if not build.links:
        if (
            named in ("ParentTarget", "TriggeringSource")
            and not build.targets
            and build.trigger_mode in ABOUT_AN_OBJECT
            and isinstance(build.trigger_card, dict)
        ):
            return "Objects::TriggeredOn"
        return None
    kind, acted_on, destination = build.links[-1]
    if kind in ZONE_MOVES:
        # CR 400.7: what moved is a new object, which `those()` names.
        earlier = named in ("ParentTarget", "TrackedSet") or (
            named == "SelfRef" and acted_on == "SelfRef"
        )
        if not earlier:
            return None
        if destination == "Exile" and returns(effect):
            return "those()"
        if destination == "Battlefield" and not returns(effect):
            return "those()"
        return None
    if kind in ("Pump", "GenericEffect") and named == "ParentTarget":
        if returns(effect):
            return None
        if acted_on == "SelfRef":
            return "this()"
        if acted_on == "Typed" and len(build.targets) == 1 and not build.moved:
            return "target()"
    return None


def moved_back(code: Node, build: Build) -> str:
    """The instruction of "return [it] to the battlefield" or "to its owner's hand"."""
    code.expect("type", "ChangeZone", required=True)
    origin = code.take("origin")
    if origin not in (None, "Exile", "Graveyard"):
        raise Unsupported(f"{KIND}: return from {origin!r}", f"{KIND}.effect.origin")
    destination = code.take("destination")
    code.take("target")
    for flag in ("owner_library", "enter_tapped", "enters_attacking"):
        code.expect(flag, False)
    under = code.take("enters_under")
    transformed = code.take("enter_transformed", False)
    counters: list[str] = []
    for entry in items(code.take("enter_with_counters", [])):
        pair = items(entry)
        count = cast(Json, pair[1]) if len(pair) == 2 else {}
        if tag(count) != "Fixed" or not isinstance(count.get("value"), int):
            raise Unsupported(f"{KIND}: counters", f"{KIND}.effect.enter_with_counters")
        counters.append(f"({counter_name(pair[0])}, Amount::Fixed({count['value']}))")
    code.finish()
    yours = "under your control" in build.description
    if under not in (None, "You") or (under == "You") != yours:
        raise Unsupported(f"{KIND}: controller", f"{KIND}.effect.enters_under")
    if destination == "Hand" and not (under or transformed or counters):
        return "return_to_hand(carried_object())"
    if destination != "Battlefield" or type(transformed) is not bool:
        raise Unsupported(f"{KIND}: destination", f"{KIND}.effect.destination")
    if transformed:
        if counters:
            raise Unsupported(f"{KIND}: transformed", f"{KIND}.effect.transformed")
        if under:
            return "return_transformed_under(carried_object(), you())"
        return "return_transformed(carried_object())"
    if not under and not counters:
        return "return_to_battlefield(carried_object())"
    build.uses.add("use vellum_card::PutOnto;")
    return (
        "put_onto_battlefield(&PutOnto { objects: carried_object(), "
        f"under: {'Some(you())' if under else 'None'}, tapped: false, linked: false, "
        f"attacking: None, counters: &[{', '.join(counters)}], changed: &[], "
        "attacking_if: None, counters_if: None })"
    )


def on_it(effect: Json, build: Build) -> str:
    """The one instruction of a delayed ability on the object it carries."""
    code = Node(effect, f"{KIND}.effect")
    kind = effect.get("type")
    if kind == "ChangeZone" and effect.get("destination") != "Exile":
        return moved_back(code, build)
    code.take("type")
    code.take("target")
    if kind == "ChangeZone":
        origin = code.take("origin")
        if origin not in (None, "Battlefield"):
            raise Unsupported(f"{KIND}: exile from {origin!r}", f"{KIND}.effect.origin")
        code.take("destination")
        for flag in (
            "owner_library",
            "enter_transformed",
            "enter_tapped",
            "enters_attacking",
        ):
            code.expect(flag, False)
        code.finish()
        return "exile(carried_object())"
    if kind == "Sacrifice":
        code.expect("count", {"type": "Fixed", "value": 1})
    elif kind == "Destroy":
        code.expect("cant_regenerate", False)
    elif kind == "Bounce":
        code.expect("destination", None)
    code.finish()
    return ACTIONS[str(kind)]


def acts_on_it(effect: Json) -> bool:
    return effect.get("type") in ("ChangeZone", *ACTIONS) and tag(
        effect.get("target")
    ) in ("ParentTarget", "TrackedSet", "SelfRef", "TriggeringSource", "LastCreated")


def listed(trigger: str, drafted: Ability, build: Build, maker: str) -> str:
    """Lists `drafted`'s effects as a delayed ability with `trigger`, and returns the
    `maker` call that makes it, whose `{}` is the ability's index."""
    build.delayed.append(
        Ability(
            f"Ability::triggered(&{trigger})", drafted.effects, drafted.targets
        ).expression()
    )
    return maker.format(f"{PLACEHOLDER}{len(build.delayed) - 1}")


def at_a_step(node: Node, condition: Json, build: Build) -> str | None:
    """ "[Act on the object] at the beginning of [the next step]"."""
    kind, phase = condition.get("type"), condition.get("phase")
    expected: Json = {"type": kind, "phase": phase}
    if kind == "AtNextPhaseForPlayer":
        expected["player"] = 0
    worded = {
        TIMINGS[phrase][2]
        for phrase in later_timings(build.description)
        if TIMINGS.get(phrase, ("", "", ""))[:2] == (kind, phase)
    }
    effect = one_instruction(node.fields.get("effect"))
    if (
        condition != expected
        or len(worded) != 1
        or effect is None
        or not acts_on_it(effect)
    ):
        return None
    carried = referent(effect, build)
    if carried is None:
        return None
    node.take("condition")
    node.take("effect")
    node.take("uses_tracked_set")
    instruction = on_it(effect, build)
    return listed(
        worded.pop(),
        Ability("", (instruction,), ()),
        build,
        f"delay_with({{}}, {carried})",
    )


def read_later(nested: object, build: Build) -> Ability:
    """The delayed ability `nested`, which chooses its own targets as it triggers
    (CR 603.3d) and whose links say nothing to the ones around it."""
    outer = (build.targets, build.links, build.chain, build.moved)
    build.targets, build.links, build.chain, build.moved = [], [], [], ""
    try:
        return ability(nested, build, "Ability::triggered", parent=True)
    finally:
        build.targets, build.links, build.chain, build.moved = outer


def plain_event(condition: Json) -> Json | None:
    """The trigger node of a `WheneverEvent` condition that says only an event, its
    zones and its `valid_card`."""
    if set(condition) != {"type", "trigger"}:
        return None
    trigger = condition["trigger"]
    if not isinstance(trigger, dict):
        return None
    event = cast(Json, trigger)
    if any(
        key not in ("mode", "valid_card", "origin", "destination")
        and value not in PLAIN_TRIGGER.get(key, ())
        for key, value in event.items()
    ):
        return None
    zones = (event.get("origin"), event.get("destination"))
    wanted = (
        ("Battlefield", "Graveyard")
        if event.get("mode") == "ChangesZone"
        else (None, None)
    )
    return event if zones == wanted else None


def that_creature(subject: object, build: Build) -> str | None:
    """The target that "that creature" of a "dies this turn" trigger names."""
    if not THAT_DIES.search(build.description.lower()) or build.moved:
        return None
    if subject == {"type": "ParentTarget"}:
        index = 0 if len(build.targets) == 1 else None
    elif tag(subject) == "ParentTargetSlot":
        index = cast(Json, subject).get("index")
    else:
        return None
    if type(index) is not int or not 0 <= index < len(build.targets):
        return None
    return "target()" if index == 0 else f"nth_target({index})"


def this_turn(node: Node, condition: Json, build: Build) -> str | None:
    """ "When that creature dies this turn" and "whenever a creature ... this turn"."""
    if condition.get("type") == "WhenDies":
        if condition != {
            "type": "WhenDies",
            "filter": {"type": "ParentTarget"},
            "lifetime": "ThisTurn",
        }:
            return None
        mode, subject = "ChangesZone", condition["filter"]
    else:
        event = plain_event(condition)
        if event is None or event.get("mode") not in EVENTS:
            return None
        mode, subject = str(event["mode"]), event.get("valid_card")
    nested = node.fields.get("effect")
    if not isinstance(nested, dict):
        return None
    name, words = EVENTS[mode]
    carried = that_creature(subject, build) if mode == "ChangesZone" else None
    if carried is not None:
        who = "vellum_card::Subject::Carried(Filter::Types(Types::CREATURE))"
        maker = f"delay_with({{}}, {carried})"
    elif tag(subject) == "Typed" and words.search(build.description.lower()):
        typed = Node(subject, f"{KIND}.condition.valid_card")
        typed.take("type")
        who = f"vellum_card::Subject::A({filter_of(typed, build)})"
        typed.finish()
        maker = "grant_trigger({})"
    else:
        return None
    node.take("condition")
    node.take("effect")
    node.take("uses_tracked_set")
    text = cast(Json, nested)
    effect = text.get("effect")
    if isinstance(effect, dict):
        target = tag(cast(Json, effect).get("target"))
        theirs = ("ParentTargetController", "TriggeringSourceController")
        if target in theirs:
            text = {**text, "effect": {**effect, "target": {"type": CONTROLLER}}}
    damage = damage_to_controller(nested) if carried is not None else None
    drafted = (
        Ability("", (damage,), ()) if damage is not None else read_later(text, build)
    )
    return listed(
        f"Trigger::of(vellum_card::TriggerEvent::{name}, {who})"
        ".until(Duration::EndOfTurn)",
        drafted,
        build,
        maker,
    )


def damage_to_controller(nested: object) -> str | None:
    """ "[This] deals N damage to that creature's controller", of the creature that died."""
    effect = one_instruction(nested)
    if effect is None or effect.get("type") != "DealDamage":
        return None
    code = Node(effect, f"{KIND}.effect")
    code.take("type")
    amount = code.take("amount")
    code.expect("target", {"type": "ParentTargetController"}, required=True)
    code.finish()
    if tag(amount) != "Fixed" or not isinstance(cast(Json, amount).get("value"), int):
        return None
    value = cast(Json, amount)["value"]
    return f"deal_damage_to(controller_of(Objects::TriggeredOn), {value})"


def controller(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target(players="controller_of(Objects::TriggeredOn)")


before: Reader = EFFECTS.reader(KIND)


def create_delayed(node: Node, build: Build) -> str:
    raw = node.fields.get("condition")
    if isinstance(raw, dict) and build.scope.duration is None:
        condition = cast(Json, raw)
        read = (
            this_turn
            if condition.get("type") in ("WheneverEvent", "WhenDies")
            else at_a_step
        )
        drafted = read(node, condition, build)
        if drafted is not None:
            return drafted
    return before(node, build)


TARGETS.register(CONTROLLER, controller)
EFFECTS.readers[KIND] = create_delayed
