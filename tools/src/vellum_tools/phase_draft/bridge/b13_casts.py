"""`SpellCast` triggers whose spell has a quality that `b2_targets_filter` does not say: a mana
value, what it targets, the zone it is cast from, a list of colors, types or subtypes, a
keyword, `{X}` or the chosen type.

Phase's `valid_card` is not trusted to say what the card says, so both are turned into the
same form and compared: a set of alternatives, each a set of qualities. The words of the
trigger's opening give one set and Phase's filter the other, and they must be equal. The
filter is then built from the set.

Vellum has no word for a "kicked" or "outlaw" spell, the renderer says neither
"from your graveyard" nor "that has convoke", and no trigger compares a spell's mana value
with a characteristic, so those are refused with a kind that names the gap.
"""

from __future__ import annotations

import itertools
import json
import re
from collections.abc import Callable
from typing import cast

from ..build import Ability, Build
from ..compose import ability
from ..node import COLORS, Json, Node, Unsupported, items, node_kind, tag
from ..registry import PROPERTIES, TRIGGER_WRAPPERS, TriggerReader
from ..subtypes import subtype_variants
from ..targets import filter_of
from ..trigger_events import BATTLEFIELD
from .b2_targets_filter import (
    CAST_PHRASE,
    LISTED_SPELL,
    PLAIN_SPELL,
    SPELL_TYPES,
    asks_what_it_targets,
    cast_who,
    is_heroic,
)

# One quality of a spell, such as ("type", "Creature") or ("mv", "GE", "5").
Atom = tuple[str, ...]
# The alternatives in the order the words say them, which the filter keeps.
Branches = list[frozenset[Atom]]
ANY_SPELL: Branches = [frozenset()]

# The trigger's opening up to the first comma after "spell", so that a list with commas
# ("an artifact, instant, or sorcery spell") stays whole.
OPENING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (?P<who>you cast|a player casts|an opponent casts) "
    r"(?P<phrase>.+?\bspell\b[^,]*(?:, [^,]*?\b(?:from|with|that)\b[^,]*)??)(?:, |$)"
)
PHRASE: re.Pattern[str] = re.compile(
    r"^(?P<article>an?|another) (?:(?P<head>.+?) )??spell(?: (?P<tail>.+))?$"
)
ORIGINS: tuple[tuple[re.Pattern[str], dict[str, str]], ...] = (
    (re.compile(r" ?from exile$"), {"type": "Equals", "data": "Exile"}),
    (re.compile(r" ?from your hand$"), {"type": "Equals", "data": "Hand"}),
    (re.compile(r" ?from your graveyard$"), {"type": "Equals", "data": "Graveyard"}),
    (
        re.compile(r" ?from anywhere other than (?:your|their) hand$"),
        {"type": "NotEquals", "data": "Hand"},
    ),
)
TYPE_WORDS: tuple[str, ...] = (
    "artifact",
    "creature",
    "enchantment",
    "instant",
    "planeswalker",
    "sorcery",
)
MANA_VALUE: re.Pattern[str] = re.compile(
    r"^with mana value (\d+)(?: or (less|greater))?$"
)
KEYWORD: re.Pattern[str] = re.compile(r"^with (flying|infect)$")
NO_WORD: tuple[tuple[re.Pattern[str], str], ...] = (
    (re.compile(r"\bkicked\b"), "kicked"),
    (re.compile(r"\boutlaw\b"), "outlaw"),
    (re.compile(r"\bgraveyard\b"), "graveyard wording"),
    (re.compile(r"\bthat (?:has|'s)\b|\bspell that's\b"), "that-has wording"),
    (
        re.compile(r"\bmana value (?:less|greater) than\b"),
        "mana value of a characteristic",
    ),
)


def creature(controller: str | None) -> Json:
    return {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": controller,
        "properties": [],
    }


def bare(kind: str) -> Json:
    return {
        "type": "Typed",
        "type_filters": [kind],
        "controller": None,
        "properties": [],
    }


