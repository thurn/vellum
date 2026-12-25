"""How a created token arrives: Phase's `Token` and `CopyTokenOf` effects, with their
`tapped` and `enters_attacking` flags and the player a `Token` names as its `owner`.

A `Token` is read when it is one of the predefined artifact tokens Vellum's shared token
module defines (CR 111.10: Treasure, Food, Gold, Clue, Blood, Powerstone, Map, Junk, Lander
and Mutagen), whose characteristics Phase spells out in full and whose abilities the rules
fix,
or a creature token whose record is the only one among the tokens the card makes (in the card
store) with its name, types, colors, power, toughness and keywords. Any other token raises
`effect:Token.name` or `effect:Token.record`. `Investigate` is `investigate()`. Its `owner` is
the player who creates it (CR 111.2):
`Controller` is `you()`; an opponent is read only from the exact wording the description
gives ("target opponent creates", "each opponent creates"); "its controller creates" is the
controller of the ability's last target (Phase's `ParentTargetController`, see
`b13_token_owner`).

Phase drops "that's tapped and attacking" from some `CopyTokenOf` nodes (Flamerush
Rider's flags are both false), so a copy is read as attacking from the flags or from the
whitelisted phrases below, and any other mention of "tapped" in the description is
rejected rather than guessed at.

`ChangeZone.enters_attacking` stays rejected: the `effects` family module owns the
`ChangeZone` reader and expects the flag false.
"""

from __future__ import annotations

import re

from ... import set_groups
from ..amounts import amount
from ..build import Build, token_constant, token_face
from ..effects_zones import count_of
from ..node import COLORS, Json, Node, Unsupported, fixed, number, tag
from ..registry import EFFECTS, TOKEN_ABILITIES, TokenAbilities
from ..targets import objects_of
from .b13_token_owner import controller_says, creating_words

# Predefined tokens (CR 111.10): Phase's name, Vellum's static in `crate::tokens`, and the
# types Phase gives them. Each is a colorless artifact with no power, toughness or keywords;
# Phase gives none of its abilities, which the rules define.
PREDEFINED: dict[str, tuple[str, list[str]]] = {
    "Treasure": ("TREASURE", ["Artifact", "Treasure"]),
    "Food": ("FOOD", ["Artifact", "Food"]),
    "Gold": ("GOLD", ["Artifact", "Gold"]),
    "Clue": ("CLUE", ["Artifact", "Clue"]),
    "Blood": ("BLOOD", ["Artifact", "Blood"]),
    "Powerstone": ("POWERSTONE", ["Artifact", "Powerstone"]),
    "Map": ("MAP", ["Artifact", "Map"]),
    "Junk": ("JUNK", ["Artifact", "Junk"]),
    "Lander": ("LANDER", ["Artifact", "Lander"]),
    "Mutagen": ("MUTAGEN", ["Artifact", "Mutagen"]),
}
ZERO = {"type": "Fixed", "value": 0}

# Tokens that a shared static in `crate::tokens` defines, with the quoted ability Phase drops.
SHARED = {
    "Eldrazi Spawn": "ELDRAZI_SPAWN",
    "Eldrazi Scion": "ELDRAZI_SCION",
}
# Keywords a token's "with <keywords>" clause names, as `Keywords::` constants.
SIMPLE_KEYWORDS: dict[str, str] = {
    word: word.upper().replace(" ", "_")
    for word in (
        "flying",
        "first strike",
        "double strike",
        "deathtouch",
        "defender",
        "haste",
        "hexproof",
        "indestructible",
        "lifelink",
        "menace",
        "reach",
        "trample",
        "vigilance",
        "flash",
    )
}
# The clause of the description that creates tokens: from "create" to the end of its sentence.
CREATE_CLAUSE: re.Pattern[str] = re.compile(r"\bcreates?\b[^.]*", re.I)
# The list ends before a word that starts the next instruction ("with flying, then ...").
NEXT_INSTRUCTION = (
    r"(?!(?:then|where|you|create|put|attach|draw|that|they|it|its|for|each)\b)"
)
TOKEN_WITH: re.Pattern[str] = re.compile(
    r"\btokens?\s+with\s+(?P<list>[a-z]+(?: strike)?"
    rf"(?:(?:, | and |, and ){NEXT_INSTRUCTION}[a-z]+(?: strike)?)*)",
    re.I,
)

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
    if kind == "ParentTargetController" and controller_says(description):
        node.finish()
        return f"controller_of(nth_target({build.parent_target()}))"
    raise Unsupported(f"Token.owner: unsupported {kind!r}", f"Token.owner:{kind}")


