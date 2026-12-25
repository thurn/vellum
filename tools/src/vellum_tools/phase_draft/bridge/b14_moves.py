"""Triggers on cards moving between zones that the earlier readers refuse.

- "Is put into [a/your/an opponent's] graveyard from anywhere" or "from your library" is
  `TriggerEvent::PutIntoGraveyard`, whose player is the graveyard's.
- "Enchanted artifact is put into a graveyard" is `TriggerEvent::Dies` of the attached
  permanent, which can only leave the battlefield (CR 303.4).
- "It" or "that card" after a move into a graveyard is the card there.
- "Leaves your graveyard" is `TriggerEvent::LeavesGraveyard`.
- "Enters from a graveyard" and "enters from your hand" are `TriggerEvent::EntersFrom`,
  which reads the zone and never whose it was, so "from your graveyard" is refused.
- "Dies or a creature card is put into a graveyard from a library" is one trigger with an
  alternative (`Trigger::also`).

Every other shape is left to the earlier readers, which refuse it by node kind.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build, Target
from ..node import Json, Node, Unsupported, items, tag
from ..registry import TARGETS, TRIGGER_WRAPPERS, TargetReader, TriggerReader
from ..target_counts import TargetCounts
from ..targets import filter_of
from ..trigger_events import (
    ANOTHER,
    BATTLEFIELD,
    GRAVEYARD,
    SELF,
    expect_plain,
    finish,
    subject,
)

# It registers the reader of `TriggeringSource` that this module reads around.
from . import b8_triggering_source  # isort: skip

# The player and `Players` of each graveyard the words name.
WHOSE: dict[str, tuple[str | None, str]] = {
    "a": (None, "Players::EachPlayer"),
    "your": ("You", "Players::You"),
    "an opponent's": ("Opponent", "Players::EachOpponent"),
}
PUT: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (?P<subject>[^.]+?) is put into "
    r"(?P<whose>a|your|an opponent's) graveyard from (?P<from>anywhere|your library), "
)
LEAVES: re.Pattern[str] = re.compile(r"^Whenever a card leaves your graveyard, ")
LEAVE_BATCH: re.Pattern[str] = re.compile(
    r"^Whenever one or more (?P<types>artifact and/or creature|artifact) cards "
    r"leave your graveyard, "
)
ENTERS_FROM: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) [^.]+? enters(?: the battlefield)? from "
    r"(?P<zone>a graveyard|your hand), "
)
ENTRY_ZONES: dict[str, str] = {"Graveyard": "a graveyard", "Hand": "your hand"}
ATTACHED_PUT: re.Pattern[str] = re.compile(
    r"^When enchanted artifact is put into a graveyard, "
)
# The openings after which "it" is the card in the graveyard: of the permanent with the
# ability, of the attached permanent, and of another card.
ITS_OWN: re.Pattern[str] = re.compile(
    r"^(?:When|Whenever) (?!(?:a|an|another) )[^,]+? is put into your graveyard from "
    r"your library, (?P<effect>.+)$"
)
ANOTHERS: re.Pattern[str] = re.compile(
    r"^(?:When|Whenever) (?:enchanted artifact is put into a graveyard"
    r"|(?:a|an|another) [^,]*?card is put into (?:a|your|an opponent's) graveyard "
    r"from (?:anywhere|your library)), (?P<effect>.+)$"
)
LATER: re.Pattern[str] = re.compile(
    r"\bat the (?:beginning|end) of\b|\bwhen(?:ever)?\b"
)
DIES_OR_MILLED: re.Pattern[str] = re.compile(
    r"^Whenever a creature dies or a creature card is put into a graveyard from a library, "
)


def refuse(kind: str, why: str) -> Unsupported:
    return Unsupported(f"trigger.ChangesZone: {why}", f"trigger:ChangesZone.{kind}")


def triggered(trigger: str) -> str:
    return f"Ability::triggered(&const {{ {trigger} }})"


def owned(player: str) -> Json:
    return {"type": "Owned", "controller": player}


def bare_player(player: str) -> Json:
    return {"type": "Typed", "type_filters": [], "controller": player, "properties": []}


def card_filter(value: Json, dropped: list[Json], build: Build) -> str:
    """The filter of a `Typed` card without "card" itself and the properties in `dropped`,
    which the caller has read."""
    node = Node(dict(value), "valid_card")
    node.expect("type", "Typed", required=True)
    node.fields["type_filters"] = [
        kind for kind in items(node.fields.get("type_filters")) if kind != "Card"
    ]
    node.fields["properties"] = [
        prop for prop in items(node.fields.get("properties")) if prop not in dropped
    ]
    code = filter_of(node, build)
    node.finish()
    return code


def plain(node: Node, zones: list[str]) -> None:
    """The fields a graveyard trigger does not use, once its players have been read."""
    for field in ("phase", "valid_source"):
        node.expect(field, None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("batched", False)
    node.expect("trigger_zones", zones, required=True)


# A subject that names a card of a kind, not the card with the ability, which Phase writes
# as "~" and the drafter as its name or "this <type>".
OF_A_KIND: re.Pattern[str] = re.compile(r"(?:a|an|another) ")


def put_into_graveyard(node: Node, build: Build) -> list[Ability]:
    found = PUT.match(build.description)
    origin = node.take("origin")
    words = {None: "anywhere", "Library": "your library"}
    if found is None or words.get(cast("str | None", origin)) != found["from"]:
        raise refuse("put-into-graveyard.wording", "wording of the move")
    node.expect("destination", "Graveyard", required=True)
    player, whose = WHOSE[found["whose"]]
    said = found["subject"]
    valid_card = node.take("valid_card")
    target = node.take("valid_target")
    if target is not None and (player is None or target != bare_player(player)):
        raise refuse("put-into-graveyard.valid_target", "another player")
    zone = "None" if origin is None else f"Some(Zone::{origin})"
    if valid_card == SELF:
        if OF_A_KIND.match(said):
            raise refuse("put-into-graveyard.wording", "subject")
        plain(node, GRAVEYARD)
        head = f"Trigger::put_into_graveyard({whose}, {zone})"
        return finish(node, build, triggered(head))
    if (
        not OF_A_KIND.match(said)
        or not said.endswith(" card")
        or tag(valid_card) != "Typed"
    ):
        raise refuse("put-into-graveyard.valid_card", "subject")
    card = cast(Json, valid_card)
    properties = items(card.get("properties"))
    other = ANOTHER in properties
    if (
        card.get("controller") is not None
        or "Card" not in items(card.get("type_filters"))
        or other != said.startswith("another ")
        or [p for p in properties if tag(p) == "Owned"]
        != ([] if player is None else [owned(player)])
    ):
        raise refuse("put-into-graveyard.valid_card", "subject")
    dropped = [ANOTHER] if player is None else [ANOTHER, owned(player)]
    kind = "Another" if other else "A"
    who = f"vellum_card::Subject::{kind}({card_filter(card, dropped, build)})"
    plain(node, BATTLEFIELD)
    head = (
        f"Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard {{ from: {zone} }}, "
        f"{who}).whose({whose})"
    )
    return finish(node, build, triggered(head))


def attached_put(node: Node, build: Build) -> list[Ability]:
    node.expect("origin", None)
    node.expect("destination", "Graveyard", required=True)
    node.expect(
        "valid_card",
        {
            "type": "Typed",
            "type_filters": ["Artifact"],
            "controller": None,
            "properties": [{"type": "EnchantedBy"}],
        },
        required=True,
    )
    node.expect("valid_target", None)
    plain(node, BATTLEFIELD)
    who = "vellum_card::Subject::AttachedTo"
    head = f"Trigger::of(vellum_card::TriggerEvent::Dies, {who})"
    return finish(node, build, triggered(head))


def owned_alternatives(node: Node, build: Build) -> list[Ability]:
    """ "Whenever an artifact or enchantment is put into your graveyard from the
    battlefield": every alternative is a card you own."""
    if (
        " is put into your graveyard from the battlefield, " not in build.description
        or node.take("valid_target") != bare_player("You")
    ):
        raise refuse("owner-wording", "wording")
    valid_card = cast(Json, node.take("valid_card"))
    branches: list[object] = []
    for branch in items(valid_card.get("filters")):
        properties = items(cast(Json, branch).get("properties"))
        if tag(branch) != "Typed" or owned("You") not in properties:
            raise refuse("owner", "an alternative that is not yours")
        rest = [p for p in properties if p != owned("You")]
        branches.append({**cast(Json, branch), "properties": rest})
    node.expect("origin", "Battlefield", required=True)
    node.expect("destination", "Graveyard", required=True)
    who = subject({"type": "Or", "filters": branches}, build, True)
    plain(node, BATTLEFIELD)
    head = (
        "Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard "
        f"{{ from: Some(Zone::Battlefield) }}, {who}).whose(Players::You)"
    )
    return finish(node, build, triggered(head))


