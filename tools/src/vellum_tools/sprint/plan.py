"""`just sprint plan`: a day of the calendar as card batches, and the tickets that work it.

`plan <day>` prints the day's cards by batch and level of depth. `--batch` writes the operations
that `ignite ticket batch` files: the day's epic and its tickets. `--start` writes the sprint's
epic, the shared work, the scheduled steward and days 1 to 3 instead.

A card whose name a day epic already lists stays there, and a day with an epic takes no more
cards, so no card is in two batches.
"""

from __future__ import annotations

import argparse
import json
import re
import string
import sys
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass, field, replace
from datetime import UTC, datetime, timedelta
from pathlib import Path
from typing import Any, cast

from .. import bugs, card_files, card_store, paths
from . import calendar, depth

Json = card_store.Json
TEMPLATES: Path = Path(__file__).parent / "templates"
PLAN: Path = paths.REPO / "docs" / "proven-sprint.md"
EPIC = "Proven Sprint"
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
    "close": (("tier:light",), 20),
    "steward": (("tier:light",), 30),
}
# The design sections every day shares, and the headings of the plan that hold them.
SHARED: tuple[tuple[str, str], ...] = (
    ("principles", "Principles"),
    ("critic", "How a design is judged"),
    ("reading", "Reading a card"),
    ("bug-questions", "The question after each bug"),
)
# The extra run of the steward after the first night.
MONDAY: timedelta = timedelta(hours=8)


@dataclass(frozen=True)
class Batch:
    level: str
    cards: tuple[str, ...]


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


def listed_cards(design: str) -> Iterable[str]:
    """The cards that the card sections of a day epic's design name."""
    batch = False
    for line in design.splitlines():
        if line.startswith("## "):
            batch = line.startswith("## cards-")
        elif batch and line.startswith("- "):
            yield line[2:]


def filed(run: Callable[..., Any] = bugs.ignite_ticket) -> Filed:
    listed = run("list", "--label", "sprint:proven", "--all")
    epics = [t for t in listed if t["type"] == "epic" and t["title"] == EPIC]
    if not epics:
        return Filed()
    days: set[int] = set()
    cards: set[str] = set()
    lists: dict[int, tuple[str, ...]] = {}
    for ticket in run("list", "--parent", epics[0]["id"], "--all"):
        if found := DAY_TITLE.match(ticket["title"]):
            days.add(int(found[1]))
            listed_there = tuple(listed_cards(run("show", ticket["id"])["design"]))
            lists[int(found[1])] = listed_there
            if ticket["status"] != "closed":
                cards.update(listed_there)
    return Filed(epics[0]["id"], frozenset(days), frozenset(cards), lists)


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
    """The batches of these days, placed among the days that have no epic yet."""
    wanted = list(numbers)
    open_days = tuple(
        d for d in calendar.days(sources.sprint) if d.number not in held.days
    )
    by_number = {d.number: d for d in open_days}
    for number in wanted:
        if number not in by_number:
            why = (
                "has an epic already"
                if number in held.days
                else "is not in the calendar"
            )
            raise ValueError(f"day {number} {why}")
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
    return [
        (by_number[n], batches(by_number[n], placed[n], pool, sizes)) for n in wanted
    ]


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
    """The operations of one batch file."""

    def __init__(self, pin: bool) -> None:
        self.ops: list[Json] = []
        self.pin = pin
        self.pinned = 0

    def create(
        self,
        fields: Json,
        parent: str | None = None,
        deps: Iterable[str] = (),
    ) -> str:
        """Adds a ticket and returns the name later operations use for it."""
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
        parked: bool = False,
        extra: Json | None = None,
    ) -> str:
        """Adds a ticket of this kind. A `parked` one waits until the steward opens it."""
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
            **({"allocation": 0} if parked else {}),
            **(extra or {}),
        }
        return self.create(fields, parent, deps)


