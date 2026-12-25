"""Tokens that `b5_arrival` and `b13_tokens` refuse: ones with a keyword that takes a number
or is an ability (prowess, toxic 1, devour 2, forestwalk, protection from black), ones
whose printed record lacks a keyword the effect gives (a Soldier "with haste"), legendary
ones, ones named other than their types, and the predefined Vibranium and Heartwood tokens
and Royal Role (CR 111.10m, 111.10w and 111.10x).

This reader runs only when the earlier one refuses, so a token that already reads is
written as before. It reads the noun phrase that creates the token ("a 1/1 red Soldier
creature token with haste") together with Phase's fields, and requires the two to name the
same keywords. A record of the card store matches when its name, supertypes, types, colors,
power and toughness are the token's, its keywords are among the token's (a printed token
need not say "haste"), and its other rules text is the quoted abilities. A match of every
keyword is preferred, and two that still fit are refused.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass
from typing import cast

from ... import set_groups
from ..amounts import amount
from ..build import Build, token_constant, token_face
from ..node import COLORS, Json, Node, Unsupported, fixed, tag
from ..registry import EFFECTS, Reader
from . import b5_arrival, b9_token_abilities, b13_protection, b13_tokens

KIND = "effect:Token.record"
KEYWORD_KIND = "effect:Token.keywords"

# Words the text says for a keyword, with the `Keywords::` flags it sets.
FLAGS: dict[str, tuple[str, ...]] = {
    word: (word.upper().replace(" ", "_"),)
    for word in (
        *b5_arrival.SIMPLE_KEYWORDS,
        "banding",
        "changeling",
        "fear",
        "horsemanship",
        "infect",
        "intimidate",
        "shadow",
        "shroud",
        "skulk",
        "wither",
        "plainswalk",
        "islandwalk",
        "swampwalk",
        "mountainwalk",
        "forestwalk",
    )
}
# Keywords that are abilities of their own.
BARE: dict[str, str] = {
    "prowess": "Ability::prowess()",
    "training": "Ability::TRAINING",
}
# Keywords with a number, and the numbers the engine's builder takes.
NUMBERED: dict[str, tuple[int, int, str]] = {
    "devour": (0, 10, "Ability::devour({n})"),
    "firebending": (1, 10, "firebending({n})"),
    "toxic": (1, 255, "Ability::toxic({n})"),
}
ITEM = (
    r"(?:protection from (?:white|blue|black|red|green)"
    rf"|(?:{'|'.join(NUMBERED)}) [0-9]+"
    rf"|{'|'.join(sorted([*FLAGS, *BARE], key=len, reverse=True))})"
)
ITEM_RE: re.Pattern[str] = re.compile(ITEM)
# What stands for a quotation while the noun phrase around it is read.
MARK = "\x00"
LISTED = rf"(?:{ITEM}|{MARK}|equip \{{[0-9]+\}})"
WITH: re.Pattern[str] = re.compile(
    rf" with (?P<list>{LISTED}(?:(?:, and |, | and ){LISTED})*)(?![\w/])", re.I
)
SEPARATOR: re.Pattern[str] = re.compile(r", and |, | and ")
# What may follow the noun phrase: the end of its instruction, or a count or condition.
AFTER: re.Pattern[str] = re.compile(
    r"(?:$|[.,;]| for each\b| equal to\b| if\b| where\b| instead\b| under\b"
    r"| (?:that's|that are) (?:tapped and )?attacking\b| attached\b| and (?:a|an|you)\b"
    r"| then\b| at the beginning of the next\b)",
    re.I,
)
# A later instruction that says more about the token.
MORE: re.Pattern[str] = re.compile(
    r"\b(?:it|they|that token|those tokens|the tokens?)\b[^.]*\b(?:has|have)\b", re.I
)
COLOR_NAMES: dict[str, str] = {
    letter: color.lower() for color, letter in COLORS.items()
}


@dataclass(frozen=True)
class Phrase:
    """The items of the "with" list, quotations apart, and the quoted texts."""

    keywords: list[str]
    quoted: list[str]


def reject(reason: str, kind: str = KIND) -> Unsupported:
    return Unsupported(f"Token: {reason}", kind)


def phase_word(value: object) -> str:
    """The words the text says for one of Phase's `keywords` entries."""
    if isinstance(value, str):
        word = re.sub(r"(?<!^)(?=[A-Z])", " ", value).lower()
        if word in FLAGS or word in BARE:
            return word
    elif isinstance(value, dict) and len(cast(Json, value)) == 1:
        [(key, given)] = cast(Json, value).items()
        if key == "Toxic" and type(given) is int:
            return f"toxic {given}"
        if key == "Firebending" and tag(given) == "Fixed":
            return f"firebending {fixed(given, 1, 10)}"
        if key == "Firebending" and type(given) is int:
            return f"firebending {given}"
        if key == "Devour" and isinstance(given, dict):
            node = Node(cast(object, given), "Token.keywords.Devour")
            count = node.take("n")
            node.expect("quality", "Creature", required=True)
            node.finish()
            if type(count) is int:
                return f"devour {count}"
        if key == "Landwalk" and f"{str(given).lower()}walk" in FLAGS:
            return f"{str(given).lower()}walk"
        if key == "Protection" and isinstance(given, dict):
            color = cast(Json, given).get("Color")
            if len(cast(Json, given)) == 1 and str(color) in COLORS:
                return f"protection from {str(color).lower()}"
    raise reject(f"unsupported keyword {value!r}", KEYWORD_KIND)


