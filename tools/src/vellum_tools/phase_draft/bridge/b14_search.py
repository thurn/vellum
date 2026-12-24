"""Library searches that `b13_search` and `library_search` do not read.

- "Search your library for up to X ... cards, where X is ...": a counted number.
- "Search target opponent's library for a card": `Effect::SearchZones` of their library.
- "Search your library and/or graveyard for a card named ...", and "your graveyard, hand,
  and library": `Effect::SearchZones` of several zones.
- "Search your library for a white card, a blue card, ...": one card of each kind.
- "Put one onto the battlefield tapped and the other into your hand", as Phase's `split`.
- "If [the additional cost was paid], instead search ...": two whole searches.
- "Target player searches their library ...", of a target chosen earlier or for this.

Every shape is checked against the ability's Oracle text.
"""

from __future__ import annotations

import copy
import re
from typing import cast

from ..amounts import amount
from ..build import Build
from ..library_search import searched_filter
from ..node import Json, Node, Unsupported, node_kind, tag
from ..registry import PREFIX_FOLDS
from ..targets import target
from .b13_dig import stated
from .b13_search import NUMBER_WORDS, check_tail, moved, on_top

INSTEAD = {"type": "AdditionalCostPaidInstead"}
SPLIT_WORDS = "put one onto the battlefield tapped and the other into your hand"
ZONES: dict[str, str] = {
    "Graveyard": "Zone::Graveyard",
    "Hand": "Zone::Hand",
    "Library": "Zone::Library",
}


def reject(kind: str) -> Unsupported:
    return Unsupported(f"{kind}: unsupported shape or wording", kind)


def links_of(child: object) -> list[Json]:
    """The links after the search, each a copy without the marks that say nothing."""
    links: list[Json] = []
    while isinstance(child, dict):
        link = copy.deepcopy(cast(Json, child))
        link.pop("sub_link", None)
        links.append(link)
        child = link.get("sub_ability")
    return links


def bare(link: Json) -> Json:
    """The stated fields of the effect of a link that says nothing else."""
    for key, value in link.items():
        if key in ("effect", "sub_ability") or value is None or value is False:
            continue
        if key == "kind" and value in ("Spell", "Activated"):
            continue
        raise Unsupported(f"sub_ability.{key}: unsupported", f"sub_ability.{key}")
    return stated(cast(Json, link.get("effect") or {}))


def at(links: list[Json], index: int) -> Json:
    if index >= len(links):
        raise reject("SearchLibrary.sub_ability")
    return links[index]


def tail_of(links: list[Json], used: int) -> object:
    return links[used - 1].get("sub_ability")


def counted(value: object, build: Build) -> tuple[str, int | None]:
    """The `Amount` of a search, and its number when the text names one."""
    node = cast(Json, value) if isinstance(value, dict) else {}
    text = build.description.lower()
    if node == {"type": "Fixed", "value": 1}:
        return "Amount::Fixed(1)", 1
    # An "up to" number may be written as a plain count.
    fixed_up_to = node.get("type") == "Fixed" and set(node) == {"type", "value"}
    if fixed_up_to:
        node = {"type": "UpTo", "max": node}
    if node.get("type") != "UpTo" or set(node) != {"type", "max"}:
        raise Unsupported(
            "SearchLibrary.count: unsupported", node_kind("SearchLibrary.count", value)
        )
    maximum = cast(Json, node["max"])
    if tag(maximum) == "Fixed" and type(maximum.get("value")) is int:
        number = cast(int, maximum["value"])
        word = NUMBER_WORDS.get(number, "")
        if not word or f"up to {word} " not in text:
            raise reject("SearchLibrary.count:exactly")
        return f"Amount::Fixed({number})", number
    if "up to x " not in text and "up to that many " not in text:
        raise reject("SearchLibrary.count:counted")
    return amount(maximum, build), None


