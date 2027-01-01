"""`just sprint plan`: a day of the calendar as card batches, and the tickets that work it.

`plan <day>` prints the day's cards by batch and level of depth. `--batch` writes the operations
that `ignite ticket batch` files: the day's epic, its tickets and its two tickets of the epic
for shared work. `--start` writes the sprint's epic, the shared work, the scheduled steward and
days 1 to 3 instead. `--finish` moves what is open after day 31 out of the sprint (`finish.py`).

Each ticket carries the time before which no worker gets it. Every command reads what is filed
and writes only what is missing: a ticket is known by its title. A day with an epic keeps the
cards that its epic lists, so no card is in two batches.
"""

from __future__ import annotations

import argparse
import json
import re
import string
import subprocess
import sys
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass, field
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import Any, cast

from .. import bugs, card_files, card_store, paths
from . import calendar, depth, finish, opening
from .opening import Batch

Json = card_store.Json
TEMPLATES: Path = Path(__file__).parent / "templates"
PLAN: Path = paths.REPO / "docs" / "proven-sprint.md"
EPIC = "Proven Sprint"
SHARED_TITLE = f"{EPIC}: shared work"
BATCH_HEADING: re.Pattern[str] = re.compile(
    r"^## cards-\d+\. Batch \d+, (\w+), \d+ cards$", re.M
)
DAY_TITLE: re.Pattern[str] = re.compile(rf"{EPIC}, day (\d+): ")
# The labels that keep the sprint in the cloud and on its two accounts. Tickets inherit them.
ROUTING: tuple[str, ...] = (
    "sprint:proven",
    "machine:cloud",
    *(
        f"no-provider:{provider}"
        for provider in ("claude", "claude-api", "codex", "agy-claude", "agy-gemini")
    ),
)
# The accounts of `--pin-accounts`, in the proportion their tickets take.
ACCOUNTS: tuple[str, ...] = ("claude-b", "claude-b", "claude-c")
# Each kind's labels beside `sprint:<kind>`, and its estimate in agent minutes.
KINDS: dict[str, tuple[tuple[str, ...], int]] = {
    "design": (("tier:high", "operator-tier"), 90),
    "vocabulary": (("tier:light",), 60),
    "cards": (("tier:light",), 60),
    "oracle": (("tier:light",), 60),
    "coverage": (("tier:light",), 60),
    "audit": (("tier:light",), 90),
    "close": (("tier:light",), 20),
    "steward": (("tier:light",), 30),
}
# The design sections every day shares, and the headings of the plan that hold them.
SHARED: tuple[tuple[str, str], ...] = (
    ("principles", "Principles"),
    ("critic", "How a design is judged"),
    ("arena", "Arena comes first"),
    ("verdicts", "A verdict for each interaction"),
    ("reading", "Reading a card"),
    ("bug-questions", "The question after each bug"),
)
# The days that have no design of their own: one design of the shared work covers their
# everyday keywords.
EVERYDAY_DAYS: tuple[int, ...] = (1, 2)
EVERYDAY = (
    "defender",
    "ascend",
    "first strike",
    "double strike",
    "vigilance",
    "menace",
    "deathtouch",
)
# The days of the sprint after which depth is audited.
AUDITS: tuple[int, ...] = (6, 13)


@dataclass(frozen=True)
class Times:
    """When each kind of ticket may start, from the start of the sprint. Nothing starts before
    it, and only the sample and the design of day 3 start before the first morning."""

    start: datetime

    @property
    def review_of_the_night(self) -> datetime:
        return self.start + timedelta(hours=8)

    @property
    def morning(self) -> datetime:
        return self.start + timedelta(hours=10)

    def day(self, number: int) -> datetime:
        return self.start + timedelta(days=number - 1)

    def design(self, number: int) -> datetime:
        return max(self.start, self.day(number - 2))

    def building(self, number: int) -> datetime:
        """The vocabulary, the builds and the review of a day."""
        return max(self.morning, self.day(number - 1))

    def working(self, number: int) -> datetime:
        """The cards of a day, its close, its oracle gaps and its coverage."""
        return max(self.morning, self.day(number))

    @property
    def everyday(self) -> datetime:
        """Thursday at 7:00 AM, when the second account starts its week."""
        return self.start + timedelta(days=3, hours=9)