def keyword_parts(words: list[str]) -> tuple[list[str], list[str]]:
    """The `Keywords::` flags and the abilities of the token's keywords."""
    flags: list[str] = []
    abilities: list[str] = []
    protections: list[str] = []
    for word in words:
        if word in FLAGS:
            flags.extend(FLAGS[word])
        elif word in BARE:
            abilities.append(BARE[word])
        elif word.startswith("protection from "):
            protections.append(word.removeprefix("protection from "))
        else:
            name, _, count = word.partition(" ")
            least, most, expression = NUMBERED[name]
            if not least <= int(count) <= most:
                raise reject(f"{word} is out of range", KEYWORD_KIND)
            abilities.append(expression.format(n=int(count)))
    if protections:
        ordered = sorted(protections, key=b13_protection.ORDER.index)
        abilities.extend(a.expression() for a in b13_protection.ability(ordered))
    return flags, abilities


def noun_phrase(
    code: Node, name: str, listed_keywords: list[object], build: Build
) -> Phrase:
    """The "with" list of the one noun phrase that creates this token."""
    text = b13_tokens.NEXT_SENTENCE.sub(r"\1 with ", build.description)
    quotes: list[str] = b9_token_abilities.QUOTED.findall(text)
    marked = b9_token_abilities.QUOTED.sub(
        lambda m: MARK + ("." if m[1].endswith(".") else ""), text
    )
    types = cast(list[str], code.fields.get("types") or [])
    words = [w for w in types if w not in ("Artifact", "Creature", "Enchantment")]
    colors = [str(c).lower() for c in cast(list[object], code.fields.get("colors"))]
    power, toughness = code.fields.get("power"), code.fields.get("toughness")
    creature = "Creature" in types
    stats = (
        f"{fixed(power)}/{fixed(toughness)}"
        if creature and tag(power) == "Fixed" and tag(toughness) == "Fixed"
        else ""
    )
    proper = name != " ".join(words)
    found: list[tuple[str, str, str]] = []
    start = 0
    for token in re.finditer(r"\btokens?\b", marked, re.I):
        before = marked[start : token.start()]
        start = token.end()
        verb = list(re.finditer(r"\b(?:creates?|and(?= an? ))\b", before, re.I))
        if not verb:
            continue
        phrase = before[verb[-1].start() :].casefold()
        rest = marked[token.end() :]
        named = re.match(rf" named {re.escape(name)}(?![\w'])", rest, re.I)
        if named:
            rest = rest[named.end() :]
        elif proper and name.casefold() not in phrase:
            continue
        if stats and stats not in phrase:
            continue
        if not proper and any(
            not re.search(rf"\b{re.escape(w.casefold())}\b", phrase) for w in words
        ):
            continue
        if sorted(re.findall(r"\b(?:white|blue|black|red|green)\b", phrase)) != sorted(
            colors
        ):
            continue
        with_list = WITH.match(rest)
        if with_list:
            rest = rest[with_list.end() :]
        found.append((phrase, with_list["list"] if with_list else "", rest))
    if len(found) > 1:
        # "a 3/3 Wurm with deathtouch and a 3/3 Wurm with lifelink": Phase's keywords say
        # which of the two this node creates.
        want = sorted(phase_word(v) for v in listed_keywords)
        found = [
            f
            for f in found
            if sorted(i.lower() for i in SEPARATOR.split(f[1]) if i) == want
        ]
    if len(found) != 1:
        raise reject(f"{len(found)} phrases of the description create {name!r}")
    phrase, listed, rest = found[0]
    if not AFTER.match(rest) or MORE.search(rest):
        raise reject("the description says more about the token")
    for flag_name, word in (("tapped", "tapped"), ("enters_attacking", "attacking")):
        said = re.search(rf"\b{word}\b", f"{phrase} {rest.split('.')[0]}", re.I)
        if said and not code.fields.get(flag_name):
            raise reject(f"the description says {word} and Phase does not")
    items = [i for i in SEPARATOR.split(listed) if i]
    keywords = [i.lower() for i in items if ITEM_RE.fullmatch(i.lower())]
    quoted = [i for i in items if i == MARK]
    equips = [f"Equip {i.split()[1]}" for i in items if i.lower().startswith("equip ")]
    if len(quoted) != len(quotes):
        raise reject("a quotation the token is not created with")
    return Phrase(keywords, quotes + equips)


