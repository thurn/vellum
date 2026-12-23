"""`ChangeZoneAll` of every matching card out of graveyards: to the battlefield ("Return all
land cards from your graveyard to the battlefield tapped"), to hand, and shuffled into
your library.

The set is `Objects::All` for every graveyard and `Objects::InZoneOf` for yours. Cards a
tracked set names ("from among the milled cards"), "put there this turn" and every other
property `typed_filters` cannot say are rejected. A move into a library is read only once
`library_shuffle.merged_shuffle` has folded the shuffle that follows it into the node.
"""

from __future__ import annotations

from ..build import Build
from ..library_shuffle import MERGED
from ..node import Node, Unsupported, items, tag
from ..registry import EFFECTS, Reader
from ..targets import ANOTHER, typed_filters

YOURS = "Filter::Whose(&Players::You)"
OWNED = "Filter::Owned(&Players::You)"
IN_GRAVEYARD = "Filter::InZone(Zone::Graveyard)"


def reject(detail: str, message: str) -> Unsupported:
    label = f"effect:ChangeZoneAll.{detail}"
    return Unsupported(f"{label}: {message}", label)


def joined(kind: str, filters: list[str]) -> str:
    if len(filters) > 1:
        return f"Filter::{kind}(&[{', '.join(filters)}])"
    return filters[0] if filters else "Filter::Any"


def typed_cards(value: object, build: Build) -> tuple[bool, str]:
    """Whether a `Typed` filter names only your cards, and its filter without the words that
    say so or say "in a graveyard"."""
    node = Node(value, "ChangeZoneAll.target")
    node.expect("type", "Typed", required=True)
    if not items(node.fields.get("type_filters")):
        raise reject("target.type_filters", "no type")
    if ANOTHER in items(node.fields.get("properties", [])):
        raise reject("target.properties", "another")
    _, filters = typed_filters(node, build)
    node.finish()
    if IN_GRAVEYARD not in filters:
        raise reject("target", "not cards in a graveyard")
    yours = YOURS in filters or OWNED in filters
    rest = [f for f in filters if f not in (YOURS, OWNED, IN_GRAVEYARD)]
    return yours, joined("All", rest)


def graveyard_cards(value: object, build: Build) -> tuple[bool, str]:
    """Whether the cards are only yours, and the `Objects` of every one that matches."""
    if value == {"type": "Controller"}:
        return True, "graveyard_of(&Players::You)"
    if tag(value) == "Or":
        node = Node(value, "ChangeZoneAll.target")
        node.take("type")
        members = [typed_cards(m, build) for m in items(node.take("filters"))]
        node.finish()
        if len({yours for yours, _ in members}) != 1:
            raise reject("target.filters", "members of different owners")
        yours = members[0][0]
        filter_ = joined("AnyOf", [f for _, f in members])
    elif tag(value) == "Typed":
        yours, filter_ = typed_cards(value, build)
    else:
        raise Unsupported(
            f"effect:ChangeZoneAll.target: unsupported {tag(value)!r}",
            f"effect:ChangeZoneAll.target@{tag(value)}",
        )
    if not yours:
        return False, f"Objects::All {{ zone: Zone::Graveyard, filter: {filter_} }}"
    if filter_ == "Filter::Any":
        return True, "graveyard_of(&Players::You)"
    return True, f"cards_in(Zone::Graveyard, &you(), {filter_})"


def out_of_graveyards(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.all_players or scope.up_to:
        raise reject("player_scope", "a duration, each player or up to")
    code.expect("origin", "Graveyard", required=True)
    destination = code.take("destination")
    target = code.take("target")
    value = target
    # A targeted or dropped card filter is never a `Controller`, which only a shuffle names.
    if destination != "Library" and tag(value) == "Controller":
        raise reject("target@Controller", "no card filter")
    yours, objects = graveyard_cards(value, build)
    if destination == "Hand":
        return f"return_to_hand({objects})"
    if destination == "Library":
        code.expect("library_shuffle", MERGED, required=True)
        if not yours:
            raise reject("destination", "a shuffle of other players' graveyards")
        return f"shuffle_into(you(), {objects})"
    tapped = code.take("enter_tapped", False)
    under = code.take("enters_under")
    if type(tapped) is not bool or under not in (None, "You"):
        raise reject("enters_under", f"unsupported value {under!r}")
    if not tapped and under is None:
        return f"return_to_battlefield({objects})"
    player = "Some(you())" if under else "None"
    return (
        f"put_onto_battlefield(&PutOnto {{ objects: {objects}, under: {player}, "
        f"tapped: {str(tapped).lower()}, linked: false, attacking: None, "
        "counters: None })"
    )


def graveyard_moves(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if code.fields.get("origin") == "Graveyard" and code.fields.get(
            "destination"
        ) in ("Battlefield", "Hand", "Library"):
            return out_of_graveyards(code, build)
        return previous(code, build)

    return read


EFFECTS.readers["ChangeZoneAll"] = graveyard_moves(EFFECTS.reader("ChangeZoneAll"))
