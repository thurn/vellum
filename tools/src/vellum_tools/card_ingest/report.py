"""What `just card ingest` found: each card's outcome, failures and debts, the buckets that group
cards failing for the same reason, and each step's own figures.

What a step finds about a card is a failure, which keeps the card out, or a debt, with which it
may land (`set_drafts.debt` says which, by the bucket). A card's `failures` and `debts` list
both, and `owes` gives the words that go on the `// Provisional` line of a card that landed or
would have. The report's own `debts` counts those cards by word, and `debt_buckets` the cards by
what was found.

A card's `outcome` is its first failure, or `kept` for a card whose file stays in the tree
(`passed` in a `--measure` run, which keeps nothing). A bucket's `alone` counts the cards whose
only failure is in that bucket. It is known only in a `--measure` run, where a card goes on to
the later steps after a failure: an ordinary run stops a card at its first failure, so the
report writes `alone` as null.

`notes.build_attempts` lists this run's Cargo calls in order. A null `crate` denotes the
full build, and a crate name denotes a bisection probe. Each entry gives the number of
drafts visible to that call, its exit status and its elapsed wall seconds. The list is
local to one run and is omitted from checkpoints and merged reports.
"""

from __future__ import annotations

import json
from collections import Counter
from collections.abc import Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING, cast

from .. import provisional
from . import marker

if TYPE_CHECKING:
    from .driver import Card

# How many of the largest buckets the command prints.
SHOWN = 25

# The outcomes of a card that passed every step.
LANDED: frozenset[str] = frozenset({"kept", "passed", "rewritten"})

ATTEMPT_NOTES: frozenset[str] = frozenset(
    {"checkpoint", "seconds", "build_attempts", "baseline"}
)

# Buckets that a step puts every card past it in when it fails for the whole run (the build
# or the interface sweep could not start, or the oracle run produced no report). Such a bucket
# holds all the cards that reached the step, whatever else is wrong with each, so counting it
# made every other bucket's `alone` 0. `alone` leaves these out.
WHOLE_RUN_BUCKETS: frozenset[str] = frozenset(
    {"layout:sweep", "oracle:could not run", "ui:build", "ui:setup"}
)


# The bucket of a card of which no scenario passed in either oracle.
UNCONFIRMED = "unconfirmed"

# These failures mean a check did not return a verdict about the card.
INCOMPLETE_BUCKETS: frozenset[str] = WHOLE_RUN_BUCKETS | {
    "build:unattributed",
    "fuzz:no-report",
    "generated:no-report",
    "script:incomplete",
    "script:listing",
}


# A checkpoint may add only the verdicts that its step can produce. The first
# mutation check runs the generator too, so it can also find a crashing card.
REJECTIONS: dict[str, set[str]] = {
    "build": {"build"},
    "render": {"render"},
    "agree": {"disagrees"},
    "unmutated": {"unmutated", "generated"},
    "generated": {"generated", "no-scenarios"},
    "oracles": {"oracle", "unconfirmed"},
    "ui": {"ui"},
    "fuzz": {"fuzz", "fuzz-interaction"},
}


