"""Library searches that `library_search.search_chain` does not read.

A search is Phase's `SearchLibrary`, the move of the found cards out of the library and a
`Shuffle`, and then whatever the text says next. `search_prefix` reads those first links as
one `Effect::Search` and hands the rest of the chain back to be read as ordinary links, so
it also reads a search that is not the first instruction of its ability.

The words for where the cards go are matched up to the shuffle that follows them, so a
parse that left a word out ("tapped with a stun counter on it") is rejected. Older Oracle
text says "that card" where newer text says "it", or "Then shuffle" as its own sentence,
and both name one `Found`. The landing rule's render comparison still refuses a card whose
words the renderer does not say back.
"""

from __future__ import annotations

import copy
import json
import re
from typing import cast

from ..amounts import amount
from ..build import Build
from ..library_search import link_effect, search_chain, searched_filter
from ..node import Json, Node, Unsupported, node_kind, tag
from ..registry import PREFIX_FOLDS
from ..targets import target

# Phase's `max` for "any number of".
ANY_NUMBER = 2147483647
NUMBER_WORDS: dict[int, str] = dict(
    enumerate(
        ("two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"), 2
    )
)

# What may stand between the words for where the cards go and "shuffle".
SHUFFLE = r"(?:, then|\. then|,) shuffle"
# The one wording of a search by a targeted player, which is of their own library.
OWN = r"target (?:player|opponent) searches their library"
ONE = r"(?:it|that card|the card)"
EACH = r"(?:it|that card|the card|them|those cards)"
REVEALED = rf"reveals? {EACH},? (?:and )?puts? {EACH} into (?:your|their) hand"
# The words for a `Found`, by the destination of the move, whether the search reveals and
# whether the permanent enters tapped.
WORDS: dict[tuple[str, bool, bool], tuple[tuple[str, str], ...]] = {
    ("Hand", True, False): ((REVEALED, "RevealToHand"),),
    ("Hand", False, False): (
        (r"puts? (?:it|them) into (?:your|their) hand", "ItToHand"),
        (
            r"puts? (?:that card|the card|those cards) into (?:your|their) hand",
            "ToHand",
        ),
    ),
    ("Battlefield", False, False): (
        (r"puts? (?:it|them) onto the battlefield", "OntoBattlefield"),
        (
            r"puts? (?:that card|the card|those cards) onto the battlefield",
            "ThatCardOntoBattlefield",
        ),
    ),
    ("Battlefield", False, True): (
        (rf"puts? {EACH} onto the battlefield tapped", "OntoBattlefieldTapped"),
    ),
    ("Graveyard", False, False): (
        (rf"puts? {EACH} into (?:your|their) graveyard", "IntoGraveyard"),
    ),
    ("Exile", False, False): ((rf"exiles? {EACH}", "Exile"),),
}
MOVE_FLAGS = (
    "owner_library",
    "enter_transformed",
    "under_your_control",
    "enters_attacking",
)


def plain_link(value: object) -> Node:
    """A link of the search itself, which may only be marked as the next sentence."""
    if not isinstance(value, dict):
        raise Unsupported(
            "SearchLibrary: an unsupported chain", "SearchLibrary.sub_ability"
        )
    link = copy.deepcopy(cast(Json, value))
    if link.get("sub_link") == "SequentialSibling":
        del link["sub_link"]
    if link.get("sorcery_speed") is None:
        link["sorcery_speed"] = False
    return Node(link, "sub_ability")


def found_count(value: object, build: Build) -> tuple[str, int | None]:
    """The `Amount` of a search, and its number when the text names one."""
    node = value if isinstance(value, dict) else {}
    text = build.description.lower()
    if node.get("type") == "Fixed" and type(node.get("value")) is int:
        most = cast(int, node["value"])
        exact = True
    elif node.get("type") == "UpTo" and set(node) == {"type", "max"}:
        maximum = cast(Json, node["max"])
        exact = False
        if tag(maximum) == "Fixed" and type(maximum.get("value")) is int:
            most = cast(int, maximum["value"])
        else:
            expression = amount(maximum, build)
            if expression != "Amount::ThatMany" or "up to that many" not in text:
                raise Unsupported(
                    "SearchLibrary.count: up to a counted number",
                    "SearchLibrary.count:counted",
                )
            return expression, None
    else:
        raise Unsupported(
            "SearchLibrary.count: unsupported", node_kind("SearchLibrary.count", value)
        )
    if most == 1 and exact:
        return "Amount::Fixed(1)", 1
    if most == ANY_NUMBER and not exact and "any number of" in text:
        return "Amount::Fixed(u8::MAX)", most
    # "Search your library for three cards" must find three of any card, and may find
    # fewer of cards with a quality (CR 701.23b), as `Effect::Search` does. The renderer
    # says "up to three" for both, so the landing rule refuses the first wording.
    word = NUMBER_WORDS.get(most, "")
    if not word or not re.search(rf"\b(?:up to|for) {word} ", text):
        raise Unsupported('SearchLibrary: not "up to"', "SearchLibrary.count:exactly")
    return f"Amount::Fixed({most})", most


