"""`ChangeZoneAll` of every matching card out of a graveyard into exile ("Exile target
player's graveyard", "Exile all creature cards from all graveyards") and of your hand or
library ("Put the cards in your hand on the bottom of your library").

It also reads the return of what the permanent exiled ("return the exiled card to the
battlefield under its owner's control"). `link_exile` then makes the card's one exile a
linked one, which `exiled_with_this()` names (CR 607.2a).

The sentence must name whose cards move, since Phase writes "target opponent" and "each
opponent" alike.
"""

from __future__ import annotations

import re

from ..build import Build
from ..library_shuffle import MERGED
from ..node import Node, Unsupported, items, tag
from ..registry import EFFECTS, Reader
from ..targets import all_of, typed_filters
from . import b12_graveyard_moves as graveyards

# Whose graveyard a sentence names, with the target it adds and the players it means.
OWNERS: tuple[tuple[str, str, str], ...] = (
    (r"target player's graveyard", "TargetSpec::player()", "target_player()"),
    (r"target opponent's graveyard", "TargetSpec::opponent()", "target_player()"),
    (r"each opponent's graveyard", "", "Players::EachOpponent"),
)
# "Their graveyard" of the player the ability already targets.
THEIRS: re.Pattern[str] = re.compile(
    r"\b(?:their|that player's) graveyard\b", re.IGNORECASE
)
PLAYER_SPECS = ("TargetSpec::player()", "TargetSpec::opponent()")


def reject(detail: str, message: str) -> Unsupported:
    label = f"effect:ChangeZoneAll.{detail}"
    return Unsupported(f"{label}: {message}", label)


def named_players(code: Node, build: Build, cards: bool) -> str:
    """The players whose graveyard the sentence names, adding the target it names. With
    `cards`, the sentence names some cards "from" that graveyard."""
    text = build.description
    for words, spec, players in OWNERS:
        said = rf"\bexile {'[^.]*? from ' if cards else ''}{words}"
        if re.search(said, text, re.IGNORECASE):
            if spec:
                build.add_target(spec)
            return players
    raise reject("target", "the text does not say whose graveyard")


def owned_by(value: object) -> str | None:
    """The controller of a `Typed` target's `Owned` property, or None."""
    if not isinstance(value, dict):
        return None
    for prop in items(value.get("properties", [])):
        if isinstance(prop, dict) and prop.get("type") == "Owned":
            return str(prop.get("controller"))
    return None


def graveyard_to_exile(value: object, code: Node, build: Build) -> str:
    kind = tag(value)
    if kind == "Player":
        Node(value, "ChangeZoneAll.target").expect("type", "Player", required=True)
        return f"exile(graveyard_of(&{named_players(code, build, False)}))"
    if kind == "ParentTarget":
        if (
            len(build.targets) != 1
            or build.targets[0] not in PLAYER_SPECS
            or THEIRS.search(build.description) is None
        ):
            raise reject("target@ParentTarget", "no one targeted player")
        return "exile(graveyard_of(&target_player()))"
    if not isinstance(value, dict):
        raise reject("target", "unsupported target")
    if value.get("type_filters") == [] and value.get("controller") == "Opponent":
        if kind != "Typed" or value.get("properties"):
            raise reject("target.properties", "unsupported")
        return f"exile(graveyard_of(&{named_players(code, build, False)}))"
    owner = owned_by(value)
    if owner is not None:
        if owner not in ("TargetPlayer", "Opponent"):
            raise reject("target.properties", f"owned by {owner}")
        properties = items(value.get("properties", []))
        rest = dict(value)
        rest["properties"] = [
            p
            for p in properties
            if not (isinstance(p, dict) and p.get("type") == "Owned")
        ]
        every = rest.get("type_filters") == ["Card"]
        filter_ = (
            "Filter::Any" if every else all_of(graveyards.typed_cards(rest, build)[1])
        )
        players = named_players(code, build, not every)
        if (owner == "Opponent") != (players == "Players::EachOpponent"):
            raise reject("target.properties", "the owner differs from the text")
        if every:
            return f"exile(graveyard_of(&{players}))"
        return f"exile(cards_in(Zone::Graveyard, &{players}, {filter_}))"
    yours, objects = graveyards.graveyard_cards(value, build)
    if yours or "all graveyards" not in build.description:
        raise reject("target", "not every graveyard")
    return f"exile({objects})"


# "Your hand" or "your library" as every card there, by Phase's origin.
YOURS: dict[str, tuple[str, str]] = {
    "Hand": (
        "hand_of(&Players::You)",
        r"\b(?:cards (?:in|from) your hand|your hand)\b",
    ),
    "Library": ("library_of(&Players::You)", r"\bcards from your library\b"),
}


def every_card_of_yours(origin: str) -> dict[str, object]:
    return {
        "type": "Typed",
        "type_filters": ["Card"],
        "controller": "You",
        "properties": [{"type": "InZone", "zone": origin}],
    }


