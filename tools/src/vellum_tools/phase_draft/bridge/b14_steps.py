"""Triggers on turn steps, attacks, blocks and entering that the earlier readers refuse.

- "Each of your postcombat main phases" and "combat on each player's turn" are
  `TriggerEvent::Step`.
- "Whenever one or more [creatures] you control attack a player" is
  `TriggerEvent::PlayerAttacks` counted for each attacked player. That event's player is
  the attacking one, so an effect on "that player" is refused.
- "Whenever one or more creatures attack" and "... attack you" are `PlayerAttacks` of any
  player.
- "Whenever a [creature] becomes blocked" is `TriggerEvent::BecomesBlocked` of another
  object than the permanent with the ability.
- "Enters untapped" is `TriggerEvent::EntersUntapped`.
- "Attacks for the first time each turn", which Phase writes as the ordinal of the attack.

A step of "enchanted creature's controller" or of "the chosen player" has no vocabulary:
a step trigger's `whose` reads neither, so each is refused by its own node kind.
"""

from __future__ import annotations

import re
from dataclasses import replace
from typing import cast

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, tag
from ..registry import TRIGGER_QUALIFIERS, TRIGGER_WRAPPERS, TriggerReader
from ..trigger_events import (
    BATTLEFIELD,
    SELF,
    constructed,
    expect_plain,
    finish,
    subject,
    wording,
)
from ..triggers import dispatch

CREATURES = "Filter::Types(Types::CREATURE)"
NOT_TAPPED: Json = {"type": "Not", "condition": {"type": "ZoneChangeObjectIsTapped"}}
UNTAPPED: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) [^.]+? enters untapped(?:, |$)"
)
# Players a step trigger's `valid_target` names that no step's `whose` can be.
STEP_PLAYERS: dict[str, str] = {
    "ParentTargetController": "enchanted-controller",
    "SourceChosenPlayer": "chosen-player",
}
YOUR_EACH: re.Pattern[str] = re.compile(
    r"^At the beginning of each of your (?:second|postcombat) main phases, "
)
EACH_COMBAT: str = "At the beginning of combat on each player's turn, "
ATTACK_PLAYER: re.Pattern[str] = re.compile(
    r"^Whenever one or more [^,]+? you control attack a player, "
)
ANY_ATTACK: str = "Whenever one or more creatures attack, "
ATTACK_YOU: str = "Whenever one or more creatures attack you, "
COMMANDER_ATTACK: str = "Whenever you attack with your commander, "
FIRST_ATTACK: re.Pattern[str] = re.compile(
    r"^Whenever [^.,]+(?:, [^.]+?)? attacks for the first time each turn, "
)
# A card with a plural name "attack"s.
PLURAL_ATTACK: re.Pattern[str] = re.compile(r"^(Whenever [^.]+?) attack, ")


def refuse(event: str, why: str) -> Unsupported:
    return Unsupported(f"trigger.{event}: {why}", f"trigger:{event}.{why}")


def triggered(trigger: str) -> str:
    return f"Ability::triggered(&const {{ {trigger} }})"


def creatures(controller: str | None) -> Json:
    return {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": controller,
        "properties": [],
    }


def step(node: Node, build: Build) -> None:
    """Rewrites the fields of a step trigger into those the step reader knows."""
    target = node.fields.get("valid_target")
    if kind := STEP_PLAYERS.get(str(tag(target))):
        raise refuse("Phase", kind)
    if YOUR_EACH.match(build.description) and node.fields.get("constraint") == {
        "type": "OnlyDuringYourTurn"
    }:
        del node.fields["constraint"]
    if (
        build.description.startswith(EACH_COMBAT)
        and target in (None, {"type": "Player"})
        and node.fields.get("constraint") is None
    ):
        node.fields["valid_target"] = None
        build.description = build.description.replace(
            EACH_COMBAT, "At the beginning of each combat, "
        )


def attack_a_player(node: Node, build: Build) -> list[Ability]:
    if "that player" in build.description:
        raise refuse("YouAttack", "attacked-player")
    node.expect("attack_target_filter", "Player", required=True)
    valid_card = node.take("valid_card")
    if tag(valid_card) != "Typed" or cast(Json, valid_card).get("controller") != "You":
        raise refuse("YouAttack", "valid_card")
    who = subject({**cast(Json, valid_card), "controller": None}, build)
    prefix = "vellum_card::Subject::A("
    if not who.startswith(prefix):
        raise refuse("YouAttack", "valid_card")
    node.expect("batched", True, required=True)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    head = (
        f"Trigger::attack_with(Players::You, {who[len(prefix) : -1]}, "
        "Declared::at_least(1).at_player())"
    )
    return finish(node, build, triggered(head))


def any_attack(node: Node, build: Build) -> list[Ability]:
    node.expect("valid_card", creatures(None), required=True)
    target = node.take("valid_target")
    if target not in (None, {"type": "Player"}):
        raise refuse("YouAttack", "valid_target")
    node.expect("batched", True, required=True)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    head = (
        f"Trigger::attack_with(Players::EachPlayer, {CREATURES}, Declared::at_least(1))"
    )
    return finish(node, build, triggered(head))


