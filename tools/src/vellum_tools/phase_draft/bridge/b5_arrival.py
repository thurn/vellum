"""How a created token arrives: Phase's `Token` and `CopyTokenOf` effects, with their
`tapped` and `enters_attacking` flags and the player a `Token` names as its `owner`.

A `Token` is read only when it is one of the predefined tokens Vellum's shared token
module defines (Treasure, Food, Clue, Map), whose characteristics Phase spells out in full; any
other token raises `effect:Token.name`. Its `owner` is the player who creates it (CR 111.2):
`Controller` is `you()`; an opponent is read only from the exact wording the description
gives ("target opponent creates", "each opponent creates"); "its controller creates" is the
controller of the ability's last target (Phase's `ParentTargetController`).

Phase drops "that's tapped and attacking" from some `CopyTokenOf` nodes (Flamerush
Rider's flags are both false), so a copy is read as attacking from the flags or from the
whitelisted phrases below, and any other mention of "tapped" in the description is
rejected rather than guessed at.

`ChangeZone.enters_attacking` stays rejected: the `effects` family module owns the
`ChangeZone` reader and expects the flag false.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, fixed
from ..registry import EFFECTS
from ..targets import objects_of

# Predefined tokens: Phase's name, Vellum's static in `crate::tokens`, and the types Phase
# gives them. Each has no power, toughness, colors or keywords.
PREDEFINED: dict[str, tuple[str, list[str]]] = {
    "Treasure": ("TREASURE", ["Artifact", "Treasure"]),
    "Food": ("FOOD", ["Artifact", "Food"]),
    "Clue": ("CLUE", ["Artifact", "Clue"]),
    "Map": ("MAP", ["Artifact", "Map"]),
}
ZERO = {"type": "Fixed", "value": 0}

# The wording of a copy that arrives tapped and attacking, which Phase may drop.
ATTACKING_PHRASES = ("and that's tapped and attacking", "that's tapped and attacking")


def flag(code: Node, key: str) -> bool:
    value = code.take(key, False)
    if type(value) is not bool:
        raise Unsupported(
            f"{code.path}.{key}: expected a boolean", code.field_kind(key)
        )
    return value


def attacking_players(description: str) -> str:
    """A named planeswalker or battle cannot be represented by a set of players."""
    # The named player form already includes the choice of their planeswalker.
    description = description.replace(
        "attacking that player or a planeswalker they control", "attacking that player"
    )
    if re.search(r"\battacking\b[^.;]*\b(?:planeswalker|battle)\b", description, re.I):
        raise Unsupported(
            "arrival: attacking a specified permanent", "arrival:enters_attacking"
        )
    return (
        "that_player()" if "attacking that player" in description else "each_opponent()"
    )


def defenders(build: Build) -> str:
    """Whom tokens that arrive attacking attack: "that player" or any opponent."""
    return attacking_players(build.description)


def owner(value: object, build: Build) -> str:
    """The `Players` expression of the player who creates the tokens (CR 111.2)."""
    node = Node(value, "Token.owner")
    kind = node.take("type")
    description = build.description
    if kind == "Controller":
        node.finish()
        return "you()"
    if kind == "Typed":
        node.expect("type_filters", [])
        node.expect("properties", [])
        node.expect("controller", "Opponent")
        node.finish()
        if "target opponent creates" in description:
            ix = build.add_target("TargetSpec::opponent()")
            build.uses.add("use vellum_card::SpecIx;")
            return f"Players::Target(SpecIx::new({ix}))"
        if "each opponent creates" in description:
            return "each_opponent()"
        raise Unsupported(
            "Token.owner: an opponent the description does not name",
            "Token.owner:Typed",
        )
    if kind == "ParentTargetController" and "its controller creates" in description:
        node.finish()
        return f"controller_of(nth_target({build.parent_target()}))"
    raise Unsupported(f"Token.owner: unsupported {kind!r}", f"Token.owner:{kind}")


def token(code: Node, build: Build) -> str:
    """`create_tokens`, `create_tapped_tokens` or `create_attacking_tokens` of a predefined
    token."""
    name = code.take("name")
    if not isinstance(name, str) or name not in PREDEFINED:
        raise Unsupported(
            f"Token.name: no predefined token {name!r}", "effect:Token.name"
        )
    static, types = PREDEFINED[name]
    for key, expected in (
        ("power", ZERO),
        ("toughness", ZERO),
        ("types", types),
        ("colors", []),
        ("keywords", []),
    ):
        code.expect(key, expected, required=True)
    count = fixed(code.take("count"))
    tapped = flag(code, "tapped")
    attacking = flag(code, "enters_attacking")
    player = owner(code.take("owner"), build)
    build.uses.add(f"use crate::tokens::{static};")
    if f"&{static}" not in build.creating:
        build.creating.append(f"&{static}")
    if attacking:
        return (
            f"create_attacking_tokens({player}, &{static}, {count}, {defenders(build)})"
        )
    if tapped:
        return f"create_tapped_tokens({player}, &{static}, {count})"
    return f"create_tokens({player}, &{static}, {count})"


def copy_arrival(tapped: bool, attacking: bool, description: str) -> str:
    """The `Arrival` of a token copy, from Phase's flags or the whitelisted wording."""
    said = any(phrase in description for phrase in ATTACKING_PHRASES)
    if attacking or said:
        return f"Arrival::attacking({attacking_players(description)})"
    if tapped:
        return "Arrival::TAPPED"
    if "tapped" in description:
        raise Unsupported(
            "CopyTokenOf: the description says tapped in a way not read",
            "CopyTokenOf.tapped",
        )
    return "Arrival::NONE"


def copy_token_of(code: Node, build: Build) -> str:
    """`create_copies_arriving` of a token copy of a target."""
    tapped = flag(code, "tapped")
    attacking = flag(code, "enters_attacking")
    arrival = copy_arrival(tapped, attacking, build.description)
    objects = objects_of(code.take("target"), build)
    count = fixed(code.take("count"))
    if arrival == "Arrival::NONE" and count == 1:
        return f"create_copy(you(), {objects})"
    return f"create_copies_arriving(you(), {objects}, Amount::Fixed({count}), None, {arrival})"


EFFECTS.register("Token", token)
EFFECTS.register("CopyTokenOf", copy_token_of)