@dataclass(frozen=True)
class Filed:
    """What Ignite already holds of the sprint."""

    # The sprint's epic, or None before `--start` was filed.
    epic: str | None = None
    # The days that have an epic.
    days: frozenset[int] = frozenset()
    # The cards that the epics of days still open list.
    cards: frozenset[str] = frozenset()
    # The cards that each day's epic lists, of closed days too.
    lists: dict[int, tuple[str, ...]] = field(default_factory=dict)
    # Each ticket of the sprint by its title.
    tickets: Mapping[str, str] = field(default_factory=dict)
    # The design of each day's epic.
    designs: Mapping[int, str] = field(default_factory=dict)
    # The days whose epic is closed.
    closed: frozenset[int] = frozenset()


def listed_cards(design: str) -> Iterable[str]:
    """The cards that the card sections of a day epic's design name."""
    batch = False
    for line in design.splitlines():
        if line.startswith("## "):
            batch = line.startswith("## cards-")
        elif batch and line.startswith("- "):
            yield line[2:]


def filed_batches(design: str) -> list[Batch]:
    """The batches that a day epic's design lists."""
    parts = BATCH_HEADING.split(design)[1:]
    return [
        Batch(level, tuple(listed_cards(f"## cards-\n{body}")))
        for level, body in zip(parts[::2], parts[1::2])
    ]


def filed(run: Callable[..., Any] = bugs.ignite_ticket) -> Filed:
    listed = run("list", "--label", "sprint:proven", "--all")
    epics = [t for t in listed if t["type"] == "epic" and t["title"] == EPIC]
    if not epics:
        return Filed()
    tickets: dict[str, str] = {t["title"]: t["id"] for t in listed}
    days: set[int] = set()
    closed: set[int] = set()
    cards: set[str] = set()
    lists: dict[int, tuple[str, ...]] = {}
    designs: dict[int, str] = {}
    for ticket in run("list", "--parent", epics[0]["id"], "--all"):
        tickets[ticket["title"]] = ticket["id"]
        found = DAY_TITLE.match(ticket["title"])
        if found or ticket["title"] == SHARED_TITLE:
            for child in run("list", "--parent", ticket["id"], "--all"):
                tickets[child["title"]] = child["id"]
        if found:
            number = int(found[1])
            days.add(number)
            designs[number] = run("show", ticket["id"])["design"]
            lists[number] = tuple(listed_cards(designs[number]))
            if ticket["status"] == "closed":
                closed.add(number)
            else:
                cards.update(lists[number])
    return Filed(
        epics[0]["id"],
        frozenset(days),
        frozenset(cards),
        lists,
        tickets,
        designs,
        frozenset(closed),
    )


def staging_commit() -> str:
    """The commit of `origin/staging`, fetched now."""
    for command in (("fetch", "origin", "staging"), ("rev-parse", "origin/staging")):
        done = subprocess.run(
            ["git", *command],
            cwd=paths.REPO,
            capture_output=True,
            text=True,
            check=False,
        )
        if done.returncode:
            raise ValueError(f"git {command[0]}: {done.stderr.strip()}")
    return done.stdout.strip()


# Named outside `Sources`, whose field `bugs` hides the module.
TICKET_COMMAND: Callable[..., Any] = bugs.ignite_ticket


@dataclass(frozen=True)
class Sources:
    cards: Path = card_files.CARDS
    store: Path = card_store.STORE
    bugs: Path = depth.BUGS
    allowlist: Path = depth.ALLOWLIST
    checked: Path = depth.CHECKED
    sprint: Path = calendar.SPRINT
    plan: Path = PLAN
    filed: Callable[[], Filed] = field(default=filed)
    commit: Callable[[], str] = field(default=staging_commit)
    tickets: Callable[..., Any] = field(default=TICKET_COMMAND)

    def pool(self) -> depth.Pool:
        return depth.read(
            self.cards,
            self.store,
            self.bugs,
            self.allowlist,
            self.checked,
            self.sprint,
        )