def effect_search(player: str, card: str, count: str, found: str) -> str:
    if count == "Amount::Fixed(1)":
        return f"search({player}, {card}, Found::{found})"
    searcher = "Players::You" if player == "you()" else player
    return (
        f"Effect::Search {{ player: {searcher}, filter: {card}, count: {count}, "
        f"found: Found::{found} }}"
    )


def zones_search(
    owner: str, zones: list[str], card: str, count: str, found: str, either: bool
) -> str:
    listed = ", ".join(ZONES[zone] for zone in zones)
    return (
        f"Effect::SearchZones {{ searcher: Players::You, owner: &{owner}, "
        f"zones: &[{listed}], filter: {card}, count: {count}, found: Found::{found}, "
        f"either: {str(either).lower()} }}"
    )


def is_shuffle(effect: Json, targeted: bool) -> bool:
    who = cast(Json, effect.get("target") or {})
    if set(effect) != {"type", "target"} or effect["type"] != "Shuffle":
        return False
    if targeted:
        return set(who) == {"type", "group"} and who["type"] == "DeclaredPlayer"
    return who == {"type": "Controller"}


# -- Another player's library ------------------------------------------------------------


def their_found(move: Json, text: str) -> str:
    """The `Found` of the move of cards out of another player's library."""
    destination = move.get("destination")
    tapped = move.pop("enter_tapped", False)
    down = move.pop("face_down_in_exile", False)
    under = move.pop("enters_under", None)
    if move != {
        "type": "ChangeZone",
        "origin": "Library",
        "destination": destination,
        "target": {"type": "Any"},
    }:
        raise reject("SearchLibrary.target_player")
    if destination == "Exile" and under is None and not tapped:
        words = (
            r"exile (?:it|them) face down" if down else r"(?:and )?exile (?:it|them)"
        )
        if re.search(words, text) and down == ("face down" in text):
            return "ExileFaceDown" if down else "Exile"
    if destination == "Graveyard" and under is None and not tapped and not down:
        if re.search(r"put (?:it|them|that card) into their graveyard", text):
            return "IntoGraveyard"
    if destination == "Battlefield" and under == "You" and not tapped and not down:
        if "put that card onto the battlefield under your control" in text:
            return "ThatCardOntoBattlefield"
        if "put it onto the battlefield under your control" in text:
            return "OntoBattlefield"
    raise reject(f"SearchLibrary.target_player@{destination}")


def their_library(node: Node, links: list[Json], build: Build) -> tuple[str, int]:
    """ "Search target opponent's library for ... Then that player shuffles"."""
    text = build.description.lower()
    who = node.take("target_player")
    card = searched_filter(node.take("filter"), build)
    count, _ = counted(node.take("count"), build)
    node.expect("reveal", False)
    node.finish()
    subject = target(who, build)
    word = "opponent" if "opponent" in subject.spec else "player"
    if (
        subject.players != "target_player()"
        or not subject.spec
        or f"search target {word}'s library for " not in text
        or "that player shuffles" not in text
    ):
        raise reject("SearchLibrary.target_player")
    move = at(links, 0)
    down = move.pop("face_down_in_exile", None)
    effect = bare(move)
    if down:
        effect["face_down_in_exile"] = True
    found = their_found(effect, text)
    if not is_shuffle(bare(at(links, 1)), True):
        raise reject("Shuffle.target")
    build.add_target(subject.spec)
    return zones_search(subject.players, ["Library"], card, count, found, False), 2