class InfrastructureError(RuntimeError):
    """A shared verification step failed for the whole run (missing report, setup error,
    incomplete sweep, or unattributed build failure) rather than rejecting individual cards.
    """

    def __init__(self, step: str, bucket: str, detail: str) -> None:
        super().__init__(f"{step} ({bucket}): {detail}")
        self.step = step
        self.bucket = bucket
        self.detail = detail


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
    # What each card may land owing, in the same form, for the cards that owe something.
    debts: dict[str, list[dict[str, object]]] = field(default_factory=dict)
    # Each card's outcome when it failed nothing: `kept`, `passed`, `rewritten` or `drafted`.
    outcomes: dict[str, str] = field(default_factory=dict)
    notes: dict[str, object] = field(default_factory=dict)
    # Selection mode and provenance (`crate` or `manifest`, skips, digest).
    selection: dict[str, object] = field(default_factory=dict)
    # None for crate reports, which predate completion tracking.
    complete: bool | None = None
    # Set when a shared check failed for the whole run; an incomplete run never counts as a
    # completed measurement and keeps no files.
    infrastructure_failure: dict[str, str] | None = None

    @property
    def completed(self) -> bool:
        """Whether the run completed without a shared infrastructure failure."""
        return self.infrastructure_failure is None

    def fail_infrastructure(self, error: InfrastructureError) -> None:
        """Records a shared infrastructure failure that stopped the run."""
        self.complete = False
        self.infrastructure_failure = {
            "step": error.step,
            "bucket": error.bucket,
            "detail": error.detail,
        }

    def add(self, name: str) -> None:
        """Lists a card the run looks at, with no failure yet."""
        self.failures.setdefault(name, [])

    def reject(
        self, card: Card, outcome: str, detail: str, bucket: str, **extra: object
    ) -> None:
        """Records one thing a step found about `card`: the step's outcome, what it found and
        the bucket of cards with the same fault. It is a debt when `set_drafts.debt` names one
        for the bucket, and otherwise a failure, which keeps the card out."""
        # Imported here: `set_drafts` imports this module.
        from ..set_drafts import debt

        entry: dict[str, object] = {
            "outcome": outcome,
            "bucket": bucket,
            "detail": detail,
            **extra,
        }
        self.add(card.name)
        if debt(bucket) is None:
            self.failures[card.name].append(entry)
        else:
            self.debts.setdefault(card.name, []).append(entry)

    def debts_of(self, name: str) -> list[dict[str, object]]:
        return self.debts.get(name, [])

    def owes(self, name: str) -> tuple[str, ...]:
        """The debts of a card that landed, or that would have: those every ingested card has,
        and those the steps found. None for a card that did not pass."""
        from ..set_drafts import debt

        if self.failures.get(name) or self.outcomes.get(name) not in LANDED:
            return ()
        found = {debt(str(each["bucket"])) for each in self.debts_of(name)}
        return tuple(w for w in provisional.ORDER if w in found or w in marker.ALWAYS)

    def note(self, key: str, value: object) -> None:
        """Records a step's own figure, such as how many cards it played."""
        self.notes[key] = value

    def build_attempt(
        self, crate: str | None, cards: int, returncode: int, seconds: float
    ) -> None:
        attempts = self.notes.setdefault("build_attempts", [])
        assert isinstance(attempts, list)
        attempts.append(
            {
                "crate": crate,
                "cards": cards,
                "returncode": returncode,
                "seconds": round(seconds, 3),
            }
        )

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
        """The cards that the rule before 2026-12-15 would have passed, but of which neither
        oracle could play some scenario."""
        return sum(
            any(f.get("old_rule") is True for f in found + self.debts_of(name))
            for name, found in self.failures.items()
        )

    def debt_counts(self) -> dict[str, int]:
        """How many of the cards that landed, or would have, owe each debt."""
        counts = Counter(word for name in self.failures for word in self.owes(name))
        return {word: counts[word] for word in provisional.ORDER if counts[word]}

    def debt_buckets(self) -> dict[str, int]:
        """How many cards have each debt's bucket, largest first."""
        counts = Counter(
            bucket
            for name in self.failures
            for bucket in {str(each["bucket"]) for each in self.debts_of(name)}
        )
        return dict(sorted(counts.items(), key=lambda item: (-item[1], item[0])))

    def has_incomplete_checks(self) -> bool:
        return any(
            str(f["bucket"]) in INCOMPLETE_BUCKETS
            for found in self.failures.values()
            for f in found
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

    def raw_alone(self) -> dict[str, int]:
        """Counts single-bucket failures with all buckets included."""
        counts: Counter[str] = Counter()
        for found in self.failures.values():
            buckets = {str(f["bucket"]) for f in found}
            for bucket in buckets:
                counts[bucket] += int(len(buckets) == 1)
        return dict(sorted(counts.items()))

    def progress(self) -> dict[str, object]:
        """The cumulative verdicts before settlement. Each attempt supplies its own provenance."""
        return {
            "failures": self.failures,
            "debts": self.debts,
            "notes": {
                key: value
                for key, value in self.notes.items()
                if key not in ATTEMPT_NOTES
            },
        }

    def restore(self, saved: object, names: list[str], step: str) -> None:
        """Restore only a successful stage, without importing final outcomes or timings."""
        from ..set_drafts import debt

        if not isinstance(saved, dict) or set(saved) != {"failures", "debts", "notes"}:
            raise ValueError("invalid stage report")
        failures, debts, notes = saved["failures"], saved["debts"], saved["notes"]
        if not isinstance(notes, dict) or ATTEMPT_NOTES.intersection(notes):
            raise ValueError("invalid stage notes")
        if not isinstance(failures, dict) or list(failures) != names:
            raise ValueError("stage report membership differs")
        if (
            not isinstance(debts, dict)
            or not set(self.debts) <= set(debts) <= set(names)
            or not all(debts.values())
        ):
            raise ValueError("stage debt membership differs")
        for before, after, owed in (
            (self.failures, failures, False),
            (self.debts, debts, True),
        ):
            for name, found in after.items():
                previous = before.get(name, [])
                if not isinstance(found, list) or found[: len(previous)] != previous:
                    raise ValueError("invalid failure history")
                for entry in found[len(previous) :]:
                    if (
                        not isinstance(entry, dict)
                        or not all(
                            isinstance(entry.get(k), str)
                            for k in ("outcome", "detail", "bucket")
                        )
                        or entry["outcome"] not in REJECTIONS.get(step, set())
                        or entry["bucket"] in INCOMPLETE_BUCKETS
                        or (debt(entry["bucket"]) is not None) is not owed
                        or not isinstance(entry.get("old_rule", False), bool)
                    ):
                        raise ValueError("invalid rejection")
        self.failures = cast(dict[str, list[dict[str, object]]], failures)
        self.debts = cast(dict[str, list[dict[str, object]]], debts)
        self.notes.update(notes)

    def packet(self) -> dict[str, object]:
        store_names: dict[str, str] = {}
        if (
            self.measure
            and self.complete is True
            and self.selection.get("mode") == "manifest"
            and "manifest" not in self.selection
        ):
            # A merged report accounts for the whole manifest without a shard path.
            selected, _ = _manifest_members(self)
            store_names = {engine: store for store, engine in selected.items()}
        packet: dict[str, object] = {
            "crates": self.crates,
            "phase_release": self.phase_release,
            "measure": self.measure,
            "start_commit": self.start_commit,
            "completed": self.completed,
            "infrastructure_failure": (
                dict(self.infrastructure_failure)
                if self.infrastructure_failure is not None
                else None
            ),
            "counts": self.counts(),
            "old_rule": self.old_rule(),
            "debts": self.debt_counts(),
            "debt_buckets": self.debt_buckets(),
            "cards": {
                name: {
                    "outcome": self.outcome(name),
                    "failures": [dict(f) for f in found],
                    "debts": [dict(f) for f in self.debts_of(name)],
                    "owes": list(self.owes(name)),
                    **(
                        {"store_name": store_names[name]} if name in store_names else {}
                    ),
                }
                for name, found in sorted(self.failures.items())
            },
            "buckets": self.buckets(),
            "notes": self.notes,
            "selection": self.selection,
        }
        if self.complete is not None:
            packet["complete"] = self.complete
        if self.selection.get("mode") == "manifest" and self.measure:
            packet["raw_alone"] = self.raw_alone()
        return packet

    def summary(self) -> dict[str, object]:
        """The packet without the per-card list, small enough for a ticket comment."""
        packet = self.packet()
        del packet["cards"]
        del packet["notes"]
        packet["selection"] = {
            key: value
            for key, value in self.selection.items()
            if key not in {"selected_names", "skipped_names"}
        }
        packet["seconds"] = self.notes.get("seconds", {})
        if "baseline" in self.notes:
            packet["baseline"] = self.notes["baseline"]
        return packet

    def write(self, path: Path, *, exclusive: bool = False) -> None:
        """Writes the report, and beside it `<name>.summary.json`, the summary."""
        path.parent.mkdir(parents=True, exist_ok=True)
        mode = "x" if exclusive else "w"
        with summary_path(path).open(mode, encoding="utf-8") as summary:
            summary.write(json.dumps(self.summary(), separators=(",", ":")) + "\n")
        with path.open(mode, encoding="utf-8") as report:
            report.write(json.dumps(self.packet(), indent=1) + "\n")

    def lines(self) -> list[str]:
        """What the command prints: the counts, what the cards that passed owe, and the largest
        buckets."""
        out = [f"{outcome}: {n}" for outcome, n in sorted(self.counts().items())]
        out.append(f"old_rule: {self.old_rule()}")
        out += self.debt_lines()
        if self.infrastructure_failure is not None:
            failure = self.infrastructure_failure
            out.append(
                f"infrastructure_failure: {failure['step']} "
                f"({failure['bucket']}): {failure['detail']}"
            )
        return out + self.bucket_lines()

    def debt_lines(self) -> list[str]:
        """How many of the cards that passed owe each debt."""
        counts = self.debt_counts()
        if not counts:
            return []
        said = ", ".join(f"{word} {n}" for word, n in counts.items())
        return [f"The cards that passed owe: {said}"]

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
    if not isinstance(packet, dict) or not isinstance(packet.get("measure"), bool):
        raise ValueError(f"missing or invalid measure mode in {path}")
    release, commit = packet.get("phase_release"), packet.get("start_commit", "")
    if not isinstance(release, str) or not isinstance(commit, str):
        raise ValueError(f"invalid Phase release or start commit in {path}")
    report = Report(list(packet["crates"]), release, packet["measure"], commit)
    for name, found in packet["cards"].items():
        report.failures[name] = list(found["failures"])
        # A report older than the debts has none, and lists what is one now as a failure.
        if owed := found.get("debts"):
            report.debts[name] = list(owed)
        if not found["failures"]:
            report.outcomes[name] = str(found["outcome"])
    report.notes = dict(packet["notes"])
    selection = packet.get("selection")
    if selection is not None:
        if not isinstance(selection, dict):
            raise ValueError(f"invalid selection in {path}")
        report.selection = dict(selection)
    complete = packet.get("complete")
    if isinstance(complete, bool):
        report.complete = complete
    infra = packet.get("infrastructure_failure")
    if isinstance(infra, dict):
        report.infrastructure_failure = {str(k): str(v) for k, v in infra.items()}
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


def _name_map(report: Report, key: str) -> dict[str, str]:
    raw = report.selection.get(key)
    if not isinstance(raw, dict):
        raise ValueError(f"manifest report is missing {key} membership")
    names: dict[str, str] = {}
    for name, value in raw.items():
        if not isinstance(name, str) or not name.strip():
            raise ValueError(f"invalid card name in manifest report {key}")
        if not isinstance(value, str) or not value.strip():
            raise ValueError(f"missing {key} value for card {name!r}")
        names[name] = value
    return names


def _manifest_members(report: Report) -> tuple[dict[str, str], dict[str, str]]:
    if report.complete is not True or report.has_incomplete_checks():
        raise ValueError("cannot merge an incomplete manifest run")
    selected = _name_map(report, "selected_names")
    skipped = _name_map(report, "skipped_names")
    shared = selected.keys() & skipped.keys()
    if shared:
        raise ValueError(
            f"manifest cards are both selected and skipped: {sorted(shared)}"
        )
    requested = len(selected) + len(skipped)
    if (
        not requested
        or report.selection.get("requested") != requested
        or report.selection.get("selected") != len(selected)
        or report.selection.get("skipped") != dict(Counter(skipped.values()))
    ):
        raise ValueError("manifest membership does not match the selection counts")
    # A manifest uses store names, while verification reports use engine names.
    judged = set(selected.values())
    if len(judged) != len(selected):
        raise ValueError("ambiguous engine names in manifest selected membership")
    if judged != report.failures.keys():
        raise ValueError(
            "manifest selected membership does not match the report's cards"
        )
    passed = "passed" if report.measure else "kept"
    if any(
        not found and report.outcome(name) != passed
        for name, found in report.failures.items()
    ):
        raise ValueError("cannot merge an incomplete manifest run")
    return selected, skipped


def landing_manifest(report: Report, requested: object) -> list[str]:
    """Resolves a coordinator's exact selection of judged engine names to store names."""
    if not report.measure or report.selection.get("mode") != "manifest":
        raise ValueError("landing export requires manifest measurement reports")
    if not isinstance(requested, list) or not requested:
        raise ValueError(
            "landing selection must be a non-empty JSON array of engine names"
        )
    selected, skipped = _manifest_members(report)
    store_names = {engine: store for store, engine in selected.items()}
    seen: set[str] = set()
    for name in requested:
        if not isinstance(name, str) or not name.strip():
            raise ValueError("landing selection entries must be non-empty strings")
        if name in seen:
            raise ValueError(f"duplicate engine name in landing selection: {name!r}")
        if name not in store_names:
            if name in skipped:
                raise ValueError(f"card {name!r} was skipped: {skipped[name]}")
            raise ValueError(f"engine name {name!r} was not judged in the measurement")
        seen.add(name)
    return sorted(store_names[name] for name in seen)


def _merge_membership(
    reports: list[Report], expected_names: Iterable[str]
) -> dict[str, object]:
    selected: dict[str, str] = {}
    skipped: dict[str, str] = {}
    seen: set[str] = set()
    for one in reports:
        chosen, omitted = _manifest_members(one)
        members = chosen.keys() | omitted.keys()
        if shared := seen & members:
            raise ValueError(
                f"manifest cards in more than one report: {sorted(shared)}"
            )
        seen.update(members)
        selected.update(chosen)
        skipped.update(omitted)
    expected = set(expected_names)
    if seen != expected:
        missing, extra = sorted(expected - seen), sorted(seen - expected)
        raise ValueError(
            f"manifest membership differs from expected: "
            f"{len(missing)} missing {missing[:5]}, {len(extra)} unexpected {extra[:5]}"
        )
    return {
        "mode": "manifest",
        "requested": len(seen),
        "selected": len(selected),
        "skipped": dict(sorted(Counter(skipped.values()).items())),
        "selected_names": dict(sorted(selected.items())),
        "skipped_names": dict(sorted(skipped.items())),
    }


def merge(
    reports: list[Report], *, expected_names: Iterable[str] | None = None
) -> Report:
    """Combines reports made on the same start commit and Phase release.

    Crate reports must cover disjoint crates. Manifest reports can share crates, and must
    account for each expected store name once across selected and skipped cards.
    """
    if not reports:
        raise ValueError("no reports to merge")
    for one in reports:
        if not one.completed:
            failure = one.infrastructure_failure or {}
            raise ValueError(
                f"cannot merge incomplete report with infrastructure failure in "
                f"{failure.get('step', 'unknown')}: {failure.get('detail', '')}"
            )
    first = reports[0]
    mode = first.selection.get("mode", "crate")
    if mode not in ("crate", "manifest"):
        raise ValueError(f"unknown report selection mode: {mode!r}")
    for one in reports:
        if one.selection.get("mode", "crate") != mode:
            raise ValueError("cannot mix crate and manifest reports")
        if one.phase_release != first.phase_release:
            raise ValueError(
                f"reports are from different Phase releases: {first.phase_release!r} "
                f"and {one.phase_release!r}"
            )
        if one.start_commit != first.start_commit:
            raise ValueError(
                f"reports started at different commits: {first.start_commit!r} "
                f"and {one.start_commit!r}"
            )
    seen: set[str] = set()
    for one in reports:
        if mode == "crate" and (shared := seen & set(one.crates)):
            raise ValueError(f"crates in more than one report: {sorted(shared)}")
        seen.update(one.crates)
    merged = Report(
        sorted(seen),
        first.phase_release,
        all(r.measure for r in reports),
        first.start_commit,
    )
    if mode == "manifest":
        if expected_names is None:
            raise ValueError(
                "manifest reports require an expected manifest (--manifest FILE)"
            )
        if not first.start_commit.strip() or not first.phase_release.strip():
            raise ValueError(
                "manifest reports require a pinned start commit and Phase release"
            )
        if any(one.measure != first.measure for one in reports):
            raise ValueError("cannot mix measurement and landing manifest reports")
        merged.selection = _merge_membership(reports, expected_names)
        merged.selection["crates"] = merged.crates
        merged.complete = True
    elif expected_names is not None:
        raise ValueError("an expected manifest requires manifest reports")
    for one in reports:
        for name, found in one.failures.items():
            if name in merged.failures:
                raise ValueError(f"card {name!r} is in more than one report")
            merged.failures[name] = found
        merged.debts.update(one.debts)
        merged.outcomes.update(one.outcomes)
    shared_notes = [
        {key: value for key, value in report.notes.items() if key != "build_attempts"}
        for report in reports
    ]
    merged.notes = dict(merge_notes(shared_notes))  # type: ignore[call-overload]
    return merged
