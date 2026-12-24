"""Where cards a player looked at, revealed or found go: Vellum's `PutTo`.

- Phase's `Dig` is "look at the top N cards of your library. Put [up to] K [filter] cards
  from among them [somewhere]. Put the rest [somewhere]": Collected Company, Stock Up and Once
  Upon a Time. It drafts as `dig_choose` with a `Choose`, or as `dig` with
  `taken_into_hand(K)` or `may_reveal_into_hand(filter)` for the shapes the cards written
  before `PutTo` use. Phase gives no order for the cards put on the bottom, so the reader
  takes it from the ability's Oracle text and rejects a description that names none.
- Phase's `RevealUntil` is "reveal cards from the top of your library until you reveal a
  [filter] card. Put that card [kept] and [the rest somewhere]": Hermit Druid. Phase's
  `rest_destination` is wrong for Hermit Druid (it says `Library`), so the rest comes from the
  Oracle text, by the exact phrasings in `REST_PHRASES`.
- A `SearchLibrary` for two cards followed by a `ChangeZone` and a `Shuffle` is Cultivate's
  "put one onto the battlefield tapped and the other into your hand". Phase drops the hand,
  so the reader accepts only that exact phrasing and drafts `Found::Split`.
- A `HasSupertype` filter property: "basic", "legendary" or "snow".

Everything else is rejected with its node kind, because a draft that renders correctly but
does something else is the one failure no check catches.
"""

from __future__ import annotations

import re

from ..amounts import amount
from ..build import Build
from ..node import Node, Unsupported, fixed, node_kind, tag
from ..registry import EFFECTS, FOLDS, PROPERTIES, SEARCH_FILTERS
from ..targets import card_filter_of, target

SUPERTYPES: dict[str, str] = {
    "Basic": "Supertypes::BASIC",
    "Legendary": "Supertypes::LEGENDARY",
    "Snow": "Supertypes::SNOW",
}

# "... on the bottom of your library in any order" and "... in a random order".
BOTTOM_ORDERS: tuple[tuple[str, str], ...] = (
    ("on the bottom of your library in any order", "LibraryOrder::Any"),
    ("on the bottom of your library in a random order", "LibraryOrder::Random"),
)

# The rest of a reveal-until, by exact phrase: Phase's `rest_destination` is not read.
REST_PHRASES: tuple[tuple[str, str], ...] = (
    (
        "and all other cards revealed this way into your graveyard",
        "LibraryRest::Graveyard",
    ),
    (
        "Put the rest on the bottom of your library in a random order",
        "LibraryRest::Bottom(LibraryOrder::Random)",
    ),
    ("the rest into your graveyard", "LibraryRest::Graveyard"),
    ("and exile all other cards revealed this way", "LibraryRest::Exile"),
)

SPLIT_PHRASE = "put one onto the battlefield tapped and the other into your hand"
SPLIT = (
    "Found::Split { first: PutTo::Battlefield { tapped: true }, "
    "rest: PutTo::Hand { reveal: false } }"
)

# "You may reveal a creature or land card from among them and put it into your hand": the
# chosen card is revealed, not every card looked at.
REVEAL_CHOSEN: re.Pattern[str] = re.compile(
    r"\breveal (?:an?|up to \w+) [^.]*? from among them\b"
)


def has_supertype(node: Node, build: Build) -> str:
    value = node.take("value")
    if not isinstance(value, str) or value not in SUPERTYPES:
        raise Unsupported(
            f"target property.value: unsupported supertype {value!r}",
            node_kind("target_property", f"HasSupertype:{value}"),
        )
    return f"Filter::Supertypes({SUPERTYPES[value]})"


def card_filter(value: object, build: Build) -> str:
    """The `Filter` of a `Dig`, `RevealUntil` or `SearchLibrary` node's `filter`."""
    node = Node(value, "filter")
    kind = node.fields.get("type")
    if kind == "Any":
        node.take("type")
        node.finish()
        return "Filter::Any"
    if kind == "HasChosenName":
        return SEARCH_FILTERS.reader(kind)(node, build)
    if kind != "Typed":
        raise Unsupported(
            f"filter.type: unsupported value {kind!r}", node_kind("filter", kind)
        )
    node.take("type")
    result = card_filter_of(node, build)
    node.finish()
    return result


