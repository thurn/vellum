"""More instructions that each player or each opponent carries out.

- "Each player exiles the top card of their library", "each player returns all ... cards from
  their graveyard", and "each player chooses ... then sacrifices the rest". Each is one Vellum
  instruction over the players, who act together in turn order (CR 101.4).
- "Each player shuffles their hand and graveyard into their library", which Phase writes as
  two moves and a shuffle.
- Later instructions of yours, after the players', that deal damage or move cards.
- "Each player may ..." (`b15_each_may` says who), read in `each_may`.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, fixed, tag
from ..registry import EFFECTS, PLAYER_SCOPES, Reader
from ..targets import filter_of
from . import b13_scope

GROUPS: dict[str, str] = {
    "each_player()": "each player",
    "each_opponent()": "each opponent",
}
NUMBER_WORDS = {2: "two", 3: "three", 4: "four", 5: "five", 7: "seven", 10: "ten"}
THEM: dict[str, str] = {"type": "ScopedPlayer"}
CATEGORIES = ("Artifact", "Creature", "Enchantment", "Land", "Planeswalker")
# Verbs of your own instruction after the players', for `b13_scope.follows_controller`.
LATER = {
    "ChangeZone": r"(?:may )?(?:return|put|exile)",
    "ChangeZoneAll": r"(?:may )?(?:return|put|exile)",
    "DamageAll": r"(?:[^.]*? )?deals",
    "DamageEachPlayer": r"(?:[^.]*? )?deals",
}


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def group(build: Build, kind: str) -> str:
    """The `Players` expression of the scope, when it is every player or every opponent."""
    players = str(build.scope.all_players)
    if players not in GROUPS or build.scope.duration is not None or build.scope.up_to:
        raise reject(f"effect:{kind}@scope", "not each player or each opponent")
    return players


def worded(build: Build, kind: str, pattern: str) -> None:
    if not re.search(pattern, build.description, re.IGNORECASE):
        raise reject(f"effect:{kind}@wording", "the text differs")


def exile_top(code: Node, build: Build) -> str:
    players = group(build, "ExileTop")
    player = code.take("player")
    if player not in (THEM, {"type": "Controller"}):
        raise reject("effect:ExileTop.player", "not their library")
    count = fixed(code.take("count"), 1, 20)
    if code.take("position") not in (None, {"type": "Top"}):
        raise reject("effect:ExileTop.position", "not the top")
    code.expect("face_down", False)
    if code.take("actor") not in (None, "LibraryPlayer"):
        raise reject("effect:ExileTop.actor", "another player exiles")
    size = "card" if count == 1 else f"{NUMBER_WORDS.get(count, str(count))} cards"
    worded(
        build,
        "ExileTop",
        rf"\b{GROUPS[players]} exiles the top {size} of their library\b",
    )
    return f"exile(top_of_library(&{players}, {count}))"


# The destination, the verb and the words after the cards.
RETURNS = {
    "Battlefield": ("return_to_battlefield", "returns", r"to the battlefield"),
    "Hand": ("return_to_hand", "returns", r"(?:from their graveyard )?to their hand"),
    "Exile": ("exile", "exiles", r""),
}


def their_graveyard_cards(code: Node, build: Build) -> str:
    """The `Filter` of a `Typed` target that is cards of "their graveyard"."""
    value = code.take("target")
    if not isinstance(value, dict) or tag(value) != "Typed":
        raise reject("effect:ChangeZoneAll.target", "not typed cards")
    wanted = dict(cast(Json, value))
    properties = wanted.get("properties")
    needed: list[object] = [
        {"type": "Owned", "controller": "ScopedPlayer"},
        {"type": "InZone", "zone": "Graveyard"},
    ]
    if not isinstance(properties, list) or any(p not in properties for p in needed):
        raise reject("effect:ChangeZoneAll.target", "not their graveyard")
    wanted["properties"] = [
        p for p in cast("list[object]", properties) if p not in needed
    ]
    if wanted.get("controller") is not None:
        raise reject("effect:ChangeZoneAll.target.controller", "a controller")
    if wanted.get("type_filters") == ["Card"] and not wanted["properties"]:
        return "Filter::Any"
    node = Node(wanted, "ChangeZoneAll.target")
    node.expect("type", "Typed", required=True)
    drafted = filter_of(node, build)
    node.finish()
    return drafted


def return_all(code: Node, build: Build) -> str:
    """ "Each player returns all creature cards from their graveyard to the battlefield"."""
    players = group(build, "ChangeZoneAll")
    code.expect("origin", "Graveyard", required=True)
    destination = code.take("destination")
    if not isinstance(destination, str) or destination not in RETURNS:
        raise reject("effect:ChangeZoneAll.destination", f"unsupported {destination!r}")
    function, verb, after = RETURNS[destination]
    cards = their_graveyard_cards(code, build)
    worded(
        build,
        "ChangeZoneAll",
        (
            rf"\b{GROUPS[players]} {verb} (?:all|each) [^.]*?\btheir graveyard\b"
            if destination == "Exile"
            else rf"\b{GROUPS[players]} {verb} (?:all|each) [^.]*?\b{after}\b"
        ),
    )
    return f"{function}(cards_in(Zone::Graveyard, &{players}, {cards}))"


def hand_and_graveyard(code: Node, build: Build) -> str:
    players = group(build, "ChangeZoneAll")
    for field in ("origin", "destination", "library_shuffle", "target"):
        code.take(field)
    code.take("also_graveyard")
    worded(
        build,
        "ChangeZoneAll",
        rf"\b{GROUPS[players]} shuffles their hand and graveyard into their library\b",
    )
    return (
        f"shuffle_into({players}, Objects::CardsIn {{ players: &{players}, "
        "zones: &[Zone::Hand, Zone::Graveyard] })"
    )


def shuffle_link(value: object, origin: str) -> bool:
    """Whether `value` is the effect that shuffles their cards of `origin` away."""
    return isinstance(value, dict) and cast(Json, value) == {
        "type": "ChangeZoneAll",
        "origin": origin,
        "destination": "Library",
        "target": THEM,
        "library_shuffle": {"type": "TerminalShuffle"},
    }


def plain(effect: object) -> object:
    """An effect without the fields Phase leaves empty."""
    if not isinstance(effect, dict):
        return effect
    return {k: v for k, v in cast(Json, effect).items() if v not in (None, False, [])}


def after_shuffle(link: Json, following: object) -> Json | None:
    """The link after "each player shuffles their hand and graveyard into their library",
    when `link` and `following` are that instruction, with a draw of theirs made theirs.
    """
    if not shuffle_link(plain(link.get("effect")), "Hand"):
        return None
    if not isinstance(following, dict):
        return None
    second = cast(Json, following)
    third = second.get("sub_ability")
    if not shuffle_link(plain(second.get("effect")), "Graveyard") or not isinstance(
        third, dict
    ):
        return None
    third = cast(Json, third)
    shuffled = plain(third.get("effect")) == {"type": "Shuffle", "target": THEM}
    fourth = third.get("sub_ability")
    others = ("player_scope", "optional", "condition", "multi_target", "unless_pay")
    if not shuffled or not isinstance(fourth, dict):
        return None
    if any(node.get(name) for node in (second, third) for name in others):
        return None
    result = dict(cast(Json, fourth))
    effect = plain(result.get("effect"))
    if (
        result.get("player_scope") == link.get("player_scope")
        and isinstance(effect, dict)
        and cast(Json, effect).get("target") == THEM
    ):
        result["effect"] = {**cast(Json, effect), "target": {"type": "Controller"}}
    return result


class Moving:
    """The `ChangeZoneAll` instructions that several players carry out."""

    def check(self, link: Json, following: object, text: str) -> None:
        after = after_shuffle(link, following)
        b13_scope.Scoped("ChangeZoneAll").check(
            link, following if after is None else after, text
        )

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        if code.fields.get("also_graveyard"):
            return hand_and_graveyard(code, build)
        return return_all(code, build)


class Exiling:
    def check(self, link: Json, following: object, text: str) -> None:
        b13_scope.Scoped("ExileTop").check(link, following, text)

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        return exile_top(code, build)


def keep_rest(code: Node, build: Build) -> str:
    """ "Each player chooses from among the permanents they control an artifact, a creature,
    ..., then sacrifices the rest"."""
    kind = "ChooseAndSacrificeRest"
    players = group(build, kind)
    code.expect("chooser_scope", "EachPlayerSelf", required=True)
    categories = code.take("categories")
    if not isinstance(categories, list) or not categories:
        raise reject(f"effect:{kind}.categories", "no categories")
    names = [str(name) for name in cast("list[object]", categories)]
    if any(name not in CATEGORIES for name in names):
        raise reject(f"effect:{kind}.categories", f"unsupported {names}")
    among = code.take("choose_filter")
    if among != code.take("sacrifice_filter") or not isinstance(among, dict):
        raise reject(f"effect:{kind}.sacrifice_filter", "not the chosen kind")
    node = Node(cast(Json, among), f"{kind}.choose_filter")
    node.expect("type", "Typed", required=True)
    filter_ = filter_of(node, build)
    node.finish()
    worded(
        build,
        kind,
        rf"\b{GROUPS[players]} chooses? [^.]*?\bthey control\b.*sacrifices? the rest\b",
    )
    types = ", ".join(f"Types::{name.upper()}" for name in names)
    return f"keep_by_type_sacrifice_rest({players}, {filter_}, &[{types}])"


class Keeping:
    def check(self, link: Json, following: object, text: str) -> None:
        b13_scope.Scoped("ChooseAndSacrificeRest").check(link, following, text)

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        return keep_rest(code, build)


def only_scoped(code: Node, build: Build) -> str:
    raise reject("effect:ChooseAndSacrificeRest@subject", "no players")


b13_scope.CONTROLLERS.update(LATER)
PLAYER_SCOPES.register("ChangeZoneAll", Moving())
PLAYER_SCOPES.register("ExileTop", Exiling())
PLAYER_SCOPES.register("ChooseAndSacrificeRest", Keeping())
if "ChooseAndSacrificeRest" not in EFFECTS:
    EFFECTS.register("ChooseAndSacrificeRest", only_scoped)
