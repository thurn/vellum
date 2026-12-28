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


class _ColorCorrection(TypedDict):
    """The colors of a token by its Oracle ID, with its name for a person who reads the file."""

    name: str
    stale: list[str]
    current: list[str]


class _TokenData(TypedDict):
    unprinted: list[_UnprintedToken]
    type_lines: dict[str, list[str]]
    colors: dict[str, _ColorCorrection]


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


def token_colors(oracle_id: str, colors: list[str]) -> list[str]:
    """The colors of a printed token, corrected while Scryfall still gives the stale ones."""
    correction = _load()["colors"].get(oracle_id)
    if correction is not None and sorted(colors) == sorted(correction["stale"]):
        return correction["current"]
    return colors