def target_searches(node: Node, links: list[Json], build: Build) -> tuple[str, int]:
    """ "Target player searches their library for ...": their own library."""
    text = build.description.lower()
    who = node.take("target_player")
    card = searched_filter(node.take("filter"), build)
    count, number = counted(node.take("count"), build)
    reveal = node.take("reveal", False)
    node.finish()
    spec = ""
    if tag(who) == "DeclaredPlayer" and len(build.targets) == 1:
        player = "target_player()"
    else:
        subject = target(who, build)
        player, spec = subject.players, subject.spec
        if player != "target_player()" or not spec:
            raise reject("SearchLibrary.target_player")
    if not re.search(r"(?:searches|then searches) their library for ", text):
        raise reject("SearchLibrary.target_player")
    first = bare(at(links, 0))
    if first.get("type") == "Shuffle":
        if not is_shuffle(first, True) or reveal or number != 1:
            raise reject("SearchLibrary.target_player")
        top = bare(at(links, 1))
        if top.pop("count", {"type": "Fixed", "value": 1}) != {
            "type": "Fixed",
            "value": 1,
        }:
            raise reject("SearchLibrary.target_player")
        if top != {
            "type": "PutAtLibraryPosition",
            "target": {"type": "Any"},
            "position": {"type": "Top"},
        } or not re.search(r"then shuffles and puts that card on top", text):
            raise reject("SearchLibrary.target_player")
        found = "OnTopAfterShuffle"
    else:
        tapped = first.pop("enter_tapped", False)
        if (
            first
            != {
                "type": "ChangeZone",
                "origin": "Library",
                "destination": "Battlefield",
                "target": {"type": "Any"},
            }
            or not tapped
            or reveal
            or number != 1
            or "puts it onto the battlefield tapped, then shuffles" not in text
            or not is_shuffle(bare(at(links, 1)), True)
        ):
            raise reject("SearchLibrary.target_player")
        found = "OntoBattlefieldTapped"
    if spec:
        build.add_target(spec)
    return effect_search(player, card, count, found), 2


# -- Several zones -----------------------------------------------------------------------


def several_zones(node: Node, links: list[Json], build: Build) -> tuple[str, int]:
    """ "Search your graveyard, hand, and library for ..."."""
    text = build.description.lower()
    zones = node.take("source_zones")
    card = searched_filter(node.take("filter"), build)
    count, number = counted(node.take("count"), build)
    reveal = node.take("reveal", False)
    node.finish()
    names = [str(zone) for zone in cast(list[object], zones)]
    said = ""
    either = False
    if names == ["Graveyard", "Library"] and "your library and/or graveyard" in text:
        said, either, names = "either", True, ["Library", "Graveyard"]
    elif names == ["Graveyard", "Hand", "Library"]:
        if "your graveyard, hand, and library" in text:
            said = "all"
    if not said or number != 1:
        raise reject("SearchLibrary.source_zones")
    move = bare(at(links, 0))
    destination = move.get("destination")
    if move != {
        "type": "ChangeZone",
        "destination": destination,
        "target": {"type": "Any"},
    }:
        raise reject("SearchLibrary.source_zones@move")
    if (
        destination == "Hand"
        and reveal
        and "reveal it, and put it into your hand" in text
    ):
        found = "RevealToHand"
    elif destination == "Battlefield" and not reveal:
        if "put it onto the battlefield, then shuffle" not in text:
            raise reject("SearchLibrary.wording")
        found = "OntoBattlefield"
    else:
        raise reject("SearchLibrary.source_zones@move")
    used = 1
    if either:
        # Phase repeats the move, naming the card it found.
        repeat = bare(at(links, 1))
        if repeat != {
            "type": "ChangeZone",
            "destination": destination,
            "target": {"type": "TrackedSet", "id": 0},
        }:
            raise reject("SearchLibrary.source_zones@move")
        shuffle = dict(at(links, 2))
        condition = shuffle.pop("condition", None)
        if (
            tag(condition) != "ScopedPlayerMatches"
            or "if you search your library this way, shuffle" not in text
            or not is_shuffle(bare(shuffle), False)
        ):
            raise reject("SearchLibrary.source_zones@shuffle")
        used = 3
    else:
        if not is_shuffle(bare(at(links, 1)), False):
            raise reject("Shuffle.target")
        used = 2
    return zones_search("Players::You", names, card, count, found, either), used


# -- Kinds, splits and counted numbers ---------------------------------------------------