def equip(entry: object) -> str | None:
    """ "equip {2}" as Phase grants it: the sorcery-speed ability that attaches the token
    to a creature you control (CR 702.6a), for a generic mana cost."""
    if not isinstance(entry, dict):
        return None
    modifications = cast(Json, entry).get("modifications")
    if (
        not isinstance(modifications, list)
        or len(cast(list[object], modifications)) != 1
    ):
        return None
    grant = cast(list[object], modifications)[0]
    definition = (
        cast(Json, grant).get("definition") if isinstance(grant, dict) else None
    )
    if not isinstance(definition, dict):
        return None
    parts = cast(Json, definition)
    cost = parts.get("cost")
    if parts.get("ability_tag") != {"type": "Equip"} or not isinstance(cost, dict):
        return None
    mana = cast(Json, cost).get("cost")
    generic = cast(Json, mana).get("generic") if isinstance(mana, dict) else None
    if type(generic) is not int:
        return None
    expected: Json = {
        **EQUIP,
        "cost": {
            "type": "Mana",
            "cost": {"type": "Cost", "shards": [], "generic": generic},
        },
        "description": f"equip {{{generic}}}",
    }
    said = {k: v for k, v in parts.items() if v is not None and v is not False}
    if said != expected:
        return None
    return f"Ability::equip(ManaCost::generic({generic}))"


def counted_stats(code: Node, phrase: Phrase) -> None:
    """A token whose power and toughness its own quoted ability counts (CR 604.3): Phase
    repeats the two amounts on the token, which must be the ones that ability sets."""
    sizes = [code.fields.get(k) for k in ("power", "toughness")]
    entries = code.fields.get("static_abilities")
    if tag(sizes[0]) != "Quantity" or not isinstance(entries, list):
        return
    for entry in cast(list[object], entries):
        if not isinstance(entry, dict):
            continue
        node = cast(Json, entry)
        values = {
            str(m.get("type")): m.get("value")
            for m in cast(list[Json], node.get("modifications") or [])
        }
        if node.get("characteristic_defining") is True and all(
            isinstance(size, dict)
            and cast(Json, size).get("value") == values.get(f"SetDynamic{word}")
            for size, word in zip(sizes, ("Power", "Toughness"), strict=True)
        ):
            code.fields["power"] = code.fields["toughness"] = "*"