def put_to(destination: object, tapped: bool, reveal: bool) -> str:
    if destination == "Hand":
        return f"PutTo::Hand {{ reveal: {str(reveal).lower()} }}"
    if destination == "Battlefield":
        return f"PutTo::Battlefield {{ tapped: {str(tapped).lower()} }}"
    if destination == "Graveyard":
        return "PutTo::Graveyard"
    if destination == "Exile":
        return "PutTo::Exile"
    raise Unsupported(
        f"destination: unsupported value {destination!r}",
        node_kind("destination", destination),
    )


def bottom_order(description: str, kind: str) -> str:
    if "on top of your library" in description:
        raise Unsupported(f"{kind}: cards put on top", f"{kind}.rest_destination:top")
    for phrase, order in BOTTOM_ORDERS:
        if phrase in description:
            return order
    raise Unsupported(
        f"{kind}: no order for the cards put on the bottom",
        f"{kind}.rest_destination:order",
    )


def dig(code: Node, build: Build) -> str:
    """Phase's `Dig`, as `dig` or `dig_choose`."""
    if build.scope.duration is not None or build.scope.all_players:
        raise Unsupported(
            "Dig: unsupported with a duration or player scope", "Dig.scope"
        )
    description = build.description
    raw = code.take("count")
    # A counted look ("the top X cards") has no builder, so it is written as the effect.
    look = fixed(raw, 1) if tag(raw) == "Fixed" else None
    look_amount = amount(raw, build)
    destination = code.take("destination")
    keep = code.take("keep_count")
    if type(keep) is not int or not 1 <= keep <= 255:
        raise Unsupported(
            f"Dig.keep_count: unsupported value {keep!r}", "Dig.keep_count"
        )
    up_to = code.take("up_to")
    if type(up_to) is not bool:
        raise Unsupported("Dig.up_to: expected a boolean", "Dig.up_to")
    reveal = code.take("reveal")
    if reveal is True and not REVEAL_CHOSEN.search(description):
        raise Unsupported("Dig.reveal: every card revealed", "Dig.reveal")
    if reveal not in (True, False):
        raise Unsupported("Dig.reveal: expected a boolean", "Dig.reveal")
    tapped = code.take("enter_tapped", False)
    if type(tapped) is not bool:
        raise Unsupported("Dig.enter_tapped: expected a boolean", "Dig.enter_tapped")
    to = put_to(destination, tapped, bool(reveal))
    card = card_filter(code.take("filter"), build)
    rest_destination = code.take("rest_destination")
    if rest_destination == "Library":
        order = bottom_order(description, "Dig")
        code.expect(
            "rest_order",
            "random" if order == "LibraryOrder::Random" else "player_choice",
        )
        rest = f"LibraryRest::Bottom({order})"
    elif rest_destination == "Graveyard":
        order = ""
        rest = "LibraryRest::Graveyard"
    else:
        raise Unsupported(
            f"Dig.rest_destination: unsupported value {rest_destination!r}",
            node_kind("Dig.rest_destination", rest_destination),
        )
    count = "u8::MAX" if keep == 255 else str(keep)
    plain = card == "Filter::Any" and not up_to and destination == "Hand"
    taken = None
    if order and plain and not reveal:
        taken = f"taken_into_hand({count})"
    elif order and up_to and keep == 1 and destination == "Hand" and reveal:
        taken = f"Taken::Choose(&may_reveal_into_hand({card}))"
    if taken and look is not None:
        return f"dig(you(), {look}, {taken}, {order})"
    if taken:
        return (
            f"Effect::Dig {{ player: you(), library: None, look: {look_amount}, take: {taken}, "
            f"top: 0, top_optional: false, rest: LibraryRest::Bottom({order}) }}"
        )
    choose = (
        f"&Choose {{ count: {count}, up_to: {str(up_to).lower()}, filter: {card}, "
        f"to: {to} }}"
    )
    if look is None:
        return (
            f"Effect::Dig {{ player: you(), library: None, look: {look_amount}, "
            f"take: Taken::Choose({choose}), top: 0, top_optional: false, rest: {rest} }}"
        )
    return f"dig_choose(you(), {look}, {choose}, {rest})"


