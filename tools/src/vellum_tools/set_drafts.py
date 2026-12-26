"""Sorts a set's complete Phase drafts by what `just card ingest --measure` found about them, for
`just set plan --measured`.

A complete draft says only that every clause was translated. Most drafts then fail a step of
the landing rule, so a plan that counts them all as done leaves cards unwritten. A measuring run
takes every draft through every step and keeps no file, and its report puts each in a group:

- `passes`: the run found nothing, so `just card ingest` can land it with no one writing it.
- `provisional`: everything the run found is something that a card may owe (`debt`), so ingest
  can land it too, with those debts on its `// Provisional` line.
- `rework`: it is wrong, or nothing shows that it is right. Someone corrects the draft by hand.
- `unmeasured`: no report judged it.
"""

from __future__ import annotations

from collections.abc import Iterable, Mapping
from dataclasses import asdict, dataclass, field
from pathlib import Path

from . import provisional
from .card_ingest import report as ingest_report


@dataclass
class Drafts:
    passes: list[str] = field(default_factory=list)
    # The debts of each card.
    provisional: dict[str, list[str]] = field(default_factory=dict)
    # The buckets of each card's failures that no debt covers.
    rework: dict[str, list[str]] = field(default_factory=dict)
    unmeasured: list[str] = field(default_factory=list)

    def packet(self) -> dict[str, object]:
        return asdict(self)

    def lines(self) -> list[str]:
        groups = asdict(self)
        return [f"  {name:12}{len(cards):5}" for name, cards in groups.items()]


# The interface rules (`kit_probe`'s `Rule`) whose faults are about how a recording looks or moves.
# A card may land with one, because the fault is nearly always in shared layout or animation code,
# which a card file cannot fix, and the player can still see the cards and answer. A rule that is not
# here, such as `reachable`, `on-screen` or `blank-card`, or one added later, fails the card.
LOOKS: frozenset[str] = frozenset(
    {
        "clips",
        "crowded",
        "duplicate",
        "heading-sizes",
        "layer-drawn",
        "lines-hold",
        "no-jumps",
        "overlap",
        "phone-sizes",
        "relations-hold",
        "rest-placement",
        "row-overlap",
        "shaded",
        "step-shown",
        "step-time",
        "text-fits",
        "text-overlap",
        "whole-labels",
    }
)


def debt(bucket: str) -> str | None:
    """What a card in this bucket of an ingest report owes when it lands, or None when the bucket
    keeps the card out. This is the landing rule's one list of what is a debt: `just card ingest`,
    `just card recall`, `just set plan --measured` and `just set check` all ask it."""
    if bucket in ingest_report.INCOMPLETE_BUCKETS:
        return None
    step, _, what = bucket.partition(":")
    if step == "unmutated":
        return provisional.PROOF
    if step == "generated" and what not in ("crashed", "unplayable"):
        return provisional.PROOF
    # `no scenarios` is from reports older than the outcome `unconfirmed`, which it now is.
    if (
        step == "oracle"
        and what not in ("crashed", "no scenarios")
        and not what.endswith(":failed")
    ):
        return provisional.ORACLE_GAP
    if step == "layout" and what in LOOKS:
        return provisional.UI
    return None


def load(path: Path, release: str) -> dict[str, list[str]]:
    """The buckets of what a measuring report found about each card, failures and debts alike, by
    the engine's name for the card. A report older than the outcome `unconfirmed` holds debts
    among the failures, and gives such a card that bucket when no oracle confirmed it.
    Raises ValueError for a report that does not hold a full verdict on today's drafts.
    """
    try:
        found = ingest_report.load(path)
    except (OSError, KeyError, TypeError, AttributeError) as error:
        raise ValueError(f"cannot read the ingest report {path}: {error}") from error
    if not found.measure:
        raise ValueError(
            f"{path} is not from a --measure run, which alone tries every step on every card"
        )
    if (
        not found.completed
        or found.complete is False
        or found.has_incomplete_checks()
        or "pending" in found.counts()
    ):
        raise ValueError(f"{path} is from a run that did not finish")
    if found.phase_release != release:
        raise ValueError(
            f"{path} measured Phase release {found.phase_release}, and the pin is {release}"
        )
    out: dict[str, list[str]] = {}
    for name, failures in found.failures.items():
        buckets = {str(each["bucket"]) for each in failures + found.debts_of(name)}
        # `old_rule` says whether a scenario passed in one oracle and none failed.
        if not any(bucket.endswith(":failed") for bucket in buckets) and any(
            debt(str(each["bucket"])) == provisional.ORACLE_GAP
            and each.get("old_rule") is False
            for each in failures
        ):
            buckets.add(ingest_report.UNCONFIRMED)
        out[name] = sorted(buckets)
    return out


def sort(
    drafted: Iterable[str],
    engine_names: Mapping[str, str],
    reports: Iterable[Mapping[str, list[str]]],
) -> Drafts:
    """Groups the drafted cards, named as in the store. A report names a double-faced card by its
    front face, as `engine_names` does. A later report replaces an earlier one's verdict.
    """
    verdicts: dict[str, list[str]] = {}
    for each in reports:
        verdicts.update(each)
    result = Drafts()
    for name in drafted:
        buckets = verdicts.get(engine_names[name])
        if buckets is None:
            result.unmeasured.append(name)
        elif not buckets:
            result.passes.append(name)
        elif wrong := [bucket for bucket in buckets if debt(bucket) is None]:
            result.rework[name] = wrong
        else:
            owed = {debt(bucket) for bucket in buckets}
            result.provisional[name] = [w for w in provisional.ORDER if w in owed]
    return result