def on_top(links: list[object], reveal: bool, several: bool, build: Build) -> str:
    """ "Then shuffle and put that card on top": the `Found`."""
    shuffle = link_effect(plain_link(links[0]), "Shuffle")
    shuffle.expect("target", {"type": "Controller"}, required=True)
    shuffle.finish()
    if len(links) < 2:
        raise Unsupported(
            "SearchLibrary: an unsupported chain", "SearchLibrary.sub_ability"
        )
    top = link_effect(plain_link(links[1]), "PutAtLibraryPosition")
    top.expect("target", {"type": "Any"}, required=True)
    top.expect("position", {"type": "Top"}, required=True)
    top.expect("count", {"type": "Fixed", "value": 1})
    top.finish()
    said = rf"then shuffle and put {ONE} on top"
    if reveal:
        said = rf"reveal {ONE}, {said}"
    if several or not re.search(said, build.description, re.IGNORECASE):
        raise Unsupported("SearchLibrary: unsupported wording", "SearchLibrary.wording")
    return "RevealOnTopAfterShuffle" if reveal else "OnTopAfterShuffle"


def moved(
    links: list[object], reveal: bool, targeted: bool, build: Build
) -> tuple[str, str]:
    """The `Found` and the destination of a search whose cards a `ChangeZone` moves."""
    link = plain_link(links[0])
    # Phase marks the move whose cards a later link names; `check_tail` checks that link.
    link.fields["forward_result"] = False
    move = link_effect(link, "ChangeZone")
    move.expect("origin", "Library", required=True)
    destination = move.take("destination")
    move.expect("target", {"type": "Any"}, required=True)
    tapped = move.take("enter_tapped", False)
    for key in MOVE_FLAGS:
        move.expect(key, False)
    move.finish()
    if len(links) < 2 or not isinstance(links[1], dict):
        raise Unsupported(
            "SearchLibrary: no shuffle after the move", "SearchLibrary.sub_ability"
        )
    then = tag(cast(Json, links[1]).get("effect"))
    if then != "Shuffle":
        raise Unsupported(
            f"SearchLibrary: {then} before the shuffle",
            f"SearchLibrary.move:{then}",
        )
    shuffle = link_effect(plain_link(links[1]), "Shuffle")
    check_shuffle(shuffle.take("target"), targeted)
    shuffle.finish()
    said = WORDS.get((str(destination), reveal, tapped is True), ())
    found = next(
        (
            name
            for words, name in said
            if re.search(words + SHUFFLE, build.description, re.IGNORECASE)
        ),
        None,
    )
    if found is None:
        raise Unsupported("SearchLibrary: unsupported wording", "SearchLibrary.wording")
    return found, str(destination)


def split(value: object, count: int | None, reveal: bool, build: Build) -> str:
    """ "Put one into your hand and the other into your graveyard": `Found::Split`."""
    said = "put one into your hand and the other into your graveyard. then shuffle"
    if (
        value
        != {
            "primary_destination": "Hand",
            "primary_count": 1,
            "rest_destination": "Graveyard",
        }
        or count != 2
        or said not in build.description.lower()
    ):
        raise Unsupported("SearchLibrary: unsupported split", "SearchLibrary.split")
    return (
        f"Split {{ first: PutTo::Hand {{ reveal: {str(reveal).lower()} }}, "
        "rest: PutTo::Graveyard }"
    )


def searching(value: object, build: Build) -> str:
    """The player who searches their library: you, or "target player"."""
    if value is None:
        return "you()"
    subject = target(value, build)
    if (
        not subject.players
        or not subject.spec
        or not re.search(OWN, build.description, re.IGNORECASE)
    ):
        raise Unsupported(
            "SearchLibrary.target_player: not a search of the player's own library",
            "SearchLibrary.target_player",
        )
    build.add_target(subject.spec)
    return subject.players


