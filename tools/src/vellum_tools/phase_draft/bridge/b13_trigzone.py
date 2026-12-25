"""Triggered abilities that work from the graveyard, from the stack or after cycling.

A trigger's `trigger_zones` says where its ability works (CR 113.6). Three shapes are read:

- `["Stack"]`: "When you cast this spell" is `Trigger::CAST` on the stack.
- `["Graveyard"]`: a trigger about something else, on a card in its owner's graveyard. The
  mode's own reader reads the event, and the ability is `.in_graveyard()`.
- `["Graveyard", "Exile"]`: "When you cycle this card" is `Ability::when_cycled`, or the
  triggered ability it expands to when it has a target.

Every other list of zones is left to the mode's reader, which refuses it.
"""

from __future__ import annotations

import re
from dataclasses import replace
from typing import cast as cast_type

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import EFFECTS, TRIGGER_WRAPPERS, TriggerReader
from ..trigger_events import BATTLEFIELD, GRAVEYARD, SELF, finish

STACK: list[str] = ["Stack"]
CYCLED_ZONES: list[str] = ["Graveyard", "Exile"]
CYCLED_HEAD = (
    "Ability::triggered(&Trigger::CYCLED)"
    ".in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))"
)
RETURN_THIS = "ReturnThisFromGraveyard"
MOVES = ("Hand", "Battlefield", "Exile")
CAST_THIS: re.Pattern[str] = re.compile(r"^When you cast this spell, ")
TARGETS_A_PLAYER: re.Pattern[str] = re.compile(r"\btarget (?:player|opponent)\b")
# The steps' reader takes the graveyard itself.
READS_GRAVEYARD: frozenset[str] = frozenset({"Phase"})


class CycledAbility(Ability):
    """A "when you cycle this card" ability, written with its constructor when its effect
    is all that follows the head."""

    def expression(self, index: int | None = None) -> str:
        if self.builder == CYCLED_HEAD and not self.targets and self.effects:
            return f"Ability::when_cycled(&{self.effect_expression()})"
        return super().expression(index)


def cast_this(node: Node, build: Build) -> list[Ability]:
    """ "When you cast this spell": the trigger works on the stack (CR 113.6k)."""
    node.path = "trigger.SpellCast"
    if not CAST_THIS.match(build.description):
        raise Unsupported(
            "trigger.SpellCast: wording a cast of this spell does not say",
            "trigger:SpellCast.this.wording",
        )
    node.expect("valid_card", SELF, required=True)
    node.expect("trigger_zones", STACK, required=True)
    for field in ("origin", "destination", "phase", "valid_source"):
        node.expect(field, None)
    # Phase repeats the player the effect targets here. The effect's reader reads it.
    player = node.take("valid_target")
    if player is not None and not (
        player == {"type": "Player"} and TARGETS_A_PLAYER.search(build.description)
    ):
        raise Unsupported(
            "trigger.SpellCast: a target of the cast this does not say",
            "trigger.SpellCast.valid_target",
        )
    node.expect("batched", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    head = "Ability::triggered(&Trigger::CAST).on_the_stack()"
    return finish(node, build, head)


def cycled(previous: TriggerReader, node: Node, build: Build) -> list[Ability]:
    node.fields["trigger_zones"] = GRAVEYARD
    return [
        CycledAbility(d.builder, d.effects, d.targets, d.relative_index)
        for d in previous(node, build)
    ]


def returns_of_this(value: object) -> object:
    """`value` with each "return this card from your graveyard" named `RETURN_THIS`. The
    ability works only there, so the card it names is the one in the graveyard."""
    if isinstance(value, list):
        return [returns_of_this(child) for child in items(value)]
    if not isinstance(value, dict):
        return value
    node = {
        key: returns_of_this(child) for key, child in cast_type(Json, value).items()
    }
    if (
        node.get("type") == "ChangeZone"
        and node.get("origin") == "Graveyard"
        and node.get("target") == SELF
        and node.get("destination") in MOVES
    ):
        node["type"] = RETURN_THIS
    return node


def return_this(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.all_players or scope.up_to:
        raise Unsupported(
            "effect: a graveyard return with a duration, each player or up to",
            f"effect:{RETURN_THIS}.scope",
        )
    code.expect("origin", "Graveyard", required=True)
    code.expect("target", SELF, required=True)
    for flag in ("owner_library", "enter_transformed", "enters_attacking"):
        code.expect(flag, False)
    code.expect("under_your_control", False)
    destination = code.take("destination")
    tapped = code.take("enter_tapped", False)
    if destination == "Exile" and tapped is False:
        return "exile(this())"
    if destination == "Hand" and tapped is False:
        return "return_to_hand(this())"
    if destination == "Battlefield" and tapped is False:
        return "return_to_battlefield(this())"
    if destination == "Battlefield" and tapped is True:
        return (
            "put_onto_battlefield(&PutOnto { objects: this(), under: None, "
            "tapped: true, linked: false, attacking: None, "
            "counters: &[], changed: &[], attacking_if: None, counters_if: None })"
        )
    raise Unsupported(
        "effect: a tapped card moved off the battlefield",
        f"effect:{RETURN_THIS}.enter_tapped",
    )


def from_graveyard(previous: TriggerReader, node: Node, build: Build) -> list[Ability]:
    if "your graveyard" not in build.description:
        raise Unsupported(
            "trigger.trigger_zones: a graveyard the wording does not say",
            "trigger.trigger_zones.wording",
        )
    node.fields["trigger_zones"] = BATTLEFIELD
    node.fields["execute"] = returns_of_this(node.fields.get("execute"))
    build.graveyard_trigger = True
    try:
        drafts = previous(node, build)
    finally:
        build.graveyard_trigger = False
    return [replace(d, builder=f"{d.builder}.in_graveyard()") for d in drafts]


def names_self(valid_card: object) -> bool:
    """Whether the subject is this object, alone or with more said of it."""
    if valid_card == SELF:
        return True
    return (
        isinstance(valid_card, dict)
        and tag(valid_card) == "And"
        and SELF in items(cast_type(Json, valid_card).get("filters"))
    )


def zoned(previous: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        zones = node.fields.get("trigger_zones")
        mode = build.trigger_mode
        this = node.fields.get("valid_card") == SELF
        if zones == STACK and mode == "SpellCast" and this:
            return cast_this(node, build)
        if zones == CYCLED_ZONES and mode == "Cycled" and this:
            return cycled(previous, node, build)
        # A trigger about this object in a graveyard is an event of its arrival there, as
        # "dies" is, and says nothing of where the ability works.
        if (
            zones == GRAVEYARD
            and not names_self(node.fields.get("valid_card"))
            and mode not in READS_GRAVEYARD
        ):
            return from_graveyard(previous, node, build)
        return previous(node, build)

    return read


EFFECTS.register(RETURN_THIS, return_this)
TRIGGER_WRAPPERS.add(zoned)
