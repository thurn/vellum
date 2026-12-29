"""The seeds of `oracle-generated`, the random scenarios `ignite/oracle.py` plays in XMage and
Forge: how many a batch tries, how they are dumped, and how a batch is divided among the
engines that run at once.

On the night of 2026-12-22 a cloud container ran 105 batches of about 110 checks one after
another. Each used 40 CPU seconds, most of them to start the two engines, and about 1.2 of the
container's 4 cores.
"""

from __future__ import annotations

import math
from collections.abc import Callable, Mapping, Sequence
from concurrent.futures import ThreadPoolExecutor

from .. import oracle_batch, oracle_runner, split_runs

Entry = dict[str, object]
# Dumps the scenarios of a count of seeds from a first one, for the labels it is given.
Dump = Callable[[int, int, list[str]], list[Entry]]

# The card the dump files random scenarios under (`vellum_cards::generate::CARD`), and what
# each one's name starts with before its seed.
GENERATED = "Generated"
GENERATED_PREFIX = f"{GENERATED} "
# XMage and Forge each play every scenario.
ENGINES = 2

# The seeds `next` tries in one batch. A seed whose script the runner refuses gives no
# scenario, so a batch yields a few fewer. Each seed can yield two checks.
BATCH = 64
# How many checks Ignite wants from `next`, when it has measured how long they take. Without it,
# `next` tries `BATCH` seeds.
WANTED_ENV = "IGNITE_NEXT_CHECKS"
# The most seeds `next` tries, whatever Ignite wants.
MAX_BATCH = 8192

# The random scenarios one start of an engine plays. All of them are one test class of XMage's,
# whose size Java limits. Starting an engine costs about what 100 scenarios do, so a larger
# chunk saves little, and a command stopped at its time limit loses the chunks it was playing.
CHUNK = 256


def batch_seeds(env: Mapping[str, str]) -> int:
    """The seeds `next` tries: `BATCH`, or enough for the checks Ignite wants, two a seed."""
    raw = env.get(WANTED_ENV, "").strip()
    wanted = (int(raw) + ENGINES - 1) // ENGINES if raw.isdigit() else 0
    return min(max(BATCH, wanted), MAX_BATCH)


def generated_label(seed: int) -> str:
    return f"{GENERATED} / {GENERATED_PREFIX}{seed}"


def dump_seeds(
    dump: Dump, seeds: list[int]
) -> tuple[list[Entry], list[tuple[int, str]]]:
    """The scenarios of `seeds`, and each seed whose own dump panics with its panic. One
    panicking seed ends a whole dump, so the seeds are split until it is alone."""

    def is_panic(error: str) -> bool:
        return "panicked at" in error

    def one(group: list[int]) -> list[Entry] | str:
        first, last = min(group), max(group)
        labels = [generated_label(s) for s in group]
        try:
            found = dump(last - first + 1, first, labels)
        except RuntimeError as e:
            return str(e)
        wanted = set(labels)
        return [e for e in found if f"{e['card']} / {e['name']}" in wanted]

    parts = [seeds[i : i + BATCH] for i in range(0, len(seeds), BATCH)]
    with ThreadPoolExecutor(max_workers=lanes()) as pool:
        dumps = list(pool.map(lambda p: split_runs.split(p, one, is_panic), parts))
    for found in dumps:
        if found.failed:
            raise RuntimeError(found.failed[0][1])
    entries = [e for found in dumps for _, group in found.finished for e in group]
    crashed = [(s, oracle_batch.panic(e)) for found in dumps for s, e in found.crashed]
    return entries, crashed


def lanes() -> int:
    """How many engines or dumps fit in the core grant at once."""
    budget = max(oracle_runner.ENGINE_CORE_BUDGET.values())
    return max(1, oracle_batch.core_grant() // budget)


def chunks(entries: list[Entry], width: int) -> list[list[Entry]]:
    """The entries each start of an engine plays: at most `CHUNK`, and few enough that `width`
    engines have work at once unless a chunk would have under `BATCH`."""
    count = max(
        math.ceil(len(entries) / CHUNK),
        min(math.ceil(width / ENGINES), len(entries) // BATCH),
        1,
    )
    size = math.ceil(len(entries) / count)
    return [entries[i : i + size] for i in range(0, len(entries), size)]


def selected(
    family: str, names: Sequence[str], dump: Dump
) -> tuple[list[Entry], dict[str, set[str]], list[dict[str, str]]]:
    """The scenarios the checks name, the engines each label is named for, and a failed result
    for each check whose scenario panics Vellum's own engine while it is generated."""
    seeds: dict[int, set[str]] = {}
    for name in names:
        seed, _, engine = name.removeprefix(f"{family}:").partition("/")
        seeds.setdefault(int(seed), set()).add(engine)
    entries, crashed = dump_seeds(dump, sorted(seeds))
    failed = [
        {
            "check": f"{family}:{seed}/{engine}",
            "outcome": "fail",
            "message": "[crash] " + " ".join(panic.split())[:292],
        }
        for seed, panic in crashed
        for engine in sorted(seeds[seed])
    ]
    # A seed can stop giving a scenario as cards are added. Its check still needs a result.
    dumped = {e["name"] for e in entries} | {
        f"{GENERATED_PREFIX}{seed}" for seed, _ in crashed
    }
    empty = [
        {
            "check": f"{family}:{seed}/{engine}",
            "outcome": "pass",
            "message": "the seed gives no scenario with the cards as they are now",
        }
        for seed, engines in seeds.items()
        if f"{GENERATED_PREFIX}{seed}" not in dumped
        for engine in sorted(engines)
    ]
    wanted = {generated_label(seed): engines for seed, engines in seeds.items()}
    return entries, wanted, failed + empty
