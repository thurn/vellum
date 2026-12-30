"""Results and their text rendering. A query returns a `Result`: plain data for `--json`,
the lines the command prints, the queries that drill into it, and a description of each
field. The lines only format numbers the data holds, so
the text and the JSON cannot disagree."""

from __future__ import annotations

import re
import shlex
from collections.abc import Sequence
from dataclasses import dataclass, field
from datetime import timezone, tzinfo
from typing import TYPE_CHECKING
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from .scope import parse_time

if TYPE_CHECKING:
    from .landing_breakdown import Breakdown, Gap


@dataclass
class Result:
    query: str
    data: dict[str, object]
    lines: list[str] = field(default_factory=list)
    more: list[str] = field(default_factory=list)
    fields: dict[str, str] = field(default_factory=dict)

    def json(self) -> dict[str, object]:
        found: dict[str, object] = {"query": self.query, **self.data, "more": self.more}
        if self.fields:
            found["fields"] = self.fields
        return found


# What each field of a query's result means, by name.
FIELDS: dict[str, str] = {
    "since": "the start of the range, in UTC; null for no start. A window counts when it "
    "starts in the range, a request or tool call when it happened in it, and a ticket when "
    "it closed in it",
    "beads_closed": "tickets, not epics, closed in the range",
    "per_day": "tickets closed per day of the range",
    "no_data": "closed tickets with no session window in the store, such as tickets that ran "
    "on another host",
    "agent_minutes": "wall-clock minutes a session worked: running tools, generating, "
    "queued for cores or waiting on background work. Per ticket: the median over closed "
    "tickets, with the 90th percentile and the median over the range before",
    "core_minutes": "CPU minutes used in the ticket's worktree while the ticket was open, from "
    "the CPU sampler; null where the sampler was not running. Per ticket: the median over "
    "closed tickets the sampler measured, with the 90th percentile and the median before",
    "dollars": "tokens times each model's published API price. Per ticket: the median over "
    "closed tickets, with the 90th percentile and the median over the range before",
    "rework": "dollars of later fixes the ticket's commits caused: a share of a Steward "
    "ticket's cost for a slow-CI failure in a range with its commits, and a share of a later "
    "ticket's cost for `fix` commits to card files it added. Part of the fixing ticket's direct "
    "dollars, so never added to a total. Per ticket: the median over closed tickets",
    "rework_percent": "rework as a percent of the ticket's direct dollars",
    "rework_from": "the tickets whose direct dollars the rework is part of, and by which rule",
    "subagent_requests": "the ticket's requests that its sessions' subagents made",
    "subagent_dollars": "the part of the ticket's dollars that its sessions' subagents spent",
    "subagent_percent": "subagent dollars as a percentage of the ticket's dollars",
    "subagents": "each subagent's share of the ticket, costliest first; a subagent goes to "
    "the ticket its parent session was working when it first ran",
    "cloud": "what the ticket's cloud sessions reported using (the hub's cloud_usage), "
    "which overlaps dollars where the store holds their transcripts",
    "commits": "commits the ticket landed, from its enact_commits",
    "cards": "card files under engine/cards/ that the ticket's commits added first",
    "queue_minutes": "minutes from the ticket's creation to its start",
    "work_minutes": "minutes from the ticket's start to its close",
    "to_master_minutes": "minutes from the ticket's last commit on staging to that commit "
    "reaching master, from master's reflog",
    "lead_minutes": "minutes from the ticket's creation to its last commit reaching master",
    "fixed_later": "percent of the card files that a later fix commit by another ticket "
    "changed",
    "per_card": "direct dollars, rework dollars and agent minutes over the card files "
    "added",
    "cores": "the machine's cores, from the CPU sampler",
    "cores_in_use": "the cores in use on average over the sampled minutes, a minute "
    "sampled over the machine's cores counting as all of them",
    "over_cores": "sampled minutes whose CPU seconds exceed what the machine's cores can "
    "do in a minute, which the sampler overcounted",
    "peak_cores": "the cores in use on average in the busiest sampled minute. The "
    "sampler's own peak between two samples is not used, because it can exceed the "
    "machine's cores",
    "saturation": "percent of the sampled minutes in which the cores in use were at least "
    "90% of the machine's",
    "queued_hours": "hours commands waited for CPU tokens, from the token pool's leases",
    "queued_core_hours": "core hours held up waiting for CPU tokens: each lease's wait "
    "times the tokens its command wanted",
    "queued": "leases by class and command: how many, the hours they waited and the core "
    "hours that held up",
    "lease_use": "per lease class and command: core hours granted (cores times seconds held), CPU hours the worktree used while held, and used over granted, most unused first",
    "narrow": "leases that got fewer CPU tokens than they wanted, by class and command",
    "core_hours": "CPU hours the sampler saw in the range",
    "bead_core_hours": "CPU hours in tickets' worktrees that belong to the tickets",
    "shared_core_hours": "CPU hours no ticket claims, per day sampled and per ticket closed",
    "shared": "CPU hours no ticket claims, by owner and kind of work, or by worktree for a "
    "worktree's minutes outside its ticket",
    "own": "the tool's own CPU: the range's ingests' CPU seconds, also as a percent of the "
    "machine",
    "capacity": "the cohort's cores per session (core minutes over agent minutes) and how "
    "many such sessions the machine's cores could run at once",
    "person_minutes": "minutes waiting on a person, beside agent minutes",
    "idle_minutes": "minutes idle after a turn ended, such as before a scheduled wake-up, "
    "beside agent minutes",
    "time": "agent minutes by what the session was doing",
    "beside": "minutes beside agent minutes: waiting on a person, and idle",
    "dollars_by_source": "dollars by where they came from: output, the fixed prefix, and "
    "new and carried context by what added it",
    "lines": "the roll-up's lines, which sum to its total; orchestration is an "
    "orchestrator session's cost charged to its epic, and (no ticket) is work in no ticket",
    "lower_bound": "true when a model with no price makes the dollars a lower bound; the "
    "text marks such a number with +",
    "unpriced": "models with no price, with their tokens",
    "plan": "estimated share of the Claude plan's weekly limit: each closed ticket's "
    "percent (median, p95), the percent per dollar fitted from plan usage samples with its "
    "standard error, and the pool's percent per hour on its busiest day",
    "percent": "share of the total, in percent",
    "tokens": "tokens of every class",
    "requests": "model requests",
    "context_tokens": "tokens of context a request read",
    "prefix_tokens": "the context of the transcript's first request, carried by every "
    "later one",
    "rows": "the session's requests and tool calls in order",
    "series": "the metric's values by day: count, median and 90th percentile",
    "marks": "efficiency changes made to the metric: when the commit reached staging, "
    "and the median and sample count over the seven days before and after it",
    "changes": "each change made to save time or tokens, from "
    "data/efficiency-changes.json, with its metric's median over the seven days before "
    "and after its commit reached staging. A sample is dated by when its unit began. With "
    "fewer than five samples on a side the verdict is too few samples",
    "strip": "the ticket's windows end to end: what each stretch of wall-clock time went to, "
    "and the context of each request",
    "fleet_cpu": "all fleet CPU in trillions of instructions retired per estimated agent-hour "
    "of delivered work (excluding repairs, faults and vizier rounds)",
    "fleet_cpu_parts": "fleet CPU broken into tip verification, the landing gate (ignite land "
    "and ignite check), the development loop (ignite test and builds outside a gate) and the rest",
    "fleet_cpu_weeks": "non-overlapping 7-day weeks ending at the range's end, each with its "
    "total and 4-part decomposition per estimated agent-hour",
    "fleet_metrics": "the fleet's headline efficiency metrics, each day's value covering the "
    "7 days before it: the CPU and token price indexes (chained from 100 at the first full "
    "week), CPU and dollars per delivered landing, and repairs per 100 delivered landings; "
    "with each metric's latest value, its value 7 days earlier, the change in percent and "
    "the weekly noise level where one was measured",
    "token_weeks": "7-day weeks ending at the range's end (or the last request): dollars, "
    "requests and delivered landings; the chained Fisher price index of dollars per request "
    "at a fixed mix of models (100 in the first week) and the share of dollars it matched; "
    "dollars per landing and the volume index (dollars per landing divided by the price index); "
    "requests and transcripts per landing; median context and prefix tokens and mean output "
    "tokens per request; the share of input tokens read from the cache; the share of requests "
    "with no price; repairs per 100 delivered landings; and the largest models' shares of "
    "dollars",
    "fleet_cpu_index_weeks": "the same weeks measured without estimates: the chained Fisher "
    "price index of a fixed basket of operations (100 in the first week, overall and per part), "
    "the share of CPU in operations both weeks ran, CPU per delivered landing, the volume index "
    "(CPU per landing divided by the price index), tip rounds, ignite check, ignite test and "
    "ignite land commands per landing, and the share of landings by area of the repository",
    "landing_breakdown": "landing record counts and measured wall minutes by check family, "
    "build product, repair intervals and wait cause, ranked within each section by growth "
    "over the preceding range. Growth adjusts for deliveries when both ranges have them. "
    "The longest row gives its ticket, recorded phase and that ticket's count in the family. "
    "An available check name is linked to the command record, whose duration can cover "
    "multiple checks. "
    "Wait totals count overlapping spans once per operation and omit repair intervals and "
    "disk samples. Gaps between landing records include their bounds and ticket. "
    "A gap is an uncovered wait when a machine and session match at both bounds.",
}