def granted(code: Node, phrase: Phrase, build: Build) -> list[str]:
    """The abilities of the quoted texts, from Phase's `static_abilities` entries."""
    entries = code.take("static_abilities", [])
    if not isinstance(entries, list) or len(entries) != len(phrase.quoted):
        raise reject("Phase's abilities differ in number from the quoted ones")
    expressions: list[str] = []
    for entry in cast(list[object], entries):
        if equipped := equip(entry):
            expressions.append(equipped)
            continue
        own = b9_token_abilities.token_build(code, build)
        ability = b9_token_abilities.one_ability(b13_tokens.undescribed(entry), own)
        if any(own.mark()) or ability.relative_index is not None:
            raise reject("an ability that needs more than its own expression")
        build.uses |= own.uses
        expressions.append(ability.expression())
    return expressions


def record_keywords(record: Json, phrase: Phrase) -> list[str] | None:
    """The keywords the record prints, or None when its other rules text is not the
    quoted abilities."""
    face = b5_arrival.cast_face(record)
    printed: list[str] = []
    other: list[str] = []
    for line in str(face.get("oracle_text") or "").splitlines():
        parts = b9_token_abilities.said(line).split(", ")
        if all(ITEM_RE.fullmatch(part) for part in parts):
            printed.extend(parts)
        elif line.strip():
            other.append(b9_token_abilities.said(line))
    if other != [b9_token_abilities.said(text) for text in phrase.quoted]:
        return None
    return printed


def record_of(
    code: Node, name: str, phrase: Phrase, words: list[str], build: Build
) -> Json:
    types = code.take("types")
    colors = code.take("colors")
    supertypes = code.take("supertypes", [])
    if not all(isinstance(v, list) for v in (types, colors, supertypes)):
        raise reject("types or colors")
    power = b5_arrival.fixed_stat(code.take("power"))
    toughness = b5_arrival.fixed_stat(code.take("toughness"))
    if "Creature" not in cast(list[object], types):
        power = toughness = None
    listed = [*cast(list[object], supertypes), *cast(list[object], types)]
    want_types = sorted(str(t) for t in listed)
    want_colors = sorted(COLORS[str(c)] for c in cast(list[object], colors))
    wanted = {name.casefold(), f"{name} token".casefold()}
    fits: list[tuple[bool, Json]] = []
    for record in build.made_tokens():
        if len(cast(list[object], record.get("faces") or [])) != 1:
            continue
        face = b5_arrival.cast_face(record)
        kinds, _, subtypes = str(face.get("type_line", "")).partition(" — ")
        have_types = sorted(
            [k for k in kinds.split() if k != "Token"] + subtypes.split()
        )
        have = record_keywords(record, phrase)
        if (
            str(record.get("name", "")).casefold() in wanted
            and have_types == want_types
            and sorted(cast(list[str], face.get("colors") or [])) == want_colors
            and (face.get("power"), face.get("toughness")) == (power, toughness)
            and have is not None
            and set(have) <= set(words)
        ):
            fits.append((set(have) == set(words), record))
    best = [r for exact, r in fits if exact] or [r for _, r in fits]
    if len(best) != 1:
        raise reject(f"{len(best)} store records match {name!r}")
    return best[0]


def card_static(code: Node, name: str, build: Build) -> str:
    """The card-local static of the token, from its record in the card store."""
    listed = code.take("keywords")
    if not isinstance(listed, list):
        raise reject("keywords", KEYWORD_KIND)
    words = [phase_word(value) for value in cast(list[object], listed)]
    phrase = noun_phrase(code, name, cast(list[object], listed), build)
    if sorted(words) != sorted(phrase.keywords):
        raise reject("Phase's keywords differ from the description's", KEYWORD_KIND)
    counted_stats(code, phrase)
    flags, abilities = keyword_parts(words)
    abilities += granted(code, phrase, build)
    record = record_of(code, name, phrase, words, build)
    token_name = str(record["name"])
    face = token_face(record, token_name)
    printing = token_constant(token_name, face, build.crate_token_faces(token_name))
    static = re.sub(r"\W+", "_", token_name.removesuffix(" Token")).strip("_").upper()
    declaration = f"static {static}: CardDef = Token::{set_groups.camel(printing)}"
    if flags:
        declaration += f".keywords(Keywords::{flags[0]}"
        declaration += "".join(f".union(Keywords::{k})" for k in flags[1:]) + ")"
    if abilities:
        declaration += f".abilities(&[{', '.join(abilities)}])"
    declaration += ".card();"
    other = [d for d in build.statics if d.startswith(f"static {static}:")]
    if other and other != [declaration]:
        raise reject("two different tokens with one name")
    if not other:
        build.statics.append(declaration)
    if build.card_name:
        build.uses.add(f"// Token printings as made by: {build.card_name}")
    return static


