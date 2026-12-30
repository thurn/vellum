"""The findings rules measured in dollars (docs/efficiency-dashboard.md, "Findings"):
wake-ups, fixed-prefix, carried-logs, small-reads, tier-gap and outlier-beads."""

from __future__ import annotations

import bisect
import sqlite3
from collections import defaultdict
from dataclasses import dataclass

from .facts import Facts
from .finding import (
    DOLLARS,
    MIN_COHORT,
    Context,
    Item,
    Rule,
    bounds,
    cohort_of,
    grouped,
    median,
    percentile,
    role_of,
    top,
    total_cost,
    total_saving,
    wanted,
    window_role,
)
from .scope import Scope
from .tokens import part_dollars

# A tool result larger than this many tokens is a carried log.
CARRIED_LOG_TOKENS = 2000
# Consecutive read-only requests from this many on are a run of small reads.
SMALL_READ_RUN = 3
# The kinds of tool call that only read: shell reads and searches, and the read tools.
READ_KINDS: frozenset[str] = frozenset(
    {"read and search", "code reader", "Read", "Grep", "Glob"}
)
# Each tier's cohort needs this many tickets before tiers are compared.
TIER_COHORT = 20
# A ticket costing more than this many times its cohort's median is an outlier.
OUTLIER_FACTOR = 5.0


def money(value: float | None) -> str:
    return "unknown" if value is None else f"${value:,.2f}"


def wake_ups(c: Context) -> list[Item]:
    """The dollars of wake-up requests in the range's windows, by role."""
    rows: list[tuple[str, str | None, float, float, float | None]] = []
    for w in c.facts.chosen(c.scope):
        spent = w.dollars.get(("purpose", "wake-up"), (0.0, 0.0))[1]
        if spent > 0:
            rows.append((window_role(c.facts, w), w.bead, spent, 0.0, spent))
    return grouped(rows)


@dataclass(frozen=True)
class Priced:
    """One priced request. "Other" is its cache writes and uncached input together."""

    host: str
    provider: str
    transcript: str
    message: str
    time: str
    dollars: float
    read_tokens: int
    read_dollars: float
    other_tokens: int
    other_dollars: float
    context: int
    prefix: int
    new: int
    bead: str | None

    def key(self) -> tuple[str, str, str]:
        return (self.host, self.provider, self.transcript)

    def parts(self) -> list[float]:
        """The dollars of the fixed prefix, the carried content and the new content."""
        fixed = min(self.prefix, self.context)
        return part_dollars(
            (fixed, self.context - fixed - self.new, self.new),
            self.read_tokens,
            self.read_dollars,
            self.other_tokens,
            self.other_dollars,
        )


PRICED_COLUMNS = """host, provider, transcript, message, time, dollars,
    coalesce(cache_read_tokens, 0), coalesce(cache_read_dollars, 0),
    coalesce(input_tokens, 0) + coalesce(cache_write_tokens, 0),
    coalesce(input_dollars, 0) + coalesce(cache_write_dollars, 0),
    coalesce(context_tokens, 0), coalesce(prefix_tokens, 0), coalesce(new_tokens, 0),
    bead"""


def priced(r: sqlite3.Row | tuple[object, ...]) -> Priced:
    """A row of `PRICED_COLUMNS`."""
    return Priced(
        str(r[0]),
        str(r[1]),
        str(r[2]),
        str(r[3]),
        str(r[4]),
        float(r[5] or 0.0),
        int(r[6]),
        float(r[7]),
        int(r[8]),
        float(r[9]),
        int(r[10]),
        int(r[11]),
        int(r[12]),
        None if r[13] is None else str(r[13]),
    )


def priced_requests(c: Context) -> list[Priced]:
    """The priced requests in the scope, by transcript, oldest first."""
    clause, given = bounds("time", c.scope)
    keep = wanted(c.facts, c.scope)
    found = [
        priced(r)
        for r in c.db.execute(
            f"""SELECT {PRICED_COLUMNS}
            FROM requests WHERE dollars IS NOT NULL{clause}
            ORDER BY host, provider, transcript, time, message""",
            given,
        )
    ]
    return [r for r in found if keep(r.bead)]


