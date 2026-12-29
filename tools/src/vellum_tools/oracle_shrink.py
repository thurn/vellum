"""Reduce a replayable scenario using batches of oracle verdicts."""

from __future__ import annotations

from collections.abc import Callable, Iterator, Sequence
from dataclasses import dataclass, replace
from itertools import islice, zip_longest

MAX_ROUNDS = 12
ZONES = ("battlefield", "hand", "graveyard")


@dataclass(frozen=True)
class Edit:
    """An action prefix and omitted setup indices in the original scenario."""

    actions: int
    omitted: tuple[tuple[int, ...], ...] = ((), (), ())


@dataclass(frozen=True)
class Verdict:
    kind: str
    message: str
    source: str = ""
    signature: str = ""

    def matches(self, baseline: Verdict) -> bool:
        return self.kind == "disagreement" and self.signature == baseline.signature


Play = Callable[[list[Edit]], Sequence[Verdict]]


def prefixes(edit: Edit, limit: int) -> list[Edit]:
    """Try shortest prefixes first, including the immediately shorter script."""
    if edit.actions == 0:
        return []
    stride = max(1, (edit.actions + limit - 1) // limit)
    lengths = sorted(set(range(0, edit.actions - 1, stride)) | {edit.actions - 1})
    return [replace(edit, actions=length) for length in lengths]


def partitions(items: tuple[int, ...]) -> Iterator[tuple[int, ...]]:
    width = (len(items) + 1) // 2
    while width > 1:
        for start in range(0, len(items), width):
            end = start + width
            yield items[start:end]
            yield items[:start] + items[end:]
        width = (width + 1) // 2


def removals(items: tuple[int, ...]) -> Iterator[tuple[int, ...]]:
    """Try the whole zone, individual cards, and larger groups with their complements."""
    if not items:
        return
    seen = {items}
    yield items
    single = ((item,) for item in items)
    keep_one = (items[:i] + items[i + 1 :] for i in range(len(items)))
    for row in zip_longest(single, keep_one, partitions(items)):
        for group in row:
            if group and group not in seen:
                seen.add(group)
                yield group


def zone_edits(edit: Edit, sizes: Sequence[int], limit: int) -> list[Edit]:
    """Share the batch across zones, with permanents taking priority over cards in hand
    and then the graveyard. Try the largest removals first within a zone."""
    options: list[Iterator[tuple[int, ...]]] = []
    for size, omitted in zip(sizes, edit.omitted, strict=True):
        remaining = tuple(sorted(set(range(size)).difference(omitted)))
        options.append(removals(remaining))
    found = islice(
        (
            (zone, group)
            for row in zip_longest(*options)
            for zone, group in enumerate(row)
            if group is not None
        ),
        limit,
    )
    edits = []
    for zone, group in sorted(found, key=lambda pair: (pair[0], -len(pair[1]))):
        omitted = list(edit.omitted)
        omitted[zone] = tuple(sorted(set(omitted[zone]).union(group)))
        edits.append(replace(edit, omitted=tuple(omitted)))
    return edits


def shrink(
    actions: int, sizes: Sequence[int], play: Play, batch_size: int
) -> tuple[Edit, Verdict]:
    """Accept an edit only when the original oracle disagreement survives its replay."""
    current = Edit(actions)
    shorter = prefixes(current, batch_size - 1)
    baseline, *results = play([current, *shorter])
    if baseline.kind != "disagreement":
        raise ValueError(
            f"the original scenario gives {baseline.kind}: {baseline.message}"
        )
    verdict = baseline

    for trial, result in zip(shorter, results, strict=True):
        if result.matches(baseline):
            current, verdict = trial, result
            break

    for _ in range(MAX_ROUNDS - 1):
        edits = zone_edits(current, sizes, batch_size)
        if not edits:
            break
        for trial, result in zip(edits, play(edits), strict=True):
            if result.matches(baseline):
                current, verdict = trial, result
                break
        else:
            break
    return current, verdict
