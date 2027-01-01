"""`just sprint report`: the numbers the steward reviews, for a day of the sprint and for the
sprint so far, and the forecast.

`sources.py` reads, `measures.py` counts and `forecast.py` judges. An input that can't be
read is printed as `not measured` and named under `Missing`, and the report is then headed
`NOT GREEN`.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections.abc import Callable, Mapping
from dataclasses import asdict
from datetime import UTC, datetime, timedelta
from typing import Any

from .. import provisional
from . import calendar, forecast, measures, outcomes, plan
from .sources import ACCOUNTS, Missing, Sources

Json = dict[str, Any]
WORDS = "data/client/prompt-words.json"
HISTORY = "docs/bugs.md"
RECORDS = "data/client/mechanics"
MISSING = "data/client/mechanics-missing.txt"
# `git grep -E` on macOS matches nothing with `\b`, so the separators are spelled out.
UNCONFIRMED = (
    r"^// Provisional \(([^)]*[ ,])?"
    rf"({provisional.ORACLE_GAP}|{provisional.NO_ORACLE})[,)]"
)
PROVISIONAL = r"^// Provisional \("
START: re.Pattern[str] = re.compile(r"starting commit[^0-9a-f]*([0-9a-f]{10,40})", re.I)
# An account's reading older than this is not fresh.
FRESH = timedelta(hours=2)
NOT_MEASURED = "not measured"


def current_day(start: datetime, days: int, now: datetime) -> int:
    """The day of the sprint that `now` is in: the first before the start, the last after
    the end."""
    return min(max((now - start) // timedelta(days=1) + 1, 1), days)


def _attempt(missing: list[str], name: str, read: Callable[[], Any]) -> Any:
    """What `read` returns, or None after noting why there is no number."""
    try:
        return read()
    except (Missing, OSError, ValueError, LookupError) as error:
        missing.append(f"{name}: {error}")
        return None


def gather(sources: Sources, number: int | None, now: datetime) -> Json:
    schedule: tuple[calendar.Day, ...] = calendar.days(sources.sprint)
    start: datetime = calendar.start(sources.sprint)
    end: datetime = start + timedelta(days=len(schedule))
    day_number: int = number or current_day(start, len(schedule), now)
    if day_number not in {day.number for day in schedule}:
        raise ValueError(f"the calendar has no day {day_number}")
    until: datetime = start + timedelta(days=day_number)
    since: datetime = until - timedelta(days=1)
    missing: list[str] = []

    def attempt(name: str, read: Callable[[], Any]) -> Any:
        return _attempt(missing, name, read)

    def within(moment: str | None, first: datetime) -> bool:
        return bool(moment) and first <= datetime.fromisoformat(str(moment)) < until

    every: list[Json] | None = attempt("tickets", sources.tickets)
    # A child without a label of its own is the sprint's through its parent.
    tickets: list[Json] = [] if every is None else measures.sprint_tickets(every)
    held: plan.Filed | None = attempt("filed days", sources.filed)
    rows: dict[str, outcomes.Row] | None = attempt(
        "files of outcomes", lambda: outcomes.read(sources.repo)
    )
    names: dict[str, str] | None = attempt("card files", sources.card_paths)

    def starting() -> set[str]:
        for ticket in tickets:
            if ticket.get("title") == "Proven Sprint":
                if found := START.search(str(ticket.get("body"))):
                    return sources.matching(found[1], PROVISIONAL)
        raise Missing("the sprint's epic names no starting commit")

    first: set[str] | None = attempt("starting commit", starting)
    now_left: set[str] | None = attempt(
        "provisional cards",
        lambda: sources.matching(sources.revision(until), PROVISIONAL),
    )

    def records() -> dict[str, Json]:
        folder = sources.repo / RECORDS
        if not folder.is_dir():
            raise Missing(f"{RECORDS} does not exist")
        return {
            path.name: json.loads(path.read_text(encoding="utf-8"))
            for path in sorted(folder.glob("*.json"))
        }

    mechanic_records: dict[str, Json] | None = attempt("mechanic records", records)
    lacking: dict[str, int] | None = attempt(
        "mechanics without a record",
        lambda: {
            name: calendar.owner(name, schedule)
            for name in (sources.repo / MISSING)
            .read_text(encoding="utf-8")
            .splitlines()
        },
    )

    def reached(days: range) -> Json:
        if (
            held is None
            or rows is None
            or names is None
            or first is None
            or now_left is None
            or mechanic_records is None
            or lacking is None
        ):
            raise Missing("an input above")
        if unfiled := [day for day in days if day not in held.lists]:
            raise Missing(f"day {unfiled[0]} has no epic")
        due = dict.fromkeys(name for day in days for name in held.lists[day])
        stored = sources.card_records([name for name in due if name in rows])
        found = measures.cards(
            due,
            names,
            first,
            now_left,
            rows,
            lambda name: outcomes.interface(stored[name], mechanic_records, lacking),
        )
        found["added"] = len(now_left - first)
        if found["unrecorded"]:
            missing.append(
                f"files of outcomes: {found['unrecorded']} reached cards have no row"
            )
        return found

    def git_numbers(first_moment: datetime) -> Json:
        base = sources.revision(first_moment)
        tip = sources.revision(until)
        cards = ("--", "engine/cards")
        return {
            "lines": measures.lines_changed(
                sources.git(
                    "diff",
                    "--numstat",
                    "--no-renames",
                    base,
                    tip,
                    "--",
                    *measures.CHANGED,
                ),
                sources.git("diff", "-U0", "--no-renames", base, tip, *cards),
            ),
            "bugs": measures.bug_classes(
                sources.git("diff", "-U0", base, tip, "--", HISTORY)
            ),
        }

    def costs(first_moment: datetime) -> list[tuple[str, str, float]]:
        found = sources.store.costs(first_moment, until)
        if not found:
            raise Missing("the efficiency store has no requests for the period")
        return found

    sprint_ids: dict[str, str] = {
        held_as: measures.kind(t) or "epic"
        for t in tickets
        for held_as in measures.stored_ids(str(t["id"]))
    }

    def spending(first_moment: datetime) -> Json:
        found = costs(first_moment)
        accounts: dict[str, dict[str, float]] = {
            name: {"spent": 0.0, "off_ticket": 0.0} for name in ACCOUNTS
        }
        by_kind: dict[str, float] = {}
        for ticket, account, dollars in found:
            of_sprint = sprint_ids.get(ticket)
            if of_sprint is not None:
                by_kind[of_sprint] = by_kind.get(of_sprint, 0.0) + dollars
            if account in accounts:
                accounts[account]["spent"] += dollars
                if of_sprint is None:
                    accounts[account]["off_ticket"] += dollars
        return {"accounts": accounts, "by_kind": dict(sorted(by_kind.items()))}

    def period(first_moment: datetime, days: range) -> Json:
        found: Json = attempt("lines and bugs", lambda: git_numbers(first_moment)) or {
            "lines": None,
            "bugs": None,
        }
        found["cards"] = attempt("cards", lambda: reached(days))
        found["dollars"] = (
            None
            if every is None
            else attempt("dollars", lambda: spending(first_moment))
        )
        landed = [t for t in tickets if within(t.get("landed_at"), first_moment)]
        found["landed"] = None if every is None else len(landed)
        found["reverted"] = None
        found["refused"] = None
        if every is not None:
            refusals = attempt(
                "refused landings",
                lambda: measures.refused(
                    sources.store.refusals(first_moment, until), tickets
                ),
            )
            reverts = measures.reverted(tickets, lambda at: within(at, first_moment))
            # With nothing landed, no refusal or revert shows that none would be.
            found["refused"] = refusals if landed or refusals else None
            found["reverted"] = reverts if landed or reverts else None
        return found

    report: Json = {
        "day": day_number,
        "from": since.isoformat(),
        "to": until.isoformat(),
        "today": period(since, range(day_number, day_number + 1)),
        "sprint": period(start, range(1, day_number + 1)),
    }
    by_now: list[Json] = [
        t
        for t in tickets
        if not t.get("landed_at") or within(t.get("landed_at"), start)
    ]
    report["batches"] = None if every is None else measures.batches(by_now)
    report["critic"] = None if every is None else measures.critic(by_now)
    report["arena"] = (
        None
        if mechanic_records is None
        else measures.verdicts(mechanic_records, by_now)
    )
    report["pairs"] = None if rows is None else measures.pairs(rows.values())

    # Money and the forecast.
    settings = calendar.accounts(sources.sprint)
    readings = attempt("accounts' weeks", sources.store.readings)
    accounts: dict[str, forecast.Account] = {}
    weeks: Json = {}
    for name in ACCOUNTS:
        worth, stop = settings[name]
        reading = None if readings is None else readings.get(name)
        if reading is None:
            missing.append(f"{name}: no reading of its week")
            accounts[name] = forecast.Account(worth, stop)
            weeks[name] = {"percent": None, "line": None, "read": None}
            continue
        used, resets, at = reading
        # A stale reading still bounds what is left of its week.
        accounts[name] = forecast.Account(worth, stop, used, resets)
        elapsed = min(max(1 - (resets - now) / forecast.WEEK, 0.0), 1.0)
        fresh = now - at <= FRESH and resets > now
        weeks[name] = {
            "percent": used if fresh else None,
            "line": round(stop * elapsed) if fresh else None,
            "read": at.astimezone(start.tzinfo).isoformat(),
        }
    report["weeks"] = weeks

    def finished() -> dict[str, list[float]]:
        cost: dict[str, float] = {}
        for ticket, _, dollars in costs(start):
            cost[ticket] = cost.get(ticket, 0.0) + dollars
        if mechanic_records is None or every is None:
            raise Missing("an input above")
        levels = {
            str(covered).lower(): str(record["level"])
            for record in mechanic_records.values()
            for covered in record["covers"]
        }
        return measures.finished(by_now, cost, levels)

    done: dict[str, list[float]] | None = attempt("finished units", finished)
    planned = calendar.prices(sources.sprint)
    report["prices"] = {
        kind: {
            "planned": planned[kind],
            "finished": None if done is None else len(done.get(kind, [])),
            "average": (
                sum(done[kind]) / len(done[kind])
                if done and len(done.get(kind, [])) >= forecast.ENOUGH
                else None
            ),
        }
        for kind in [*calendar.batch_sizes(sources.sprint)] + [*forecast.RECORD_LEVELS]
    }

    def units() -> dict[str, float]:
        if (
            every is None
            or names is None
            or first is None
            or now_left is None
            or lacking is None
        ):
            raise Missing("an input above")
        level = sources.levels()
        waiting = [
            name for name, path in names.items() if path in now_left and path in first
        ]
        return measures.units(
            measures.batches_left(waiting, level, calendar.batch_sizes(sources.sprint)),
            measures.records_left(lacking),
            tickets,
            set(lacking.values()),
            max(end - max(now, start), timedelta()) / timedelta(days=1),
        )

    left_units = attempt("work left", units)
    sofar: Json | None = report["sprint"]["dollars"]
    spent = off = None
    if sofar is not None:
        spent = sum(a["spent"] for a in sofar["accounts"].values())
        off = sum(a["off_ticket"] for a in sofar["accounts"].values())
    found = forecast.forecast(
        forecast.money_left(accounts, now, end),
        left_units,
        None if done is None else forecast.prices(planned, done),
        spent,
        off,
    )
    report["forecast"] = {**asdict(found), "cuts": list(found.cuts)}

    def oracles() -> Json:
        if first is None:
            raise Missing("no starting commit")
        if rows is None or names is None:
            raise Missing("an input above")
        # A card without a row may be unconfirmed, and its line no longer says.
        found_cards = report["sprint"]["cards"]
        if found_cards is None or found_cards["unrecorded"]:
            raise Missing("not every reached card has a row of outcomes")
        outcome: set[str] = {
            names[name]
            for name, row in rows.items()
            if row.oracle in ("partly", "none") and name in names
        }

        def count(moment: datetime) -> int:
            revision = sources.revision(moment)
            return len(sources.matching(revision, UNCONFIRMED) | outcome)

        commit = next(
            found[1]
            for t in tickets
            if t.get("title") == "Proven Sprint"
            and (found := START.search(str(t.get("body"))))
        )
        base = len(sources.matching(commit, UNCONFIRMED))
        tip = sources.revision(until)
        today = len(sources.matching(tip, UNCONFIRMED) | outcome)
        # The Sunday, at 10:00 PM, that ends the week of this day.
        sunday = min(start + timedelta(days=7 * ((day_number - 1) // 7 + 1)), end)
        goal = calendar.oracle_goal(sources.sprint)
        target = base - (base - goal) * ((sunday - start) / (end - start))
        return {
            "unconfirmed": today,
            "change": today - count(since),
            "by": sunday.isoformat(),
            "target": round(target),
        }

    report["oracles"] = attempt("oracles", oracles)

    def words() -> Json:
        path = sources.repo / WORDS
        if not path.exists():
            raise Missing(f"{WORDS} does not exist")
        return measures.prompt_words(path.read_text(encoding="utf-8"))

    report["words"] = attempt("words per prompt", words)
    # The day and the sprint meet most causes twice.
    report["missing"] = list(dict.fromkeys(missing))
    return report


# The text.


def _clock(moment: str) -> str:
    found = datetime.fromisoformat(moment)
    return f"{found:%I:%M %p}".lstrip("0")


def _date(moment: str) -> str:
    found = datetime.fromisoformat(moment)
    return f"{found:%b} {found.day}"


def _counted(counts: Mapping[str, object] | None) -> str:
    if counts is None:
        return NOT_MEASURED
    return ", ".join(f"{k} {v}" for k, v in counts.items()) or "none"


def _tens(dollars: float | None) -> str:
    return NOT_MEASURED if dollars is None else f"${round(dollars / 10) * 10:,}"


def card_lines(report: Json) -> list[str]:
    found: Json | None = report["sprint"]["cards"]
    out: list[str] = []
    if found is None:
        out.append(f"reached {NOT_MEASURED}")
    else:
        # A reached card without a row may be in any of the three.
        counts = ", ".join(
            f"{name} {NOT_MEASURED if found['unrecorded'] else f'{found[key]:,}'}"
            for name, key in (
                ("settled", "settled"),
                ("pending interface", "pending"),
                ("other open items", "open"),
            )
        )
        out.append(f"reached {found['reached']:,} of {found['due']:,} due, {counts}")
        if found["unrecorded"]:
            out.append(f"{found['unrecorded']:,} reached cards have no row of outcomes")
        if found["open_by_kind"]:
            out.append(f"open by kind: {_counted(found['open_by_kind'])}")
        if found["withdrawn"] or found["added"]:
            out.append(
                f"counted apart: {found['withdrawn']:,} withdrawn, {found['added']:,} "
                "added with a provisional line since the start"
            )
    batches: Json | None = report["batches"]
    out.append(
        f"batches: {NOT_MEASURED}"
        if batches is None
        else f"batches: {batches['landed']} landed, {batches['running']} running "
        f"(not in the averages), {batches['failed']} failed"
    )
    return out


def _prices(report: Json) -> list[str]:
    def one(kind: str, name: str, unit: str, plan: bool) -> str:
        found = report["prices"][kind]
        count = found["finished"]
        if found["average"] is None:
            said = "" if count is None else f" ({count} {unit})"
            return f"{name} {NOT_MEASURED}{said}"
        said = f"plan ${found['planned']:.2f}, {count} {unit}" if plan else str(count)
        return f"{name} ${found['average']:.2f} ({said})"

    return [
        "   ".join(
            one(level, level, "batches", level == "Deep")
            for level in ("Deep", "Standard", "Plain")
        ),
        "   ".join(
            one(level, level.capitalize(), "reviewed", False)
            for level in forecast.RECORD_LEVELS
        ),
    ]


def _arena(report: Json) -> str:
    found: Json | None = report["arena"]
    if found is None:
        return f"interactions: {NOT_MEASURED}"
    return "interactions: " + ", ".join(
        f"{count} {verdict.replace('-', ' ')}" for verdict, count in found.items()
    )


def _critic(report: Json) -> list[str]:
    found: Json | None = report["critic"]
    if found is None:
        return [NOT_MEASURED]
    return [
        f"first round: {found['first']} of {found['builds']} builds without a fail. "
        f"After the last: {found['last']}, and {found['repairs']} repairs filed",
        "by question (pass/note/fail): "
        + "  ".join(
            f"{q}: {s['pass']}/{s['note']}/{s['fail']}"
            for q, s in found["questions"].items()
        ),
    ]


def _pairs(report: Json) -> str:
    found: Json | None = report["pairs"]
    if found is None:
        return NOT_MEASURED
    causes = found["causes"]
    out = (
        f"{found.get('alike', 0):,} alike, {found.get('none possible', 0):,} no pair "
        f"possible, {found.get('differs', 0):,} differ ({causes} causes)"
    )
    for key, name in (("failed", "failed"), (NOT_MEASURED, NOT_MEASURED)):
        if found.get(key):
            out += f", {found[key]:,} {name}"
    return out


def _money(report: Json) -> list[str]:
    spending: Json | None = report["sprint"]["dollars"]
    out: list[str] = []
    for name, week in report["weeks"].items():
        if week["percent"] is None:
            since = f": no reading since {_clock(week['read'])}" if week["read"] else ""
            out.append(f"{name} {NOT_MEASURED}{since}")
            continue
        spent = (
            f"spending {NOT_MEASURED}"
            if spending is None
            else f"${spending['accounts'][name]['spent']:,.0f} spent, "
            f"${spending['accounts'][name]['off_ticket']:,.0f} of it on no ticket"
        )
        out.append(
            f"{name} {week['percent']:g}% of its week used, line {week['line']}%, {spent}"
        )
    return out


def forecast_lines(report: Json) -> list[str]:
    found: Json = report["forecast"]
    work, money, verdict = found["work"], found["money"], found["verdict"]
    less = None if money is None else forecast.FITS * money
    out = f"work {_tens(work)}, money {_tens(money)} less 10% = {_tens(less)}: "
    if verdict is None:
        out += f"forecast {NOT_MEASURED}"
    elif verdict == "fits":
        out += "fits"
    else:
        said = f"OVER by {_tens(work - less)}" if verdict == "cut" else verdict
        out += f"{said} -> cut depth first"
    cuts = [f"cut {n}: {what}" for n, what in enumerate(found["cuts"], 1)]
    return [out, *cuts]


def _oracles(report: Json) -> str:
    found: Json | None = report["oracles"]
    if found is None:
        return NOT_MEASURED
    behind = "behind" if found["unconfirmed"] > found["target"] else "on track"
    return (
        f"{found['unconfirmed']:,} unconfirmed ({found['change']:+}), target for "
        f"{_date(found['by'])} is {found['target']:,}: {behind}"
    )


def _today(report: Json) -> list[str]:
    today: Json = report["today"]
    cards: Json | None = today["cards"]
    spending: Json | None = today["dollars"]
    reverts: list[str] | None = today["reverted"]
    lines: Mapping[str, tuple[int, int]] | None = today["lines"]
    words: Json | None = report["words"]
    reached = (
        NOT_MEASURED if cards is None else f"{cards['reached']:,} of {cards['due']:,}"
    )
    by_kind = (
        NOT_MEASURED
        if spending is None
        else _counted({k: f"${v:,.2f}" for k, v in spending["by_kind"].items()})
    )
    changed = (
        NOT_MEASURED
        if lines is None
        else ", ".join(f"{d} +{a} -{r}" for d, (a, r) in lines.items())
    )
    return [
        f"cards reached: {reached}",
        f"dollars by kind: {by_kind}",
        f"landings refused: {_counted(today['refused'])}",
        "landings reverted: "
        + (NOT_MEASURED if reverts is None else ", ".join(reverts) or "none"),
        f"bugs by class: {_counted(today['bugs'])}",
        *(
            f"three or more of a class: {name}"
            for name, count in (today["bugs"] or {}).items()
            if count >= 3
        ),
        f"lines: {changed}",
        (
            f"words per prompt: {NOT_MEASURED}"
            if words is None
            else f"words per prompt: {words['mean']} over {words['prompts']} prompts"
        ),
    ]


def text(report: Json) -> str:
    sections: list[tuple[str, list[str]]] = [
        ("Cards", card_lines(report)),
        ("Prices", _prices(report)),
        ("Arena", [_arena(report)]),
        ("Critic", _critic(report)),
        ("Pairs", [_pairs(report)]),
        ("Money", _money(report)),
        ("Left", forecast_lines(report)),
        ("Oracles", [_oracles(report)]),
        ("Today", _today(report)),
    ]
    body = "\n".join(
        f"{name if index == 0 else '':<12}{line}"
        for name, lines in sections
        for index, line in enumerate(lines)
    )
    count = body.count(NOT_MEASURED)
    head = (
        f"Proven Sprint, day {report['day']} ({_date(report['from'])}, "
        f"{_clock(report['from'])} to {_date(report['to'])}, {_clock(report['to'])})"
    )
    if count:
        head += f"   NOT GREEN: {count} not measured"
    out = [head, body]
    if report["missing"]:
        out += ["", "Missing", *(f"  {line}" for line in report["missing"])]
    return "\n".join(out)


def run(args: argparse.Namespace) -> int:
    try:
        report = gather(Sources(), args.day, datetime.now(UTC))
    except ValueError as error:
        print(f"sprint report: {error}", file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2) if args.json else text(report))
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("report", help="The daily review's report")
    parser.add_argument(
        "--day",
        type=int,
        help="The day of the sprint (default: today's)",
    )
    parser.add_argument("--json", action="store_true", help="Print one JSON object")
    parser.set_defaults(func=run)