def one_of_each(node: Node, links: list[Json], build: Build) -> tuple[str, int]:
    """ "Search your library for a white card, a blue card, ... Reveal those cards, put
    them into your hand"."""
    text = build.description.lower()
    constraint = Node(node.take("selection_constraint"), "SearchLibrary.constraint")
    constraint.expect("type", "MatchEachFilter", required=True)
    kinds = constraint.take("filters")
    constraint.finish()
    value = node.take("filter")
    if (
        not isinstance(kinds, list)
        or value != {"type": "Or", "filters": kinds}
        or not 2 <= len(cast(list[object], kinds)) <= 5
    ):
        raise reject("SearchLibrary.selection_constraint")
    number = len(cast(list[object], kinds))
    node.expect("count", {"type": "Fixed", "value": number}, required=True)
    reveal = node.take("reveal", False)
    node.finish()
    card = searched_filter(value, build)
    move = bare(at(links, 0))
    used = 1
    if (
        move
        == {
            "type": "ChangeZone",
            "origin": "Library",
            "destination": "Hand",
            "target": {"type": "Any"},
        }
        and reveal
        and re.search(
            r"reveal (?:them|those cards), put them into your hand, then shuffle", text
        )
    ):
        found = (
            "RevealOneOfEachToHand"
            if number == 2
            else "OneOfEach(PutTo::Hand { reveal: true })"
        )
    elif (
        move
        == {
            "type": "ChangeZone",
            "origin": "Library",
            "destination": "Graveyard",
            "target": {"type": "Any"},
        }
        and not reveal
        and re.search(
            r"put (?:them|those cards) into your graveyard, then shuffle", text
        )
    ):
        found = "OneOfEach(PutTo::Graveyard)"
    elif (
        move
        == {
            "type": "ChangeZone",
            "origin": "Library",
            "destination": "Battlefield",
            "target": {"type": "Any"},
            "enter_tapped": True,
        }
        and not reveal
        and "put them onto the battlefield tapped, then shuffle" in text
    ):
        found = "OneOfEach(PutTo::Battlefield { tapped: true })"
    else:
        raise reject("SearchLibrary.selection_constraint@move")
    following = bare(at(links, used))
    if following == {
        "type": "ChangeZone",
        "destination": "Hand",
        "target": {"type": "TrackedSet", "id": 0},
    }:
        # Phase repeats the move, naming the cards it found.
        used += 1
        following = bare(at(links, used))
    if not is_shuffle(following, False):
        raise reject("Shuffle.target")
    return (
        f"Effect::Search {{ player: Players::You, filter: {card}, "
        f"count: Amount::Fixed({number}), found: Found::{found} }}"
    ), used + 1


def split_between(node: Node, links: list[Json], build: Build) -> tuple[str, int]:
    """ "Put one onto the battlefield tapped and the other into your hand"."""
    text = build.description.lower()
    divided = node.take("split")
    card = searched_filter(node.take("filter"), build)
    _, number = counted(node.take("count"), build)
    reveal = node.take("reveal", False)
    node.finish()
    if (
        divided
        != {
            "primary_destination": "Battlefield",
            "primary_count": 1,
            "primary_enter_tapped": True,
            "rest_destination": "Hand",
        }
        or not reveal
        or number != 2
        or SPLIT_WORDS not in text
    ):
        raise reject("SearchLibrary:split")
    used = 0
    first = bare(at(links, 0))
    if first == {
        "type": "ChangeZone",
        "destination": "Battlefield",
        "target": {"type": "ParentTarget"},
        "enter_tapped": True,
    }:
        # Phase repeats the move of the card put onto the battlefield.
        used = 1
    if not is_shuffle(bare(at(links, used)), False):
        raise reject("Shuffle.target")
    found = (
        "Split { first: PutTo::Battlefield { tapped: true }, "
        "rest: PutTo::Hand { reveal: false } }"
    )
    return effect_search("you()", card, "Amount::Fixed(2)", found), used + 1