def reject_record(reason: str) -> Unsupported:
    return Unsupported(f"Token: {reason}", "effect:Token.record")


def described_keywords(description: str) -> list[str]:
    """The keywords of the token's "with <keywords>" clause, as `Keywords::` constants.
    Phase leaves the keywords of some tokens out ("create a number of 1/1 black Harpy
    creature tokens with flying" has none), so the clause is read here, and each name
    must be a keyword with a constant of its own."""
    clause = CREATE_CLAUSE.search(description)
    found = TOKEN_WITH.search(clause.group(0)) if clause else None
    if found is None:
        return []
    words = re.split(r", and |, | and ", found["list"].lower())
    if any(word not in SIMPLE_KEYWORDS for word in words):
        raise reject_record("the description names a clause that is not a keyword")
    return [SIMPLE_KEYWORDS[word] for word in words]


def token_keywords(code: Node, build: Build) -> list[str]:
    """The `Keywords::` constants of a token: Phase's own and the description's agree."""
    listed = code.take("keywords")
    if not isinstance(listed, list) or any(
        not isinstance(word, str) for word in listed
    ):
        raise Unsupported(
            "Token.keywords: a keyword with a parameter", "effect:Token.keywords"
        )
    named: list[str] = []
    for word in listed:
        spelled = re.sub(r"(?<!^)(?=[A-Z])", " ", str(word)).lower()
        if spelled not in SIMPLE_KEYWORDS:
            raise Unsupported(
                f"Token.keywords: unsupported {word!r}", "effect:Token.keywords"
            )
        named.append(SIMPLE_KEYWORDS[spelled])
    said = described_keywords(build.description)
    if named and sorted(named) != sorted(said):
        raise reject_record("Phase's keywords differ from the description's")
    return said


def unaccounted_clause(build: Build) -> bool:
    """Whether the sentence that creates the token says something about it that Phase's
    fields do not: a quoted ability, or a "with", "has" or "gains" clause, once the
    keywords have been read."""
    clause = CREATE_CLAUSE.search(build.description)
    text = creating_words(clause.group(0) if clause else build.description)
    text = TOKEN_WITH.sub("tokens", text)
    return bool(re.search(r"[\"“”]|\b(?:with|has|have|gains?|gets?)\b", text, re.I))


def token_abilities(code: Node, build: Build) -> TokenAbilities | None:
    for reader in TOKEN_ABILITIES:
        found = reader(code, build)
        if found is not None:
            return found
    return None