# What a "that targets ..." tail says, as Phase's inner filter.
TARGETED: dict[str, Json] = {
    "a creature": creature(None),
    "a creature you control": creature("You"),
    "an artifact or land": {"type": "Or", "filters": [bare("Artifact"), bare("Land")]},
    "~": {"type": "SelfRef"},
}


def refuse(why: str) -> Unsupported:
    return Unsupported(
        f"trigger: SpellCast {why}", node_kind("trigger", f"SpellCast@{why}")
    )


def targets_atom(inner: object) -> Atom:
    return ("targets", json.dumps(inner, sort_keys=True))


def noun(word: str) -> Atom:
    if word in TYPE_WORDS:
        return ("type", word.capitalize())
    if word in subtype_variants():
        return ("subtype", word)
    raise refuse("spell phrasing")


def item(words: str) -> frozenset[Atom]:
    """One member of a list: "noncreature", "Vampire creature", "Bolas planeswalker"."""
    if words == "noncreature":
        return frozenset({("nontype", "Creature")})
    return frozenset(noun(word) for word in words.split(" "))


def head_branches(head: str) -> Branches:
    """The alternatives that the words before "spell" say."""
    words = head.split(" ")
    listed = [word for word in re.split(r", or |, | or | ", head) if word]
    if all(word.capitalize() in COLORS and word != "colorless" for word in listed):
        return [frozenset({("color", w.capitalize())}) for w in listed]
    shared: set[Atom] = set()
    while words:
        word = words[0]
        if word in ("multicolored", "historic"):
            shared.add((word,))
        elif word == "colorless":
            shared.add(("colorless",))
        elif word == "legendary":
            shared.add(("supertype", "Legendary"))
        elif word == "nonlegendary":
            shared.add(("nonsupertype", "Legendary"))
        elif word.startswith("non") and word[3:].capitalize() in COLORS:
            shared.add(("notcolor", word[3:].capitalize()))
        elif word.capitalize() in COLORS and len(words) > 1:
            shared.add(("color", word.capitalize()))
        else:
            break
        words = words[1:]
    rest = " ".join(words)
    if not rest:
        return [frozenset(shared)]
    return [item(member) | shared for member in re.split(r", or |, | or ", rest)]


def tail_atoms(tail: str) -> frozenset[Atom]:
    if not tail:
        return frozenset()
    found = MANA_VALUE.match(tail)
    if found:
        comparison = {"less": "LE", "greater": "GE", None: "EQ"}[found[2]]
        return frozenset({("mv", comparison, found[1])})
    keyword = KEYWORD.match(tail)
    if keyword:
        return frozenset({("keyword", keyword[1].capitalize())})
    if tail == "with {X} in its mana cost":
        return frozenset({("x",)})
    if tail == "of the chosen type":
        return frozenset({("chosen",)})
    if tail.startswith("that targets "):
        inner = TARGETED.get(tail[len("that targets ") :])
        if inner is not None:
            return frozenset({targets_atom(inner)})
    raise refuse("spell that targets" if "targets" in tail else "spell phrasing")


def said(phrase: str) -> tuple[bool, Branches]:
    """Whether the words say "another", and the alternatives they say."""
    for pattern, why in NO_WORD:
        if pattern.search(phrase):
            raise refuse(why)
    either = phrase.split(" or a spell ")
    if len(either) == 2:
        first_other, first = said(either[0])
        second_other, second = said(f"a spell {either[1]}")
        if first_other or second_other:
            raise refuse("spell phrasing")
        return False, first + second
    found = PHRASE.match(phrase)
    if found is None:
        raise refuse("spell phrasing")
    head = head_branches(found["head"]) if found["head"] else ANY_SPELL
    tail = tail_atoms(found["tail"] or "")
    return found["article"] == "another", [branch | tail for branch in head]