def commander_attack(node: Node, build: Build) -> list[Ability]:
    commander: Json = {
        "type": "Typed",
        "type_filters": [],
        "controller": None,
        "properties": [{"type": "Owned", "controller": "You"}, {"type": "IsCommander"}],
    }
    node.expect("valid_card", commander, required=True)
    node.expect(
        "valid_target",
        {"type": "Typed", "type_filters": [], "controller": "You", "properties": []},
    )
    node.expect("batched", True, required=True)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    who = subject(commander, build)
    prefix = "vellum_card::Subject::A("
    head = (
        f"Trigger::attack_with(Players::You, {who[len(prefix) : -1]}, "
        "Declared::at_least(1))"
    )
    return finish(node, build, triggered(head))


def attacks_you(node: Node, build: Build) -> list[Ability]:
    """ "Whenever one or more creatures attack you", of any player's creatures."""
    if "those creatures" in build.description:
        raise refuse("Attacks", "attackers-carried")
    node.expect("valid_card", creatures(None), required=True)
    node.expect("valid_target", {"type": "Controller"}, required=True)
    node.expect("attack_target_filter", "Player", required=True)
    node.expect("batched", True, required=True)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    head = (
        "Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you())"
    )
    return finish(node, build, triggered(head))


def first_attack(node: Node, build: Build) -> list[Ability]:
    node.expect("attack_declaration_ordinal", 1, required=True)
    node.expect("valid_card", SELF, required=True)
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    drafted = finish(node, build, "Ability::triggered(&Trigger::ATTACKS)")
    return [
        replace(ability, builder=f"{ability.builder}.first_time_each_turn()")
        for ability in drafted
    ]


def becomes_blocked(node: Node, build: Build) -> list[Ability]:
    """ "Whenever [another object than this] becomes blocked"."""
    valid_card = node.take("valid_card")
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    wording(node, build, "BecomesBlocked", False)
    who = subject(valid_card, build)
    # The event's player is the defending player, which "that player" never is here, and
    # only an attachment keeps "defending player" (CR 508.5).
    if "that player" in build.description or (
        who != "vellum_card::Subject::AttachedTo"
        and "defending player" in build.description
    ):
        raise refuse("BecomesBlocked", "defending-player")
    return finish(node, build, constructed("BecomesBlocked{ by: None }", who, False))


def reader_of(node: Node, build: Build) -> TriggerReader | None:
    """The reader of this module for the trigger, or None for an earlier one."""
    mode, said = build.trigger_mode, build.description
    if mode == "Phase":
        step(node, build)
    elif mode == "YouAttack":
        if said.endswith(" attack"):
            # A modal trigger's description stops before its modes.
            build.description = f"{said}, "
        if ATTACK_PLAYER.match(said):
            return attack_a_player
        if said.startswith(ANY_ATTACK):
            return any_attack
        if said.startswith(COMMANDER_ATTACK):
            return commander_attack
        if "attack a player" in said and "that player" in said:
            raise refuse("YouAttack", "attacked-player")
    elif mode == "Attacks":
        target = node.fields.get("attack_target_filter")
        if target == "Battle" and " attacks a battle" in said:
            raise refuse("Attacks", "battle")
        if target == "Player" and " attacks a player" in said:
            # `Trigger::ATTACKS` also matches an attack on a planeswalker.
            raise refuse("Attacks", "a-player")
        if said.startswith(ATTACK_YOU) and node.fields.get("batched") is True:
            return attacks_you
        if node.fields.get("valid_card") == SELF:
            build.description = PLURAL_ATTACK.sub(r"\1 attacks, ", said)
            if FIRST_ATTACK.match(said) and "attack_declaration_ordinal" in (
                node.fields
            ):
                return first_attack
    elif mode == "BecomesBlocked":
        other = node.fields.get("valid_target")
        if node.fields.get("valid_card") != SELF and other is None:
            return becomes_blocked
    return None


def steps(previous: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        return (reader_of(node, build) or previous)(node, build)

    return read


def entered_untapped(node: Node, build: Build) -> list[Ability]:
    """ "When [permanent] enters untapped": Phase writes "untapped" as a condition. Any
    other trigger with a negated condition is read as usual."""
    mode = "ChangesZone"
    if (
        node.fields.get("condition") != NOT_TAPPED
        or node.fields.get("origin") is not None
        or node.fields.get("destination") != "Battlefield"
    ):
        return dispatch(node, build, mode)
    if not UNTAPPED.match(build.description):
        raise refuse("Enters", "wording")
    outer = build.trigger_mode, build.trigger_card
    build.trigger_mode, build.trigger_card = mode, node.fields.get("valid_card")
    try:
        node.take("description")
        node.take("condition")
        node.expect("constraint", None)
        valid_card = node.take("valid_card")
        node.expect("destination", "Battlefield", required=True)
        node.expect("batched", False)
        expect_plain(node, zones=BATTLEFIELD)
        who = subject(valid_card, build)
        if who == "vellum_card::Subject::This":
            head = "Ability::triggered(&Trigger::ENTERS_UNTAPPED)"
        else:
            head = constructed("EntersUntapped", who, False)
        return finish(node, build, head)
    finally:
        build.trigger_mode, build.trigger_card = outer


TRIGGER_QUALIFIERS.register("ChangesZone+Not", entered_untapped)
TRIGGER_WRAPPERS.add(steps)
