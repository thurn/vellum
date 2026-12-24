"""`card phase-coverage`: how far the Phase translator gets on every card in the store.

Every card record is classified with `set_plan.classify` and a `draft.Drafter` that has no
renderer, so the report measures what the translator alone can draft. It prints the tier
counts, the cards with a complete draft, the Phase status counts, and the most common
blockers, and writes `$VELLUM_CACHE/phase/coverage-report.json`. A card's blockers come
from its own draft, one for each unresolved clause: the clause's node kind, or its reason.
`set_plan`'s vocabulary groups are not used, because they drop a blocker that some written
card also has. `--compare <report>` shows the change since an earlier report,
`--cards <kind>` lists the cards that one blocker alone stops, and `--crate <name>` limits
the run to one card crate.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tempfile
from collections import Counter
from collections.abc import Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from . import (
    card,
    card_store,
    draft,
    paths,
    phase_data,
    render_diff,
    set_groups,
    set_plan,
)

Json = card_store.Json
TOP = 60
MOVERS = 10
# How a report's blockers were counted. A report without it counted them another way.
BLOCKERS_FROM = "draft"
# Reasons group only without the numbers that name one card's thing.
LONG_NUMBER: re.Pattern[str] = re.compile(r"\d{7,}")


def report_path() -> Path:
    return paths.cache_root() / "phase" / "coverage-report.json"


def no_render(names: list[str]) -> str:
    """The coverage run drafts from Phase alone, so no card is ever rendered."""
    return "no render"


class CoverageDrafter(draft.Drafter):
    """A drafter that keeps each draft, so that the blockers are read from the draft that
    `set_plan.classify` made."""

    def __init__(self, sources: card.Sources) -> None:
        super().__init__(sources, no_render, audit=False)
        self.drafts: dict[tuple[str, bool], draft.Draft] = {}

    def draft(self, record: Json, *, phase_gap: bool = False) -> draft.Draft:
        key = (str(record["name"]), phase_gap)
        if key not in self.drafts:
            self.drafts[key] = super().draft(record, phase_gap=phase_gap)
        return self.drafts[key]


def draft_blockers(proposal: draft.Draft) -> list[str]:
    """What blocks an incomplete draft."""
    kinds = {
        LONG_NUMBER.sub("#", clause.node_kind or clause.reason)
        for clause in proposal.unresolved
    }
    return sorted(kinds or {proposal.source_note or "no draft"})


def phase_cannot_supply(record: Json, data: dict[str, Json], gaps: set[str]) -> bool:
    """Whether Phase reports a gap for the card or has no entry for it, or for a face of
    a card whose faces are drafted one by one."""
    names = [str(record["name"])]
    if record.get("layout") in draft.FACE_LAYOUTS:
        names = [face.name for face in render_diff.oracle_faces(record)]
    return str(record["name"]).casefold() in gaps or any(
        name.lower() not in data for name in names
    )


def flagged(value: object) -> bool:
    """Whether a Phase entry carries an `Unimplemented` or `Unknown` node anywhere."""
    if isinstance(value, str):
        return value in ("Unimplemented", "Unknown")
    if isinstance(value, dict):
        return any(
            key in ("Unimplemented", "Unknown") or flagged(item)
            for key, item in value.items()
        )
    if isinstance(value, list):
        return any(flagged(item) for item in value)
    return False


def phase_status(
    name: str, data: dict[str, Json] | str, gaps: set[str] | str
) -> list[str]:
    """The Phase counts a card falls under: none or several of the statuses below."""
    found: list[str] = []
    if isinstance(data, str) or (entry := data.get(name.lower())) is None:
        found.append("no_phase_entry")
    else:
        if flagged(entry):
            found.append("unimplemented_or_unknown")
        if entry.get("parse_warnings"):
            found.append("parse_warnings")
    if not isinstance(gaps, str) and name.casefold() in gaps:
        found.append("phase_gap")
    return found


@dataclass
class Report:
    release: str = ""
    counts: dict[str, int] = field(default_factory=dict)
    cards: dict[str, Json] = field(default_factory=dict)

    def packet(self) -> Json:
        return {
            "phase_release": self.release,
            "blockers_from": BLOCKERS_FROM,
            "counts": self.counts,
            "cards": self.cards,
        }


def release_of(pin: Path = phase_data.PIN) -> str:
    try:
        return str(json.loads(pin.read_text())["card_data_hash"])
    except (OSError, ValueError, KeyError):
        return ""


def crate_records(records: Iterable[Json], crate: str | None) -> list[Json]:
    if crate is None:
        return list(records)
    sets = {
        code
        for group in set_groups.load()
        if group.crate == crate
        for code in group.sets
    }
    return [record for record in records if record.get("first_set") in sets]


def all_records(store: Path) -> list[Json]:
    with card_store.Store(store) as opened:
        return [
            record
            for kind, record in opened
            if kind == "card" and "first_set" in record
        ]


def measure(
    records: list[Json],
    sources: card.Sources,
    drafter: draft.Drafter | None = None,
) -> Report:
    drafter = drafter or CoverageDrafter(sources)
    gaps = phase_data.read_gaps()
    data = drafter.phase
    gap_names = set() if isinstance(gaps, str) else gaps
    entries = {} if isinstance(data, str) else data
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    plan = set_plan.classify(records, drafter, escalations, set(), gap_names)
    tier_of: dict[str, str] = {name: "implemented" for name in plan.implemented}
    for tier, names in plan.tiers.items():
        tier_of.update({name: tier for name in names})
    report = Report(release=release_of())
    status: Counter[str] = Counter()
    for record in records:
        name = str(record["name"])
        tier = tier_of[name]
        row: Json = {"tier": tier, "blockers": []}
        if tier != "implemented":
            gap = name.casefold() in gap_names
            proposal = drafter.draft(record, phase_gap=gap)
            if not proposal.complete:
                row["blockers"] = draft_blockers(proposal)
                if phase_cannot_supply(record, entries, gap_names):
                    row["phase_cannot_supply"] = True
        report.cards[name] = row
        status.update(phase_status(name, data, gaps))
    report.counts = {
        "cards": len(records),
        **{
            f"tier:{tier}": len(names)
            for tier, names in {"implemented": plan.implemented, **plan.tiers}.items()
        },
        "complete_drafts": len(plan.tiers["drafted"]),
        "incomplete_drafts": sum(
            bool(row["blockers"]) for row in report.cards.values()
        ),
        "phase_cannot_supply": sum(
            "phase_cannot_supply" in row for row in report.cards.values()
        ),
        **{
            f"phase:{key}": status[key]
            for key in (
                "no_phase_entry",
                "phase_gap",
                "unimplemented_or_unknown",
                "parse_warnings",
            )
        },
    }
    return report


def blocker_table(cards: dict[str, Json]) -> list[tuple[str, int, int]]:
    """Each blocker with the cards it blocks and the cards it alone blocks, most first. A
    card that Phase cannot supply is never counted as alone: no reader would draft it.
    """
    blocked: Counter[str] = Counter()
    alone: Counter[str] = Counter()
    for row in cards.values():
        kinds = cast(list[str], row["blockers"])
        blocked.update(kinds)
        if len(kinds) == 1 and not row.get("phase_cannot_supply"):
            alone[kinds[0]] += 1
    return sorted(
        ((kind, count, alone[kind]) for kind, count in blocked.items()),
        key=lambda row: (-row[1], row[0]),
    )


def stopped_alone(cards: dict[str, Json], kind: str) -> list[str]:
    """The cards that the blocker `kind` alone stops."""
    return sorted(
        name
        for name, row in cards.items()
        if row["blockers"] == [kind] and not row.get("phase_cannot_supply")
    )


def render(report: Report) -> Iterable[str]:
    counts = report.counts
    yield f"Phase release {report.release or 'unknown'} · {counts['cards']} cards"
    yield "\nTier                 Cards"
    for key, value in counts.items():
        if key.startswith("tier:"):
            yield f"{key[5:]:20}{value:6}"
    yield f"\n{'Complete drafts':20}{counts['complete_drafts']:6}"
    yield f"{'Incomplete drafts':20}{counts['incomplete_drafts']:6}"
    yield f"{'  Phase cannot supply':20}{counts['phase_cannot_supply']:6}"
    yield "\nPhase status         Cards"
    for key, value in counts.items():
        if key.startswith("phase:"):
            yield f"{key[6:]:25}{value:6}"
    yield f"\nTop {TOP} blockers\n{'Blocked':>8}{'Alone':>8}  Node kind or reason"
    for kind, count, alone in blocker_table(report.cards)[:TOP]:
        yield f"{count:8}{alone:8}  {kind}"


def compare(report: Report, earlier: Json) -> Iterable[str]:
    before = cast(dict[str, int], earlier.get("counts", {}))
    yield f"\nChange since Phase release {earlier.get('phase_release') or 'unknown'}"
    for key, value in report.counts.items():
        old = before.get(key, 0)
        yield f"{key:28}{old:7} -> {value:7}  ({value - old:+d})"
    if earlier.get("blockers_from") != BLOCKERS_FROM:
        yield (
            "\nThe counts of blockers are not comparable with this report, which counted "
            "them from the set plan's vocabulary groups."
        )
        return
    old_table = {
        kind: count
        for kind, count, _ in blocker_table(
            cast(dict[str, Json], earlier.get("cards", {}))
        )
    }
    new_table = {kind: count for kind, count, _ in blocker_table(report.cards)}
    change = {
        kind: new_table.get(kind, 0) - old_table.get(kind, 0)
        for kind in old_table.keys() | new_table.keys()
    }
    grew = sorted(
        (kv for kv in change.items() if kv[1] > 0), key=lambda kv: (-kv[1], kv[0])
    )
    shrank = sorted(
        (kv for kv in change.items() if kv[1] < 0), key=lambda kv: (kv[1], kv[0])
    )
    yield "\nBlockers that grew most"
    yield from (f"{delta:+7}  {kind}" for kind, delta in grew[:MOVERS]) or ["   none"]
    yield "\nBlockers that shrank most"
    yield from (f"{delta:+7}  {kind}" for kind, delta in shrank[:MOVERS]) or ["   none"]


def write(report: Report, destination: Path) -> None:
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=destination.parent, delete=False
    ) as output:
        temporary = Path(output.name)
        try:
            json.dump(report.packet(), output, ensure_ascii=False, indent=1)
            output.write("\n")
            output.close()
            temporary.replace(destination)
        finally:
            temporary.unlink(missing_ok=True)


def run(
    args: argparse.Namespace,
    sources: card.Sources = card.Sources(),
    destination: Path | None = None,
) -> int:
    earlier: Json | None = None
    if args.compare:
        try:
            earlier = cast(
                Json, json.loads(Path(args.compare).read_text(encoding="utf-8"))
            )
        except (OSError, ValueError) as error:
            print(f"Cannot read {args.compare}: {error}", file=sys.stderr)
            return 1
    drafter = CoverageDrafter(sources)
    if isinstance(drafter.phase, str):
        print(drafter.phase, file=sys.stderr)
        return 1
    records = crate_records(all_records(sources.store), args.crate)
    if not records:
        print(f"No cards for crate {args.crate!r}", file=sys.stderr)
        return 1
    report = measure(records, sources, drafter)
    if args.cards:
        names = stopped_alone(report.cards, args.cards)
        print(f"{len(names)} cards that {args.cards} alone stops")
        for name in names:
            print(name)
    else:
        for line in render(report):
            print(line)
    if earlier is not None:
        for line in compare(report, earlier):
            print(line)
    destination = destination or report_path()
    write(report, destination)
    print(f"\nWrote {destination}")
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = sub.add_parser(
        "phase-coverage",
        help="count the cards the Phase translator drafts, and what blocks the rest",
    )
    parser.add_argument(
        "--compare", metavar="REPORT", help="an earlier report to compare with"
    )
    parser.add_argument(
        "--crate", help="only the cards first printed in this card crate"
    )
    parser.add_argument(
        "--cards", metavar="KIND", help="list the cards that this blocker alone stops"
    )
    parser.set_defaults(func=run)