def property_atom(value: object) -> Atom | None:
    """The quality of one of Phase's filter properties, or None for `Another`."""
    if not isinstance(value, dict):
        raise refuse("filter")
    fields = dict(cast(Json, value))
    kind = str(fields.pop("type", ""))
    # The zone that `shapes` gives a spell says none of its qualities.
    if (kind == "Another" and not fields) or (kind, fields) == (
        "InZone",
        {"zone": "Stack"},
    ):
        return None
    if kind in ("Multicolored", "Historic") and not fields:
        return (kind.lower(),)
    if fields == {"comparator": "GE", "count": 2} and kind == "ColorCount":
        return ("multicolored",)
    if fields == {"comparator": "EQ", "count": 0} and kind == "ColorCount":
        return ("colorless",)
    if kind == "HasColor" and set(fields) == {"color"}:
        return ("color", str(fields["color"]))
    if kind == "NotColor" and set(fields) == {"color"}:
        return ("notcolor", str(fields["color"]))
    if kind in ("HasSupertype", "NotSupertype") and set(fields) == {"value"}:
        name = "supertype" if kind == "HasSupertype" else "nonsupertype"
        return (name, str(fields["value"]))
    if kind == "WithKeyword" and set(fields) == {"value"}:
        return ("keyword", str(fields["value"]))
    if kind == "HasXInManaCost" and not fields:
        return ("x",)
    if kind == "IsChosenCreatureType" and not fields:
        return ("chosen",)
    if kind == "Targets" and set(fields) == {"filter"}:
        return targets_atom(fields["filter"])
    # Phase writes `Cmc` with a comparator, which `shapes` may fold into the kind.
    comparison = kind[3:] if kind.startswith("Cmc") else ""
    if kind == "Cmc":
        comparison = str(fields.pop("comparator", ""))
    number = fields.get("value")
    if (
        comparison in ("GE", "LE", "EQ")
        and set(fields) == {"value"}
        and isinstance(number, dict)
        and set(number) == {"type", "value"}
        and number["type"] == "Fixed"
    ):
        return ("mv", comparison, str(number["value"]))
    raise refuse(f"filter {kind}")


def type_atom(value: object) -> Atom | None:
    if value in ("Card", "Any"):
        return None
    if isinstance(value, str) and value.lower() in TYPE_WORDS:
        return ("type", value)
    if isinstance(value, dict) and set(value) == {"Subtype"}:
        return ("subtype", str(value["Subtype"]))
    if value == {"Non": "Creature"}:
        return ("nontype", "Creature")
    raise refuse("filter type")


def phase_branches(value: object) -> tuple[bool, Branches]:
    """Whether Phase's filter says `Another`, and the alternatives it says."""
    if value is None:
        return False, ANY_SPELL
    if not isinstance(value, dict):
        raise refuse("filter")
    kind = tag(value)
    if kind in ("Or", "And") and set(value) == {"type", "filters"}:
        members = [
            phase_branches(member) for member in cast(list[object], value["filters"])
        ]
        others = {other for other, _ in members}
        if kind == "Or":
            if len(others) > 1:
                raise refuse("filter")
            return others.pop(), [branch for _, b in members for branch in b]
        product = itertools.product(*(branches for _, branches in members))
        return True in others, [frozenset().union(*choice) for choice in product]
    if kind != "Typed" or value.get("controller") is not None:
        raise refuse("filter")
    node = Node(dict(value), "trigger valid_card")
    node.expect("type", "Typed")
    node.expect("controller", None)
    atoms = {type_atom(t) for t in items(node.take("type_filters"))}
    other = False
    for entry in items(node.take("properties", [])):
        atom = property_atom(entry)
        if atom is None:
            other = other or tag(entry) == "Another"
        else:
            atoms.add(atom)
    node.finish()
    return other, [frozenset(a for a in atoms if a is not None)]


def typed_code(types: list[object], properties: list[object], build: Build) -> str:
    """The filter that the family readers build for one type or property."""
    spell: Json = {
        "type": "Typed",
        "type_filters": types,
        "controller": None,
        "properties": properties,
    }
    return filter_of(Node(spell, "trigger valid_card"), build)


def property_code(value: Json, build: Build) -> str:
    node = Node(value, "trigger valid_card")
    key = node.take("type")
    code = PROPERTIES.reader(key)(node, build)
    node.finish()
    return code