def check_shuffle(value: object, targeted: bool) -> None:
    """The shuffle is by the owner of the searched library."""
    effect = cast(Json, value) if isinstance(value, dict) else {}
    if not targeted:
        if effect != {"type": "Controller"}:
            raise Unsupported(
                "SearchLibrary: another player shuffles", "Shuffle.target"
            )
    elif set(effect) != {"type", "group"} or effect["type"] != "DeclaredPlayer":
        raise Unsupported("SearchLibrary: another player shuffles", "Shuffle.target")


def check_tail(tail: object, destination: str, count: int | None, build: Build) -> None:
    """A later link's "it" is the card the search put onto the battlefield, which only the
    first link after the search can name (`b1_damage_trigger.parent_target`)."""
    text = json.dumps(tail)
    if '"ParentTarget"' not in text:
        return
    rest = dict(cast(Json, tail))
    after = rest.pop("sub_ability", None)
    if (
        build.targets
        or destination != "Battlefield"
        or count != 1
        or '"ParentTarget"' in json.dumps(after)
        # "It's still a land" names the found card as `SelfRef`, which would be read as
        # the source of the ability.
        or '"SelfRef"' in text
    ):
        raise Unsupported(
            "SearchLibrary: a later link names a card the search did not put there",
            "SearchLibrary.sub_ability:ParentTarget",
        )


def search_prefix(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    """The effect of a search and the chain left after its shuffle, or None when the body
    is no search or another reader takes the whole chain."""
    if body.fields.get("type") != "SearchLibrary":
        return None
    # `b13_repeat` reads the search of the target's controller.
    if tag(body.fields.get("target_player")) == "ParentTargetController":
        return None
    description = build.description
    if "put one" in description and "the other" in description:
        return None
    links: list[object] = []
    link = child
    while isinstance(link, dict):
        links.append(link)
        link = cast(Json, link).get("sub_ability")
    if not links:
        return None
    # "If this spell was kicked, instead search ..." replaces the search, so
    # `b1_cost_slots.kicked_instead` must read the whole chain.
    instead = {"type": "AdditionalCostPaidInstead"}
    if any(cast(Json, item).get("condition") == instead for item in links):
        return None
    if not parent:
        chain = [{"effect": dict(body.fields), "duration": duration}, *links]
        try:
            read = search_chain(
                [Node(copy.deepcopy(item), "ability") for item in chain], build
            )
        except Unsupported:
            read = None
        if read is not None:
            return None
    if duration is not None:
        raise Unsupported("SearchLibrary: a duration", "SearchLibrary.duration")
    node = Node(copy.deepcopy(body.fields), "SearchLibrary")
    node.take("type")
    card = searched_filter(node.take("filter"), build)
    stated = node.take("count")
    reveal = node.take("reveal", False)
    divided = node.take("split")
    searched = node.take("target_player")
    node.finish()
    expression, count = found_count(stated, build)
    if type(reveal) is not bool:
        raise Unsupported(
            "SearchLibrary.reveal: expected a boolean", "SearchLibrary.reveal"
        )
    searcher = searching(searched, build)
    targeted = searched is not None
    if divided is not None:
        if targeted:
            raise Unsupported("SearchLibrary: unsupported split", "SearchLibrary.split")
        found = split(divided, count, reveal, build)
        destination = "Hand"
        shuffle = link_effect(plain_link(links[0]), "Shuffle")
        check_shuffle(shuffle.take("target"), False)
        shuffle.finish()
        used = 1
    elif tag(cast(Json, links[0]).get("effect")) == "Shuffle":
        if targeted:
            raise Unsupported(
                "SearchLibrary: another player's cards put on top",
                "SearchLibrary.target_player",
            )
        found = on_top(links, reveal, count != 1, build)
        destination, used = "Library", 2
    else:
        found, destination = moved(links, reveal, targeted, build)
        used = 2
    tail = cast(Json, links[used - 1]).get("sub_ability")
    if tail is not None:
        check_tail(tail, destination, count, build)
    build.links.append(("SearchLibrary", "Any", destination))
    if count == 1:
        return f"search({searcher}, {card}, Found::{found})", tail
    # As `search_chain` writes it.
    player = "Players::You" if searcher == "you()" else searcher
    return (
        f"Effect::Search {{ player: {player}, filter: {card}, "
        f"count: {expression}, found: Found::{found} }}"
    ), tail


PREFIX_FOLDS.add(search_prefix)
