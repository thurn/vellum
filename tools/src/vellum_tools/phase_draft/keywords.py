"""Keywords that are not plain `Keywords` flags."""

from __future__ import annotations

from typing import cast

from .build import Ability, Build
from .node import Json, Unsupported
from .registry import KEYWORDS

__all__ = ["KEYWORDS", "keyword", "name"]


def name(value: object) -> str | None:
    """The keyword a Phase `keywords` entry such as `{"Equip": {...}}` names."""
    if isinstance(value, dict) and len(value) == 1:
        key = next(iter(cast(Json, value)))
        return key if isinstance(key, str) else None
    return None


def keyword(value: object, build: Build) -> Ability | str:
    """A `Keywords::` constant, or the ability a keyword's reader builds. The reader
    sets `build.description` to the Oracle line it read."""
    key = name(value)
    if key is None:
        raise Unsupported(f"keyword: unsupported {value!r}")
    return KEYWORDS.reader(key)(cast(Json, value)[key], build)
