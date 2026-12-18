"""Keywords that are not plain `Keywords` flags."""

from __future__ import annotations

from typing import cast

from .build import Ability, Build
from .node import Json, Unsupported
from .registry import KEYWORDS

__all__ = ["KEYWORDS", "keyword", "name"]


def name(value: object) -> str | None:
    """The keyword a Phase `keywords` entry such as `{"Equip": {...}}`, or a bare one such
    as `"Provoke"`, names."""
    if isinstance(value, str):
        return value
    if isinstance(value, dict) and len(value) == 1:
        key = next(iter(cast(Json, value)))
        return key if isinstance(key, str) else None
    return None


def keyword(value: object, build: Build) -> Ability | str | None:
    """A `Keywords::` constant, the ability a keyword's reader builds, or None for a
    keyword the reader added to `build.casting`. The reader sets `build.description` to
    the Oracle line it read."""
    key = name(value)
    if key is None:
        raise Unsupported(f"keyword: unsupported {value!r}")
    # A bare keyword's reader is given no parameter.
    parameter = None if isinstance(value, str) else cast(Json, value)[key]
    return KEYWORDS.reader(key)(parameter, build)


from . import keywords_params  # noqa: E402,F401  registers the keywords with parameters
