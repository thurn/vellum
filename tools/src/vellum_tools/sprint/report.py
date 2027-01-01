"""`just sprint report`: the numbers the steward reviews, for a day of the sprint and for the
sprint so far.

Each number is a function of its own that takes its input as an argument. `gather` reads the
inputs: git, the tickets, the efficiency store and the fleet. An input that can't be read is
named under `missing`, and everything that doesn't need it is still printed.

Sprint tickets are those with a `sprint:` label, and the sprint's epics and what is under
them. Their dollars are read kind by kind (`sprint:<kind>`), from the start of a period to
now, less what was spent from its end to now.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import subprocess
import sys
from collections import Counter
from collections.abc import Callable, Iterable, Mapping, Sequence
from dataclasses import dataclass, field
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import Any, cast

from .. import bugs, paths
from . import calendar, plan

Json = dict[str, Any]

KINDS: tuple[str, ...] = (
    "design",
    "vocabulary",
    "build",
    "judge",
    "cards",
    "guard",
    "repair",
    "close",
    "steward",
)
ACCOUNTS: tuple[str, ...] = ("claude-b", "claude-c")
WORDS = "data/client/prompt-words.json"
HISTORY = "docs/bugs.md"
CHANGED: tuple[str, ...] = ("engine/cards", "engine/crates/vellum_card", "client")
# The reasons for which a landing was turned down on its content. The others, such as a tip
# that moved, say nothing about the work.
REFUSALS: tuple[str, ...] = ("failed-checks", "broken-base", "conflict", "other")
REVERTED = "A tip round reverted this landing:"
PROVISIONAL = r"^// Provisional \("
CRITIC: re.Pattern[str] = re.compile(
    r"^[ \t`*-]*critic:[ \t]*(.+?)[ \t]+round[ \t]+(\d+):(.*)$", re.M
)
SCORE: re.Pattern[str] = re.compile(r"\b([1-8]) (pass|note|fail)\b")
CLASS: re.Pattern[str] = re.compile(r"\bClass:\s+([a-z][a-z-]*)\.")


class Missing(Exception):
    """An input that can't be read, and why."""


@dataclass(frozen=True)
class Period:
    start: datetime
    end: datetime

    def holds(self, moment: str | None) -> bool:
        if not moment:
            return False
        return self.start <= datetime.fromisoformat(moment) < self.end