def targets_code(inner: Json, build: Build) -> str:
    if inner == {"type": "SelfRef"}:
        return "targets_this()"
    members: list[object] = (
        items(inner["filters"]) if tag(inner) == "Or" else [cast(object, inner)]
    )
    codes = [
        filter_of(Node(dict(cast(Json, m)), "target property filter"), build)
        for m in members
    ]
    permanents = (
        codes[0] if len(codes) == 1 else f"Filter::AnyOf(&[{', '.join(codes)}])"
    )
    return (
        "Filter::Targets { what: &Recipients::Permanents(Objects::All { "
        f"zone: Zone::Battlefield, filter: {permanents} }}), only: false }}"
    )


WUBRG: list[str] = ["WHITE", "BLUE", "BLACK", "RED", "GREEN"]
MANA_VALUES: dict[str, str] = {"GE": "at_least", "LE": "at_most", "EQ": "is"}
ATOM_CODE: dict[str, Callable[[Atom, Build], str]] = {
    "type": lambda a, b: f"Filter::Types(Types::{a[1].upper()})",
    "subtype": lambda a, b: typed_code([{"Subtype": a[1]}], [], b),
    "nontype": lambda a, b: "noncreature()",
    "color": lambda a, b: f"Filter::Colors(Colors::{a[1].upper()})",
    "notcolor": lambda a, b: f"Filter::Not(&Filter::Colors(Colors::{a[1].upper()}))",
    "multicolored": lambda a, b: "Filter::Multicolored",
    "historic": lambda a, b: property_code({"type": "Historic"}, b),
    "colorless": lambda a, b: "Filter::Colorless",
    "supertype": lambda a, b: property_code({"type": "HasSupertype", "value": a[1]}, b),
    "nonsupertype": lambda a, b: property_code(
        {"type": "NotSupertype", "value": a[1]}, b
    ),
    "keyword": lambda a, b: property_code({"type": "WithKeyword", "value": a[1]}, b),
    "chosen": lambda a, b: property_code({"type": "IsChosenCreatureType"}, b),
    "x": lambda a, b: "Filter::ManaCostHasX",
    "mv": lambda a, b: f"mana_value_{MANA_VALUES[a[1]]}({a[2]})",
    "targets": lambda a, b: targets_code(json.loads(a[1]), b),
}
# The order of a conjunction: what the spell is before what is asked of it.
ORDER: tuple[str, ...] = tuple(ATOM_CODE)


def conjunction(atoms: frozenset[Atom], build: Build) -> list[str]:
    ordered = sorted(atoms, key=lambda a: (ORDER.index(a[0]), a))
    return [ATOM_CODE[a[0]](a, build) for a in ordered]


def every(codes: list[str]) -> str:
    if not codes:
        return "Filter::Any"
    return codes[0] if len(codes) == 1 else f"Filter::All(&[{', '.join(codes)}])"


def one_of(alternatives: list[frozenset[Atom]], build: Build) -> str:
    """The filter of alternatives that share nothing."""
    single = [next(iter(a)) for a in alternatives if len(a) == 1]
    if len(single) == len(alternatives):
        kinds = {atom[0] for atom in single}
        names = [atom[1].upper() for atom in single]
        if kinds == {"type"}:
            names.sort()
            if names == ["INSTANT", "SORCERY"]:
                return "instant_or_sorcery()"
            union = "".join(f".union(Types::{name})" for name in names[1:])
            return f"Filter::Types(Types::{names[0]}{union})"
        # A union of colors prints them in their own order (CR 105.1).
        if kinds == {"color"} and names == sorted(names, key=WUBRG.index):
            union = "".join(f".union(Colors::{name})" for name in names[1:])
            return f"Filter::Colors(Colors::{names[0]}{union})"
    codes = [every(conjunction(a, build)) for a in alternatives]
    return f"Filter::AnyOf(&[{', '.join(codes)}])"


def filter_code(branches: Branches, build: Build) -> str:
    shared = frozenset[Atom].intersection(*branches)
    codes = conjunction(shared, build)
    rest = [branch - shared for branch in branches]
    if len(rest) > 1:
        if not all(rest):
            raise refuse("filter")
        codes.insert(0, one_of(rest, build))
    return every(codes)


