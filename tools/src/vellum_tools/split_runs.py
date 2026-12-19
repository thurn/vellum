"""Runs a step's command over many cards, and when one card makes the whole run crash, splits
the cards in halves and runs each half again, down to single cards. Only the cards whose own
run crashes are blamed, and the rest keep the results of the runs that finished. A crash that
no card can cause, such as a build that fails, is not split: it fails every card of its run.

With `k` crashing cards among `n`, this takes at most about `2 k log2 n` runs, and one run when
no card crashes.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Generic, TypeVar

C = TypeVar("C")
R = TypeVar("R")


@dataclass
class Split(Generic[C, R]):
    """What the runs found: each finished run's result with the cards it covered, and each
    card whose run crashed alone with what the crash said."""

    finished: list[tuple[list[C], R]] = field(default_factory=list)
    crashed: list[tuple[C, str]] = field(default_factory=list)
    failed: list[tuple[list[C], str]] = field(default_factory=list)
    runs: int = 0


def split(
    cards: list[C],
    run: Callable[[list[C]], R | str],
    by_card: Callable[[str], bool] = lambda _: True,
) -> Split[C, R]:
    """Runs `run` on `cards`. `run` returns its result, or a `str` saying how it crashed.
    `by_card` says whether a crash can come from a card; one that can't is not split."""
    found: Split[C, R] = Split()
    pending = [cards] if cards else []
    while pending:
        group = pending.pop()
        found.runs += 1
        result = run(group)
        if not isinstance(result, str):
            found.finished.append((group, result))
        elif not by_card(result):
            found.failed.append((group, result))
        elif len(group) == 1:
            found.crashed.append((group[0], result))
        else:
            half = len(group) // 2
            pending += [group[half:], group[:half]]
    return found