def fixed_prefix(c: Context) -> list[Item]:
    """Each request's dollars for its fixed prefix, by role, against the same request with
    a prefix at the 10th percentile of that role's transcripts in the range."""
    requests = priced_requests(c)
    prefix: dict[tuple[str, str, str], int] = defaultdict(int)
    roles: dict[tuple[str, str, str], str] = {}
    for r in requests:
        prefix[r.key()] = max(prefix[r.key()], r.prefix)
        roles.setdefault(r.key(), role_of(c.facts, r.bead))
    sizes: dict[str, list[float]] = defaultdict(list)
    for key, size in prefix.items():
        if size:
            sizes[roles[key]].append(float(size))
    low = {role: percentile(found, 0.1) for role, found in sizes.items()}
    rows: list[tuple[str, str | None, float, float, float | None]] = []
    for r in requests:
        key = r.key()
        size = prefix[key]
        if not r.context or not r.prefix or not size:
            continue
        spent = r.parts()[0]
        reference = spent * min(low[roles[key]] / size, 1.0)
        rows.append((roles[key], r.bead, spent, reference, spent - reference))
    return grouped(rows)


def write_rates(
    c: Context, ends: dict[tuple[str, str, str], list[str]]
) -> dict[tuple[str, str, str, str], float]:
    """For each result, by host, provider, transcript and end time: the dollars per token
    of new content in the first request after it ended, which is what writing it cost.
    Zero where that request has no price or there is none."""
    found: dict[tuple[str, str, str, str], float] = {}
    for key, moments in ends.items():
        rows = c.db.execute(
            f"""SELECT {PRICED_COLUMNS} FROM requests
            WHERE host = ? AND provider = ? AND transcript = ?
            ORDER BY time, message""",
            key,
        ).fetchall()
        requests = [priced(r) for r in rows]
        times = [r.time for r in requests]
        for end in moments:
            reader = bisect.bisect_right(times, end)
            first = requests[reader] if reader < len(requests) else None
            rate = first.parts()[2] / first.new if first and first.new else 0.0
            found[(*key, end)] = rate
    return found


def carried_logs(c: Context) -> list[Item]:
    """The cost of tool results over 2,000 tokens, which is writing each one and then
    carrying it, by command kind, against the same results at 2,000 tokens each."""
    clause, given = bounds("start", c.scope)
    keep = wanted(c.facts, c.scope)
    results = [
        r
        for r in c.db.execute(
            f"""SELECT coalesce(kind, 'other'), added_tokens,
                coalesce(carrying_dollars, 0), bead, host, provider, transcript, end
            FROM tool_calls WHERE added_tokens > ?{clause}""",
            (CARRIED_LOG_TOKENS, *given),
        )
        if keep(r[3])
    ]
    ends: dict[tuple[str, str, str], list[str]] = defaultdict(list)
    for r in results:
        ends[(str(r[4]), str(r[5]), str(r[6]))].append(str(r[7]))
    rates = write_rates(c, ends)
    rows: list[tuple[str, str | None, float, float, float | None]] = []
    for kind, added, carrying, bead, host, provider, transcript, end in results:
        rate = rates[(str(host), str(provider), str(transcript), str(end))]
        spent = float(carrying) + float(added) * rate
        if spent > 0:
            reference = spent * CARRIED_LOG_TOKENS / float(added)
            rows.append((str(kind), bead, spent, reference, spent - reference))
    return grouped(rows)