# An equip ability as Phase spells it, without its cost and text.
EQUIP: Json = {
    "kind": "Activated",
    "effect": {
        "type": "Attach",
        "target": {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": "You",
            "properties": [],
        },
        "selection": {"at_resolution": {}},
    },
    "activation_restrictions": [{"type": "AsSorcery"}],
    "ability_tag": {"type": "Equip"},
}
# The predefined tokens whose colors or keywords `b5_arrival.PREDEFINED` cannot say.
PREDEFINED: dict[str, tuple[str, list[str], list[str], list[str]]] = {
    "Heartwood": ("HEARTWOOD", ["Artifact", "Heartwood"], ["Green", "Red"], []),
    "Vibranium": ("VIBRANIUM", ["Artifact", "Vibranium"], [], ["Indestructible"]),
}


def create(
    code: Node,
    build: Build,
    static_of: Callable[[Node, str, Build], str] | None = None,
    amount_of: Callable[[object, Build], str] = amount,
) -> str:
    name = code.take("name")
    if not isinstance(name, str) or not build.description:
        raise reject("no name or no description")
    if name in PREDEFINED:
        static, types, colors, keywords = PREDEFINED[name]
        for key, expected in (
            ("power", b5_arrival.ZERO),
            ("toughness", b5_arrival.ZERO),
            ("types", types),
            ("colors", colors),
            ("keywords", keywords),
        ):
            code.expect(key, expected, required=True)
        build.uses.add(f"use crate::tokens::{static};")
    else:
        static = (static_of or card_static)(code, name, build)
    if f"&{static}" not in build.creating:
        build.creating.append(f"&{static}")
    count = code.take("count")
    tapped = b5_arrival.flag(code, "tapped")
    attacking = b5_arrival.flag(code, "enters_attacking")
    player = b5_arrival.owner(code.take("owner"), build)
    if tag(count) == "Fixed":
        number_of = fixed(count)
        if attacking:
            defenders = b5_arrival.defenders(build)
            return f"create_attacking_tokens({player}, &{static}, {number_of}, {defenders})"
        if tapped:
            return f"create_tapped_tokens({player}, &{static}, {number_of})"
        return f"create_tokens({player}, &{static}, {number_of})"
    arrival = (
        f"Arrival::attacking({b5_arrival.defenders(build)})"
        if attacking
        else "Arrival::TAPPED" if tapped else "Arrival::NONE"
    )
    return f"create_tokens_arriving({player}, &{static}, {amount_of(count, build)}, {arrival})"


token_before: Reader = EFFECTS.reader("Token")


def token(code: Node, build: Build) -> str:
    """The earlier readers' expression, or else this module's. A refusal is theirs, so
    that a shape neither reads keeps its node kind."""
    fields = dict(code.fields)
    held = (
        list(build.targets),
        list(build.statics),
        set(build.uses),
        list(build.creating),
    )
    try:
        return token_before(code, build)
    except Unsupported as error:
        if not error.node_kind.startswith("effect:Token"):
            raise
        code.fields.clear()
        code.fields.update(fields)
        build.targets[:], build.statics[:], build.creating[:] = (
            held[0],
            held[1],
            held[3],
        )
        build.uses.clear()
        build.uses.update(held[2])
        try:
            return create(code, build)
        except Unsupported as own:
            raise error from own


b13_tokens.ROLES["Royal Role"] = "ROYAL_ROLE"
EFFECTS.readers["Token"] = token