def reveal_until(code: Node, build: Build) -> str:
    """Phase's `RevealUntil`, as `reveal_until_then`."""
    if build.scope.duration is not None or build.scope.all_players:
        raise Unsupported(
            "RevealUntil: unsupported with a duration or player scope",
            "RevealUntil.scope",
        )
    description = build.description
    subject = target(code.take("player"), build)
    if subject.players != "you()" or subject.spec:
        raise Unsupported("RevealUntil.player: not you", "RevealUntil.player")
    card = card_filter(code.take("filter"), build)
    code.expect("count", {"type": "Fixed", "value": 1})
    kept = code.take("kept_destination")
    tapped = code.take("enter_tapped", False)
    if type(tapped) is not bool:
        raise Unsupported(
            "RevealUntil.enter_tapped: expected a boolean", "RevealUntil.enter_tapped"
        )
    # Phase's `rest_destination` is not trusted: the rest comes from the Oracle text.
    code.take("rest_destination")
    said = {
        "Hand": "Put that card into your hand",
        "Battlefield": "Put that card onto the battlefield"
        + (" tapped" if tapped else ""),
        "Graveyard": "Put that card into your graveyard",
    }.get(str(kept))
    if said is None or said not in description:
        raise Unsupported(
            f"RevealUntil.kept_destination: unsupported value {kept!r}",
            node_kind("RevealUntil.kept_destination", kept),
        )
    found = put_to(kept, tapped, False)
    rest = next((rest for phrase, rest in REST_PHRASES if phrase in description), None)
    if rest is None:
        raise Unsupported(
            "RevealUntil: unsupported rest", "RevealUntil.rest_destination"
        )
    return f"reveal_until_then(you(), {card}, &Revealed {{ found: {found}, rest: {rest} }})"


def sub_ability(node: Node, kind: str) -> Node:
    """The effect of a plain sub-ability of a fold's chain, its other fields checked."""
    node.expect("kind", "Spell", required=True)
    for key in (
        "cost",
        "duration",
        "description",
        "target_prompt",
        "condition",
        "sub_ability",
    ):
        node.take(key)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        node.expect(key, False)
    effect = Node(node.take("effect"), "effect")
    node.finish()
    effect.expect("type", kind, required=True)
    return effect


def split_search(chain: list[Node], build: Build) -> str | None:
    """Cultivate's "put one onto the battlefield tapped and the other into your hand", a
    `SearchLibrary` for two followed by a `ChangeZone` to the battlefield and a shuffle.
    """
    first = chain[0]
    search = Node(first.fields.get("effect"), "effect")
    if search.fields.get("type") != "SearchLibrary":
        return None
    description = build.description
    if "put one" not in description or "the other" not in description:
        return None
    if SPLIT_PHRASE not in description or len(chain) != 3:
        raise Unsupported("SearchLibrary: unsupported split", "SearchLibrary:split")
    if first.fields.get("duration") is not None:
        raise Unsupported("SearchLibrary: a duration", "SearchLibrary:split")
    search.take("type")
    card = card_filter(search.take("filter"), build)
    if fixed(search.take("count"), 2, 2) != 2:
        raise Unsupported("SearchLibrary: not two", "SearchLibrary:split")
    # Cultivate reveals both cards; the reveal is not part of the split.
    search.take("reveal")
    search.finish()
    move = sub_ability(chain[1], "ChangeZone")
    move.expect("origin", "Library")
    move.expect("destination", "Battlefield")
    move.expect("target", {"type": "Any"})
    move.expect("enter_tapped", True)
    for key, value in (
        ("owner_library", False),
        ("enter_transformed", False),
        ("under_your_control", False),
        ("enters_attacking", False),
    ):
        move.expect(key, value)
    move.finish()
    shuffle = sub_ability(chain[2], "Shuffle")
    shuffle.expect("target", {"type": "Controller"})
    shuffle.finish()
    return (
        "Effect::Search { player: Players::You, filter: "
        f"{card}, count: Amount::Fixed(2), found: {SPLIT} }}"
    )


PROPERTIES.register("HasSupertype", has_supertype)
EFFECTS.register("Dig", dig)
EFFECTS.register("RevealUntil", reveal_until)
FOLDS.add(split_search)
