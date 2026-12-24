"""`just efficiency fleet [<metric>]`, the fleet metrics (docs/efficiency-dashboard.md, "The fleet
metrics"): the fleet's headline efficiency metrics for CPU and tokens, each as a daily series
of trailing 7-day values. Ignite's dashboard draws them on its Efficiency page.

Each day's value covers the 7 days that end at that day's start (UTC), so a point is as steady
as the weekly figures of `just efficiency cpu` and `just efficiency tokens` while the line
still moves every day. The two price indexes chain one trailing week to the next, from 100 at
the first full week. The metrics need no estimate of how much work a ticket was:

- `cpu-price`: the CPU price index of `cpu_index`, the unit cost of a fixed basket of build
  and check operations.
- `cpu-per-landing`: all fleet CPU per delivered landing, in trillions of instructions.
- `token-price`: the token price index of `token_index`, dollars per request at a fixed mix
  of models.
- `dollars-per-landing`: all model dollars per delivered landing.
- `repairs-per-100`: regression repairs landed per 100 delivered landings, the guard against
  work made cheaper by being made worse.
- `land-minutes`: the mean minutes an `ignite land` that landed its ticket took.

Reads what `fleet_cpu` and `token_index` read. Writes nothing.
"""

from __future__ import annotations

import sqlite3
from collections import defaultdict
from dataclasses import asdict, dataclass
from datetime import timedelta
from typing import TypeVar

from . import cpu_index, token_index
from .facts import Facts
from .fleet_cpu import (
    RecordCpu,
    TicketWork,
    format_iso,
    instruction_rates,
    load_records,
    load_tickets,
    parse_epoch,
    parse_utc,
)
from .render import Result, describe
from .scope import Scope

WINDOW_DAYS = 7
# To time a land command, its rows belong together until this long passes with none running.
# `cpu_index.LAND_IDLE_SECONDS` (300) suits counting commands, but it drops the earlier passes
# of a landing that waited longer than that. Against the daemon's handles of 136 landings on
# jarvis from 2026-12-22 to 2026-12-24, whose mean was 27.0 minutes, 300 seconds gives 21.2 and
# this gives 25.7.
LAND_SPAN_IDLE_SECONDS = 1800.0
K = TypeVar("K")


@dataclass(frozen=True)
class Spec:
    name: str
    title: str
    unit: str
    digits: int
    # The weekly move below which a change is noise, in percent, from the backtests in the
    # doc; None where none was measured.
    noise_percent: float | None
    # A line drawn across the chart, such as the index's base of 100.
    reference: float | None
    about: str


SPECS: tuple[Spec, ...] = (
    Spec(
        "cpu-price",
        "CPU price index",
        "",
        1,
        10.0,
        100.0,
        "What a fixed basket of build and check operations costs in CPU, against 100 at "
        "the first full week. A different mix of tickets moves the counts, not the index; "
        "slower or colder builds raise it.",
    ),
    Spec(
        "cpu-per-landing",
        "CPU per landing",
        "T instr",
        1,
        None,
        None,
        "All fleet CPU in trillions of instructions retired, per delivered landing. It is "
        "the CPU price index times the volume of operations per landing.",
    ),
    Spec(
        "token-price",
        "Token price index",
        "",
        1,
        5.0,
        100.0,
        "Mean dollars per model request at a fixed mix of models, against 100 at the first "
        "full week. Moving work between models does not move it; longer contexts and fewer "
        "cache hits raise it.",
    ),
    Spec(
        "dollars-per-landing",
        "Dollars per landing",
        "$",
        2,
        None,
        None,
        "All model dollars, at API prices, per delivered landing, operator sessions "
        "included. It is the token price index times the volume of requests per landing.",
    ),
    Spec(
        "repairs-per-100",
        "Repairs per 100 landings",
        "",
        1,
        None,
        None,
        "Regression repairs landed per 100 delivered landings. Cheaper work that breaks "
        "more shows here.",
    ),
    Spec(
        "land-minutes",
        "Land duration",
        "min",
        1,
        None,
        None,
        "Mean minutes from the first build or check of the ignite land command that landed a "
        "ticket to the landing, waits for cores and for the staging lease included. Landings "
        "with no recorded build or check, mostly quick ones through the express lane, are not "
        "counted, and neither are attempts that did not land.",
    ),
)
BY_NAME: dict[str, Spec] = {s.name: s for s in SPECS}