def describe(*names: str) -> dict[str, str]:
    return {n: FIELDS[n] for n in names}


def mark(lower_bound: bool) -> str:
    """The mark after a sum that a model with no price makes a lower bound."""
    return "+" if lower_bound else ""


# A number as text, maybe marked as a lower bound: a table aligns it as a number.
MARKED: re.Pattern[str] = re.compile(r"^-?\d+(\.\d+)?\+?$")
# How wide a line of split parts may grow before the next part starts a new line.
WIDTH = 100


def wrap(head: str, parts: Sequence[str], indent: int = 10) -> list[str]:
    """`head`, then `parts` joined by bars, broken into lines of at most `WIDTH` characters
    whose continuations are indented by `indent`."""
    lines = [head]
    for part in parts:
        joined = f"{lines[-1]} | {part}" if lines[-1] != head else f"{head}{part}"
        if len(joined) > WIDTH and lines[-1] != head:
            lines.append(" " * indent + part)
        else:
            lines[-1] = joined
    return lines


def cell(value: object) -> str:
    """A value as a table shows it: unknown is a dash, never zero."""
    if value is None:
        return "-"
    if isinstance(value, float):
        return f"{value:.2f}"
    return str(value)


def table(headers: Sequence[str], rows: Sequence[Sequence[object]]) -> list[str]:
    """`rows` under `headers` in columns two spaces apart, numbers right-aligned."""
    shown = [[cell(v) for v in row] for row in rows]
    widths: list[int] = [
        max([len(h), *(len(r[i]) for r in shown)]) for i, h in enumerate(headers)
    ]
    numeric: list[bool] = [
        bool(rows)
        and all(
            isinstance(r[i], (int, float))
            or r[i] is None
            or (isinstance(r[i], str) and MARKED.match(str(r[i])) is not None)
            for r in rows
        )
        for i in range(len(headers))
    ]

    def line(values: Sequence[str]) -> str:
        return "  ".join(
            v.rjust(w) if n else v.ljust(w) for v, w, n in zip(values, widths, numeric)
        ).rstrip()

    return [line(list(headers)), *(line(r) for r in shown)]