def read_only(c: Context, keys: set[tuple[str, str, str]]) -> dict[str, bool]:
    """Whether each request (by host, provider, transcript and message) of `keys`'
    transcripts made tool calls, all of them reads. A call belongs to the first request at
    or after it, as token accounting assigns them."""
    found: dict[str, bool] = {}
    for host, provider, transcript in sorted(keys):
        given = (host, provider, transcript)
        requests = [
            (str(r[0]), str(r[1]))
            for r in c.db.execute(
                "SELECT time, message FROM requests WHERE host = ? AND provider = ? "
                "AND transcript = ? ORDER BY time, message",
                given,
            )
        ]
        times = [t for t, _ in requests]
        kinds: dict[int, list[str]] = defaultdict(list)
        for start, kind in c.db.execute(
            "SELECT start, coalesce(kind, 'other') FROM tool_calls WHERE host = ? "
            "AND provider = ? AND transcript = ?",
            given,
        ):
            owner = bisect.bisect_left(times, str(start))
            if owner < len(requests):
                kinds[owner].append(str(kind))
        for index, (_, message) in enumerate(requests):
            calls = kinds.get(index, [])
            found["\t".join((*given, message))] = bool(calls) and all(
                k in READ_KINDS for k in calls
            )
    return found


def small_reads(c: Context) -> list[Item]:
    """Runs of three or more consecutive requests whose only tool calls read, by role,
    against one request that asks for it all. That saves the cache reads of the context by
    every request of the run after the first; what they wrote would be written anyway.
    """
    requests = priced_requests(c)
    reads = read_only(c, {r.key() for r in requests})
    rows: list[tuple[str, str | None, float, float, float | None]] = []
    run: list[Priced] = []
    last: tuple[str, str, str] | None = None

    def close() -> None:
        if len(run) >= SMALL_READ_RUN:
            spent = sum((r.dollars for r in run), 0.0)
            saved = sum((r.read_dollars for r in run[1:]), 0.0)
            bead = run[-1].bead
            rows.append((role_of(c.facts, bead), bead, spent, spent - saved, saved))
        run.clear()

    for r in requests:
        if r.key() != last:
            close()
            last = r.key()
        if reads.get("\t".join((*r.key(), r.message))):
            run.append(r)
        else:
            close()
    close()
    return grouped(rows)


def bead_costs(facts: Facts, scope: Scope) -> dict[str, float]:
    """Each ticket closed in the scope with windows in the store: its direct dollars plus its
    rework."""
    windows = facts.bead_windows(scope)
    found = facts.rework()
    return {
        b.id: sum(w.total_dollars() for w in windows[b.id]) + found.dollars(b.id)
        for b in facts.closed(scope)
        if windows.get(b.id)
    }


def tier_gap(c: Context) -> list[Item]:
    """For each role, every tier dearer per ticket than the role's cheapest tier, against the
    same number of tickets at the cheapest tier's mean cost; only tiers with twenty tickets or
    more are compared."""
    costs = bead_costs(c.facts, c.scope)
    tiers: dict[str, dict[str, dict[str, float]]] = {}
    for bead, cost in costs.items():
        tier = c.facts.beads[bead].label("tier")
        if tier is not None:
            by_tier = tiers.setdefault(role_of(c.facts, bead), {})
            by_tier.setdefault(tier, {})[bead] = cost
    items: list[Item] = []
    for role, by_tier in sorted(tiers.items()):
        big = {t: beads for t, beads in by_tier.items() if len(beads) >= TIER_COHORT}
        if len(big) < 2:
            continue
        mean = {t: sum(b.values()) / len(b) for t, b in big.items()}
        cheap = min(mean, key=lambda t: (mean[t], t))
        for tier, beads in sorted(big.items()):
            if tier == cheap:
                continue
            spent = sum(beads.values())
            reference = len(beads) * mean[cheap]
            items.append(
                Item(
                    f"{role}: tier:{tier} over tier:{cheap}",
                    len(beads),
                    spent,
                    reference,
                    spent - reference,
                    {b: v - mean[cheap] for b, v in beads.items()},
                )
            )
    return sorted(items, key=lambda i: (-(i.saving or 0.0), i.name))