@dataclass
class Point:
    at: str
    value: float


@dataclass
class Metric:
    name: str
    title: str
    unit: str
    digits: int
    about: str
    noise_percent: float | None
    reference: float | None
    latest: float | None
    week_before: float | None
    change_percent: float | None
    points: list[Point]


@dataclass
class Fleet:
    metric: str | None
    metrics: list[Metric]


def day_of(moment: str) -> str:
    return moment[:10]


def merged(days: list[dict[K, tuple[int, float]]]) -> dict[K, tuple[int, float]]:
    """The baskets of several days as one."""
    found: dict[K, tuple[int, float]] = {}
    for basket in days:
        for key, (n, total) in basket.items():
            had = found.get(key, (0, 0.0))
            found[key] = (had[0] + n, had[1] + total)
    return found


def load_spans(db: sqlite3.Connection, scope: Scope) -> list[RecordCpu]:
    """When each record of a session ran, for timing land commands. Unlike `load_records` it
    keeps the rows that used no CPU, such as cached checks and waits, because a land command
    spends time on them too."""
    clause, params = "session IS NOT NULL", []
    if scope.host is not None:
        clause, params = clause + " AND host = ?", [scope.host]
    return [
        RecordCpu(
            str(at),
            "",
            0.0,
            False,
            machine=str(machine),
            session=str(session),
            verb=str(verb),
            started=parse_epoch(str(at)) - float(wall) - float(queued),
            klass=str(klass),
            ticket=str(ticket or ""),
        )
        for at, machine, session, verb, wall, queued, klass, ticket in db.execute(
            f"""SELECT at, machine, session, verb, wall_seconds, queued_seconds, class, ticket
            FROM ignite_records WHERE {clause}""",
            params,
        )
    ]


def land_minutes(
    records: list[RecordCpu], tickets: list[TicketWork]
) -> dict[str, list[float]]:
    """By day, the minutes of each land command that landed its ticket. A ticket whose last
    command ended over `LAND_SPAN_IDLE_SECONDS` before it landed was landed by a later command
    that wrote no records, so it has no known duration and is left out."""
    commands: dict[str, list[cpu_index.LandCommand]] = defaultdict(list)
    for command in cpu_index.land_commands(records, LAND_SPAN_IDLE_SECONDS):
        for ticket in command.tickets:
            commands[ticket].append(command)
    found: dict[str, list[float]] = defaultdict(list)
    for t in tickets:
        landed = parse_epoch(t.landed_at)
        # A record names its ticket by the store's ID, or by the hub's when ingest could not
        # resolve it.
        started = [c for i in {t.bead, t.id} for c in commands.get(i, ())]
        started = [c for c in started if c.started <= landed]
        if not started:
            continue
        last = max(started, key=lambda c: c.started)
        if landed - last.ended <= LAND_SPAN_IDLE_SECONDS:
            found[day_of(t.landed_at)].append((landed - last.started) / 60)
    return found


