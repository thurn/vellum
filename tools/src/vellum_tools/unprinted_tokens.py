"""Card-store records for unprinted tokens and corrections for printed tokens."""

from __future__ import annotations

import json
from functools import cache
from typing import TypedDict, cast

from . import paths

Json = dict[str, object]


class _UnprintedToken(TypedDict):
    makers: list[str]
    record: Json


class _TokenData(TypedDict):
    unprinted: list[_UnprintedToken]
    type_lines: dict[str, list[str]]


@cache
def _load() -> _TokenData:
    path = paths.REPO / "data" / "unprinted-tokens.json"
    return cast(_TokenData, json.loads(path.read_text(encoding="utf-8")))


def unprinted_by_maker() -> dict[str, list[Json]]:
    """Unprinted token and emblem records indexed by the card that creates them."""
    by_maker: dict[str, list[Json]] = {}
    for entry in _load()["unprinted"]:
        for maker in entry["makers"]:
            by_maker.setdefault(maker, []).append(entry["record"])
    return by_maker


def type_line_correction(name: str) -> list[str] | None:
    """The stale and corrected type lines for a printed token, if recorded."""
    return _load()["type_lines"].get(name)
