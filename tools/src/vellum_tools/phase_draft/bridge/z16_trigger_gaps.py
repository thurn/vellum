"""Trigger events that existing vocabulary says, which the earlier readers refused.

This module is named to load last, because it wraps readers the others register.

- `CycledOrDiscarded` is the discard trigger: cycling discards the card (CR 702.29a), so
  "whenever you cycle or discard a card" is one event for each card discarded.
- `AbilityActivated` is `Trigger::activates`, which never hears a mana ability, so only a
  trigger that excludes mana abilities is read, and none that restricts the ability's source.
- `Blocks` of a creature other than this permanent is `TriggerEvent::Blocks` with that
  subject.
- A `valid_target` that repeats who the words already name, or that an effect's own target
  left on the trigger, is dropped.
"""

from __future__ import annotations

import re

from ..build import Ability, Build, Target
from ..node import Json, Node, Unsupported
from ..registry import (
    EFFECTS,
    TARGETS,
    TRIGGER_QUALIFIERS,
    TRIGGERS,
    Reader,
    TargetReader,
    TriggerReader,
)
from ..target_counts import TargetCounts
from ..trigger_events import BATTLEFIELD, SELF, expect_plain, finish, subject
from .b13_trigsubj import object_filter

CONTROLLER: Json = {"type": "Controller"}
ANY_PLAYER: Json = {"type": "Player"}
ANOTHER_CARD: Json = {
    "type": "Typed",
    "type_filters": [],
    "controller": None,
    "properties": [{"type": "Another"}],
}
NON_MANA: Json = {"type": "ActivatedAbilityIsNonMana"}

CYCLED_OR_DISCARDED: re.Pattern[str] = re.compile(
    r"^Whenever you cycle or discard (?P<which>a|another) card, "
)
NOT_FOR_MANA = r"(?: that isn't a mana ability|, if it isn't a mana ability), "
ACTIVATES: tuple[tuple[Json | None, str, re.Pattern[str]], ...] = (
    (
        CONTROLLER,
        "Players::You",
        re.compile(rf"^Whenever you activate an ability{NOT_FOR_MANA}"),
    ),
    (
        None,
        "Players::EachPlayer",
        re.compile(rf"^Whenever a player activates an ability{NOT_FOR_MANA}"),
    ),
)
BLOCKS: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (?:(?!\b(?:blocks|and|if|while)\b)[^,])+? blocks"
    r"(?: (?P<what>(?:a|an) [^,]*?creature))?, "
)
# An effect's own target that Phase repeats on the trigger.
EFFECT_TARGETS: re.Pattern[str] = re.compile(
    r"\btarget (?:player|opponent)\b|\bfor each opponent\b"
)


def refuse(kind: str, why: str) -> Unsupported:
    return Unsupported(f"trigger.{kind}: {why}", f"trigger:{kind}")