def day_tickets(
    ops: Ops,
    day: calendar.Day,
    found: list[Batch],
    parent: str,
    plan: Path,
    begins: datetime | None,
) -> None:
    """The day's epic and its tickets. `begins` is the start of the sprint when it is being
    filed: what runs on the first night is then three batches of day 1, one of each level, and
    the design of day 3, all deferred to that time; the steward opens the rest.
    """
    start = begins is not None
    at_start = None if begins is None else deferred(begins)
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
            "acceptance": "Every card listed lost its provisional line, or has a repair.",
            "design": "\n\n".join(sections),
        },
        parent,
    )
    values: Json = {"day": n, "family": family}
    design = ops.ticket(
        "design",
        f"Day {n}: design {family}",
        template("design", **values),
        "Every mechanic of the family has a record and a level, and its builds are filed.",
        epic,
        sections=("principles", "critic"),
        parked=start and n != 3,
        extra=at_start if n == 3 else None,
    )
    vocabulary = ops.ticket(
        "vocabulary",
        f"Day {n}: one spelling for each idea of {family}",
        template("vocabulary", **values),
        "Each clause of the family has one spelling.",
        epic,
        sections=("common",),
        parked=start,
    )
    opened: set[str] = set()
    cards: list[str] = []
    for number, batch in enumerate(found, 1):
        first_night = start and n == 1 and batch.level not in opened
        if first_night:
            opened.add(batch.level)
        cards.append(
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
                # The first night has no vocabulary to wait for.
                deps=() if first_night else (vocabulary,),
                sections=(f"cards-{number}", "reading"),
                parked=start and n == 1 and not first_night,
                extra=at_start if first_night else None,
            )
        )
    ops.ticket(
        "close",
        f"Day {n}: close",
        template("close", **values),
        "The day's numbers are recorded, and what slipped has moved to a named day.",
        epic,
        deps=(design, vocabulary, *cards),
        sections=("common",),
    )


def sprint_tickets(ops: Ops, sources: Sources) -> str:
    """The sprint's epic, the shared work and the steward. Returns the epic."""
    common = (
        "## common. Rules for every ticket of the sprint\n\nThe plan is "
        "`docs/proven-sprint.md`, and the `proven` skill has the steps of each kind."
    )
    epic = ops.create(
        {
            "title": EPIC,
            "type": "epic",
            "priority": 1,
            "body": "Settle every provisional card. The plan is `docs/proven-sprint.md`.",
            "acceptance": "No card file has a `// Provisional` line.",
            "design": "\n\n".join([common, *shared_design(sources.plan)]),
            "labels": list(ROUTING),
        }
    )
    ops.create(
        {
            "title": f"{EPIC}: shared work",
            "type": "epic",
            "priority": 2,
            "body": "Guards over classes of bugs, oracle gaps and other work of no one day.",
            "acceptance": "Its tickets are done.",
            "design": common,
        },
        epic,
    )
    ops.ticket(
        "steward",
        f"{EPIC}: daily steward",
        template("steward", run="This is the daily run."),
        "The day is measured, the day after next is filed and the notes are rewritten.",
        None,
        extra={
            "type": "meta",
            "every_hours": 24,
            "labels": [*ROUTING, "sprint:steward", "tier:light"],
        },
    )
    monday = calendar.start(sources.sprint) + MONDAY
    ops.ticket(
        "steward",
        f"{EPIC}: the steward's extra run of Monday morning",
        template(
            "steward",
            run='This is the extra run: follow "Monday, January 4, 6:00 AM" of steward.md.',
        ),
        "The first three batches are compared, and the rest of day 1 is open.",
        epic,
        extra=deferred(monday),
    )
    return epic


def operations(
    day: int | None, start: bool, pin: bool, sources: Sources
) -> tuple[list[Json], list[str]]:
    """The batch file's operations, and the listing of each day they file."""
    held = sources.filed()
    ops = Ops(pin)
    if start:
        if held.epic is not None:
            raise ValueError(f"the sprint's epic is filed already: {held.epic}")
        days = schedule((1, 2, 3), sources, held)
        parent = sprint_tickets(ops, sources)
    else:
        if day is None:
            raise ValueError("name a day, or give --start")
        if held.epic is None:
            raise ValueError("the sprint's epic is not filed yet: file --start first")
        days = schedule((day,), sources, held)
        parent = held.epic
    begins = calendar.start(sources.sprint) if start else None
    for found, parts in days:
        day_tickets(ops, found, parts, parent, sources.plan, begins)
    return ops.ops, [listing(found, parts) for found, parts in days]


def run(args: argparse.Namespace, sources: Sources = Sources()) -> int:
    try:
        if args.batch is None:
            if args.start or args.pin_accounts or args.day is None:
                raise ValueError(
                    "name a day to print, or give --batch to write tickets"
                )
            held = sources.filed()
            # A filed day can't be placed again, so print what would be filed next.
            ((day, found),) = schedule((args.day,), sources, replace(held, epic=None))
            print(listing(day, found))
            return 0
        ops, listings = operations(args.day, args.start, args.pin_accounts, sources)
    except (ValueError, bugs.TicketError) as error:
        print(f"sprint plan: {error}", file=sys.stderr)
        return 1
    args.batch.write_text(
        json.dumps({"ops": ops}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
    )
    print("\n\n".join(listings))
    print(
        f"\nWrote {len(ops)} tickets to {args.batch}: ignite ticket batch {args.batch}"
    )
    if args.start:
        print(
            "The steward's copies fall due at the time of day its ticket is filed: file "
            "this on Sunday at 8:00 PM Pacific."
        )
    return 0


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
    parser.set_defaults(func=run)
