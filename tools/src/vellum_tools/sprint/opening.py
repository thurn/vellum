"""The batches of the sprint's first night: 200 cards that show what each level of depth costs.

Two Deep batches, one Standard and one Plain come from day 1. Each Deep batch has its share of
cards with a rare mechanic, cards that no oracle confirmed and cards that ask a choice. Where
day 1 has too few cards of a kind, they are taken from later days, and as many other cards of
day 1 go to those days, so that every day keeps its size.
"""

from __future__ import annotations

from collections.abc import Callable, Mapping
from dataclasses import dataclass

from .. import provisional
from . import calendar, depth

# The level of each batch of the first night, in the order they are filed.
LEVELS: tuple[str, ...] = (depth.DEEP, depth.DEEP, depth.STANDARD, depth.PLAIN)
# A Deep batch has one card in five of each of its three kinds.
SHARE = 5


@dataclass(frozen=True)
class Batch:
    level: str
    cards: tuple[str, ...]


def sample(
    placed: Mapping[int, list[str]], pool: depth.Pool, sizes: Mapping[str, int]
) -> list[Batch]:
    """The four batches, from the cards of day 1 and then of each later day of `placed`."""
    order: list[str] = [name for day in sorted(placed) for name in placed[day]]
    levels = {name: pool.level(name) for name in order}
    kinds: tuple[Callable[[str], bool], ...] = (
        lambda name: any(
            pool.facts.carriers.get(m, 0) < depth.RARE
            for m in calendar.mechanics_of(pool.records[name])
        ),
        lambda name: provisional.NO_ORACLE in provisional.words(pool.texts[name]),
        lambda name: depth.chooses(pool.texts[name]),
    )
    taken: set[str] = set()
    found: list[list[str]] = [[] for _ in LEVELS]

    def take(batch: int, count: int, wanted: Callable[[str], bool]) -> None:
        picked: list[str] = []
        for name in order:
            if len(picked) == count:
                break
            if name not in taken and wanted(name):
                picked.append(name)
                taken.add(name)
        found[batch].extend(picked)

    for number, level in enumerate(LEVELS):
        if level == depth.DEEP:
            for kind in kinds:
                take(number, sizes[level] // SHARE, kind)
    for number, level in enumerate(LEVELS):
        take(
            number,
            sizes[level] - len(found[number]),
            lambda name: levels[name] == level,
        )
    return [
        Batch(level, tuple(sorted(cards)))
        for level, cards in zip(LEVELS, found)
        if cards
    ]


def trade(
    placed: Mapping[int, list[str]],
    sampled: list[Batch],
    leads: tuple[str, ...],
    pool: depth.Pool,
) -> dict[int, list[str]]:
    """`placed` with the sample taken out of every day. Day 1 is left with its other cards, and
    gives one of them to a later day for each card the sample took from it. Cards that no
    mechanic of `leads`, those of day 1, put there go first."""
    taken = {name for batch in sampled for name in batch.cards}
    out = {
        day: [name for name in names if name not in taken]
        for day, names in placed.items()
    }
    donors = [
        day
        for day in sorted(placed)
        if day != 1
        for name in placed[day]
        if name in taken
    ]
    given = sorted(
        out[1],
        key=lambda name: (
            bool(calendar.mechanics_of(pool.records[name]) & set(leads)),
            name,
        ),
    )[: len(donors)]
    for day, name in zip(donors, given):
        out[day] = sorted([*out[day], name])
    out[1] = [name for name in out[1] if name not in set(given)]
    return out