def series(
    db: sqlite3.Connection, facts: Facts, scope: Scope
) -> dict[str, list[Point]]:
    """Each metric's trailing 7-day value for every day whose window the records cover."""
    rates, fleet_rate = instruction_rates(db)
    records = load_records(db, facts, scope, rates, fleet_rate)
    requests = token_index.load_requests(db, scope)
    tickets = load_tickets(db, facts, scope)
    if not records or not requests:
        return {s.name: [] for s in SPECS}
    cpu_days: dict[str, list[cpu_index.Record]] = defaultdict(list)
    for rec in records:
        cpu_days[day_of(rec.at)].append(rec)
    token_days: dict[str, list[token_index.Request]] = defaultdict(list)
    for req in requests:
        token_days[day_of(req.time)].append(req)
    landed: dict[str, int] = defaultdict(int)
    for t in tickets:
        if t.delivered:
            landed[day_of(t.landed_at)] += 1
    repaired: dict[str, int] = defaultdict(int)
    for (moment,) in db.execute(
        "SELECT landed_at FROM ignite_tickets WHERE repair = 1 AND landed_at IS NOT NULL"
    ):
        repaired[day_of(str(moment))] += 1
    lands = land_minutes(load_spans(db, scope), tickets)
    cpu_basket = {d: cpu_index.basket(rs) for d, rs in cpu_days.items()}
    token_basket = {d: token_index.basket(rs) for d, rs in token_days.items()}

    # The first window starts on the first whole day both records and requests cover.
    first = max(parse_utc(records[0].at), parse_utc(requests[0].time))
    start = first.replace(hour=0, minute=0, second=0, microsecond=0) + timedelta(days=1)
    last = min(parse_utc(records[-1].at), parse_utc(requests[-1].time))
    end = last.replace(hour=0, minute=0, second=0, microsecond=0)
    found: dict[str, list[Point]] = {s.name: [] for s in SPECS}
    cpu_index_value = token_index_value = 100.0
    before_cpu: cpu_index.Basket | None = None
    before_tokens: token_index.Basket | None = None
    day = start + timedelta(days=WINDOW_DAYS)
    while day <= end:
        names = [
            (day - timedelta(days=n)).strftime("%Y-%m-%d")
            for n in range(1, WINDOW_DAYS + 1)
        ]
        cpu_week = merged([cpu_basket.get(n, {}) for n in names])
        token_week = merged([token_basket.get(n, {}) for n in names])
        if before_cpu is not None:
            step = cpu_index.fisher(before_cpu, cpu_week, None)
            if step is not None:
                cpu_index_value *= step[0]
        if before_tokens is not None:
            token_step = token_index.fisher(before_tokens, token_week)
            if token_step is not None:
                token_index_value *= token_step[0]
        before_cpu, before_tokens = cpu_week, token_week
        at = format_iso(day)
        landings = sum(landed[n] for n in names)
        cpu = sum(total for _, total in cpu_week.values())
        dollars = sum(total for _, total in token_week.values())
        found["cpu-price"].append(Point(at, round(cpu_index_value, 1)))
        found["token-price"].append(Point(at, round(token_index_value, 1)))
        if landings:
            found["cpu-per-landing"].append(Point(at, round(cpu / landings, 1)))
            found["dollars-per-landing"].append(Point(at, round(dollars / landings, 2)))
            found["repairs-per-100"].append(
                Point(at, round(100 * sum(repaired[n] for n in names) / landings, 1))
            )
        took = [minutes for n in names for minutes in lands.get(n, ())]
        if took:
            found["land-minutes"].append(Point(at, round(sum(took) / len(took), 1)))
        day += timedelta(days=1)
    return found


def metric(spec: Spec, points: list[Point]) -> Metric:
    latest = points[-1].value if points else None
    week_before = points[-1 - WINDOW_DAYS].value if len(points) > WINDOW_DAYS else None
    change = (
        round(100 * (latest - week_before) / week_before, 1)
        if latest is not None and week_before
        else None
    )
    return Metric(
        spec.name,
        spec.title,
        spec.unit,
        spec.digits,
        spec.about,
        spec.noise_percent,
        spec.reference,
        latest,
        week_before,
        change,
        points,
    )


def query(
    db: sqlite3.Connection, facts: Facts, scope: Scope, name: str | None
) -> Result:
    """The headline metrics, or one of them with its whole trend."""
    if name is not None and name not in BY_NAME:
        raise KeyError(f"no fleet metric {name}; one of {', '.join(BY_NAME)}")
    found = series(db, facts, scope)
    chosen = [BY_NAME[name]] if name is not None else list(SPECS)
    data = Fleet(name, [metric(s, found[s.name]) for s in chosen])
    lines = ["fleet  trailing 7 days, by day"]
    for m in data.metrics:
        shown = "-" if m.latest is None else f"{m.latest:.{m.digits}f}"
        change = (
            ""
            if m.change_percent is None
            else f"  {m.change_percent:+.1f}% on the week"
        )
        if m.unit == "$" and m.latest is not None:
            shown = "$" + shown
        unit = "" if m.unit == "$" else m.unit
        lines.append(f"{m.title:<26} {shown} {unit}".rstrip() + change)
    if name is not None:
        lines += ["", *(f"{p.at[:10]}  {p.value}" for p in data.metrics[0].points)]
    return Result(
        "fleet",
        asdict(data),
        lines,
        ["efficiency cpu", "efficiency tokens"],
        describe("fleet_metrics"),
    )
