"""Select, dump and divide the exploration scenarios that Ignite plays in XMage and Forge.

On the night of 2026-12-22 a cloud container ran 105 batches of about 110 checks one after
another. Each used 40 CPU seconds, most of them to start the two engines, and about 1.2 of the
container's 4 cores.
"""

from __future__ import annotations

import math
from collections.abc import Callable, Iterable, Mapping
from concurrent.futures import ThreadPoolExecutor
from random import Random
from typing import Protocol, TypeVar

from .. import oracle_batch, oracle_exports, oracle_runner, split_runs

Entry = dict[str, object]
T = TypeVar("T")


class Dump(Protocol):
    def __call__(
        self,
        generated: int,
        seed: int | None = None,
        names: Iterable[str] | None = None,
        /,
        *,
        cards: Iterable[str] | None = None,
        pairs: int = 0,
        windows: int = 0,
    ) -> list[Entry]: ...


# All three seeded sources are filed under this card.
GENERATED = "Generated"
SEED_SOURCES: tuple[str, ...] = (GENERATED, "Pair", "Window")
# XMage and Forge each play every scenario.
ENGINES = 2

# The default number of scenarios `next` lists in a batch, with up to two checks per scenario.
BATCH = 64
# How many checks Ignite wants from `next`, when it has measured how long they take.
WANTED_ENV = "IGNITE_NEXT_CHECKS"
# The most scenarios `next` lists, whatever Ignite wants.
MAX_BATCH = 8192

# The random scenarios one start of an engine plays. All of them are one test class of XMage's,
# whose size Java limits. Starting an engine costs about what 100 scenarios do, so a larger
# chunk saves little, and a command stopped at its time limit loses the chunks it was playing.
CHUNK = 256


def batch_seeds(env: Mapping[str, str]) -> int:
    """How many scenarios `next` should list for the requested check count."""
    raw = env.get(WANTED_ENV, "").strip()
    wanted = (int(raw) + ENGINES - 1) // ENGINES if raw.isdigit() else 0
    return min(max(BATCH, wanted), MAX_BATCH)


def dump_group(
    group: list[T], run: Callable[[list[T]], list[Entry]]
) -> split_runs.Split[T, list[Entry]]:
    """Isolate panics to one seed or card, and propagate errors such as a missing build."""

    def one(part: list[T]) -> list[Entry] | str:
        try:
            return run(part)
        except RuntimeError as error:
            return str(error)

    result = split_runs.split(group, one, lambda message: "panicked at" in message)
    if result.failed:
        raise RuntimeError(result.failed[0][1])
    return result


def dump_seeds(
    dump: Dump, seeds: list[int], source: str = GENERATED
) -> tuple[list[Entry], list[tuple[Entry, str]]]:
    """Rebuild the given seeds for one source and identify any seed whose dump panics."""

    def entry(seed: int) -> Entry:
        return {"card": GENERATED, "name": f"{source} {seed}"}

    def run(group: list[int]) -> list[Entry]:
        first = group[0]
        count = group[-1] - first + 1
        labels = [oracle_exports.label(entry(seed)) for seed in group]
        wanted = set(labels)
        if source == "Pair":
            found = dump(0, first, labels, pairs=count)
        elif source == "Window":
            found = dump(0, first, labels, windows=count)
        else:
            found = dump(count, first, labels)
        return [item for item in found if oracle_exports.label(item) in wanted]

    # Do not generate an entire range when the named checks come from distant batches.
    parts: list[list[int]] = []
    for seed in seeds:
        if not parts or seed - parts[-1][0] >= BATCH:
            parts.append([])
        parts[-1].append(seed)
    with ThreadPoolExecutor(max_workers=lanes()) as pool:
        dumps = list(pool.map(lambda group: dump_group(group, run), parts))
    entries = [item for found in dumps for _, group in found.finished for item in group]
    crashed = [
        (entry(seed), oracle_batch.panic(error))
        for found in dumps
        for seed, error in found.crashed
    ]
    return entries, crashed


def sample_cards(dump: Dump, cards: list[str], count: int, rng: Random) -> list[Entry]:
    """Choose cards uniformly among candidates that yield a dump, then one scenario per card."""
    rng.shuffle(cards)
    chosen: dict[str, Entry] = {}
    for start in range(0, len(cards), BATCH):
        result = dump_group(
            cards[start : start + BATCH],
            lambda group: dump(0, cards=group),
        )
        by_card: dict[str, list[Entry]] = {}
        for _, entries in result.finished:
            for entry in entries:
                by_card.setdefault(str(entry["card"]), []).append(entry)
        available = sorted(by_card.keys() - chosen.keys())
        rng.shuffle(available)
        for card in available[: count - len(chosen)]:
            chosen[card] = rng.choice(by_card[card])
        if len(chosen) == count:
            return list(chosen.values())
    raise RuntimeError(
        f"found only {len(chosen)} cards with exported scenarios, need {count}"
    )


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
    dump: Dump, checks: Mapping[str, tuple[str, str, str]]
) -> tuple[list[Entry], dict[str, set[str]], list[dict[str, str]]]:
    """Dump the named checks and give a verdict for any scenario that cannot be dumped."""
    wanted: dict[str, set[str]] = {}
    seeds: dict[str, set[int]] = {}
    cards: dict[str, str] = {}
    for card, scenario, engine in checks.values():
        label = f"{card} / {scenario}"
        wanted.setdefault(label, set()).add(engine)
        source, _, seed = scenario.partition(" ")
        if card == GENERATED and source in SEED_SOURCES:
            seeds.setdefault(source, set()).add(int(seed))
        else:
            cards[label] = card

    entries: list[Entry] = []
    crashes: dict[str, str] = {}
    for source, named in seeds.items():
        found, crashed = dump_seeds(dump, sorted(named), source)
        entries.extend(found)
        crashes.update((oracle_exports.label(entry), panic) for entry, panic in crashed)
    if cards:

        def run(labels: list[str]) -> list[Entry]:
            return dump(
                0, None, labels, cards=sorted({cards[label] for label in labels})
            )

        result = dump_group(list(cards), run)
        entries.extend(entry for _, group in result.finished for entry in group)
        crashes.update(
            (label, oracle_batch.panic(error)) for label, error in result.crashed
        )

    entries = [entry for entry in entries if oracle_exports.label(entry) in wanted]
    dumped = {oracle_exports.label(entry) for entry in entries}
    results: list[dict[str, str]] = []
    for check, (card, scenario, _) in checks.items():
        label = f"{card} / {scenario}"
        if label in dumped:
            continue
        if label in crashes:
            outcome, message = (
                "fail",
                "[crash] " + " ".join(crashes[label].split())[:292],
            )
        else:
            outcome, message = "pass", (
                "the seed gives no scenario with the cards as they are now"
                if card == GENERATED
                else "the card no longer exports this scenario"
            )
        results.append({"check": check, "outcome": outcome, "message": message})
    return entries, wanted, results
