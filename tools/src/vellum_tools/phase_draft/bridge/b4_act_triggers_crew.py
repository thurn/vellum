"""Readers for the crew, saddle and day/night act triggers (`TriggerEvent::Acts`):
"whenever this creature crews a Vehicle", "whenever this creature saddles a Mount or crews a
Vehicle", "whenever this Vehicle becomes crewed" and "whenever day becomes night or night
becomes day".

Phase gives each a mode (`Crews`, `SaddlesOrCrews`, `BecomesCrewed`, `DayTimeChanges`). The
crew and saddle modes are read only of the permanent itself (`valid_card: SelfRef`), and each
reader requires the exact Oracle opening of its mode, so a condition Phase leaves out, as
"during your main phase" or "for the first time each turn", is rejected with the wording.

Phase writes "that Vehicle" in a `GenericEffect` as every Vehicle (a `Typed` filter of the
Vehicle subtype with no controller or property). Under "whenever this creature crews a
Vehicle, that Vehicle ..." the reader reads that effect's grant as applying to the Vehicle
crewed (`Objects::TriggeredOn`, `that_card()`), through an effect type of its own, since no
reader takes a `GenericEffect` of any other shape. Any other effect is read as it is.
"""

from __future__ import annotations

import copy

from ..build import Ability, Build
from ..compose import PUMP_KEYWORDS, ability
from ..node import Node, Unsupported, items
from ..registry import DURATIONS, EFFECTS, TRIGGERS, TriggerReader, duration_key

SELF: dict[str, object] = {"type": "SelfRef"}

# Phase's every-Vehicle filter, which stands for "that Vehicle" under a crews trigger.
EVERY_VEHICLE: dict[str, object] = {
    "type": "Typed",
    "type_filters": [{"Subtype": "Vehicle"}],
    "controller": None,
    "properties": [],
}
# The node this reader puts in its place, read as the Vehicle crewed, and the effect type
# of the grant that holds it.
CREWED: dict[str, object] = {"type": "CrewedVehicle"}
GRANT: str = "CrewedVehicleGrant"

# Each mode's Oracle opening and its Vellum trigger.
OPENINGS: dict[str, tuple[str, str]] = {
    "Crews": (
        "Whenever this creature crews a Vehicle, ",
        "Trigger::crews(Subject::This)",
    ),
    "SaddlesOrCrews": (
        "Whenever this creature saddles a Mount or crews a Vehicle, ",
        "Trigger::saddles_or_crews(Subject::This)",
    ),
    "BecomesCrewed": (
        "Whenever this Vehicle becomes crewed, ",
        "Trigger::BECOMES_CREWED",
    ),
    "DayTimeChanges": (
        "Whenever day becomes night or night becomes day, ",
        "Trigger::DAY_NIGHT_CHANGES",
    ),
}


def head(node: Node, build: Build, mode: str) -> str:
    """The trigger's builder, from its subject and Oracle opening."""
    valid_card = node.take("valid_card")
    expected = None if mode == "DayTimeChanges" else SELF
    if valid_card != expected:
        raise Unsupported(
            f"trigger.{mode}: unsupported subject {valid_card!r}",
            f"trigger:{mode}.valid_card",
        )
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
    opening, trigger = OPENINGS[mode]
    if not build.description.startswith(opening):
        raise Unsupported(
            f"trigger.{mode}: unsupported wording", f"trigger:{mode}.wording"
        )
    if mode in ("Crews", "SaddlesOrCrews"):
        build.uses.add("use vellum_card::Subject;")
    return f"Ability::triggered(&{trigger})"


def crewed(execute: object, build: Build) -> object:
    """`execute` with Phase's every-Vehicle filter of a `GenericEffect` read as the Vehicle
    crewed, where the effect's sentence starts "that Vehicle"."""
    effect = build.description.split(", ", 1)[1] if ", " in build.description else ""
    if not effect.startswith("that Vehicle "):
        return execute
    value = copy.deepcopy(execute)
    body = value.get("effect") if isinstance(value, dict) else None
    if not isinstance(body, dict) or body.get("type") != "GenericEffect":
        return execute
    statics = items(body.get("static_abilities"))
    grant = statics[0] if len(statics) == 1 else None
    if not isinstance(grant, dict) or grant.get("affected") != EVERY_VEHICLE:
        return execute
    grant["affected"] = CREWED
    body["type"] = GRANT
    return value


def crewed_vehicle_grant(node: Node, build: Build) -> str:
    """A keyword the Vehicle crewed gains for the ability's duration: "that Vehicle gains
    haste until end of turn"."""
    node.expect("target", None)
    node.take("duration")
    statics = items(node.take("static_abilities"))
    if len(statics) != 1:
        raise Unsupported(f"{GRANT}: expected one static ability")
    grant = Node(statics[0], GRANT)
    grant.expect("mode", "Continuous", required=True)
    grant.expect("affected", CREWED, required=True)
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.take("description")
    modifications = items(grant.take("modifications"))
    grant.finish()
    if len(modifications) != 1:
        raise Unsupported(f"{GRANT}: expected one modification")
    keyword = Node(modifications[0], f"{GRANT} modification")
    keyword.expect("type", "AddKeyword", required=True)
    name = keyword.take("keyword")
    keyword.finish()
    if not isinstance(name, str) or name not in PUMP_KEYWORDS:
        raise Unsupported(f"{GRANT}: unsupported keyword {name!r}")
    until = DURATIONS.reader(duration_key(build.scope.duration))(
        build.scope.duration, build
    )
    return (
        "modify(that_card(), "
        f"&[Modification::AddKeywords(Keywords::{PUMP_KEYWORDS[name]})], {until})"
    )


def act_trigger(mode: str) -> TriggerReader:
    """The reader of one mode."""

    def read(node: Node, build: Build) -> list[Ability]:
        builder = head(node, build, mode)
        execute = node.take("execute")
        if mode == "Crews":
            execute = crewed(execute, build)
        return [ability(execute, build, builder)]

    return read


for _mode in OPENINGS:
    TRIGGERS.register(_mode, act_trigger(_mode))
EFFECTS.register(GRANT, crewed_vehicle_grant)