def outlier_beads(c: Context) -> list[Item]:
    """Tickets costing more than five times their cohort's median (same role and tier),
    against that median, by cohort."""
    costs = bead_costs(c.facts, c.scope)
    cohorts: dict[str, dict[str, float]] = defaultdict(dict)
    for bead, cost in costs.items():
        cohorts[cohort_of(c.facts, bead)][bead] = cost
    rows: list[tuple[str, str | None, float, float, float | None]] = []
    for name, beads in cohorts.items():
        if len(beads) < MIN_COHORT:
            continue
        middle = median(list(beads.values()))
        for bead, cost in beads.items():
            if cost > OUTLIER_FACTOR * middle:
                rows.append((name, bead, cost, middle, cost - middle))
    return grouped(rows)


def say_wake_ups(items: list[Item]) -> str:
    return (
        f"Wake-up requests, which find nothing to do and wait again, cost "
        f"{money(total_cost(items))} a week, most of it in {top(items)} sessions"
    )


def say_fixed_prefix(items: list[Item]) -> str:
    return (
        f"Fixed prefixes cost {money(total_cost(items))} a week; prefixes at each role's "
        f"10th percentile would save {money(total_saving(items))}, most in {top(items)}"
    )


def say_carried_logs(items: list[Item]) -> str:
    count = sum(i.count for i in items)
    return (
        f"{count} tool results over {CARRIED_LOG_TOKENS:,} tokens cost "
        f"{money(total_cost(items))} a week to write and read again; cut to {CARRIED_LOG_TOKENS:,} "
        f"tokens they would save {money(total_saving(items))}, most from {top(items)}"
    )


def say_small_reads(items: list[Item]) -> str:
    count = sum(i.count for i in items)
    return (
        f"{count} runs of three or more read-only requests cost "
        f"{money(total_cost(items))} a week; one request per run would save "
        f"{money(total_saving(items))}"
    )


def say_tier_gap(items: list[Item]) -> str:
    return (
        f"Tickets at dearer tiers cost {money(total_saving(items))} a week more than the "
        f"same tickets at their role's cheapest tier, direct cost plus rework; the largest "
        f"gap is {top(items)}, {money(items[0].saving if items else 0.0)}"
    )


def say_outlier_beads(items: list[Item]) -> str:
    count = sum(i.count for i in items)
    return (
        f"{count} tickets cost over {OUTLIER_FACTOR:g} times their cohort's median, "
        f"{money(total_saving(items))} a week above it"
    )


RULES: tuple[Rule, ...] = (
    Rule(
        "wake-ups",
        DOLLARS,
        "zero: no request wakes only to wait again",
        wake_ups,
        say_wake_ups,
        "efficiency dollars --by purpose",
    ),
    Rule(
        "fixed-prefix",
        DOLLARS,
        "the same requests with a fixed prefix at the 10th percentile of that role's "
        "transcripts in the range",
        fixed_prefix,
        say_fixed_prefix,
        "efficiency dollars --by role",
    ),
    Rule(
        "carried-logs",
        DOLLARS,
        f"the same tool results at {CARRIED_LOG_TOKENS:,} tokens each",
        carried_logs,
        say_carried_logs,
        "efficiency dollars --by source",
    ),
    Rule(
        "small-reads",
        DOLLARS,
        "the cost of the last request of each run of three or more consecutive requests "
        "whose only tool calls read (shell reads and searches, Read, Grep and Glob)",
        small_reads,
        say_small_reads,
        "efficiency time --by kind",
    ),
    Rule(
        "tier-gap",
        DOLLARS,
        "the dearer tier's tickets at the cheapest tier's mean direct cost plus rework, for "
        f"tiers of one role with at least {TIER_COHORT} closed tickets each",
        tier_gap,
        say_tier_gap,
        "efficiency cards --by tier",
    ),
    Rule(
        "outlier-beads",
        DOLLARS,
        f"the median direct cost plus rework of the ticket's cohort (role and tier, at least "
        f"{MIN_COHORT} tickets), for tickets over {OUTLIER_FACTOR:g} times it",
        outlier_beads,
        say_outlier_beads,
        "efficiency summary",
    ),
)