# The single words that `b2_targets_filter.plain_spell` reads, beside the colors.
PLAIN_WORDS: tuple[str, ...] = (
    *SPELL_TYPES,
    "noncreature",
    "instant or sorcery",
    "multicolored",
    "historic",
)


def claims(node: Node, build: Build) -> bool:
    """Whether this module reads the trigger: one `b2_targets_filter` has no words for."""
    if node.fields.get("spell_cast_origin") is not None:
        return True
    constraint = tag(node.fields.get("constraint"))
    if constraint is not None:
        return False
    if asks_what_it_targets(node.fields.get("valid_card")):
        return node.fields.get("valid_target") != {"type": "Controller"}
    clause = CAST_PHRASE.match(build.description.split(", ")[0])
    if clause is None:
        return False
    listed = LISTED_SPELL.match(clause[3])
    if listed and all(
        name in SPELL_TYPES or name[0].isupper() for name in listed[1].split(" or ")
    ):
        return False
    plain = PLAIN_SPELL.match(clause[3])
    if plain:
        word = plain[1]
        return word is not None and not (
            word in PLAIN_WORDS or word.capitalize() in COLORS
        )
    return True


def qualified_cast(node: Node, build: Build) -> list[Ability]:
    found = OPENING.match(build.description)
    if found is None:
        raise refuse("spell phrasing")
    phrase = found["phrase"]
    origin = node.take("spell_cast_origin")
    worded: object = None
    for pattern, value in ORIGINS:
        cut = pattern.search(phrase)
        if cut:
            phrase, worded = phrase[: cut.start()], value
            break
    other, branches = said(phrase)
    if origin != worded:
        raise refuse("zone a spell is cast from")
    valid_card = node.take("valid_card")
    # Phase may leave a colorless or multicolored spell's filter out: never fill it in.
    phase_other, phase_said = phase_branches(valid_card)
    if other != phase_other or set(branches) != set(phase_said):
        raise refuse("disagrees")
    whose = cast_who(found["who"], node.take("valid_target"))
    if whose is None:
        raise refuse("caster")
    for key, expected in (
        ("origin", None),
        ("destination", None),
        ("trigger_zones", BATTLEFIELD),
        ("phase", None),
        ("damage_kind", "Any"),
        ("secondary", False),
        ("valid_source", None),
        ("batched", False),
        ("condition", None),
        ("unless_pay", None),
    ):
        node.expect(key, expected)
    execute = node.take("execute")
    optional = node.take("optional", False)
    if not isinstance(execute, dict) or (
        optional and execute.get("optional") is not True
    ):
        raise Unsupported(
            "trigger.optional: differs from its effect", "trigger.optional"
        )
    spell = filter_code(branches, build)
    if "&" in spell:
        # Its own const block, so that a filter built by a const fn lives long enough.
        spell = f"const {{ {spell} }}"
    subject = "Another" if other else "A"
    if origin is None:
        if other:
            trigger = (
                "Trigger::of(vellum_card::TriggerEvent::Casts, "
                f"vellum_card::Subject::{subject}({spell})).whose({whose})"
            )
        else:
            trigger = f"Trigger::casts({whose}, {spell})"
    elif other:
        raise refuse("spell phrasing")
    elif cast(Json, origin)["type"] == "NotEquals":
        trigger = f"Trigger::casts_outside_hand({whose}, {spell})"
    else:
        trigger = (
            f"Trigger::casts_from({whose}, {spell}, Zone::{cast(Json, origin)['data']})"
        )
    builder = f"Ability::triggered(&const {{ {trigger} }})"
    if is_heroic(build):
        builder += ".heroic()"
    return [ability(execute, build, builder)]


def casts(inner: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        if build.trigger_mode == "SpellCast" and claims(node, build):
            return qualified_cast(node, build)
        return inner(node, build)

    return read


TRIGGER_WRAPPERS.add(casts)