def cycled_or_discarded(node: Node, build: Build) -> list[Ability]:
    found = CYCLED_OR_DISCARDED.match(build.description)
    if found is None:
        raise refuse("CycledOrDiscarded.wording", "wording the event does not say")
    other = found["which"] == "another"
    if node.take("valid_card") != (ANOTHER_CARD if other else None):
        raise refuse("CycledOrDiscarded.valid_card", "the card differs from the words")
    node.expect("valid_target", CONTROLLER, required=True)
    for name in ("origin", "destination", "phase", "valid_source"):
        node.expect(name, None)
    node.expect("batched", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("trigger_zones", BATTLEFIELD)
    head = "Ability::triggered(&Trigger::discards(Players::You))"
    if other:
        head = (
            "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Discards, "
            "vellum_card::Subject::Another(Filter::Any)).whose(Players::You) })"
        )
    return finish(node, build, head)


def activated(node: Node, build: Build) -> list[Ability]:
    """Only the qualified reader below calls this with a trigger it accepts: without the
    condition the trigger would hear mana abilities, which the event never does."""
    raise refuse("AbilityActivated.mana", "a trigger that hears mana abilities")


def activated_not_for_mana(node: Node, build: Build) -> list[Ability]:
    node.expect("condition", NON_MANA, required=True)
    player = node.take("valid_target")
    whose = [
        code
        for value, code, words in ACTIVATES
        if value == player and words.match(build.description)
    ]
    if not whose:
        raise refuse("AbilityActivated.wording", "wording the event does not say")
    node.expect("valid_card", None)
    for name in ("origin", "destination", "phase", "valid_source", "constraint"):
        node.expect(name, None)
    node.expect("batched", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("trigger_zones", BATTLEFIELD)
    node.take("description")
    node.take("mode", None)
    outer = build.trigger_mode
    # `triggers.dispatch` sets this for every other reader, and the effect's readers ask.
    build.trigger_mode = "AbilityActivated"
    try:
        head = f"Ability::triggered(&Trigger::activates({whose[0]}))"
        return finish(node, build, head)
    finally:
        build.trigger_mode = outer


def blocks(previous: TriggerReader) -> TriggerReader:
    """A block by a creature other than this permanent."""

    def read(node: Node, build: Build) -> list[Ability]:
        valid_card = node.fields.get("valid_card")
        found = BLOCKS.match(build.description)
        if valid_card in (SELF, None) or found is None:
            return previous(node, build)
        node.take("valid_card")
        other = node.take("valid_target")
        if (other is None) != (found["what"] is None):
            raise refuse("Blocks.valid_target", "the blocked creature differs")
        what = "None"
        if other is not None:
            what = f"Some(&{object_filter(other, 'Blocks', build)})"
        node.expect("batched", False)
        node.expect("destination", None)
        expect_plain(node, zones=BATTLEFIELD)
        who = subject(valid_card, build)
        head = (
            "Ability::triggered(&const { Trigger::of("
            f"vellum_card::TriggerEvent::Blocks {{ what: {what} }}, {who}) }})"
        )
        return finish(node, build, head)

    return read


ACTIVATOR: re.Pattern[str] = re.compile(r"^Whenever a player activates an ability ")
ITS_BLOCKER_CONTROLLER: re.Pattern[str] = re.compile(
    r"^Whenever [^,]+ blocks, [^.]*\bthat creature's controller\b[^.]*\.?$"
)
ATTACHED_BLOCKS_IT: re.Pattern[str] = re.compile(
    r"^When(?:ever)? (?:enchanted|equipped) creature blocks, destroy it\."
)


def blocker_controller(previous: TargetReader) -> TargetReader:
    """ "That creature's controller" after another creature blocks: the trigger's object is
    the blocker."""

    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if (
            not up_to
            and not build.targets
            and not build.links
            and ITS_BLOCKER_CONTROLLER.match(build.description)
        ):
            node.take("type")
            return Target(
                players="Players::ControllerOf(Objects::TriggeredOn)", kind="Parent"
            )
        return previous(node, build, up_to)

    return read


def the_blocker(previous: TargetReader) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if (
            not up_to
            and not build.links
            and ATTACHED_BLOCKS_IT.match(build.description)
        ):
            node.take("type")
            return Target(objects="Objects::TriggeredOn", kind="Parent")
        return previous(node, build, up_to)

    return read


def the_activator(previous: TargetReader) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if build.trigger_mode == "AbilityActivated" and not up_to:
            if ACTIVATOR.match(build.description):
                node.take("type")
                return Target(players="that_player()", kind="Parent")
        return previous(node, build, up_to)

    return read


def copy_that_ability(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if (
            build.trigger_mode != "AbilityActivated"
            or code.fields.get("target") != {"type": "ParentTarget"}
            or "copy that ability. You may choose new targets" not in build.description
        ):
            return previous(code, build)
        code.take("target")
        code.expect("retarget", {"type": "MayChooseNewTargets"}, required=True)
        code.expect("starting_loyalty_from_casualty_sacrifice", False)
        return "copy_spell(Objects::TriggeredOn)"

    return read


def named_twice(previous: TriggerReader) -> TriggerReader:
    """Drops a `valid_target` that says nothing the words and the event don't."""

    def read(node: Node, build: Build) -> list[Ability]:
        player = node.fields.get("valid_target")
        text = build.description
        if (
            (player == CONTROLLER and text.startswith("Whenever you gain life, "))
            or (
                player == {"type": "Opponent"}
                and text.startswith("At the beginning of each opponent's ")
                and node.fields.get("phase") is not None
            )
            or (player == ANY_PLAYER and EFFECT_TARGETS.search(text))
        ):
            node.fields["valid_target"] = None
        return previous(node, build)

    return read


def itself_or_another_leaves(previous: TriggerReader) -> TriggerReader:
    """ "Whenever this or another creature leaves": Phase gives the zones of a trigger
    about itself. A leaves-the-battlefield ability looks back (CR 603.10a), so the
    battlefield is where it works."""

    def read(node: Node, build: Build) -> list[Ability]:
        card = node.fields.get("valid_card")
        if (
            isinstance(card, dict)
            and card.get("type") == "Or"
            and SELF in card.get("filters", [])
            and node.fields.get("trigger_zones")
            == ["Battlefield", "Graveyard", "Exile"]
        ):
            node.fields["trigger_zones"] = BATTLEFIELD
        return previous(node, build)

    return read


TRIGGERS.register("CycledOrDiscarded", cycled_or_discarded)
TRIGGERS.register("AbilityActivated", activated)
TRIGGER_QUALIFIERS.register(
    "AbilityActivated+ActivatedAbilityIsNonMana", activated_not_for_mana
)
TRIGGERS.readers["Blocks"] = blocks(TRIGGERS.reader("Blocks"))
for _mode in ("LifeGained", "Phase", "Attacks"):
    TRIGGERS.readers[_mode] = named_twice(TRIGGERS.reader(_mode))
TRIGGERS.readers["LeavesBattlefield"] = itself_or_another_leaves(
    TRIGGERS.reader("LeavesBattlefield")
)
TARGETS.readers["ParentTargetController"] = blocker_controller(
    TARGETS.reader("ParentTargetController")
)
TARGETS.readers["TriggeringSource"] = the_blocker(TARGETS.reader("TriggeringSource"))
TARGETS.readers["TriggeringPlayer"] = the_activator(TARGETS.reader("TriggeringPlayer"))
EFFECTS.readers["CopySpell"] = copy_that_ability(EFFECTS.reader("CopySpell"))
_BATTALION = "Attacks+MinCoAttackers"
TRIGGER_QUALIFIERS.readers[_BATTALION] = named_twice(
    TRIGGER_QUALIFIERS.reader(_BATTALION)
)
