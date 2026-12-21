"""How `vl oracle` dumps many cards' scenarios and plays them in batches.

A dump that panics names no card, so the cards are split in halves and dumped again
(`split_runs.py`), and only a card whose own dump panics is left out, with its
panic. That happens before the wait for the oracle lock, and no oracle plays a scenario until
every dump has finished, so a panicking card costs extra dumps (seconds each), not extra
playbacks of both engines (minutes each). When no dump panics, there is one dump. The
scenarios of the other cards are then played together, in the order of the cards asked for,
in batches of at most `PLAYBACK_BATCH` cards, and each engine's results of the batches are
merged into one.
"""

from __future__ import annotations

import os
import time
from collections.abc import Callable, Iterator, Mapping
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import TypeVar

from . import card_store
from .split_runs import split

Json = card_store.Json
T = TypeVar("T")

# The most cards whose scenarios one playback plays. Both engines play a batch in one run, so
# the cost of starting them is paid once per batch, while a batch stays small enough that an
# XMage compile of its exported tests and Forge's results file stay bounded.
PLAYBACK_BATCH = 64


def panic(output: str) -> str:
    """The place and message of the panic in a dump's output."""
    said = output.splitlines()
    start = next(i for i, line in enumerate(said) if "panicked at" in line)
    return "\n".join(said[start : start + 2]).strip()


def names_of(card: str) -> set[str]:
    """The names a card's scenarios may carry: the dump uses the normal face's name for an
    adventurer card or a double-faced card, while the card tools also accept the card store's
    full name."""
    return {card, card.partition(" // ")[0]}


@dataclass
class Dumped:
    """What the dumps of a run found: each scenario to play, in the order of the cards asked
    for, each card whose own dump panicked with the panic, and how many dumps ran."""

    entries: list[Json]
    crashed: list[tuple[str, str]]
    runs: int


def dumped(
    cards: list[str],
    dump: Callable[[list[str]], list[Json]],
    failure: type[Exception],
) -> Dumped:
    """Dumps `cards` (every card's when empty) with `dump`, which returns every scenario it
    dumped or raises `failure`, whose message says what went wrong. A failure that is not a
    panic, which no card causes, is raised again, and so is a panic when no card is left to
    play. Raises RuntimeError when the cards have no scenario."""
    if not cards:
        return Dumped(dump([]), [], 1)

    def one(group: list[str]) -> list[Json] | str:
        try:
            return dump(group)
        except failure as e:
            return str(e)

    found = split(cards, one, lambda error: "panicked at" in error)
    if found.failed:
        raise failure(found.failed[0][1])
    # Every dump holds every card's own scenarios, so each card's are taken from the dump of
    # the group it was in, once.
    by_card: dict[str, list[Json]] = {}
    for group, entries in found.finished:
        for card in group:
            names = names_of(card)
            by_card[card] = [e for e in entries if e["card"] in names]
    entries = [e for card in cards for e in by_card.get(card, [])]
    crashed = [(card, panic(error)) for card, error in found.crashed]
    if not entries and crashed:
        # No card is left to play: say the panic, as a dump of these cards alone would.
        raise failure("\n".join(error for _, error in crashed))
    if not entries:
        raise RuntimeError(f"no scenarios found for {', '.join(cards)}")
    return Dumped(entries, crashed, found.runs)


def batches(entries: list[Json]) -> list[list[Json]]:
    """The entries in order, cut into runs of at most `PLAYBACK_BATCH` cards, with each card's
    scenarios in one batch."""
    out: list[list[Json]] = []
    cards: set[object] = set()
    for entry in entries:
        if entry["card"] not in cards and len(cards) == PLAYBACK_BATCH:
            cards = set()
        if not cards:
            out.append([])
        cards.add(entry["card"])
        out[-1].append(entry)
    return out


def merged(parts: list[dict[str, object]]) -> dict[str, object]:
    """One engine's results over several batches: counts summed, lists joined in order, and
    anything else taken from the last batch."""
    out: dict[str, object] = {}
    for part in parts:
        for key, value in part.items():
            had = out.get(key)
            if isinstance(value, list) and isinstance(had, list):
                out[key] = [*had, *value]
            elif (
                isinstance(value, int)
                and not isinstance(value, bool)
                and isinstance(had, int)
                and not isinstance(had, bool)
            ):
                out[key] = had + value
            else:
                out[key] = value
    return out