def enters_from(node: Node, build: Build) -> list[Ability]:
    origin = node.take("origin")
    found = ENTERS_FROM.match(build.description)
    if found is None or ENTRY_ZONES.get(str(origin)) != found["zone"]:
        raise refuse(f"zones:{origin}>Battlefield.wording", "whose zone")
    node.expect("destination", "Battlefield", required=True)
    node.expect("valid_card", SELF, required=True)
    node.expect("batched", False)
    expect_plain(node, zones=BATTLEFIELD, origin=None)
    head = (
        f"Trigger::of(vellum_card::TriggerEvent::EntersFrom(Zone::{origin}), "
        "vellum_card::Subject::This)"
    )
    return finish(node, build, triggered(head))


def clause(value: object, origin: str, destination: str | None) -> object:
    """The `valid_card` of a clause of exactly these zones."""
    node = Node(value, "zone_change_clauses")
    node.expect("origin", {"type": "Equals", "data": origin}, required=True)
    node.expect("destination", destination)
    valid_card = node.take("valid_card")
    node.finish()
    return valid_card


def clauses(node: Node, build: Build) -> list[Ability]:
    """A trigger whose moves Phase lists in `zone_change_clauses`."""
    found = items(node.take("zone_change_clauses"))
    for field in ("valid_card", "origin", "destination", "valid_target"):
        node.expect(field, None)
    plain(node, BATTLEFIELD)
    if len(found) == 1 and LEAVES.match(build.description):
        card = clause(found[0], "Graveyard", None)
        yours: Json = {
            "type": "Typed",
            "type_filters": ["Card"],
            "controller": "You",
            "properties": [],
        }
        if card != yours:
            raise refuse("clauses.valid_card", "not any card of yours")
        head = "Trigger::leaves_graveyard(Players::You, Filter::Any)"
        return finish(node, build, triggered(head))
    if len(found) != 2:
        raise refuse("zone_change_clauses", "clauses")
    if DIES_OR_MILLED.match(build.description):
        creature: Json = {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [],
        }
        milled: Json = {**creature, "type_filters": ["Creature", "Card"]}
        if (
            clause(found[0], "Battlefield", "Graveyard") != creature
            or clause(found[1], "Library", "Graveyard") != milled
        ):
            raise refuse("clauses.valid_card", "not any creature")
        who = "vellum_card::Subject::A(Filter::Types(Types::CREATURE))"
        head = (
            f"Trigger::of(vellum_card::TriggerEvent::Dies, {who}).also(&const {{ "
            "Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard "
            f"{{ from: Some(Zone::Library) }}, {who}) }})"
        )
        return finish(node, build, triggered(head))
    first = clause(found[0], "Battlefield", "Graveyard")
    second = clause(found[1], "Battlefield", "Graveyard")
    words = re.match(
        r"^Whenever [^.]+? dies or another [^,]+? is put into a graveyard from the "
        r"battlefield, ",
        build.description,
    )
    if first != SELF or words is None:
        raise refuse("zone_change_clauses", "clauses")
    who = subject({"type": "Or", "filters": [first, second]}, build, True)
    head = f"Trigger::of(vellum_card::TriggerEvent::Dies, {who})"
    return finish(node, build, triggered(head))


