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

# Buckets that a step puts every card past it in when it fails for the whole run (the build
# or the interface sweep could not start, or the oracle run produced no report). Such a bucket
# holds all the cards that reached the step, whatever else is wrong with each, so counting it
# made every other bucket's `alone` 0. `alone` leaves these out.
WHOLE_RUN_BUCKETS: frozenset[str] = frozenset(
    {"layout:sweep", "oracle:could not run", "ui:build", "ui:setup"}
)


@dataclass
class Report:
    crates: list[str]
    phase_release: str = ""
    measure: bool = False
    # The commit the run started at, so that shard reports are merged only when they judged
    # the same engine and card tree.
    start_commit: str = ""
    # Each card's failures in the order the steps found them, by card name.
    failures: dict[str, list[dict[str, object]]] = field(default_factory=dict)
    # Each card's outcome when it failed nothing: `kept`, `passed` or `drafted`.
    outcomes: dict[str, str] = field(default_factory=dict)
    notes: dict[str, object] = field(default_factory=dict)
    # Selection mode and provenance (`crate` or `manifest`, skips, digest).
    selection: dict[str, object] = field(default_factory=dict)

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
            real = buckets - WHOLE_RUN_BUCKETS
            if len(real) == 1:
                alone.update(real)
        return {
            bucket: {"cards": n, "alone": alone[bucket] if self.measure else None}
            for bucket, n in sorted(cards.items(), key=lambda item: (-item[1], item[0]))
        }

    def packet(self) -> dict[str, object]:
        return {
            "crates": self.crates,
            "phase_release": self.phase_release,
            "measure": self.measure,
            "start_commit": self.start_commit,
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
            "selection": self.selection,
        }

    def summary(self) -> dict[str, object]:
        """The packet without the per-card list, small enough for a ticket comment."""
        packet = self.packet()
        del packet["cards"]
        del packet["notes"]
        packet["seconds"] = self.notes.get("seconds", {})
        return packet

    def write(self, path: Path) -> None:
        """Writes the report, and beside it `<name>.summary.json`, the summary."""
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(self.packet(), indent=1) + "\n")
        summary_path(path).write_text(
            json.dumps(self.summary(), separators=(",", ":")) + "\n"
        )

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


def summary_path(report: Path) -> Path:
    return report.with_name(report.stem + ".summary.json")


def load(path: Path) -> Report:
    """Reads a report that `Report.write` wrote."""
    packet = json.loads(path.read_text())
    report = Report(
        list(packet["crates"]),
        str(packet["phase_release"]),
        bool(packet["measure"]),
        str(packet.get("start_commit", "")),
    )
    for name, found in packet["cards"].items():
        report.failures[name] = list(found["failures"])
        if not found["failures"]:
            report.outcomes[name] = str(found["outcome"])
    report.notes = dict(packet["notes"])
    selection = packet.get("selection")
    if isinstance(selection, dict):
        report.selection = dict(selection)
    return report


def merge_notes(parts: list[object]) -> object:
    """Adds up the figures of each shard: numbers sum, and mappings sum key by key."""
    if all(isinstance(p, dict) for p in parts):
        keys = sorted({k for p in parts for k in p})  # type: ignore[attr-defined]
        return {
            k: merge_notes([p[k] for p in parts if k in p])  # type: ignore[index,operator]
            for k in keys
        }
    if all(isinstance(p, (int, float)) and not isinstance(p, bool) for p in parts):
        total = sum(parts)  # type: ignore[arg-type]
        return round(total, 1) if isinstance(total, float) else total
    return parts[0]


def merge(reports: list[Report]) -> Report:
    """Combines the reports of disjoint crate sets made from one Phase release and one start
    commit into the report one run over all of them would have made. `alone` is known only
    when every input is a `--measure` report. Raises `ValueError` for reports that differ in
    release or commit or that share a crate or a card."""
    if not reports:
        raise ValueError("no reports to merge")
    first = reports[0]
    for other in reports[1:]:
        if other.phase_release != first.phase_release:
            raise ValueError(
                f"reports are from different Phase releases: {first.phase_release!r} "
                f"and {other.phase_release!r}"
            )
        if other.start_commit != first.start_commit:
            raise ValueError(
                f"reports started at different commits: {first.start_commit!r} "
                f"and {other.start_commit!r}"
            )
    seen: set[str] = set()
    for one in reports:
        shared = seen & set(one.crates)
        if shared:
            raise ValueError(f"crates in more than one report: {sorted(shared)}")
        seen.update(one.crates)
    merged = Report(
        sorted(seen),
        first.phase_release,
        all(r.measure for r in reports),
        first.start_commit,
    )
    for one in reports:
        for name, found in one.failures.items():
            if name in merged.failures:
                raise ValueError(f"card {name!r} is in more than one report")
            merged.failures[name] = found
        merged.outcomes.update(one.outcomes)
    merged.notes = dict(merge_notes([r.notes for r in reports]))  # type: ignore[call-overload]
    return merged