def counted_number(node: Node, links: list[Json], build: Build) -> tuple[str, int]:
    """ "Search your library for up to X basic land cards, where X is ..."."""
    card = searched_filter(node.take("filter"), build)
    count, _ = counted(node.take("count"), build)
    reveal = node.take("reveal", False)
    node.finish()
    if type(reveal) is not bool:
        raise reject("SearchLibrary.reveal")
    raw: list[object] = list(links)
    if tag(at(links, 0).get("effect")) == "Shuffle":
        found = on_top(raw, reveal, True, build)
    else:
        found, _ = moved(raw, reveal, False, build)
    return effect_search("you()", card, count, found), 2


def paid_for(build: Build) -> str:
    """The condition of "if [the additional cost was paid]"."""
    if any(o.startswith("CastingOption::Evidence(") for o in build.casting):
        if "if evidence was collected" in build.description.lower():
            return "Condition::Paid(CastingKind::Evidence)"
    from .b1_cost_slots import kicked

    return kicked(build)


def instead(body: Node, links: list[Json], build: Build) -> str:
    """ "Search your library for a basic land card. If evidence was collected, instead
    search your library for a creature or land card." """
    alternative = dict(links[0])
    alternative.pop("condition")
    otherwise = alternative.pop("else_ability", None)
    if len(links) < 3 or otherwise != links[0].get("else_ability") or not otherwise:
        raise reject("condition:AdditionalCostPaidInstead")
    second = cast(Json, alternative.get("effect"))
    rest = links_of(alternative.get("sub_ability"))
    if (
        links_of(otherwise) != rest
        or len(rest) != 2
        or "instead " not in (build.description)
    ):
        raise reject("condition:AdditionalCostPaidInstead")
    condition = paid_for(build)
    searches: list[str] = []
    for fields in (second, dict(body.fields)):
        node = Node(copy.deepcopy(fields), "SearchLibrary")
        node.expect("type", "SearchLibrary")
        card = searched_filter(node.take("filter"), build)
        count, _ = counted(node.take("count"), build)
        reveal = node.take("reveal", False)
        node.finish()
        found, _ = moved(list(copy.deepcopy(rest)), bool(reveal), False, build)
        searches.append(effect_search("you()", card, count, found))
    return f"if_else({condition}, &{searches[0]}, &{searches[1]})"


def shape_of(body: Node, links: list[Json]) -> str:
    """Which reader of this module takes the search, or "" when another does."""
    fields = body.fields
    who = tag(fields.get("target_player"))
    if fields.get("source_zones") is not None:
        return "zones"
    if who in ("DeclaredPlayer", "Player"):
        return "target"
    if who == "Typed":
        return "their"
    if who is not None:
        return ""
    if tag(fields.get("selection_constraint")) == "MatchEachFilter":
        return "each"
    if fields.get("split") is not None:
        divided = cast(Json, fields["split"])
        return "split" if divided.get("primary_destination") == "Battlefield" else ""
    if links and links[0].get("condition") == INSTEAD:
        return "instead" if links[0].get("else_ability") else ""
    count = fields.get("count")
    if tag(count) == "UpTo" and tag(cast(Json, count).get("max")) == "Ref":
        maximum = cast(Json, cast(Json, count)["max"])
        return "counted" if tag(maximum) == "Ref" else ""
    return ""


READERS = {
    "zones": several_zones,
    "target": target_searches,
    "their": their_library,
    "each": one_of_each,
    "split": split_between,
    "counted": counted_number,
}


def more_searches(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    if body.fields.get("type") != "SearchLibrary" or duration is not None:
        return None
    links = links_of(child)
    shape = shape_of(body, links)
    if not shape:
        return None
    if shape == "instead":
        expression = instead(body, links, build)
        build.links.append(("SearchLibrary", "Any", "Hand"))
        return expression, None
    node = Node(copy.deepcopy(body.fields), "SearchLibrary")
    node.take("type")
    expression, used = READERS[shape](node, links, build)
    tail = tail_of(links, used)
    if tail is not None:
        check_tail(tail, "Hand", None, build)
    build.links.append(("SearchLibrary", "Any", "Library"))
    return expression, tail


# Before `b13_search`, which refuses these shapes.
PREFIX_FOLDS.readers.insert(0, more_searches)