def your_cards(kind: str) -> Json:
    return {
        "type": "Typed",
        "type_filters": [kind],
        "controller": None,
        "properties": [owned("You")],
    }


def leave_batch(node: Node, build: Build) -> list[Ability]:
    """ "Whenever one or more artifact and/or creature cards leave your graveyard"."""
    found = LEAVE_BATCH.match(build.description)
    assert found is not None
    valid_card = node.take("valid_card")
    branches = (
        items(cast(Json, valid_card).get("filters"))
        if tag(valid_card) == "Or"
        else [valid_card]
    )
    kinds = ["Artifact", "Creature"] if "and/or" in found["types"] else ["Artifact"]
    expected = [your_cards(kind) for kind in kinds]
    if branches != expected:
        raise refuse("leave.valid_card", "not the cards the words name")
    filters = [card_filter(card, [owned("You")], build) for card in expected]
    card = (
        filters[0] if len(filters) == 1 else f"Filter::AnyOf(&[{', '.join(filters)}])"
    )
    node.expect("batched", True, required=True)
    node.expect("origin", "Graveyard", required=True)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD, origin=None)
    head = f"Trigger::leaves_graveyard(Players::You, {card}).batched()"
    return finish(node, build, triggered(head))


def reader_of(node: Node, build: Build) -> TriggerReader | None:
    """The reader of this module for the trigger, or None for an earlier one."""
    mode = build.trigger_mode
    origin, destination = node.fields.get("origin"), node.fields.get("destination")
    if mode == "ChangesZoneAll":
        batch = origin == "Graveyard" and destination is None
        return leave_batch if batch and LEAVE_BATCH.match(build.description) else None
    if mode != "ChangesZone":
        return None
    if node.fields.get("zone_change_clauses"):
        return clauses
    if destination == "Graveyard" and origin in (None, "Library"):
        if origin is None and ATTACHED_PUT.match(build.description):
            return attached_put
        return put_into_graveyard if PUT.match(build.description) else None
    if destination == "Battlefield" and origin in ENTRY_ZONES:
        return enters_from
    valid_card = node.fields.get("valid_card")
    if (origin, destination) == ("Battlefield", "Graveyard") and tag(
        valid_card
    ) == "Or":
        yours = node.fields.get("valid_target") == bare_player("You")
        return owned_alternatives if yours else None
    return None


_triggering_source: TargetReader = TARGETS.reader(b8_triggering_source.KEY)


def moved_card(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """Phase's `TriggeringSource` after a move into a graveyard. Every other trigger, and
    an effect with a later or an earlier instruction, is the earlier reader's."""
    own = ITS_OWN.match(build.description)
    found = own or ANOTHERS.match(build.description)
    earlier = any(link[1] != b8_triggering_source.KEY for link in build.links)
    if (
        up_to
        or earlier
        or build.trigger_mode != "ChangesZone"
        or found is None
        or LATER.search(found["effect"])
    ):
        return _triggering_source(node, build, up_to)
    objects = "Objects::TriggeredOnIn(Zone::Graveyard)" if own else "that_card()"
    return b8_triggering_source.found_object(objects)


def moves(previous: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        return (reader_of(node, build) or previous)(node, build)

    return read


TRIGGER_WRAPPERS.add(moves)
TARGETS.readers[b8_triggering_source.KEY] = moved_card
