"""The Proven Sprint's calendar (`data/proven-sprint.json`), and which
day owns each provisional card. This is the file's only reader.

A mechanic is a keyword ability, keyword action or ability word that Scryfall's catalogs list
and that the card store gives the card as a keyword, plus the few names of `UNLISTED`.

A card's day is the day that names its rarest mechanic, counted over the provisional cards. It
keeps that day unless the day is past or full. Every other card fills the days in order: first
each day takes the cards that match its themes, in the order it lists them, then each day with
room takes any card. A card that a full day turned away fills a later day. A theme matches a
card that has it as a mechanic, or, for a keyword action such as "destroy", one whose rules
text says the word. The theme `NONE` matches a card with no mechanic.

The cards that fit no day are shared among all the days, each in proportion to the room it
has. Then a day whose batches would cost over `DAY_LIMIT` gives cards to the cheapest days
after it.

A day that has an epic is not worked out here: its cards are those that the epic lists.
"""

from __future__ import annotations

import functools
import json
import re
from collections import Counter
from collections.abc import Callable, Mapping, Sequence, Set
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
# The dollars of one day's card batches above which it gives cards to later days.
DAY_LIMIT = 140.0
# A day takes cards that a costly day gives up only up to this many, and a tenth over its size.
MOST_CARDS = 1100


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


def prices(path: Path = SPRINT) -> Mapping[str, float]:
    """The dollars of one unit of each kind of work: a batch, a record or a ticket."""
    found = cast(dict[str, float], _settings(path)["prices"])
    return {kind: float(dollars) for kind, dollars in found.items()}


def accounts(path: Path = SPRINT) -> Mapping[str, tuple[float, float]]:
    """What each account's week is worth in dollars, and the percentage it stops at."""
    found = cast(dict[str, Json], _settings(path)["accounts"])
    return {name: (float(a["week"]), float(a["stop"])) for name, a in found.items()}


def oracle_goal(path: Path = SPRINT) -> int:
    """The cards that no oracle fully confirmed may number at most this at the end."""
    return int(_settings(path)["oracle_goal"])


def _card_prices(path: Path) -> dict[str, float]:
    """The dollars of one card at each level: its share of a batch."""
    dollars = prices(path)
    return {level: dollars[level] / size for level, size in batch_sizes(path).items()}


def owner(mechanic: str, calendar: tuple[Day, ...] | None = None) -> int:
    """The day that designs `mechanic`: the one whose `mechanics` name it, else the first day
    from day 3 on whose `themes` name it, else the day of days 1 and 2 whose themes do.
    """
    calendar = days() if calendar is None else calendar
    for day in calendar:
        if mechanic in day.mechanics:
            return day.number
    for day in sorted(calendar, key=lambda day: (day.number < 3, day.number)):
        if mechanic in day.themes:
            return day.number
    raise LookupError(f"no day of the calendar names {mechanic!r}")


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


def place(
    records: Mapping[str, Json],
    calendar: tuple[Day, ...],
    level: Callable[[str], str],
    card_prices: Mapping[str, float],
) -> Placement:
    """Put each card of `records` on exactly one day of `calendar`, the days still to come.
    `level` gives a card's level of depth, and `card_prices` the dollars of a card of each.
    """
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
    _spread(out, calendar, pool, after)
    price = {name: card_prices[level(name)] for name in records}
    _level_costs(out, calendar, price, set(lead))
    return Placement(
        {number: sorted(names) for number, names in out.items()},
        {day.number: carriers[day.number] for day in calendar},
    )


def _shares(total: int, weights: list[int]) -> list[int]:
    """`total` split in proportion to `weights`, the largest remainders rounded up."""
    whole = sum(weights)
    out = [total * weight // whole for weight in weights]
    left = sorted(range(len(weights)), key=lambda i: (-(total * weights[i] % whole), i))
    for i in left[: total - sum(out)]:
        out[i] += 1
    return out


def _spread(
    out: dict[int, list[str]],
    calendar: tuple[Day, ...],
    pool: list[str],
    after: Mapping[str, int],
) -> None:
    """Put the cards of `pool`, which fit no day, on all days, each in proportion to the room
    it has. Where they are more than all the room, the rest goes in proportion to size.
    """
    if not pool:
        return
    room = [max(day.size - len(out[day.number]), 0) for day in calendar]
    if len(pool) <= sum(room):
        shares = _shares(len(pool), room)
    else:
        extra = _shares(len(pool) - sum(room), [day.size for day in calendar])
        shares = [a + b for a, b in zip(room, extra)]
    # The cards turned away latest take the latest days.
    left = sorted(pool, key=lambda name: -after[name])
    for day, share in reversed(list(zip(calendar, shares))):
        out[day.number] += left[:share]
        left = left[share:]


def _level_costs(
    out: dict[int, list[str]],
    calendar: tuple[Day, ...],
    price: Mapping[str, float],
    leading: Set[str],
) -> None:
    """Move cards of each day that costs over `DAY_LIMIT` to the cheapest days after it that
    stay within the limit. Cards that no mechanic of a day put there move first, the dearest
    of them first."""
    cost = {number: sum(price[n] for n in names) for number, names in out.items()}
    most = {day.number: min(MOST_CARDS, day.size * 11 // 10) for day in calendar}
    for index, day in enumerate(calendar):
        own = day.number
        later = [d.number for d in calendar[index + 1 :]]
        for name in sorted(out[own], key=lambda n: (n in leading, -price[n], n)):
            if cost[own] <= DAY_LIMIT:
                break
            takers = [
                number
                for number in later
                if len(out[number]) < most[number]
                and cost[number] + price[name] <= DAY_LIMIT
            ]
            if not takers:
                continue
            taker = min(takers, key=lambda number: (cost[number], number))
            out[own].remove(name)
            out[taker].append(name)
            cost[own] -= price[name]
            cost[taker] += price[name]


def placement(
    records: Mapping[str, Json],
    calendar: tuple[Day, ...],
    level: Callable[[str], str],
    *,
    lists: Mapping[int, Sequence[str]],
    held: Set[str] = frozenset(),
    path: Path = SPRINT,
) -> Placement:
    """The cards of each day of `calendar`. A day of `lists`, which has an epic, keeps the
    cards listed there. The other cards of `records`, but for those that `held` names because
    an open day lists them, are placed on the other days."""
    open_days = tuple(day for day in calendar if day.number not in lists)
    cards: dict[int, list[str]] = {}
    carriers: dict[int, int] = {}
    if open_days:
        others = {name: r for name, r in records.items() if name not in held}
        found = place(others, open_days, level, _card_prices(path))
        cards, carriers = found.cards, found.carriers
    for day in calendar:
        if day.number in lists:
            listed = sorted(lists[day.number])
            cards[day.number] = listed
            carriers[day.number] = sum(
                bool(mechanics_of(records[name]) & set(day.mechanics))
                for name in listed
                if name in records
            )
    return Placement(cards, carriers)


def assign(
    from_day: int = 1,
    *,
    level: Callable[[str], str],
    lists: Mapping[int, Sequence[str]] | None = None,
    held: Set[str] = frozenset(),
    cards: Path = card_files.CARDS,
    store: Path = card_store.STORE,
    path: Path = SPRINT,
) -> dict[int, list[str]]:
    """The cards of each day from `from_day` on, as `placement` gives them."""
    calendar = tuple(day for day in days(path) if day.number >= from_day)
    if not calendar:
        raise ValueError(f"the calendar has no day {from_day} or later")
    records = provisional_cards(cards, store)
    return placement(
        records, calendar, level, lists=lists or {}, held=held, path=path
    ).cards
