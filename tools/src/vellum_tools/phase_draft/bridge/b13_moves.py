"""Triggers on groups of objects and on moves between zones, and conditions about the object
that moved.

- "Whenever one or more [permanents] enter" is `Trigger::batched` of `Enters`, once for all
  that one event puts onto the battlefield (CR 603.2c).
- "Whenever one or more cards leave your graveyard" is `TriggerEvent::LeavesGraveyard`,
  batched.
- "Is put into a graveyard from the battlefield" is "dies" (CR 700.4). Oracle says it of
  what need not be a creature, and the renderer does the same.
- "If that enchantment is an Aura" after an enters or dies event is
  `Condition::Is(Objects::TriggeredOn, ..)`.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import CONDITIONS, TRIGGER_WRAPPERS, TriggerReader
from ..targets import filter_of
from ..trigger_events import (
    BATTLEFIELD,
    GRAVEYARD_FORM,
    SELF,
    expect_plain,
    finish,
    subject,
)
from .b7_conditions_objects import tested_filter
from .b9_batched_moves import OWNED, SUBJECT, moved_reference

ENTERED: tuple[object, object] = (None, "Battlefield")
DIED: tuple[object, object] = ("Battlefield", "Graveyard")
ENTER: re.Pattern[str] = re.compile(
    rf"^Whenever one or more {SUBJECT} enter(?: the battlefield)?"
    r"(?: under (?:your|an opponent's) control)?(?:, |$)"
)
LEAVE: re.Pattern[str] = re.compile(
    r"^Whenever one or more (?P<type>creature )?cards leave your graveyard(?:, |$)"
)
# The `type_filters` of each card type the words name, and its filter.
LEAVING: dict[str | None, tuple[list[str], str]] = {
    None: (["Card"], "Filter::Any"),
    "creature ": (["Creature"], "Filter::Types(Types::CREATURE)"),
}
PLAYER: Json = {"type": "Player"}


def may_be_noncreature(valid_card: object, build: Build) -> bool:
    """Whether the subject of a dies trigger need not be a creature."""
    if valid_card == SELF:
        card_type = build.card_type
        return isinstance(card_type, dict) and "Creature" not in items(
            cast(Json, card_type).get("core_types")
        )
    branches = (
        items(cast(Json, valid_card).get("filters"))
        if isinstance(valid_card, dict) and tag(valid_card) == "Or"
        else [valid_card]
    )
    return any(
        isinstance(branch, dict)
        and tag(branch) == "Typed"
        and "Creature" not in items(cast(Json, branch).get("type_filters"))
        for branch in branches
    )


def say_dies(node: Node, build: Build) -> None:
    """Reads the longer words for "dies" where Oracle uses them of this subject, and the
    plural "die" of a card with a plural name."""
    valid_card = node.fields.get("valid_card")
    if GRAVEYARD_FORM in build.description:
        if not may_be_noncreature(valid_card, build):
            return
        build.description = build.description.replace(GRAVEYARD_FORM, "dies", 1)
    elif valid_card == SELF:
        build.description = build.description.replace("When ~ die, ", "When ~ dies, ")
    # Phase repeats the player the effect targets here. The effect's reader reads it.
    if node.fields.get("valid_target") == PLAYER and re.search(
        r"\btarget player\b", build.description
    ):
        node.fields["valid_target"] = None


def batched_enters(node: Node, build: Build) -> list[Ability]:
    node.path = "trigger.Enters"
    if found := moved_reference(node.fields.get("execute")):
        raise Unsupported(
            f"trigger.Enters: the effect reads what moved ({found})",
            f"trigger:Enters.batched.moved:{found}",
        )
    if not ENTER.match(build.description):
        raise Unsupported(
            "trigger.Enters: wording a batched entry does not say",
            "trigger:Enters.batched.wording",
        )
    node.expect("batched", True, required=True)
    node.expect("destination", "Battlefield", required=True)
    who = subject(node.take("valid_card"), build)
    if not who.startswith(
        ("vellum_card::Subject::A(", "vellum_card::Subject::Another(")
    ):
        raise Unsupported(
            "trigger.Enters: a batched entry of one object",
            "trigger:Enters.batched.valid_card",
        )
    expect_plain(node, zones=BATTLEFIELD)
    code = f"Trigger::of(vellum_card::TriggerEvent::Enters, {who}).batched()"
    return finish(node, build, f"Ability::triggered(&const {{ {code} }})")


def leaves_graveyard(node: Node, build: Build) -> list[Ability]:
    node.path = "trigger.ChangesZoneAll"
    if found := moved_reference(node.fields.get("execute")):
        raise Unsupported(
            f"trigger.ChangesZoneAll: the effect reads what moved ({found})",
            f"trigger.ChangesZoneAll.moved:{found}",
        )
    match = LEAVE.match(build.description)
    if match is None:
        raise Unsupported(
            "trigger.ChangesZoneAll: wording leaving your graveyard does not say",
            "trigger:ChangesZoneAll.leave.wording",
        )
    types, card = LEAVING[match["type"]]
    node.expect("batched", True, required=True)
    node.expect("origin", "Graveyard", required=True)
    node.expect("destination", None)
    filtered = Node(node.take("valid_card"), "valid_card")
    filtered.expect("type", "Typed", required=True)
    filtered.expect("type_filters", types, required=True)
    filtered.expect("controller", None)
    filtered.expect("properties", [OWNED], required=True)
    filtered.finish()
    expect_plain(node, zones=BATTLEFIELD, origin=None)
    code = f"Trigger::leaves_graveyard(Players::You, {card}).batched()"
    return finish(node, build, f"Ability::triggered(&const {{ {code} }})")


def moves(previous: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        mode = build.trigger_mode
        pair = (node.fields.get("origin"), node.fields.get("destination"))
        build.zone_change = pair if mode == "ChangesZone" else None
        if mode == "ChangesZone" and node.fields.get("batched") is True:
            if pair == ENTERED:
                return batched_enters(node, build)
        elif mode == "ChangesZone" and pair == DIED:
            say_dies(node, build)
        elif mode == "ChangesZoneAll" and pair == ("Graveyard", None):
            return leaves_graveyard(node, build)
        return previous(node, build)

    return read


def card_of(value: object, build: Build) -> str:
    """The filter of the object that moved. A `Typed` one is read by `filter_of`, which
    knows every subtype; an `Or` of them by `tested_filter`."""
    kind = "condition:ZoneChangeObjectMatchesFilter.filter"
    if tag(value) != "Typed":
        return tested_filter(value, build, "ZoneChangeObjectMatchesFilter", moved=True)
    node = Node(value, kind)
    if node.fields.get("controller") is not None:
        raise Unsupported(f"{kind}: cannot read the old controller", kind)
    matched = filter_of(node, build)
    node.take("type")
    node.finish()
    if matched == "Filter::Any":
        raise Unsupported(f"{kind}: Phase gives no restriction", kind)
    return matched


def moved_object(node: Node, build: Build) -> str:
    """ "If it was a Human", "if that land is a Desert": the object the trigger's event
    moved, as it is on the battlefield or was when it left (CR 603.10a)."""
    kind = "condition:ZoneChangeObjectMatchesFilter"
    change = build.zone_change if build.trigger_mode else None
    destination = node.take("destination")
    origin = node.take("origin")
    if (
        change not in (ENTERED, DIED)
        or destination != change[1]
        or origin not in (None, change[0])
    ):
        # "Entered from your graveyard" is a fact about another move than the trigger's.
        raise Unsupported(f"{kind}: not the move the trigger is on", f"{kind}.zones")
    matched = card_of(node.take("filter"), build)
    return f"Condition::Is(Objects::TriggeredOn, {matched})"


CONDITIONS.register("ZoneChangeObjectMatchesFilter", moved_object)
TRIGGER_WRAPPERS.add(moves)