def core_grant(env: Mapping[str, str] | None = None) -> int:
    """The core count granted to this run from `IGNITE_CORES_FILE` or `IGNITE_CORES`, falling
    back to `os.cpu_count()` when no Ignite grant is set, and to 1 on invalid values."""
    source = os.environ if env is None else env
    cores_file = source.get("IGNITE_CORES_FILE", "").strip()
    if cores_file:
        try:
            raw = Path(cores_file).read_text(encoding="utf-8").strip()
            if raw.isdigit() and int(raw) >= 1:
                return int(raw)
        except OSError:
            pass
    if "IGNITE_CORES" in source:
        raw = source["IGNITE_CORES"].strip()
        if raw.isdigit() and int(raw) >= 1:
            return int(raw)
        return 1
    return max(1, os.cpu_count() or 1)


def can_overlap(cores: int, budgets: Mapping[str, int]) -> bool:
    """Whether `cores` is at least 2 and fits the combined per-engine process budgets."""
    return (
        cores >= 2
        and bool(budgets)
        and all(v >= 1 for v in budgets.values())
        and sum(budgets.values()) <= cores
    )


def _timed(fn: Callable[[], dict[str, object]]) -> tuple[dict[str, object], float]:
    started = time.monotonic()
    return fn(), time.monotonic() - started


@contextmanager
def timed(timings: dict[str, object], key: str) -> Iterator[None]:
    """Records the wall seconds of a `with` block in `timings[key]`."""
    started = time.monotonic()
    try:
        yield
    finally:
        timings[key] = round(time.monotonic() - started, 3)


def play_batch(
    run_xmage: Callable[[], dict[str, object]],
    run_forge: Callable[[], dict[str, object]],
    *,
    overlap: bool,
) -> tuple[dict[str, object], dict[str, object], float, float]:
    """Runs XMage and Forge on one prepared batch, overlapping them when `overlap` is set.

    When overlapped, both runners are always joined before any exception propagates so neither
    engine outlives the batch or the enclosing oracle lock.
    """
    if not overlap:
        xmage_result, xmage_s = _timed(run_xmage)
        forge_result, forge_s = _timed(run_forge)
        return xmage_result, forge_result, xmage_s, forge_s
    with ThreadPoolExecutor(max_workers=2) as pool:
        xmage_future = pool.submit(_timed, run_xmage)
        forge_future = pool.submit(_timed, run_forge)
    xmage_result, xmage_s = xmage_future.result()
    forge_result, forge_s = forge_future.result()
    return xmage_result, forge_result, xmage_s, forge_s


def play_all(
    entries: list[Json],
    prepare: Callable[[list[Json]], T],
    run_xmage: Callable[[T], dict[str, object]],
    run_forge: Callable[[T], dict[str, object]],
    *,
    overlap: bool,
    budgets: Mapping[str, int],
    timings: dict[str, object] | None = None,
) -> dict[str, dict[str, object]]:
    """Plays `entries` in bounded batches, merging each engine's results in batch order."""
    cores = core_grant()
    concurrent = overlap and can_overlap(cores, budgets)
    parts: dict[str, list[dict[str, object]]] = {"xmage": [], "forge": []}
    xmage_seconds = 0.0
    forge_seconds = 0.0
    for batch in batches(entries):
        exports = prepare(batch)
        xmage_result, forge_result, xmage_s, forge_s = play_batch(
            lambda exports=exports: run_xmage(exports),
            lambda exports=exports: run_forge(exports),
            overlap=concurrent,
        )
        parts["xmage"].append(xmage_result)
        parts["forge"].append(forge_result)
        xmage_seconds += xmage_s
        forge_seconds += forge_s
    if timings is not None:
        timings["cores"] = cores
        timings["overlap"] = concurrent
        timings["xmage_seconds"] = round(xmage_seconds, 3)
        timings["forge_seconds"] = round(forge_seconds, 3)
    return {engine: merged(found) for engine, found in parts.items()}
