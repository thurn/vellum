"""A library search, which Phase splits into a chain of sub-abilities, as one `search(..)`."""

from __future__ import annotations

from typing import cast

from .build import Build
from .node import Json, Node, Unsupported, fixed, tag
from .registry import FOLDS, SEARCH_FILTERS
from .targets import card_filter_of

# Where a `SearchLibrary` chain puts what it finds: the destination of its `ChangeZone`
# and whether the search reveals, the Oracle words for one card and for several, and the
# `Found`. Each Oracle wording is matched with ", then shuffle" after it, as Vellum renders
# it, so that a found card's other words ("tapped", "under your control") are never lost.
FOUND: tuple[tuple[str | None, bool, bool, str, str], ...] = (
    ("Hand", True, False, "reveal it, put it into your hand", "RevealToHand"),
    ("Hand", True, True, "reveal them, put them into your hand", "RevealToHand"),
    ("Hand", False, False, "put it into your hand", "ItToHand"),
    ("Hand", False, False, "put that card into your hand", "ToHand"),
    ("Hand", False, True, "put them into your hand", "ItToHand"),
    ("Hand", False, True, "put those cards into your hand", "ToHand"),
    ("Battlefield", False, False, "put it onto the battlefield", "OntoBattlefield"),
    ("Battlefield", False, True, "put them onto the battlefield", "OntoBattlefield"),
    (
        "Battlefield",
        False,
        False,
        "put that card onto the battlefield",
        "ThatCardOntoBattlefield",
    ),
    (
        "Battlefield+tapped",
        False,
        False,
        "put it onto the battlefield tapped",
        "OntoBattlefieldTapped",
    ),
    (
        "Battlefield+tapped",
        False,
        True,
        "put them onto the battlefield tapped",
        "OntoBattlefieldTapped",
    ),
)
NUMBERS = ("", "a", "two", "three", "four", "five")


def link_effect(link: Node, kind: str) -> Node:
    """The effect of a later link of a fold's chain, which must have no other part."""
    if link.take("kind") not in ("Spell", "Activated"):
        raise Unsupported("sub_ability.kind: unsupported", "sub_ability.kind")
    for key in ("cost", "duration", "description", "target_prompt", "condition"):
        link.expect(key, None)
    link.expect("else_ability", None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        link.expect(key, False)
    link.take("sub_ability")
    effect_node = Node(link.take("effect"), f"{kind} sub_ability.effect")
    link.finish()
    effect_node.expect("type", kind, required=True)
    return effect_node


def searched_filter(value: object, build: Build) -> str:
    """The `Filter` of a `SearchLibrary` node's `filter`."""
    node = Node(value, "SearchLibrary.filter")
    kind = node.take("type")
    if kind == "Any":
        node.finish()
        return "Filter::Any"
    read = card_filter_of if kind == "Typed" else SEARCH_FILTERS.reader(kind)
    result = read(node, build)
    node.finish()
    return result


def search_chain(chain: list[Node], build: Build) -> str | None:
    """ "Search your library for [a card], [put it somewhere], then shuffle": Phase's
    `SearchLibrary`, `ChangeZone` from the library and `Shuffle` of its controller, as one
    `search(..)`. "Reveal it, then shuffle and put that card on top" is the same search
    with a `Shuffle` and a `PutAtLibraryPosition` on top. The Oracle words for where the
    cards go are matched exactly, so a parse that left a word out is rejected."""
    head = chain[0]
    search = head.fields.get("effect")
    if (
        not isinstance(search, dict)
        or cast(Json, search).get("type") != "SearchLibrary"
    ):
        return None
    # Cultivate's "put one ... and the other ..." is a fold of its own.
    if "put one" in build.description and "the other" in build.description:
        return None
    if len(chain) != 3:
        raise Unsupported(
            "SearchLibrary: an unsupported chain", "SearchLibrary.sub_ability"
        )
    if head.take("duration") is not None:
        raise Unsupported("SearchLibrary: a duration", "SearchLibrary.duration")
    node = Node(head.take("effect"), "SearchLibrary")
    node.take("type")
    card = searched_filter(node.take("filter"), build)
    count = fixed(node.take("count"), 1, 5)
    reveal = node.take("reveal")
    node.finish()
    if type(reveal) is not bool:
        raise Unsupported(
            "SearchLibrary.reveal: expected a boolean", "SearchLibrary.reveal"
        )
    text = build.description.lower()
    cards = f"up to {NUMBERS[count]} " if count > 1 else ""
    if count > 1 and cards not in text:
        raise Unsupported('SearchLibrary: not "up to"', "SearchLibrary.count")
    second = chain[1].fields.get("effect")
    if tag(second) == "Shuffle":
        shuffle = link_effect(chain[1], "Shuffle")
        shuffle.expect("target", {"type": "Controller"}, required=True)
        shuffle.finish()
        top = link_effect(chain[2], "PutAtLibraryPosition")
        top.expect("target", {"type": "Any"}, required=True)
        top.expect("position", {"type": "Top"}, required=True)
        top.finish()
        words = "reveal it, then shuffle and put that card on top"
        found = "RevealOnTopAfterShuffle"
        if not reveal:
            words, found = "then shuffle and put that card on top", "OnTopAfterShuffle"
        if count != 1 or words not in text:
            raise Unsupported(
                "SearchLibrary: unsupported wording", "SearchLibrary.wording"
            )
    else:
        move = link_effect(chain[1], "ChangeZone")
        move.expect("origin", "Library", required=True)
        destination = move.take("destination")
        move.expect("target", {"type": "Any"}, required=True)
        tapped = move.take("enter_tapped", False)
        for key in (
            "owner_library",
            "enter_transformed",
            "under_your_control",
            "enters_attacking",
        ):
            move.expect(key, False)
        move.finish()
        shuffle = link_effect(chain[2], "Shuffle")
        shuffle.expect("target", {"type": "Controller"}, required=True)
        shuffle.finish()
        place = f"{destination}+tapped" if tapped is True else destination
        found = next(
            (
                name
                for to, revealed, several, words, name in FOUND
                if (to, revealed, several) == (place, reveal, count > 1)
                and f"{words}, then shuffle" in text
            ),
            "",
        )
        if not found:
            raise Unsupported(
                "SearchLibrary: unsupported wording", "SearchLibrary.wording"
            )
    if count == 1:
        return f"search(you(), {card}, Found::{found})"
    return (
        f"Effect::Search {{ player: Players::You, filter: {card}, "
        f"count: Amount::Fixed({count}), found: Found::{found} }}"
    )


FOLDS.add(search_chain)
