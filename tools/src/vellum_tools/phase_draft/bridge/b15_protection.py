"""What a protection is from, whichever ability gives it (CR 702.16a).

`quality` reads one Phase `Protection` value to a `Protection` expression. The reader of the
protection a card prints as its keyword (`b13_protection`) and of the protection an effect
gives (`b8_granted_protection`) both ask it, so that the two never disagree about a quality:

- `"Multicolored"`, `"Everything"` and `{"Quality": "monocolored"}`;
- `{"CardType": text}`, which is a card type or a subtype in the plural, or one of a few whole
  phrases Phase did not parse ("each color", "colorless");
- `{"Filter": ...}` of one mana value or one supertype;
- `{"FromPlayer": "Opponent"}`, "each of your opponents";
- `"ChosenPlayer"`, which only a static ability reads, of its own permanent;
- `{"EachColor": ...}`, the colors among the permanents you control or of the target.

"The chosen card type" is left rejected, because Phase gives the one card that says it, Serra's
Emissary, no node for the player it also protects.

The module also reads "This effect doesn't remove this Aura" (CR 702.16n), which Phase says in a
field of the static ability beside the protection.
"""

from __future__ import annotations

import re

from ... import render_plural
from ..build import Ability, Build
from ..node import COLORS, Json, Node, Unsupported, items, number, tag
from ..registry import STATIC_MODES, AbilityReader
from ..subtypes import subtype_variants

# The card types a source can have, by the plural that Oracle prints.
TYPES: dict[str, str] = {
    "artifacts": "ARTIFACT",
    "battles": "BATTLE",
    "creatures": "CREATURE",
    "enchantments": "ENCHANTMENT",
    "instants": "INSTANT",
    "lands": "LAND",
    "planeswalkers": "PLANESWALKER",
    "sorceries": "SORCERY",
}
WORDS: dict[str, str] = {
    "Multicolored": "Protection::MULTICOLORED",
    "Everything": "Protection::EVERYTHING",
}
PHRASES: dict[str, str] = {
    "colorless": "Protection::From(&Filter::Colorless)",
    "each color": "Protection::Colors(Colors::ALL)",
}
SUPERTYPES: dict[str, str] = {"Snow": "SNOW", "Legendary": "LEGENDARY"}
MANA_VALUES: dict[object, str] = {
    "CmcGE": "mana_value_at_least",
    "CmcLE": "mana_value_at_most",
    "CmcEQ": "mana_value_is",
}
AMONG_YOURS = "AmongPermanentsYouControl"
OF_TARGET = {"ColorsOf": {"type": "ParentTarget"}}
YOURS = "Protection::ColorsOf(&permanents(Filter::Whose(&Players::You)))"
SPARED = {"Source": "This", "Auras": "All"}
SPARES: dict[str, re.Pattern[str]] = {
    "Source": re.compile(r"\. This effect doesn't remove (?:~|this Aura)\.?$"),
    "Auras": re.compile(r"\. This effect doesn't remove Auras\.?$"),
}


def reject(value: object, kind: str) -> Unsupported:
    return Unsupported(f"protection from {value!r}", kind)


def named(text: str) -> str | None:
    """The protection from a card type or a subtype, by the plural of its name."""
    word = text.lower()
    if word in TYPES:
        return f"Protection::From(&Filter::Types(Types::{TYPES[word]}))"
    # A spell type is no noun, and Oracle prints it as it is.
    if word == "arcane":
        return "Protection::From(&Filter::Subtype(Subtype::Arcane))"
    for name, variant in subtype_variants().items():
        if render_plural.plural(name).lower() == word:
            return f"Protection::From(&Filter::Subtype(Subtype::{variant}))"
    return None


