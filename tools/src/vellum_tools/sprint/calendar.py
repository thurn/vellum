"""The Proven Sprint's calendar (`data/proven-sprint.json`), and which
day owns each provisional card. This is the file's only reader.

A mechanic is a keyword ability, keyword action or ability word that Scryfall's catalogs list
and that the card store gives the card as a keyword, plus the few names of `UNLISTED`.

A card's day is the day that names its rarest mechanic, counted over the provisional cards. It
keeps that day unless the day is past or full. Every other card fills the days in order: first
each day takes the cards that match its themes, in the order it lists them, then each day with
room takes any card. A card that a full day turned away fills only a later day. The last day
takes what is left. A theme matches a card that has it as a mechanic, or, for a keyword
action such as "destroy", one whose rules text says the word. The theme `NONE` matches a card
with no mechanic.
"""

from __future__ import annotations

import functools
import json
import re
from collections import Counter
from collections.abc import Mapping
from dataclasses import dataclass
from datetime import date, datetime, timedelta
from pathlib import Path
from typing import cast

from .. import card_files, card_store, catalogs, paths, provisional

Json = card_store.Json
SPRINT: Path = paths.REPO / "data" / "proven-sprint.json"
NONE = "none"
# Mechanics the calendar names that Scryfall's keywords leave out, or leave out on some cards,
# and the words of a card's rules text that show each.
UNLISTED: dict[str, str] = {
    "treasure": r"\btreasures?\b",
    "food": r"\bfoods?\b",
    "role token": r"\brole tokens?\b",
    "void": r"\bvoid —",
    "attraction": r"\battractions?\b",
    "sticker": r"\bstickers?\b",
}
# A creature type that works as a mechanic: the calendar names it.
TYPES: tuple[str, ...] = ("licid",)


@dataclass(frozen=True)
class Day:
    number: int
    # A day runs from the start's time of day to the same time on this date.
    ends: date
    family: str
    mechanics: tuple[str, ...]
    themes: tuple[str, ...]
    size: int


@dataclass(frozen=True)
class Placement:
    """Where the provisional cards go."""

    # Each day's cards from the first day asked for, sorted.
    cards: dict[int, list[str]]
    # For each day, how many cards it is the day of, whether or not it has room for them.
    carriers: dict[int, int]


def _settings(path: Path) -> Json:
    return cast(Json, json.loads(path.read_text(encoding="utf-8")))


def start(path: Path = SPRINT) -> datetime:
    """When day 1 starts."""
    return datetime.fromisoformat(str(_settings(path)["start"]))


def batch_sizes(path: Path = SPRINT) -> Mapping[str, int]:
    """The cards of one card batch of each level of depth."""
    return cast(dict[str, int], _settings(path)["batch"])


def moves(path: Path = SPRINT) -> Mapping[str, str]:
    """The level of each card that a line under `moves` sets, by name. The last line of a
    card wins."""
    listed = cast(list[Json], _settings(path).get("moves", []))
    return {str(move["card"]): str(move["to"]) for move in listed}


def days(path: Path = SPRINT) -> tuple[Day, ...]:
    settings = _settings(path)
    first = start(path)
    return tuple(
        Day(
            number=cast(int, day["day"]),
            ends=(first + timedelta(days=cast(int, day["day"]))).date(),
            family=str(day["family"]),
            mechanics=tuple(cast(list[str], day["mechanics"])),
            themes=tuple(cast(list[str], day["themes"])),
            size=cast(int, day["size"]),
        )
        for day in cast(list[Json], settings["days"])
    )


@functools.cache
def catalog(*names: str) -> frozenset[str]:
    """The lower-case entries of these catalogs of `data/catalogs.json`."""
    held = cast(Json, json.loads(catalogs.CATALOGS.read_text(encoding="utf-8")))
    lists = cast(dict[str, list[str]], held["catalogs"])
    return frozenset(entry.lower() for name in names for entry in lists[name])


def rules_text(record: Json) -> str:
    faces = cast(list[Json], record["faces"])
    return "\n".join(str(face.get("oracle_text", "")) for face in faces).lower()


