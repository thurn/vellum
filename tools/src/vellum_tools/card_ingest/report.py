"""What `just card ingest` found: each card's outcome and failures, the buckets that group
cards failing for the same reason, and each step's own figures.

A card's `outcome` is its first failure, or `kept` for a card whose file stays in the tree
(`passed` in a `--measure` run, which keeps nothing). A bucket's `alone` counts the cards whose
only failure is in that bucket. It is known only in a `--measure` run, where a card goes on to
the later steps after a failure: an ordinary run stops a card at its first failure, so the
report writes `alone` as null.
"""

from __future__ import annotations

import json
from collections import Counter
from collections.abc import Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .driver import Card

# How many of the largest buckets the command prints.
SHOWN = 25


@dataclass
class Report:
    crates: list[str]
    phase_release: str = ""
    measure: bool = False
    # Each card's failures in the order the steps found them, by card name.
    failures: dict[str, list[dict[str, object]]] = field(default_factory=dict)
    # Each card's outcome when it failed nothing: `kept`, `passed` or `drafted`.
    outcomes: dict[str, str] = field(default_factory=dict)
    notes: dict[str, object] = field(default_factory=dict)

    def add(self, name: str) -> None:
        """Lists a card the run looks at, with no failure yet."""
        self.failures.setdefault(name, [])

    def reject(
        self, card: Card, outcome: str, detail: str, bucket: str, **extra: object
    ) -> None:
        """Records one failure of `card`: the step's outcome, what it found and the bucket of
        cards that fail for the same reason."""
        entry: dict[str, object] = {
            "outcome": outcome,
            "bucket": bucket,
            "detail": detail,
            **extra,
        }
        self.failures.setdefault(card.name, []).append(entry)

    def note(self, key: str, value: object) -> None:
        """Records a step's own figure, such as how many cards it played."""
        self.notes[key] = value

    def failed(self, card: Card) -> bool:
        return bool(self.failures.get(card.name))

    def settle(self, names: Iterable[str], outcome: str) -> None:
        """Gives each of `names` that failed nothing the outcome `outcome`."""
        for name in names:
            if not self.failures.get(name):
                self.outcomes[name] = outcome

    def outcome(self, name: str) -> str:
        found = self.failures.get(name)
        return str(found[0]["outcome"]) if found else self.outcomes.get(name, "pending")

    def counts(self) -> dict[str, int]:
        return dict(Counter(self.outcome(name) for name in self.failures))

    def old_rule(self) -> int:
        """The cards that step 6 rejected but the earlier rule would have passed."""
        return sum(
            any(f.get("old_rule") is True for f in found)
            for found in self.failures.values()
        )

    def buckets(self) -> dict[str, dict[str, int | None]]:
        """Each bucket's cards, largest first, and how many failed only there."""
        cards: Counter[str] = Counter()
        alone: Counter[str] = Counter()
        for found in self.failures.values():
            buckets = {str(f["bucket"]) for f in found}
            cards.update(buckets)
            if len(buckets) == 1:
                alone.update(buckets)
        return {
            bucket: {"cards": n, "alone": alone[bucket] if self.measure else None}
            for bucket, n in sorted(cards.items(), key=lambda item: (-item[1], item[0]))
        }

    def packet(self) -> dict[str, object]:
        return {
            "crates": self.crates,
            "phase_release": self.phase_release,
            "measure": self.measure,
            "counts": self.counts(),
            "old_rule": self.old_rule(),
            "cards": {
                name: {
                    "outcome": self.outcome(name),
                    "failures": [dict(f) for f in found],
                }
                for name, found in sorted(self.failures.items())
            },
            "buckets": self.buckets(),
            "notes": self.notes,
        }

    def write(self, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(self.packet(), indent=1) + "\n")

    def lines(self) -> list[str]:
        """What the command prints: the counts and the largest buckets."""
        out = [f"{outcome}: {n}" for outcome, n in sorted(self.counts().items())]
        out.append(f"old_rule: {self.old_rule()}")
        return out + self.bucket_lines()

    def bucket_lines(self) -> list[str]:
        """The largest buckets, as `lines` prints them."""
        out: list[str] = []
        buckets = self.buckets()
        if buckets:
            out.append(f"Largest buckets (of {len(buckets)}):")
            for bucket, figures in list(buckets.items())[:SHOWN]:
                alone = figures["alone"]
                said = f", {alone} alone" if alone is not None else ""
                out.append(f"  {figures['cards']:5}  {bucket}{said}")
        return out
