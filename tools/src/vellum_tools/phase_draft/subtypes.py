"""The subtypes Vellum's `Subtype` has, by the name a type line prints."""

from __future__ import annotations

import re
from functools import cache

from .. import catalogs
from .node import Node, items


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