def landing_breakdown_lines(data: Breakdown) -> list[str]:
    lines = ["", "landing breakdown (measured wall minutes)"]
    if data.previous_deliveries is None:
        lines.append("Ranked by minutes. This range has no baseline.")
    elif data.adjusted_for_deliveries:
        lines.append(
            f"Ranked by growth after adjusting for deliveries ({data.previous_deliveries} "
            "in the preceding range)."
        )
    else:
        lines.append("Ranked by growth in minutes. A range has zero deliveries.")
    prior_wait = cell(data.previous_wait_minutes)
    lines.append(
        f"Time covered by waits  {data.wait_minutes:.2f} min  ({prior_wait} before)"
    )
    for kind, title in (
        ("checks", "Check-family commands"),
        ("builds", "Build products"),
        ("repairs", "Repair intervals"),
        ("interruptions", "Landing interruptions"),
        ("worker_resumes", "Worker resumes"),
        ("disk_waits", "Disk waits"),
        ("other_waits", "Other waits"),
    ):
        rows = [row for row in data.families if row.kind == kind]
        if not rows:
            continue
        lines.extend(
            [
                "",
                title,
                *table(
                    [
                        "family / target",
                        "count",
                        "min",
                        "prior count",
                        "prior min",
                        "growth min",
                        "ticket",
                        "phase",
                        "ticket count",
                        "longest min",
                        "recorded check lookup",
                    ],
                    [
                        [
                            row.family,
                            row.count,
                            row.minutes,
                            row.previous_count,
                            row.previous_minutes,
                            row.growth_minutes,
                            row.ticket,
                            row.phase,
                            row.ticket_count,
                            row.longest_minutes,
                            (
                                f"ignite why {shlex.quote(row.recorded_check)}"
                                if row.recorded_check
                                else None
                            ),
                        ]
                        for row in rows
                    ],
                ),
            ]
        )
    lines.extend(landing_gap_lines("Uncovered landing waits", data.uncovered_waits))
    lines.extend(landing_gap_lines("Between landing sessions", data.between_sessions))
    return lines


def landing_gap_lines(title: str, gaps: list[Gap]) -> list[str]:
    if not gaps:
        return []
    display_zone: tzinfo
    try:
        display_zone = ZoneInfo("America/Los_Angeles")
    except ZoneInfoNotFoundError:
        display_zone = timezone.utc

    def bound(value: str) -> str:
        return (
            parse_time(value).astimezone(display_zone).strftime("%b %d %I:%M:%S %p %Z")
        )

    return [
        "",
        title,
        *table(
            ["ticket", "start", "end", "min"],
            [
                [gap.ticket, bound(gap.start), bound(gap.end), gap.minutes]
                for gap in gaps
            ],
        ),
    ]


def text(result: Result) -> str:
    lines = list(result.lines)
    if result.more:
        lines.append("")
        lines.append("more: " + " | ".join(result.more))
    return "\n".join(lines)