def current_day(start: datetime, days: int, now: datetime) -> int:
    """The day of the sprint that `now` is in: the first before the start, the last after
    the end."""
    return min(max((now - start) // timedelta(days=1) + 1, 1), days)


def periods(start: datetime, number: int) -> tuple[Period, Period]:
    """Day `number`, and the sprint up to the end of that day."""
    end = start + timedelta(days=number)
    return Period(end - timedelta(days=1), end), Period(start, end)


# Cards, lines and bugs, from git.


def cards_reached(diff: str) -> int:
    """The card files whose `// Provisional` line is gone, from a `git diff -U0` of them."""
    removed: set[str] = set()
    added: set[str] = set()
    path = ""
    for line in diff.splitlines():
        if line.startswith("diff --git "):
            path = line.rsplit(" b/", 1)[-1]
        elif line.startswith("-// Provisional ("):
            removed.add(path)
        elif line.startswith("+// Provisional ("):
            added.add(path)
    return len(removed - added)


def calendar_size(
    days: Iterable[calendar.Day],
    number: int,
    lists: Mapping[int, Sequence[str]],
) -> tuple[int, int]:
    """The cards of day `number`, and of all days up to it: those its epic lists, or else
    the size the calendar gives it."""
    sizes = {
        day.number: len(lists[day.number]) if day.number in lists else day.size
        for day in days
    }
    return sizes[number], sum(size for n, size in sizes.items() if n <= number)


def lines_changed(numstat: str) -> dict[str, tuple[int, int]]:
    """Lines added and removed under each directory of `CHANGED`, from `git diff --numstat`."""
    out = {directory: (0, 0) for directory in CHANGED}
    for line in numstat.splitlines():
        added, removed, path = line.split("\t", 2)
        for directory in CHANGED:
            if path.startswith(f"{directory}/") and added != "-":
                before = out[directory]
                out[directory] = (before[0] + int(added), before[1] + int(removed))
    return out


def bug_classes(diff: str) -> dict[str, int]:
    """The entries of each class that a `git diff -U0` of the bug history added. A rewrapped
    entry is removed and added again, so it counts for nothing."""
    sides = {
        sign: " ".join(
            line[1:].strip()
            for line in diff.splitlines()
            if line.startswith(sign) and not line.startswith(sign * 3)
        )
        for sign in "+-"
    }
    found = Counter(CLASS.findall(sides["+"]))
    found.subtract(CLASS.findall(sides["-"]))
    return {name: count for name, count in sorted(found.items()) if count > 0}


def repeated(classes: Mapping[str, int]) -> list[str]:
    """The classes with three or more bugs."""
    return [name for name, count in classes.items() if count >= 3]


def prompt_words(text: str) -> Json:
    """The words of each prompt of `prompt-words.json`: a number, or an object with `words`,
    by the prompt's name."""
    counts: dict[str, int] = {
        name: int(value["words"] if isinstance(value, dict) else value)
        for name, value in json.loads(text).items()
    }
    longest = sorted(counts.items(), key=lambda item: (-item[1], item[0]))[:5]
    return {
        "prompts": len(counts),
        "words": sum(counts.values()),
        "mean": round(sum(counts.values()) / len(counts), 1) if counts else 0.0,
        "longest": dict(longest),
    }


# Tickets.


def sprint_tickets(tickets: Iterable[Json]) -> list[Json]:
    """The tickets of the sprint, from every ticket."""
    held: dict[str, Json] = {str(t["id"]): t for t in tickets}

    def ours(ticket: Json | None) -> bool:
        while ticket is not None:
            if any(str(x).startswith("sprint:") for x in ticket.get("labels") or ()):
                return True
            ticket = held.get(str(ticket.get("parent")))
        return False

    return [t for t in held.values() if ours(t)]


def stored_id(ticket: str) -> str:
    """How the efficiency store spells a ticket's ID: `EJM5C.7` is `by-jm5c.7`."""
    bare = ticket[1:] if ticket[:1] in ("T", "E", "M") else ticket
    return f"by-{bare.lower()}"


def reverted(tickets: Iterable[Json], period: Period) -> list[str]:
    """The tickets whose landing was reverted in `period`, once for each revert."""
    return sorted(
        str(ticket["id"])
        for ticket in tickets
        for comment in ticket.get("comments") or ()
        if REVERTED in comment["text"] and period.holds(comment["at"])
    )


def refused(rows: Iterable[tuple[str, str]], tickets: Iterable[Json]) -> dict[str, int]:
    """The sprint's refused landings by reason, from each refusal's ticket and reason."""
    ours = {stored_id(str(t["id"])) for t in tickets}
    found = Counter(
        reason for ticket, reason in rows if ticket in ours and reason in REFUSALS
    )
    return dict(sorted(found.items()))


def critic_lines(tickets: Iterable[Json], period: Period) -> list[Json]:
    """The `critic:` lines of the judge tickets written in `period`, one for each mechanic
    and round."""
    found: dict[tuple[str, int], Json] = {}
    for ticket in tickets:
        if "sprint:judge" not in (ticket.get("labels") or ()):
            continue
        notes = [(c["text"], c["at"]) for c in ticket.get("comments") or ()]
        notes.append((ticket.get("close_reason") or "", ticket.get("closed_at")))
        for text, at in notes:
            if not period.holds(at):
                continue
            for mechanic, number, rest in CRITIC.findall(text):
                found[(mechanic.lower(), int(number))] = {
                    "mechanic": mechanic.lower(),
                    "round": int(number),
                    "scores": {q: score for q, score in SCORE.findall(rest)},
                }
    return [found[key] for key in sorted(found)]


def critic_scores(lines: Iterable[Json]) -> dict[str, dict[str, int]]:
    """How many passes, notes and fails each of the eight questions got."""
    out = {str(q): {"pass": 0, "note": 0, "fail": 0} for q in range(1, 9)}
    for line in lines:
        for question, score in line["scores"].items():
            out[question][score] += 1
    return out


# Dollars and quota.


def spent(since_start: Json, since_end: Json | None) -> Json:
    """What one `efficiency dollars` answer holds beyond another, by row and in total."""
    later = since_end or {"rows": [], "total": {"dollars": 0.0}}
    rows = {str(r["name"]): float(r["dollars"]) for r in since_start["rows"]}
    for row in later["rows"]:
        name = str(row["name"])
        rows[name] = rows.get(name, 0.0) - float(row["dollars"])
    total = float(since_start["total"]["dollars"]) - float(later["total"]["dollars"])
    return {
        "total": round(total, 2),
        "rows": {n: round(v, 2) for n, v in sorted(rows.items()) if round(v, 2)},
    }


def dollars(kinds: Mapping[str, Json], by_account: bool, cards: int | None) -> Json:
    """Dollars by kind of ticket and by account, and per card reached, from each kind's
    `spent`."""
    total = sum(float(found["total"]) for found in kinds.values())
    accounts: Counter[str] = Counter()
    if by_account:
        for found in kinds.values():
            accounts.update(found["rows"])
    return {
        "total": round(total, 2),
        "by_kind": {k: v["total"] for k, v in kinds.items() if v["total"]},
        "by_account": (
            {name: round(value, 2) for name, value in sorted(accounts.items())}
            if by_account
            else None
        ),
        "per_card": round(total / cards, 3) if cards else None,
    }


def week(fleet: Json, account: str, now: datetime) -> Json:
    """An account's percent of its week, and how far that is from the even line, which runs
    from 0 at the week's start to the account's stop percentage at its reset."""
    for usage in fleet["usage"]:
        if usage["provider"] != account or not str(usage["label"]).startswith("Weekly"):
            continue
        resets = str(usage["resets_at"])
        reset = (
            datetime.fromtimestamp(int(resets), UTC)
            if resets.isdigit()
            else datetime.fromisoformat(resets)
        )
        if reset <= now:
            raise Missing(f"{account}'s last reading is of a week that has ended")
        elapsed = max(1 - (reset - now) / timedelta(days=7), 0.0)
        stop = float(fleet["settings"]["providers"][account]["stop_percent"])
        used = float(usage["percent_used"])
        return {"percent": used, "from_line": round(used - stop * elapsed, 1)}
    raise Missing(f"ignite fleet has no weekly reading for {account}")


# The checks of the first days.


def checks(sprint: Json) -> dict[str, str]:
    """ "Starting without a trial" of the plan, over the sprint so far."""

    def verdict(passed: bool | None) -> str:
        if passed is None:
            return "not measured"
        return "passed" if passed else "missed"

    spending = sprint.get("dollars")
    cards = sprint.get("cards")
    lines = sprint.get("critic_lines")
    kinds = spending["by_kind"] if spending else {}
    per_card = kinds.get("cards", 0) / cards if cards and kinds.get("cards") else None
    mechanics = {line["mechanic"] for line in lines or ()}
    interface = sum(kinds.get(kind, 0) for kind in ("design", "build", "judge"))
    refusals = sprint.get("refused")
    return {
        "a card costs at most $0.15 to read and settle": verdict(
            None if per_card is None else per_card <= 0.15
        ),
        # A refusal may have another cause, which only reading it tells.
        "no landing is refused because of what the instructions said": verdict(
            None if refusals is None else not refusals
        ),
        "a mechanic costs at most $25 from design to critic": verdict(
            interface / len(mechanics) <= 25 if mechanics and interface else None
        ),
        "the critic fails something that the automated checks passed": verdict(
            any("fail" in line["scores"].values() for line in lines) if lines else None
        ),
    }


# The inputs.


def _run(command: list[str], cwd: Path) -> str:
    try:
        result = subprocess.run(
            command,
            cwd=cwd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
    except OSError as error:
        raise Missing(f"{command[0]}: {error}") from error
    if result.returncode:
        lines = (result.stderr or result.stdout).strip().splitlines()
        said = lines[0] if lines else f"exit {result.returncode}"
        raise Missing(f"{' '.join(command[:3])}: {said}")
    return result.stdout


def _parsed(text: str, source: str) -> Any:
    try:
        return json.loads(text)
    except ValueError as error:
        raise Missing(f"{source}: not JSON: {error}") from error


def read_tickets(repo: Path = paths.REPO) -> list[Json]:
    """The sprint's tickets with their comments. All tickets together are larger than the
    hub sends in one response, so this lists those with the sprint's labels and what is
    under its epics, and shows them in groups."""

    def ticket(*args: str) -> list[Json]:
        out = _run(["ignite", "ticket", *args, "--json"], repo)
        found = _parsed(out, f"ignite ticket {args[0]}")
        # `show` of a single ticket answers with that ticket alone.
        return cast(list[Json], found if isinstance(found, list) else [found])

    listed: dict[str, Json] = {}
    for label in ("sprint:proven", *(f"sprint:{kind}" for kind in KINDS)):
        for found in ticket("list", "--label", label, "--all"):
            listed[str(found["id"])] = found
    for epic in [i for i, t in listed.items() if t["type"] == "epic"]:
        for found in ticket("list", "--ancestor", epic, "--all"):
            listed[str(found["id"])] = found
    ids = list(listed)
    return [
        shown
        for first in range(0, len(ids), 50)
        for shown in ticket("show", *ids[first : first + 50], "--comments")
    ]


def read_fleet(repo: Path = paths.REPO) -> Json:
    return cast(
        Json, _parsed(_run(["ignite", "fleet", "--json"], repo), "ignite fleet")
    )


class Store:
    """The efficiency store. The first command brings it up to date."""

    def __init__(self, repo: Path = paths.REPO) -> None:
        self.repo = repo
        self.ingested = False

    def ask(self, *args: str) -> Json:
        fresh = ["--no-ingest"] if self.ingested else []
        out = _run(["just", "efficiency", *args, *fresh, "--json"], self.repo)
        self.ingested = True
        return cast(Json, _parsed(out, f"efficiency {args[0]}"))

    def dollars(self, by: str, kind: str, since: datetime) -> Json:
        return self.ask(
            "dollars",
            "--by",
            by,
            "--where",
            f"sprint:{kind}",
            "--since",
            since.astimezone(UTC).isoformat(timespec="seconds"),
        )

    def refusals(self, period: Period) -> list[tuple[str, str]]:
        start, end = (
            moment.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%S")
            for moment in (period.start, period.end)
        )
        answer = self.ask(
            "sql",
            "SELECT ticket, family FROM ignite_records WHERE verb = 'land-refusal' "
            f"AND at >= '{start}' AND at < '{end}'",
        )
        return [(str(row[0]), str(row[1])) for row in answer["rows"]]


@dataclass(frozen=True)
class Sources:
    repo: Path = paths.REPO
    sprint: Path = calendar.SPRINT
    tickets: Callable[[], list[Json]] = read_tickets
    fleet: Callable[[], Json] = read_fleet
    store: Store = field(default_factory=Store)
    filed: Callable[[], plan.Filed] = plan.filed

    def git(self, *args: str) -> str:
        return _run(["git", *args], self.repo)

    def revision(self, moment: datetime) -> str:
        """The last commit made before `moment`."""
        found = self.git(
            "rev-list", "-1", f"--before={moment.isoformat()}", "HEAD"
        ).strip()
        if not found:
            raise Missing(f"git has no commit before {moment.isoformat()}")
        return found


def _attempt(missing: list[str], name: str, read: Callable[[], Any]) -> Any:
    """What `read` returns, or None after noting that the number is missing."""
    try:
        return read()
    except Missing as error:
        missing.append(f"{name}: {error}")
        return None


def _from_git(sources: Sources, period: Period, missing: list[str]) -> Json:
    def span() -> tuple[str, str]:
        return sources.revision(period.start), sources.revision(period.end)

    found = _attempt(missing, "cards, lines and bugs by class", span)
    if found is None:
        return {"cards": None, "lines": None, "bugs": None}
    base: str = found[0]
    end: str = found[1]

    def cards() -> int:
        # A withdrawn draft deletes its file, which is not a card reached.
        return cards_reached(
            sources.git(
                "diff",
                "-U0",
                "-M",
                "--diff-filter=MR",
                f"-G{PROVISIONAL}",
                base,
                end,
                "--",
                "engine/cards",
            )
        )

    return {
        "cards": _attempt(missing, "cards reached", cards),
        "lines": _attempt(
            missing,
            "lines added and removed",
            lambda: lines_changed(
                sources.git(
                    "diff", "--numstat", "--no-renames", base, end, "--", *CHANGED
                )
            ),
        ),
        "bugs": _attempt(
            missing,
            "bugs by class",
            lambda: bug_classes(sources.git("diff", "-U0", base, end, "--", HISTORY)),
        ),
    }


def _dollars(
    sources: Sources,
    period: Period,
    now: datetime,
    cards: int | None,
    missing: list[str],
) -> Json | None:
    def of(by: str) -> dict[str, Json]:
        return {
            kind: spent(
                sources.store.dollars(by, kind, period.start),
                (
                    sources.store.dollars(by, kind, period.end)
                    if period.end < now
                    else None
                ),
            )
            for kind in KINDS
        }

    try:
        kinds = of("account")
        by_account = True
        if {name for found in kinds.values() for name in found["rows"]} == {"unknown"}:
            missing.append("dollars by account: the efficiency store has no account")
            by_account = False
    except Missing as error:
        missing.append(f"dollars by account: {error}")
        by_account = False
        kinds = _attempt(missing, "dollars", lambda: of("class"))
        if kinds is None:
            return None
    return dollars(kinds, by_account, cards)


def _filed(sources: Sources) -> plan.Filed:
    try:
        return sources.filed()
    except bugs.TicketError as error:
        raise Missing(str(error)) from error


def gather(sources: Sources, number: int | None, now: datetime) -> Json:
    schedule = calendar.days(sources.sprint)
    start = calendar.start(sources.sprint)
    number = number or current_day(start, len(schedule), now)
    if number not in {day.number for day in schedule}:
        raise ValueError(f"the calendar has no day {number}")
    spans: tuple[Period, Period] = periods(start, number)
    day: Period = spans[0]
    sofar: Period = spans[1]
    missing: list[str] = []
    every = _attempt(
        missing, "reverted and refused landings, critic scores", sources.tickets
    )
    # A child without a label of its own is the sprint's through its parent.
    tickets: list[Json] | None = None if every is None else sprint_tickets(every)
    held = _attempt(missing, "filed days", lambda: _filed(sources))
    sizes = calendar_size(schedule, number, {} if held is None else held.lists)

    def measure(period: Period, size: int) -> Json:
        found = _from_git(sources, period, missing)
        found["size"] = size
        found["dollars"] = _dollars(sources, period, now, found["cards"], missing)
        found["reverted"] = None
        found["refused"] = None
        found["critic_lines"] = None
        if tickets is not None:
            found["reverted"] = reverted(tickets, period)
            found["critic_lines"] = critic_lines(tickets, period)
            found["refused"] = _attempt(
                missing,
                "refused landings",
                lambda: refused(sources.store.refusals(period), tickets),
            )
        lines = found["critic_lines"]
        found["critic"] = None if lines is None else critic_scores(lines)
        found["repeated"] = None if found["bugs"] is None else repeated(found["bugs"])
        return found

    report: Json = {"day": number, "today": measure(day, sizes[0])}
    report["sprint"] = measure(sofar, sizes[1])

    def provisional() -> int:
        try:
            out = sources.git(
                "grep",
                "-l",
                "-E",
                PROVISIONAL,
                sources.revision(day.end),
                "--",
                "engine/cards",
            )
        except Missing as error:
            # `git grep` exits 1 and says nothing when no file matches.
            if str(error).endswith("exit 1"):
                return 0
            raise
        return len(out.splitlines())

    report["provisional"] = _attempt(missing, "provisional cards left", provisional)
    fleet: Json | None = _attempt(missing, "accounts' weeks", sources.fleet)
    report["weeks"] = {
        account: (
            None
            if fleet is None
            else _attempt(missing, "week", lambda: week(fleet, account, now))
        )
        for account in ACCOUNTS
    }

    def words() -> Json:
        path = sources.repo / WORDS
        if not path.exists():
            raise Missing(f"{WORDS} does not exist")
        return prompt_words(path.read_text(encoding="utf-8"))

    report["words"] = _attempt(missing, "words per prompt", words)
    report["checks"] = checks(report["sprint"])
    # The day and the sprint meet most causes twice.
    report["missing"] = list(dict.fromkeys(missing))
    return report


def _period_text(found: Json) -> list[str]:
    def known(value: object, text: Callable[[], str]) -> str:
        return "missing" if value is None else text()

    def counted(counts: Mapping[str, object]) -> str:
        return ", ".join(f"{k} {v}" for k, v in counts.items()) or "none"

    cards: int | None = found["cards"]
    spending: Json | None = found["dollars"]
    out = [
        f"  cards reached: {known(cards, lambda: str(cards))} of {found['size']}",
    ]
    if spending is None:
        out.append("  dollars: missing")
    else:
        accounts: Mapping[str, float] | None = spending["by_account"]
        per_card = spending["per_card"]
        out += [
            f"  dollars: {spending['total']:.2f}"
            + ("" if per_card is None else f", {per_card:.3f} per card"),
            f"  by account: {known(accounts, lambda: counted(accounts or {}))}",
            f"  by kind of ticket: {counted(spending['by_kind'])}",
        ]
    refusals: Mapping[str, int] | None = found["refused"]
    reverts: list[str] | None = found["reverted"]
    out.append(
        f"  landings refused: {known(refusals, lambda: counted(refusals or {}))}"
    )
    out.append(
        f"  landings reverted: {known(reverts, lambda: ', '.join(reverts or []) or 'none')}"
    )
    bugs: Mapping[str, int] | None = found["bugs"]
    out.append(f"  bugs by class: {known(bugs, lambda: counted(bugs or {}))}")
    if found["repeated"]:
        out.append(f"  three or more: {', '.join(found['repeated'])}")
    scores = found["critic"]
    if scores is None:
        out.append("  critic scores: missing")
    elif not found["critic_lines"]:
        out.append("  critic scores: none")
    else:
        out.append("  critic scores by question (pass/note/fail):")
        out.append(
            "    "
            + "  ".join(
                f"{q}: {s['pass']}/{s['note']}/{s['fail']}" for q, s in scores.items()
            )
        )
    lines: Mapping[str, tuple[int, int]] | None = found["lines"]
    changed = known(
        lines,
        lambda: ", ".join(f"{d} +{a} -{r}" for d, (a, r) in (lines or {}).items()),
    )
    out.append(f"  lines: {changed}")
    return out


def text(report: Json) -> str:
    out = [f"Day {report['day']}", *_period_text(report["today"])]
    out += ["", "Sprint so far", *_period_text(report["sprint"])]
    left = report["provisional"]
    out.append(f"  provisional cards left: {'missing' if left is None else left}")
    out += ["", "Accounts' weeks"]
    for account, found in report["weeks"].items():
        out.append(
            f"  {account}: missing"
            if found is None
            else f"  {account}: {found['percent']:g}% used, "
            f"{found['from_line']:+g} points from the even line"
        )
    words = report["words"]
    if words is not None:
        longest = ", ".join(f"{k} {v}" for k, v in words["longest"].items())
        out += [
            "",
            f"Words per prompt: {words['mean']} over {words['prompts']} prompts; "
            f"most: {longest}",
        ]
    out += ["", "Checks of the first days"]
    out += [f"  {verdict}: {name}" for name, verdict in report["checks"].items()]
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