def filtered(value: object, kind: str) -> str:
    """The protection from sources with one mana value or one supertype."""
    node = Node(value, "protection filter")
    node.expect("type", "Typed", required=True)
    node.expect("type_filters", [], required=True)
    node.expect("controller", None)
    properties = items(node.take("properties"))
    node.finish()
    if len(properties) != 1:
        raise reject(value, kind)
    quality = Node(properties[0], "protection property")
    what = quality.take("type")
    if what in MANA_VALUES:
        amount = Node(quality.take("value"), "protection value")
        amount.expect("type", "Fixed", required=True)
        limit = number(amount.take("value"), 0, 127)
        amount.finish()
        quality.finish()
        return f"Protection::From(&{MANA_VALUES[what]}({limit}))"
    if what == "HasSupertype":
        supertype = quality.take("value")
        quality.finish()
        if isinstance(supertype, str) and supertype in SUPERTYPES:
            return (
                "Protection::From(&Filter::Supertypes("
                f"Supertypes::{SUPERTYPES[supertype]}))"
            )
    raise reject(value, kind)


def quality(value: object, kind: str) -> str:
    """The `Protection` of a Phase value, but for a color chosen by a player. `kind` is the
    node kind of a value this doesn't read."""
    if isinstance(value, str) and value in WORDS:
        return WORDS[value]
    if value == "ChosenPlayer":
        return "Protection::CHOSEN_PLAYER"
    if not isinstance(value, dict) or len(value) != 1:
        raise reject(value, kind)
    [(key, inner)] = value.items()
    if key == "Color" and isinstance(inner, str) and inner in COLORS:
        if inner == "Colorless":
            return PHRASES["colorless"]
        return f"Protection::Colors(Colors::{inner.upper()})"
    if key == "CardType" and isinstance(inner, str):
        found = PHRASES.get(inner) or named(inner)
        if found is not None:
            return found
    if value == {"Quality": "monocolored"}:
        return "Protection::MONOCOLORED"
    if value == {"FromPlayer": "Opponent"}:
        return "Protection::YOUR_OPPONENTS"
    if key == "EachColor" and inner == AMONG_YOURS:
        return YOURS
    if key == "EachColor" and inner == OF_TARGET:
        return "Protection::ColorsOf(&target())"
    if key == "Filter":
        return filtered(inner, kind)
    raise reject(value, kind)


def sparing(previous: AbilityReader) -> AbilityReader:
    """A `Continuous` static ability that gives protection and doesn't remove an Aura."""

    def read(node: Node, build: Build) -> Ability:
        field = "protection_does_not_remove"
        spared = node.fields.get(field)
        if spared not in SPARED or not isinstance(spared, str):
            return previous(node, build)
        description = build.description
        if SPARES[spared].search(description) is None:
            raise Unsupported(
                f"static.{field}: the text doesn't say {spared!r}", f"static.{field}"
            )
        node.take(field)
        given = [
            m
            for m in items(node.fields.get("modifications", []))
            if isinstance(m, dict) and "Protection" in tag_of(m)
        ]
        build.description = SPARES[spared].sub(".", description)
        result = previous(node, build)
        build.description = description
        start = "Modification::AddProtection("
        if len(given) != 1 or result.builder.count(start) != 1:
            raise Unsupported(
                f"static.{field}: not one protection", f"static.{field}@several"
            )
        at = result.builder.index(start) + len(start)
        end = closing(result.builder, at)
        source = result.builder[at:end]
        builder = (
            f"{result.builder[:at]}Protection::Sparing(&{source}, "
            f"SparedAuras::{SPARED[spared]}){result.builder[end:]}"
        )
        return Ability(builder, result.effects, result.targets)

    return read


def tag_of(modification: Json) -> str:
    """The keyword an `AddKeyword` gives, by its name."""
    keyword = modification.get("keyword")
    if tag(modification) != "AddKeyword" or not isinstance(keyword, dict):
        return ""
    return next(iter(keyword), "")


def closing(text: str, start: int) -> int:
    """Where the parenthesis opened just before `start` closes."""
    depth = 1
    for at in range(start, len(text)):
        depth += {"(": 1, ")": -1}.get(text[at], 0)
        if depth == 0:
            return at
    raise Unsupported("static: an unclosed expression", "static.expression")


STATIC_MODES.readers["Continuous"] = sparing(STATIC_MODES.readers["Continuous"])