def token_record(code: Node, name: str, keywords: list[str], build: Build) -> Json:
    """The store's record of a creature token, which must be the only record among the
    tokens the card makes with this name, types, colors, power, toughness and keywords.
    """
    types = code.take("types")
    colors = code.take("colors")
    if not isinstance(types, list):
        raise reject_record("no types")
    if not isinstance(colors, list) or any(c not in COLORS for c in colors):
        raise reject_record("colors")
    power = fixed_stat(code.take("power"))
    toughness = fixed_stat(code.take("toughness"))
    want_types = sorted(str(t) for t in types)
    want_colors = sorted(COLORS[str(c)] for c in colors)
    want_keywords = sorted(k.replace("_", " ").lower() for k in keywords)
    # Phase spells a proper name in lower case ("plaguebearer of nurgle"), so the store's
    # name is compared after case folding, as a whole: "koma" never matches "Koma's Coil".
    # The creating clause must also say the full name, so a name Phase derived is refused.
    # A modal spell's mode has no description to check, and there only the exact spelling
    # that was always accepted matches.
    if build.description:
        spelled = re.compile(rf"(?<!\w){re.escape(name.casefold())}(?!\w)")
        clauses = CREATE_CLAUSE.findall(build.description.casefold())
        if not any(spelled.search(clause) for clause in clauses):
            raise reject_record(f"the creating clause does not say {name!r}")
        wanted = {name.casefold(), f"{name} Token".casefold()}
    else:
        wanted = {name, f"{name} Token"}
    matches: list[Json] = []
    for record in build.made_tokens():
        face = cast_face(record)
        line = str(face.get("type_line", ""))
        kinds, _, subtypes = line.partition(" — ")
        have_types = sorted(
            [k for k in kinds.split() if k != "Token"] + subtypes.split()
        )
        listed = record.get("keywords")
        have_keywords = sorted(
            str(k).lower() for k in (listed if isinstance(listed, list) else [])
        )
        listed_colors = face.get("colors")
        have_colors = listed_colors if isinstance(listed_colors, list) else []
        stats = (face.get("power"), face.get("toughness"))
        if (
            (
                str(record.get("name", "")).casefold()
                if build.description
                else record.get("name")
            )
            in wanted
            and have_types == want_types
            and sorted(str(c) for c in have_colors) == want_colors
            and stats == (power, toughness)
            and have_keywords == want_keywords
        ):
            matches.append(record)
    if len(matches) != 1:
        raise reject_record(f"{len(matches)} store records match {name!r}")
    return matches[0]


def cast_face(record: Json) -> Json:
    faces = record.get("faces")
    if not isinstance(faces, list) or len(faces) != 1 or not isinstance(faces[0], dict):
        raise reject_record("a token of more than one face")
    return faces[0]


def fixed_stat(value: object) -> str | None:
    """A token's power or toughness as the store spells it, or None for no value."""
    # "*" is what `b13_tokens` puts here for an X/X token, as the store spells it.
    if value is None or value == "*":
        return value
    if tag(value) != "Fixed":
        raise Unsupported(
            "Token: power or toughness is not fixed", "effect:Token.power"
        )
    return str(number(Node(value, "stat").take("value"), 0, 255))


def named_static(code: Node, name: str, build: Build) -> str:
    """The card-local static of a creature token that has a record in the card store."""
    shared = SHARED.get(name)
    if shared is not None:
        for key in ("power", "toughness", "types", "colors", "keywords"):
            code.take(key)
        build.uses.add(f"use crate::tokens::{shared};")
        if f"&{shared}" not in build.creating:
            build.creating.append(f"&{shared}")
        return shared
    # Phase gives a noncreature token no abilities, so only a creature token, whose
    # abilities are its keywords, is read.
    kinds = code.fields.get("types")
    # A noncreature token with quoted abilities ("a Planet land token named New Planet
    # with "..."") is matched to its record as a creature token is.
    if not isinstance(kinds, list) or (
        "Creature" not in kinds and not code.fields.get("static_abilities")
    ):
        raise Unsupported(
            f"Token.name: no predefined token {name!r}", "effect:Token.name"
        )
    keywords = token_keywords(code, build)
    abilities = token_abilities(code, build)
    if abilities is None and unaccounted_clause(build):
        raise reject_record("the description has a clause Phase's fields do not")
    record = token_record(code, name, keywords, build)
    if abilities is not None:
        abilities[1](record)
    # When the cards of this card's crate link printings of the token that differ, the
    # crate's build script names each with a suffixed constant, and the file names its own.
    token_name = str(record["name"])
    face = token_face(record, token_name)
    printing = token_constant(token_name, face, build.crate_token_faces(token_name))
    # The static is spelled from the store's name, not Phase's.
    printed = token_name.removesuffix(" Token")
    static = re.sub(r"\W+", "_", printed).strip("_").upper()
    declaration = f"static {static}: CardDef = Token::{set_groups.camel(printing)}"
    if keywords:
        declaration += (
            ".keywords("
            + ".union(".join(f"Keywords::{k}" for k in keywords)
            + ")" * (len(keywords) - 1)
            + ")"
        )
    if abilities is not None:
        declaration += f".abilities(&[{', '.join(abilities[0])}])"
    declaration += ".card();"
    other = [d for d in build.statics if d.startswith(f"static {static}:")]
    if other and other != [declaration]:
        raise reject_record("two different tokens with one name")
    if not other:
        build.statics.append(declaration)
    if build.card_name:
        # The store can have several printings of one token name (Bat Token), and the build
        # script refuses to choose between them unless a line names a card that links one.
        build.uses.add(f"// Token printings as made by: {build.card_name}")
    if f"&{static}" not in build.creating:
        build.creating.append(f"&{static}")
    return static


