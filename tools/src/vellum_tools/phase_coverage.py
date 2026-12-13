"""`card phase-coverage`: how far the Phase translator gets on every card in the store.

Every card record is classified with `set_plan.classify` and a `draft.Drafter` that has no
renderer, so the report measures what the translator alone can draft. It prints the tier
counts, the cards with a complete draft, the Phase status counts, and the most common
blockers, and writes `$VELLUM_CACHE/phase/coverage-report.json`. `--compare <report>` shows
the change since an earlier report, and `--crate <name>` limits the run to one card crate.
"""

from __future__ import annotations

import argparse
import json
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
    set_groups,
    set_plan,
)

Json = card_store.Json
TOP = 40
MOVERS = 10


def report_path() -> Path:
    return paths.cache_root() / "phase" / "coverage-report.json"


def no_render(names: list[str]) -> str:
    """The coverage run drafts from Phase alone, so no card is ever rendered."""
    return "no render"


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
    drafter = drafter or draft.Drafter(sources, no_render)
    gaps = phase_data.read_gaps()
    data = drafter.phase
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    plan = set_plan.classify(
        records, drafter, escalations, set(), set() if isinstance(gaps, str) else gaps
    )
    tier_of: dict[str, str] = {name: "implemented" for name in plan.implemented}
    for tier, names in plan.tiers.items():
        tier_of.update({name: tier for name in names})
    blockers: dict[str, list[str]] = {}
    for group, cards in plan.vocabulary.items():
        if group.kind == "phase":
            for name in cards:
                blockers.setdefault(name, []).append(group.label)
    report = Report(release=release_of())
    status: Counter[str] = Counter()
    for record in records:
        name = str(record["name"])
        tier = tier_of[name]
        report.cards[name] = {"tier": tier, "blockers": sorted(blockers.get(name, []))}
        status.update(phase_status(name, data, gaps))
    report.counts = {
        "cards": len(records),
        **{
            f"tier:{tier}": len(names)
            for tier, names in {"implemented": plan.implemented, **plan.tiers}.items()
        },
        "complete_drafts": len(plan.tiers["drafted"]),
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
    """Each node kind with the cards it blocks and the cards it alone blocks, most first."""
    blocked: Counter[str] = Counter()
    alone: Counter[str] = Counter()
    for row in cards.values():
        kinds = cast(list[str], row["blockers"])
        blocked.update(kinds)
        if len(kinds) == 1:
            alone[kinds[0]] += 1
    return sorted(
        ((kind, count, alone[kind]) for kind, count in blocked.items()),
        key=lambda row: (-row[1], row[0]),
    )


def render(report: Report) -> Iterable[str]:
    counts = report.counts
    yield f"Phase release {report.release or 'unknown'} · {counts['cards']} cards"
    yield "\nTier                 Cards"
    for key, value in counts.items():
        if key.startswith("tier:"):
            yield f"{key[5:]:20}{value:6}"
    yield f"\n{'Complete drafts':20}{counts['complete_drafts']:6}"
    yield "\nPhase status         Cards"
    for key, value in counts.items():
        if key.startswith("phase:"):
            yield f"{key[6:]:25}{value:6}"
    yield f"\nTop {TOP} blockers by node kind\n{'Blocked':>8}{'Alone':>8}  Node kind"
    for kind, count, alone in blocker_table(report.cards)[:TOP]:
        yield f"{count:8}{alone:8}  {kind}"


def compare(report: Report, earlier: Json) -> Iterable[str]:
    before = cast(dict[str, int], earlier.get("counts", {}))
    yield f"\nChange since Phase release {earlier.get('phase_release') or 'unknown'}"
    for key, value in report.counts.items():
        old = before.get(key, 0)
        yield f"{key:28}{old:7} -> {value:7}  ({value - old:+d})"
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
    drafter = draft.Drafter(sources, no_render)
    if isinstance(drafter.phase, str):
        print(drafter.phase, file=sys.stderr)
        return 1
    records = crate_records(all_records(sources.store), args.crate)
    if not records:
        print(f"No cards for crate {args.crate!r}", file=sys.stderr)
        return 1
    report = measure(records, sources, drafter)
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
    parser.set_defaults(func=run)
