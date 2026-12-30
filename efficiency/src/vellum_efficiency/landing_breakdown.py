"""Measured landing commands and waits from the efficiency store's Ignite records."""

from __future__ import annotations

import sqlite3
from collections import defaultdict
from collections.abc import Callable
from contextlib import closing
from dataclasses import dataclass

from . import ignite, paths
from .ingest import SourceError
from .pushes import covered
from .scope import Scope, parse_time

WAIT_KINDS = {
    "retry-repair": "repairs",
    "interrupted": "interruptions",
    "worker-resume": "worker_resumes",
    "disk-reclaim": "disk_waits",
    "disk-space": "disk_waits",
}
# Ignite records repair intervals with the wait verb, but they measure repair work.
WAIT_TOTAL_KINDS = ("interruptions", "worker_resumes", "disk_waits", "other_waits")
KINDS: tuple[str, ...] = ("checks", "builds", "repairs", *WAIT_TOTAL_KINDS)


@dataclass(frozen=True)
class Record:
    machine: str
    id: int
    ticket: str | None
    owner: str
    at: str
    seconds: float
    phase: str


@dataclass(frozen=True)
class Family:
    kind: str
    family: str
    count: int
    minutes: float
    previous_count: int | None
    previous_minutes: float | None
    growth_minutes: float | None
    ticket: str | None
    phase: str
    ticket_count: int | None
    longest_minutes: float
    recorded_check: str | None


@dataclass(frozen=True)
class Breakdown:
    previous_deliveries: int | None
    adjusted_for_deliveries: bool
    wait_minutes: float
    previous_wait_minutes: float | None
    families: list[Family]


def wait_seconds(records: list[Record]) -> float:
    """Elapsed time covered by waits owned by the same operation, without summing overlaps."""
    by_owner: dict[tuple[str, str | None, str], list[tuple[float, float]]] = (
        defaultdict(list)
    )
    for record in records:
        end = parse_time(record.at).timestamp()
        by_owner[record.machine, record.ticket, record.owner].append(
            (end - record.seconds, end)
        )
    return sum(covered(spans) for spans in by_owner.values())


def check_names(runs: list[tuple[str, Record]]) -> dict[tuple[str, int], str]:
    """One example check from the local hub's result cache, linked by command record ID.

    Results can expire or be replaced. The timing report remains available from the
    efficiency store alone, including on machines without a copy of the hub database.
    """
    hub = ignite.hub_path(paths.cache_root())
    if not runs or not hub.is_file():
        return {}
    found: dict[tuple[str, int], str] = {}
    try:
        with closing(ignite.open_ignite_db(hub)) as db:
            for family, record in runs:
                name = db.execute(
                    """SELECT check_name FROM results
                    WHERE check_name > ? AND check_name < ? AND machine = ? AND record = ?
                    ORDER BY check_name LIMIT 1""",
                    (family + ":", family + ";", record.machine, record.id),
                ).fetchone()
                if name is not None:
                    found[record.machine, record.id] = str(name[0])
    except (sqlite3.Error, SourceError):
        return {}
    return found


def query(
    db: sqlite3.Connection,
    scope: Scope,
    delivered: list[str],
    ticket_of: Callable[[str | None, str | None, str, float, float], str | None],
    cohort: set[str] | None,
) -> Breakdown:
    previous = scope.range.before()
    deliveries = sum(scope.range.holds(at) for at in delivered)
    previous_deliveries = (
        sum(previous.holds(at) for at in delivered) if previous is not None else None
    )
    adjusted = bool(deliveries and previous_deliveries)
    scale = (
        deliveries / previous_deliveries if deliveries and previous_deliveries else 1.0
    )

    current: dict[tuple[str, str], list[Record]] = defaultdict(list)
    baseline: dict[tuple[str, str], list[Record]] = defaultdict(list)
    # Disk samples cover the containing verb, including any waits and work already
    # recorded inside it. A cached check or skipped build did not run a command.
    clause = """class = 'land' AND wall_seconds > 0
      AND verb IN ('land', 'check', 'replay', 'test', 'build', 'wait')"""
    params: list[str] = []
    start = previous.since if previous is not None else scope.range.since
    for column, suffix, value in (
        ("at", " >= ?", start),
        ("at", " < ?", scope.range.until),
        ("host", " = ?", scope.host),
    ):
        if value is not None:
            clause += f" AND {column}{suffix}"
            params.append(value)
    for (
        machine,
        rec_id,
        ticket,
        session,
        tree,
        at,
        seconds,
        queued,
        verb,
        name,
    ) in db.execute(
        f"""SELECT machine, id, ticket, session, tree, at, wall_seconds,
                   queued_seconds, verb, family
            FROM ignite_records WHERE {clause}""",
        params,
    ):
        bead = ticket_of(ticket, session, at, seconds, queued)
        if cohort is not None and bead not in cohort:
            continue
        family = str(name or "unknown")
        phase = str(verb)
        if verb == "wait":
            phase, _, cause = family.partition(":")
            kind = WAIT_KINDS.get(cause, "other_waits")
        elif verb == "build":
            kind = "builds"
        else:
            kind = "checks"
        owner = session or tree or ticket or f"record-{rec_id}"
        row = Record(machine, rec_id, ticket or bead, owner, at, seconds, phase)
        bucket = current if scope.range.holds(at) else baseline
        bucket[kind, family].append(row)

    slowest = {
        key: max(records, key=lambda r: (r.seconds, r.at, r.machine, r.id))
        for key, records in current.items()
    }
    names = check_names(
        [
            (family, record)
            for (kind, family), record in slowest.items()
            if kind == "checks"
        ]
    )
    ranked: list[tuple[float, Family]] = []
    waits: list[Record] = []
    previous_waits: list[Record] = []
    for (kind, family), records in current.items():
        old = baseline.get((kind, family), [])
        command = kind in ("checks", "builds")
        seconds = sum(r.seconds for r in records) if command else wait_seconds(records)
        old_seconds = sum(r.seconds for r in old) if command else wait_seconds(old)
        growth = seconds - old_seconds * scale
        longest = slowest[kind, family]
        ranked.append(
            (
                growth,
                Family(
                    kind,
                    family,
                    len(records),
                    round(seconds / 60, 2),
                    len(old) if previous is not None else None,
                    round(old_seconds / 60, 2) if previous is not None else None,
                    round(growth / 60, 2) if previous is not None else None,
                    longest.ticket,
                    longest.phase,
                    (
                        sum(r.ticket == longest.ticket for r in records)
                        if longest.ticket is not None
                        else None
                    ),
                    round(longest.seconds / 60, 2),
                    names.get((longest.machine, longest.id)),
                ),
            )
        )
        if kind in WAIT_TOTAL_KINDS:
            waits.extend(records)
    for (kind, _), records in baseline.items():
        if kind in WAIT_TOTAL_KINDS:
            previous_waits.extend(records)
    ranked.sort(key=lambda row: (KINDS.index(row[1].kind), -row[0], row[1].family))
    return Breakdown(
        previous_deliveries,
        adjusted,
        round(wait_seconds(waits) / 60, 2),
        round(wait_seconds(previous_waits) / 60, 2) if previous is not None else None,
        [row for _, row in ranked],
    )