def chunks(groups: Iterable[list[str]], size: int) -> list[list[str]]:
    """Batches of at most `size` cards, keeping each group whole where that leaves no batch
    under half full."""
    out: list[list[str]] = []
    current: list[str] = []
    for group in groups:
        if len(current) + len(group) > size and len(current) >= size // 2:
            out.append(current)
            current = []
        current = current + group
        while len(current) > size:
            out.append(current[:size])
            current = current[size:]
    if current:
        out.append(current)
    return out


def batches(
    day: calendar.Day,
    names: Iterable[str],
    pool: depth.Pool,
    sizes: Mapping[str, int],
) -> list[Batch]:
    """The day's cards by level, each batch of one level, cards that share a mechanic
    together."""
    groups: dict[str, dict[str, list[str]]] = {level: {} for level in depth.LEVELS}
    for name in sorted(names):
        mechanics = calendar.mechanics_of(pool.records[name])
        lead = min(
            mechanics & set(day.mechanics) or mechanics,
            key=lambda m: (pool.facts.carriers.get(m, 0), m),
            default="",
        )
        groups[pool.level(name)].setdefault(lead, []).append(name)
    return [
        Batch(level, tuple(cards))
        for level, found in groups.items()
        for cards in chunks(
            (found[lead] for lead in sorted(found)),
            sizes[level],
        )
    ]


def schedule(
    numbers: Iterable[int], sources: Sources, held: Filed
) -> list[tuple[calendar.Day, list[Batch]]]:
    """The batches of these days: those its epic lists for a day that has one, and else the
    cards placed among the days that have none."""
    wanted = list(numbers)
    every = {d.number: d for d in calendar.days(sources.sprint)}
    if unknown := [n for n in wanted if n not in every]:
        raise ValueError(f"day {unknown[0]} is not in the calendar")
    found = {n: filed_batches(held.designs[n]) for n in wanted if n in held.days}
    if len(found) < len(wanted):
        open_days = tuple(d for n, d in every.items() if n not in held.days)
        pool = sources.pool()
        records = {
            name: record
            for name, record in pool.provisional().items()
            if name not in held.cards
        }
        placed = calendar.placement(
            records, open_days, pool.level, lists={}, path=sources.sprint
        ).cards
        sizes = calendar.batch_sizes(sources.sprint)
        first: list[Batch] = []
        if 1 in wanted and 1 not in held.days:
            first = opening.sample(placed, pool, sizes)
            placed = opening.trade(placed, first, every[1].mechanics, pool)
        for n in wanted:
            if n not in held.days:
                rest = batches(every[n], placed[n], pool, sizes)
                found[n] = [*(first if n == 1 else []), *rest]
    return [(every[n], found[n]) for n in wanted]


def listing(day: calendar.Day, found: list[Batch]) -> str:
    total = sum(len(batch.cards) for batch in found)
    lines = [f"Day {day.number}: {day.family}, {total} cards"]
    for number, batch in enumerate(found, 1):
        lines.append(f"\nBatch {number}, {batch.level}, {len(batch.cards)} cards")
        lines.extend(f"  {name}" for name in batch.cards)
    return "\n".join(lines)


def section(text: str, heading: str) -> str:
    """The body of the plan's `### heading`."""
    found = re.search(
        rf"^### {re.escape(heading)}\n(.*?)(?=^#{{1,3}} |\Z)", text, re.M | re.S
    )
    if found is None:
        raise ValueError(f"the plan has no section `### {heading}`")
    return found[1].strip()


def shared_design(plan: Path) -> list[str]:
    text = plan.read_text(encoding="utf-8")
    return [f"## {key}. {title}\n\n{section(text, title)}" for key, title in SHARED]


def template(kind: str, **values: object) -> str:
    text = (TEMPLATES / f"{kind}.md").read_text(encoding="utf-8")
    return string.Template(text).substitute({k: str(v) for k, v in values.items()})