def from_yours(value: object, code: Node, build: Build, origin: str) -> str:
    """Every card of your hand or library, exiled, or your hand put into your library."""
    objects, _ = YOURS[origin]
    destination = code.take("destination")
    if destination == "Exile":
        if value != every_card_of_yours(origin):
            raise reject("target", "not every card")
        return f"exile({objects})"
    if destination != "Library" or origin != "Hand" or value != {"type": "Controller"}:
        raise reject("destination", f"{origin}->{destination}")
    shuffle = code.take("library_shuffle")
    position = code.take("library_position")
    if shuffle == MERGED and position is None:
        return f"shuffle_into(you(), {objects})"
    if shuffle is None and position == {"type": "Bottom"}:
        return f"put_into_library({objects}, LibraryPosition::Bottom)"
    raise reject("library_position", "not the bottom or a shuffle")


# The words that name what the permanent exiled, and whose control it returns under.
EXILED: re.Pattern[str] = re.compile(
    r"\bexiled (?:card|with)\b|\bthe exiled (?:card|cards|creature|permanent)", re.I
)
OWNERS_CONTROL: re.Pattern[str] = re.compile(
    r"\bunder (?:its|their) owners?'s? control\b|\bunder (?:its|their) owners' control\b"
)
YOUR_CONTROL: re.Pattern[str] = re.compile(r"\bunder your control\b")
EXILED_WITH_THIS = "exiled_with_this()"
EXILE: re.Pattern[str] = re.compile(r"(?<![\w.:])exile\(")


def exiled_cards(value: object, build: Build) -> str:
    """`ExiledBySource`, or the cards of it that a type narrows."""
    if value == {"type": "ExiledBySource"}:
        return EXILED_WITH_THIS
    node = Node(value, "ChangeZoneAll.target")
    node.expect("type", "And", required=True)
    members = items(node.take("filters"))
    node.finish()
    if len(members) != 2 or members[1] != {"type": "ExiledBySource"}:
        raise reject("target@And", "not a filter of the exiled cards")
    typed = Node(members[0], "ChangeZoneAll.target")
    typed.expect("type", "Typed", required=True)
    if typed.fields.get("properties") or typed.fields.get("controller") is not None:
        raise reject("target@And", "more than a card type")
    _, filters = typed_filters(typed, build)
    typed.finish()
    if not filters:
        return EXILED_WITH_THIS
    if len(filters) != 1:
        raise reject("target@And", "several types")
    return f"matching(&{EXILED_WITH_THIS}, {filters[0]})"


def return_exiled(code: Node, build: Build) -> str:
    text = build.description
    if not EXILED.search(text):
        raise reject("target", "the text does not name the exiled cards")
    code.take("origin")
    objects = exiled_cards(code.take("target"), build)
    destination = code.take("destination")
    under = code.take("enters_under")
    code.expect("enter_tapped", False)
    if destination == "Hand" and under is None:
        return f"return_to_hand({objects})"
    if destination != "Battlefield":
        raise reject("destination", f"Exile->{destination}")
    if under is None and OWNERS_CONTROL.search(text):
        return f"return_to_battlefield({objects})"
    if under == "You" and YOUR_CONTROL.search(text):
        build.uses.add("use vellum_card::PutOnto;")
        return (
            f"put_onto_battlefield(&PutOnto {{ objects: {objects}, under: Some(you()), "
            "tapped: false, linked: false, attacking: None, counters: &[], "
            "changed: &[], attacking_if: None, counters_if: None })"
        )
    raise reject("enters_under", "differs from the text")


def link_exile(abilities: list[str]) -> list[str]:
    """The face's abilities, with the one exile of an ability that another returns made a
    linked one (CR 607.2a)."""
    returns = [text for text in abilities if EXILED_WITH_THIS in text]
    if not returns or any("exile_linked(" in text for text in abilities):
        return abilities
    exiles = sum(len(EXILE.findall(text)) for text in abilities)
    if exiles != 1 or any(EXILE.search(text) for text in returns):
        raise Unsupported(
            "ability.linked_exile: not exactly one other exile", "ability.linked_exile"
        )
    return [EXILE.sub("exile_linked(", text) for text in abilities]


def every_card(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        origin = code.fields.get("origin")
        destination = code.fields.get("destination")
        value = code.fields.get("target")
        scope = build.scope
        plain = scope.duration is None and not scope.all_players and not scope.up_to
        if plain and origin == "Exile" and tag(value) in ("ExiledBySource", "And"):
            return return_exiled(code, build)
        if (
            plain
            and origin in YOURS
            and re.search(YOURS[str(origin)][1], build.description, re.IGNORECASE)
        ):
            code.take("origin")
            code.take("target")
            return from_yours(value, code, build, str(origin))
        if (
            plain
            and origin == "Graveyard"
            and destination == "Exile"
            # The family reader's one shape, "exile all graveyards".
            and not (
                isinstance(value, dict)
                and value.get("type_filters") == ["Card"]
                and owned_by(value) is None
            )
        ):
            code.take("origin")
            code.take("destination")
            code.take("target")
            return graveyard_to_exile(value, code, build)
        return previous(code, build)

    return read


EFFECTS.readers["ChangeZoneAll"] = every_card(EFFECTS.reader("ChangeZoneAll"))
