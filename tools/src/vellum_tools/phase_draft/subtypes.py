"""The subtypes Vellum's `Subtype` has, by the name a type line prints."""

from __future__ import annotations

import re
from functools import cache

from .. import catalogs
from .node import Node, items

# The catalog of the subtypes of each card type Phase adds beside a bare subtype.
HOMES: dict[str, str] = {
    "Creature": "creature-types",
    "Land": "land-types",
    "Artifact": "artifact-types",
}


def variant(name: str) -> str:
    """The Rust variant `vellum_card_build` writes for a catalog name ("Time Lord" is
    `TimeLord`)."""
    words = re.split(r"[ -]", name)
    cleaned = (re.sub(r"[^a-zA-Z0-9]", "", word) for word in words)
    return "".join(word[:1].upper() + word[1:] for word in cleaned)


@cache
def subtype_variants() -> dict[str, str]:
    """Every subtype of `data/catalogs.json`, mapped to its `Subtype` variant."""
    entries = Node(catalogs.load()["catalogs"], "catalogs")
    return {
        name: variant(name)
        for category in catalogs.SUBTYPES
        for name in items(entries.take(category))
        if isinstance(name, str)
    }


@cache
def subtype_names(category: str) -> frozenset[str]:
    """The subtypes of one catalog of `data/catalogs.json`."""
    entries = Node(catalogs.load()["catalogs"], "catalogs")
    return frozenset(n for n in items(entries.take(category)) if isinstance(n, str))


def plurals(name: str) -> set[str]:
    """The singular and the plurals a card may print for a subtype."""
    found = {name, f"{name}s", f"{name}es"}
    if name.endswith("y"):
        found.add(f"{name[:-1]}ies")
    if name.endswith("f"):
        found.add(f"{name[:-1]}ves")
    return found


def says_bare(name: str, noun: str, description: str) -> bool:
    """Whether the text names `name` and never says it of a `noun`: "Elves you control" and
    not "Elf creatures" or "Elf or Goblin creature"."""
    word = rf"\b(?:{'|'.join(re.escape(word) for word in sorted(plurals(name)))})\b"
    of_noun = rf"(?:(?:,| and/or| or| and|, or|, and) [A-Z][\w-]*)*,? {noun}"
    # "Each creature you control that's a Wolf or a Werewolf".
    qualified = rf"\b{noun}s?\b[^.]*\bthat(?:'s| is| are)\b[^.]*{word}"
    return (
        bool(re.search(word, description))
        and not re.search(word + of_noun, description)
        and not re.search(qualified, description, re.IGNORECASE)
    )


def drop_implied_type(node: Node, description: str) -> None:
    """Phase adds the card type of a subtype to a `Typed` node that names only the subtype:
    "Elves you control" comes with "Creature", "a Plains card" with "Land". Drops that type
    where the text does not say it, since the card means every object with the subtype
    (CR 205.3). A commander is a designation (CR 903.3), so "commanders you control" comes
    with "Permanent" the same way."""
    types = items(node.fields.get("type_filters", []))
    named = [
        value
        for entry in types
        if isinstance(entry, dict)
        and set(entry) == {"Subtype"}
        and isinstance(value := entry["Subtype"], str)
    ]
    others = [t for t in types if isinstance(t, str)]
    if len(others) != 1 or len(named) + 1 != len(types):
        return
    card_type = others[0]
    properties = items(node.fields.get("properties", []))
    if card_type == "Permanent" and not named:
        if {"type": "IsCommander"} not in properties or not re.search(
            r"\b[Cc]ommanders?\b(?! (?:permanent|creature))", description
        ):
            return
    else:
        home = HOMES.get(card_type)
        if home is None or not named:
            return
        noun = card_type.lower()
        if not all(
            name in subtype_names(home) and says_bare(name, noun, description)
            for name in named
        ):
            return
    node.fields["type_filters"] = [t for t in types if t != card_type]