def deferred(until: datetime) -> Json:
    """The field that keeps a ticket from any worker until `until`."""
    return {"defer_until": until.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")}


class Ops:
    """The operations of one batch file: the tickets that `held` doesn't have yet."""

    def __init__(self, pin: bool, held: Mapping[str, str]) -> None:
        self.ops: list[Json] = []
        self.pin = pin
        self.pinned = 0
        self.held = held

    def create(
        self,
        fields: Json,
        parent: str | None = None,
        deps: Iterable[str] = (),
    ) -> str:
        """Adds a ticket and returns the name later operations use for it. A ticket that is
        filed already is not added, and its ID is returned."""
        if (found := self.held.get(str(fields["title"]))) is not None:
            return found
        if self.pin and fields.get("type") != "epic":
            account = ACCOUNTS[self.pinned % len(ACCOUNTS)]
            fields["labels"] = [
                *cast(list[str], fields["labels"]),
                f"provider:{account}",
            ]
            self.pinned += 1
        op: Json = {"op": "create", "fields": {"status": "open", **fields}}
        if parent is not None:
            op["parent"] = parent
        if wanted := [{"on": on} for on in deps]:
            op["deps"] = wanted
        self.ops.append(op)
        return f"${len(self.ops) - 1}"

    def ticket(
        self,
        kind: str,
        title: str,
        body: str,
        acceptance: str,
        parent: str | None,
        deps: Iterable[str] = (),
        sections: Iterable[str] = (),
        until: datetime | None = None,
        extra: Json | None = None,
    ) -> str:
        """Adds a ticket of this kind, which no worker gets before `until`."""
        labels, estimate = KINDS[kind]
        fields: Json = {
            "title": title,
            "type": "task",
            "priority": 2,
            "body": body,
            "acceptance": acceptance,
            "labels": [
                f"sprint:{kind}",
                *labels,
                *(f"design:{key}" for key in sections),
            ],
            "estimate_minutes": estimate,
            **({} if until is None else deferred(until)),
            **(extra or {}),
        }
        return self.create(fields, parent, deps)


def common(plan: Path) -> str:
    """The design of the sprint's epic and of the epic for shared work."""
    rules = (
        "## common. Rules for every ticket of the sprint\n\nThe plan is "
        "`docs/proven-sprint.md`, and the `proven` skill has the steps of each kind."
    )
    return "\n\n".join([rules, *shared_design(plan)])


def shared_epic(ops: Ops, sources: Sources, parent: str) -> str:
    return ops.create(
        {
            "title": SHARED_TITLE,
            "type": "epic",
            "priority": 2,
            "body": "Guards over classes of bugs, oracle gaps and other work of no one day.",
            "acceptance": "Its tickets are done.",
            "design": common(sources.plan),
        },
        parent,
    )


def day_tickets(
    ops: Ops,
    day: calendar.Day,
    found: list[Batch],
    parent: str,
    shared: str,
    plan: Path,
    times: Times,
) -> None:
    """The day's epic and its tickets, and its two tickets of the epic for shared work."""
    n, family = day.number, day.family
    themes = [
        "cards with no mechanic" if theme == calendar.NONE else theme
        for theme in day.themes
    ]
    sections = [
        f"## common. Day {n}: {family}\n\nThe plan is `docs/proven-sprint.md`. Mechanics that "
        f"lead the day: {', '.join(day.mechanics) or 'none'}. Themes: "
        f"{', '.join(themes) or 'none'}.",
        *shared_design(plan),
    ]
    for number, batch in enumerate(found, 1):
        names = "\n".join(f"- {name}" for name in batch.cards)
        sections.append(
            f"## cards-{number}. Batch {number}, {batch.level}, "
            f"{len(batch.cards)} cards\n\n{names}"
        )
    count = sum(len(batch.cards) for batch in found)
    epic = ops.create(
        {
            "title": f"{EPIC}, day {n}: {family}",
            "type": "epic",
            "priority": 2,
            "body": f"Day {n} of the Proven Sprint: the family {family}, {count} cards.",
            "acceptance": "Each card on its lists is reached (read at its level, its line "
            "gone, and everything that is left has a ticket) or has moved to a named day. A "
            "filed repair doesn't stand in for reading a card.",
            "design": "\n\n".join(sections),
        },
        parent,
    )
    values: Json = {"day": n, "family": family}
    waits: list[str] = []
    if n not in EVERYDAY_DAYS:
        builds = deferred(times.building(n))["defer_until"]
        waits.append(
            ops.ticket(
                "design",
                f"Day {n}: design {family}",
                template(
                    "design",
                    what=f"the family {family} for day {n} of the Proven Sprint",
                    builds=builds,
                    review=builds,
                ),
                "Every mechanic of the family has a record and a level, and its builds "
                "and review are filed.",
                epic,
                sections=("principles", "critic", "arena", "verdicts"),
                until=times.design(n),
            )
        )
    # The cards of day 1 start at once, so no vocabulary can be ready for them.
    vocabulary: list[str] = []
    if n > 1:
        vocabulary.append(
            ops.ticket(
                "vocabulary",
                f"Day {n}: one spelling for each idea of {family}",
                template("vocabulary", **values),
                "Each clause of the family has one spelling.",
                epic,
                sections=("common",),
                until=times.building(n),
            )
        )
    waits += vocabulary
    for number, batch in enumerate(found, 1):
        sampled = n == 1 and number <= len(opening.LEVELS)
        waits.append(
            ops.ticket(
                "cards",
                f"Day {n}: cards {number} of {len(found)} ({batch.level})",
                template(
                    "cards",
                    **values,
                    batch=number,
                    level=batch.level,
                    count=len(batch.cards),
                ),
                "Each card is read at its level, its line is gone, and each fault is fixed "
                "or filed.",
                epic,
                deps=vocabulary,
                sections=(f"cards-{number}", "reading"),
                until=times.start if sampled else times.working(n),
            )
        )
    before = len(ops.ops)
    close = ops.ticket(
        "close",
        f"Day {n}: close",
        template("close", **values),
        "The day's numbers are recorded, and what slipped has moved to a named day.",
        epic,
        deps=waits,
        sections=("common",),
        until=times.working(n),
    )
    if len(ops.ops) == before:
        # The close is filed already: it must wait for what this batch adds.
        for new in waits:
            if new.startswith("$"):
                op: Json = {"op": "dep_add", "id": close, "on": new}
                ops.ops.append(op)
    for kind, title, done in (
        ("oracle", "oracle gaps", "The largest causes of oracle gaps are closed."),
        ("coverage", "scenario coverage", "Cards that missed mistakes catch them."),
    ):
        ops.ticket(
            kind,
            f"Day {n}: {title}",
            template(kind, **values),
            f"{done} The note names the cause, the cards it freed and the count left.",
            shared,
            until=times.working(n),
        )


def sprint_tickets(ops: Ops, sources: Sources, times: Times) -> tuple[str, str]:
    """The sprint's epic, the shared work and the steward. Returns the two epics."""
    body = "Settle every provisional card. The plan is `docs/proven-sprint.md`."
    if EPIC not in ops.held:
        body += f"\n\nStarting commit: {sources.commit()}"
    epic = ops.create(
        {
            "title": EPIC,
            "type": "epic",
            "priority": 1,
            "body": body,
            "acceptance": "Every card that had a `// Provisional` line at the starting "
            "commit is accounted for: settled, reached with its open items by kind, or "
            "withdrawn. Every open item has a ticket. Cards that landed with a line after "
            "that commit are counted apart.",
            "design": common(sources.plan),
            "labels": list(ROUTING),
        }
    )
    shared = shared_epic(ops, sources, epic)
    ops.ticket(
        "steward",
        f"{EPIC}: daily steward",
        template("steward", run="This is the daily run."),
        "The day is measured, the day three days ahead is filed and the notes are "
        "rewritten.",
        None,
        extra={
            "type": "meta",
            "every_hours": 24,
            "labels": [*ROUTING, "sprint:steward", "tier:light"],
        },
    )
    ops.ticket(
        "steward",
        f"{EPIC}: the steward's extra run of Monday morning",
        template(
            "steward",
            run='This is the extra run: follow "Monday, January 4, 6:00 AM" of steward.md.',
        ),
        "The first batches that finished are compared with the plan.",
        epic,
        until=times.review_of_the_night,
    )
    for days in AUDITS:
        when = times.start + timedelta(days=days)
        date = f"{when:%b} {when.day}"
        ops.ticket(
            "audit",
            f"{EPIC}: audit of depth, {date}",
            template("audit", date=date),
            "100 cards were read again at Deep, and the note counts the faults found.",
            shared,
            until=when,
        )
    at = deferred(times.everyday)["defer_until"]
    ops.ticket(
        "design",
        "Days 1 and 2: design the everyday keywords",
        template(
            "design",
            what=f"the everyday keywords of days 1 and 2 of the Proven Sprint "
            f"({', '.join(EVERYDAY)}), whose builds and review go under this epic",
            builds=at,
            review=at,
        ),
        "Each of the seven keywords has a record and a level, and their builds and review "
        "are filed.",
        shared,
        sections=("principles", "critic", "arena", "verdicts"),
        until=times.everyday,
    )
    return epic, shared


def operations(
    day: int | None, start: bool, pin: bool, sources: Sources
) -> tuple[list[Json], list[str]]:
    """The batch file's operations, and the listing of each day they file."""
    held = sources.filed()
    ops = Ops(pin, held.tickets)
    times = Times(calendar.start(sources.sprint))
    if start:
        days = schedule((1, 2, 3), sources, held)
        parent, shared = sprint_tickets(ops, sources, times)
    else:
        if day is None:
            raise ValueError("name a day, or give --start")
        if held.epic is None:
            raise ValueError("the sprint's epic is not filed yet: file --start first")
        days = schedule((day,), sources, held)
        parent = held.epic
        shared = shared_epic(ops, sources, parent)
    for found, parts in days:
        if found.number not in held.closed:
            day_tickets(ops, found, parts, parent, shared, sources.plan, times)
    return ops.ops, [listing(found, parts) for found, parts in days]


def run(args: argparse.Namespace, sources: Sources = Sources()) -> int:
    try:
        if args.finish:
            if args.batch is None or args.start or args.day is not None:
                raise ValueError("give --finish only --batch")
            if (sprint := sources.filed().epic) is None:
                raise ValueError("the sprint's epic is not filed")
            ops, told = finish.operations(sprint, sources.tickets)
            write(args.batch, ops)
            print(told)
            return 0
        if args.batch is None:
            if args.start or args.pin_accounts or args.day is None:
                raise ValueError(
                    "name a day to print, or give --batch to write tickets"
                )
            ((day, found),) = schedule((args.day,), sources, sources.filed())
            print(listing(day, found))
            return 0
        ops, listings = operations(args.day, args.start, args.pin_accounts, sources)
    except (ValueError, bugs.TicketError) as error:
        print(f"sprint plan: {error}", file=sys.stderr)
        return 1
    write(args.batch, ops)
    print("\n\n".join(listings))
    if not ops:
        print("\nNothing is missing.")
        return 0
    print(
        f"\nWrote {len(ops)} operations to {args.batch}: ignite ticket batch {args.batch}"
    )
    if args.start:
        print(
            "The steward's copies fall due at the time of day its ticket is filed: file "
            "this on Sunday at 8:00 PM Pacific."
        )
    return 0


def write(batch: Path, ops: list[Json]) -> None:
    batch.write_text(
        json.dumps({"ops": ops}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
    )


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("plan", help="a day's card batches and their tickets")
    parser.add_argument("day", type=int, nargs="?", help="the day of the calendar")
    parser.add_argument(
        "--batch", type=Path, help="write `ignite ticket batch` operations"
    )
    parser.add_argument(
        "--start",
        action="store_true",
        help="write the sprint's epic, its steward and days 1 to 3",
    )
    parser.add_argument(
        "--pin-accounts",
        action="store_true",
        help="name claude-b or claude-c on each ticket, two to one",
    )
    parser.add_argument(
        "--finish",
        action="store_true",
        help="move what is open after day 31 to a standalone epic",
    )
    parser.set_defaults(func=run)
