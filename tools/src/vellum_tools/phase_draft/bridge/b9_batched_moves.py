"""The reader of the `ChangesZoneAll` trigger mode: "Whenever one or more ...", once per
event however many objects move.

Two shapes are `Trigger::batched`: creatures that die, and cards put into your graveyard from
your library or from anywhere. Every other pair of zones is rejected. So is "leave your
graveyard", because `Malformed::BatchedTrigger` refuses `TriggerEvent::LeavesGraveyard`, and
so is an effect that reads the objects that moved ("them", "that many", "their total
power"), which a batched trigger does not carry.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, node_kind, tag
from ..registry import TRIGGERS
from ..targets import filter_of
from ..trigger_events import ANOTHER, BATTLEFIELD, expect_plain, finish, subject

# A subject holds no other event, so a compound trigger is rejected.
SUBJECT = r"(?:(?!\b(?:enters?|dies?|attacks?|blocks?|becomes?|leaves?)\b).)+?"
DIE: re.Pattern[str] = re.compile(rf"^Whenever one or more {SUBJECT} die(?:, |$)")
PUT: re.Pattern[str] = re.compile(
    r"^Whenever one or more (?:(?P<type>creature|land|permanent) )?cards are put into "
    r"your graveyard from (?P<from>your library|anywhere)(?:, |$)"
)
ORIGINS: dict[str | None, tuple[str, str]] = {
    "Library": ("your library", "Some(Zone::Library)"),
    None: ("anywhere", "None"),
}
OWNED: Json = {"type": "Owned", "controller": "You"}
YOU: Json = {"type": "Typed", "type_filters": [], "controller": "You", "properties": []}
# The `type_filters` entry of each card type the words name, and its filter.
CARD_TYPES: dict[str | None, tuple[list[str], str]] = {
    None: (["Card"], "Filter::Any"),
    "creature": (["Creature", "Card"], "Filter::Types(Types::CREATURE)"),
    "land": (["Land", "Card"], "Filter::Types(Types::LAND)"),
    "permanent": (["Permanent", "Card"], "Filter::Types(Types::PERMANENT)"),
}
# The references to what the trigger's event moved.
MOVED: frozenset[str] = frozenset(
    {"ParentTarget", "TrackedSet", "EventContextAmount", "TriggeringSource"}
)


def moved_reference(value: object) -> str | None:
    """The first tag in `value` that reads the objects that moved."""
    if isinstance(value, dict):
        if (kind := tag(value)) in MOVED:
            return str(kind)
        children = list(value.values())
    elif isinstance(value, list):
        children = items(value)
    else:
        return None
    return next(filter(None, map(moved_reference, children)), None)


def changes_zone_all(node: Node, build: Build) -> list[Ability]:
    node.path = "trigger.ChangesZoneAll"
    node.expect("batched", True, required=True)
    origin = node.take("origin")
    destination = node.take("destination")
    if found := moved_reference(node.fields.get("execute")):
        raise Unsupported(
            f"trigger.ChangesZoneAll: the effect reads what moved ({found})",
            node_kind("trigger.ChangesZoneAll.moved", found),
        )
    if (origin, destination) == ("Battlefield", "Graveyard"):
        return die(node, build)
    if destination == "Graveyard" and origin in ORIGINS:
        return put_into_graveyard(node, build, origin)
    raise Unsupported(
        f"trigger.ChangesZoneAll: unsupported zones {(origin, destination)!r}",
        f"trigger:ChangesZoneAll.zones:{origin}>{destination}",
    )


def die(node: Node, build: Build) -> list[Ability]:
    if not DIE.match(build.description):
        raise wording("die")
    who = subject(node.take("valid_card"), build, leaving=True)
    if not who.startswith(
        ("vellum_card::Subject::A(", "vellum_card::Subject::Another(")
    ):
        raise Unsupported(
            "trigger.ChangesZoneAll.valid_card: one object", "valid_card:Or"
        )
    # The words of `expect_plain` for the two zones, which were taken above.
    expect_plain(node, zones=BATTLEFIELD)
    code = f"Trigger::of(vellum_card::TriggerEvent::Dies, {who}).batched()"
    return finish(node, build, f"Ability::triggered(&const {{ {code} }})")


def put_into_graveyard(node: Node, build: Build, origin: str | None) -> list[Ability]:
    words, zone = ORIGINS[origin]
    match = PUT.match(build.description)
    if match is None or match["from"] != words:
        raise wording("put_into_graveyard")
    types, card = CARD_TYPES[match["type"]]
    filtered = Node(node.take("valid_card"), "valid_card")
    filtered.expect("type", "Typed", required=True)
    filtered.expect("type_filters", types, required=True)
    filtered.expect("controller", None)
    properties = items(filtered.take("properties"))
    other = ANOTHER in properties
    if [prop for prop in properties if prop != ANOTHER] != [OWNED] or other:
        # "Your graveyard" is `whose`; any further property is one the words above lack.
        raise Unsupported(
            "trigger.ChangesZoneAll.valid_card: not just your cards",
            "trigger:ChangesZoneAll.valid_card.properties",
        )
    filtered.finish()
    node.expect("valid_target", YOU, required=True)
    expect_plain(node, zones=BATTLEFIELD)
    code = (
        f"Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard {{ from: {zone} }}, "
        f"vellum_card::Subject::A({card})).whose(Players::You).batched()"
    )
    return finish(node, build, f"Ability::triggered(&const {{ {code} }})")


def wording(event: str) -> Unsupported:
    return Unsupported(
        f"trigger.ChangesZoneAll: wording {event} does not say",
        f"trigger:ChangesZoneAll.{event}.wording",
    )


TRIGGERS.register("ChangesZoneAll", changes_zone_all)