def mechanics_of(record: Json) -> frozenset[str]:
    """The lower-case names of the mechanics of a card in the card store."""
    listed = catalog("keyword-abilities", "keyword-actions", "ability-words")
    keywords = cast(list[str], record.get("keywords", []))
    found = {keyword.lower() for keyword in keywords} & listed
    text = rules_text(record)
    found |= {name for name, shown in UNLISTED.items() if re.search(shown, text)}
    faces = cast(list[Json], record["faces"])
    types = {
        word
        for face in faces
        for word in str(face.get("type_line", "")).lower().split()
    }
    return frozenset(found | (types & set(TYPES)))


def provisional_cards(
    cards: Path = card_files.CARDS, store: Path = card_store.STORE
) -> dict[str, Json]:
    """The record of each implemented card whose file has a `// Provisional` line, by name."""
    files = card_files.implemented(cards, store)
    names = sorted(
        name
        for name, path in files.items()
        if provisional.LINE.search(path.read_text(encoding="utf-8"))
    )
    return dict(zip(names, _records(names, store)))


def _records(names: list[str], store: Path) -> list[Json]:
    with card_store.Store(store) as opened:
        return opened.cards(names)


def all_mechanics(
    cards: Path = card_files.CARDS, store: Path = card_store.STORE
) -> frozenset[str]:
    """Every mechanic on an implemented card."""
    names = list(card_files.implemented(cards, store))
    return frozenset().union(*map(mechanics_of, _records(names, store)))


def _matches(theme: str, mechanics: frozenset[str], record: Json) -> bool:
    if theme == NONE:
        return not mechanics
    if theme in mechanics:
        return True
    if theme not in catalog("keyword-actions"):
        return False
    return (
        re.search(rf"\b{re.escape(theme)}(s|d|ed)?\b", rules_text(record)) is not None
    )


def place(records: Mapping[str, Json], calendar: tuple[Day, ...]) -> Placement:
    """Put each card of `records` on exactly one day of `calendar`, the days still to come."""
    mechanics: dict[str, frozenset[str]] = {
        name: mechanics_of(record) for name, record in records.items()
    }
    counts: Counter[str] = Counter(m for found in mechanics.values() for m in found)
    named = {m: day.number for day in calendar for m in day.mechanics}

    def rarity(mechanic: str) -> tuple[int, str]:
        return (counts[mechanic], mechanic)

    lead = {
        name: min(found & named.keys(), key=rarity)
        for name, found in mechanics.items()
        if found & named.keys()
    }
    out: dict[int, list[str]] = {day.number: [] for day in calendar}
    carriers = Counter(named[mechanic] for mechanic in lead.values())
    size = {day.number: day.size for day in calendar}
    # The day after which a card may be placed.
    after: dict[str, int] = {name: 0 for name in records}
    for name in sorted(lead, key=lambda name: (rarity(lead[name]), name)):
        number = named[lead[name]]
        if len(out[number]) < size[number]:
            out[number].append(name)
        else:
            after[name] = number

    placed = {name for names in out.values() for name in names}

    def common_first(name: str) -> tuple[int, list[str], str]:
        # Cards that share a mechanic stay together, the widespread ones first.
        found = sorted(mechanics[name], key=rarity)
        return (-counts[found[0]] if found else 0, found[:1], name)

    pool = sorted(records.keys() - placed, key=common_first)

    def fill(day: Day, theme: str | None) -> None:
        nonlocal pool
        left: list[str] = []
        for name in pool:
            if (
                len(out[day.number]) < day.size
                and after[name] < day.number
                and (theme is None or _matches(theme, mechanics[name], records[name]))
            ):
                out[day.number].append(name)
            else:
                left.append(name)
        pool = left

    for day in calendar:
        for theme in day.themes:
            fill(day, theme)
    for day in calendar:
        fill(day, None)
    out[calendar[-1].number] += pool
    return Placement(
        {number: sorted(names) for number, names in out.items()},
        {day.number: carriers[day.number] for day in calendar},
    )


def assign(
    from_day: int = 1,
    *,
    cards: Path = card_files.CARDS,
    store: Path = card_store.STORE,
    path: Path = SPRINT,
) -> dict[int, list[str]]:
    """Every provisional card on exactly one day from `from_day` on."""
    calendar = tuple(day for day in days(path) if day.number >= from_day)
    if not calendar:
        raise ValueError(f"the calendar has no day {from_day} or later")
    return place(provisional_cards(cards, store), calendar).cards