def token(code: Node, build: Build) -> str:
    """`create_tokens`, `create_tapped_tokens`, `create_attacking_tokens` or
    `create_tokens_arriving` of a predefined token or of a creature token with a record in
    the card store."""
    name = code.take("name")
    if not isinstance(name, str):
        raise Unsupported(f"Token.name: {name!r}", "effect:Token.name")
    if name in PREDEFINED:
        static, types = PREDEFINED[name]
        for key, expected in (
            ("power", ZERO),
            ("toughness", ZERO),
            ("types", types),
            ("colors", []),
            ("keywords", []),
        ):
            code.expect(key, expected, required=True)
        build.uses.add(f"use crate::tokens::{static};")
        if f"&{static}" not in build.creating:
            build.creating.append(f"&{static}")
    else:
        static = named_static(code, name, build)
    count = code.take("count")
    tapped = flag(code, "tapped")
    attacking = flag(code, "enters_attacking")
    player = owner(code.take("owner"), build)
    if tag(count) == "Fixed":
        number_of = fixed(count)
        if attacking:
            return f"create_attacking_tokens({player}, &{static}, {number_of}, {defenders(build)})"
        if tapped:
            return f"create_tapped_tokens({player}, &{static}, {number_of})"
        return f"create_tokens({player}, &{static}, {number_of})"
    arrival = (
        f"Arrival::attacking({defenders(build)})"
        if attacking
        else "Arrival::TAPPED" if tapped else "Arrival::NONE"
    )
    return f"create_tokens_arriving({player}, &{static}, {amount(count, build)}, {arrival})"


def investigate(code: Node, build: Build) -> str:
    """`investigate()`: "Investigate" means "Create a Clue token"
    (CR 701.16a)."""
    description = build.description
    if re.search(r"\binvestigate (?:twice|\w+ times|for each)", description, re.I):
        raise Unsupported(
            "Investigate: a count Phase does not give", "effect:Investigate.count"
        )
    if re.search(r"\binvestigates\b", description, re.I):
        raise Unsupported(
            "Investigate: another player investigates", "effect:Investigate.owner"
        )
    build.uses.add("use crate::tokens::investigate;")
    clue = "&crate::tokens::CLUE"
    if clue not in build.creating and "&CLUE" not in build.creating:
        build.creating.append(clue)
    return "investigate()"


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
    count, expression = count_of(code.take("count"), build)
    if arrival == "Arrival::NONE" and count == 1:
        return f"create_copy(you(), {objects})"
    return f"create_copies_arriving(you(), {objects}, {expression}, None, &{arrival})"


EFFECTS.register("Token", token)
EFFECTS.register("Investigate", investigate)
EFFECTS.register("CopyTokenOf", copy_token_of)
