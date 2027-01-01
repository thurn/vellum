"""`just sprint record`: what each card of a batch was given, and what is left.

A batch deletes the `// Provisional` lines of its cards, so the rows of
`data/proven/day-<nn>/batch-<nn>.tsv` are then the only record of what a card still owes. A card
has one row in all those files. The facts come from the packet of the last `just set check` and
from `just card pairs --json`, never from the card's line, and a fact that neither measured is
`not measured`. A card with a fact that is not good needs a ticket, given with `--open`.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from collections.abc import Callable, Mapping, Sequence
from dataclasses import astuple, dataclass, field, fields
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

from .. import bugs, card_files, card_store, paths, provisional
from . import calendar, depth, plan

if TYPE_CHECKING:
    from .. import card

Json = card_store.Json
FOLDER: Path = Path("data") / "proven"
UNMEASURED: str = "not measured"
TICKET: re.Pattern[str] = re.compile(r"[A-Z0-9]+(\.\d+)*")


@dataclass(frozen=True)
class Row:
    card: str
    read: str
    scenarios: str
    rulings: str
    oracle: str
    pairs: str
    # The tickets that hold what is left.
    open: tuple[str, ...]


HEADER: tuple[str, ...] = tuple(column.name for column in fields(Row))


def _line(row: Row) -> str:
    *facts, tickets = astuple(row)
    return "\t".join([*facts, ",".join(tickets) or "-"])


def _files(root: Path) -> dict[Path, dict[str, Row]]:
    found: dict[Path, dict[str, Row]] = {}
    seen: dict[str, Path] = {}
    for path in sorted((root / FOLDER).glob("day-*/batch-*.tsv")):
        header, *lines = path.read_text(encoding="utf-8").splitlines()
        if tuple(header.split("\t")) != HEADER:
            raise ValueError(f"{path}: the header is not {' '.join(HEADER)}")
        rows = found[path] = {}
        for line in lines:
            name, level, scenarios, rulings, oracle, pairs, tickets = line.split("\t")
            opened = () if tickets == "-" else tuple(tickets.split(","))
            row = Row(name, level, scenarios, rulings, oracle, pairs, opened)
            if other := seen.get(row.card):
                raise ValueError(f"{row.card} has a row in {other} and in {path}")
            seen[row.card] = path
            rows[row.card] = row
    return found


def read(root: Path) -> dict[str, Row]:
    """The row of every recorded card, by name, from the repository at `root`."""
    return {name: row for rows in _files(root).values() for name, row in rows.items()}


def interface(
    card: Json,
    records: Mapping[str, Mapping[str, object]],
    missing: Mapping[str, int],
) -> str:
    """How far the card's interface is. `records` are the mechanic records, `missing` the day
    that makes the record of each mechanic that has none. A mechanic in neither needs none.
    """
    mechanics = calendar.mechanics_of(card)
    covered = {
        str(name)
        for record in records.values()
        for name in cast(list[str], record["covers"])
    }
    if days := [missing[m] for m in mechanics - covered if m in missing]:
        return f"pending day {max(days)}"
    return "reviewed" if mechanics & covered else "nothing"


def settled(row: Row, interface: str) -> bool:
    """Whether nothing is open: every fact is good and the interface waits for no day."""
    return (
        not row.open
        and not interface.startswith("pending")
        and row.scenarios == "enough"
        and row.rulings == "all"
        and row.oracle == "confirmed"
        and (row.pairs.startswith("alike ") or row.pairs == "none possible")
    )


def measured(name: str, packet: Json) -> tuple[str, str, str]:
    """The `scenarios`, `rulings` and `oracle` of the card the engine calls `name`."""
    scenarios = rulings = oracle = UNMEASURED
    if name in cast(list[str], packet.get("played", [])):
        misses = len(cast(dict[str, list[str]], packet["unproven"]).get(name, []))
        scenarios = f"misses {misses}" if misses else "enough"
    unrecorded = cast(dict[str, int], packet.get("unrecorded", {}))
    if (count := unrecorded.get(name)) is not None:
        rulings = f"{count} missing" if count else "all"
    judged = cast(dict[str, bool], packet.get("confirmed", {}))
    if (confirmed := judged.get(name)) is not None:
        if not confirmed:
            oracle = "none"
        else:
            gaps = cast(dict[str, list[str]], packet["gaps"])
            oracle = "partly" if gaps.get(name) else "confirmed"
    return scenarios, rulings, oracle


def paired(found: Json | None) -> str:
    if found is None:
        return UNMEASURED
    if found["differs"]:
        return "differs"
    if found["failed"]:
        return "failed"
    return f"alike {found['pairs']}" if found["pairs"] else "none possible"


def owed(row: Row, name: str, packet: Json) -> list[str]:
    """What of this card needs a ticket."""
    out = [
        f"{column} {value}"
        for column, value, bad in (
            ("scenarios", row.scenarios, row.scenarios.startswith("misses")),
            ("rulings", row.rulings, row.rulings.endswith("missing")),
            ("oracle", row.oracle, row.oracle in ("partly", "none")),
            ("pairs", row.pairs, row.pairs in ("differs", "failed")),
        )
        if bad
    ]
    if provisional.UI in cast(dict[str, list[str]], packet.get("debts", {})).get(
        name, []
    ):
        out.append("owes ui")
    if cast(dict[str, Json], packet.get("cards", {})).get(name, {}).get("failures"):
        out.append("fails `just set check`")
    return out


def card_pairs(names: Sequence[str]) -> list[Json]:
    """What `just card pairs --json` found. It exits with a failure when a game differs."""
    done = subprocess.run(
        ["just", "card", "pairs", "--json", *names],
        cwd=paths.REPO,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    start = re.search(r"^\[", done.stdout, re.M)
    if start is None:
        raise ValueError(done.stderr.strip()[-2000:] or "it printed no list")
    return cast(list[Json], json.loads(done.stdout[start.start() :]))


@dataclass(frozen=True)
class Sources:
    root: Path = paths.REPO
    cards: Path = card_files.CARDS
    store: Path = card_store.STORE
    # The packet of `just set check`, or None for this tree's.
    packet: Path | None = None
    pairs: Callable[[Sequence[str]], list[Json]] = field(default=card_pairs)
    tickets: Callable[..., Any] = field(default=bugs.ignite_ticket)


def epic_batch(day: int, batch: int, run: Callable[..., Any]) -> tuple[str, list[str]]:
    """The level and the cards of a batch, as its day's epic lists them."""
    if (sprint := plan.filed(run).epic) is None:
        raise ValueError("the sprint has no epic")
    for ticket in run("list", "--parent", sprint, "--all"):
        found = plan.DAY_TITLE.match(ticket["title"])
        if not found or int(found[1]) != day:
            continue
        design = run("show", ticket["id"])["design"]
        section = re.search(
            rf"^## cards-{batch}\. Batch {batch}, (\w+), .*?\n(.*?)(?=^## |\Z)",
            design,
            re.M | re.S,
        )
        if section is None:
            raise ValueError(f"day {day} has no batch {batch}")
        return section[1], list(plan.listed_cards(f"## cards-\n{section[2]}"))
    raise ValueError(f"day {day} has no epic")


def given_tickets(
    given: Sequence[Sequence[str]], sources: card.Sources
) -> dict[str, tuple[str, ...]]:
    """The tickets of each card that `--open <ticket> <card>...` names."""
    from .. import set_check

    out: dict[str, dict[str, None]] = {}
    for values in given:
        ticket, names = values[0], values[1:]
        if not TICKET.fullmatch(ticket) or not names:
            raise ValueError("give --open a ticket ID and then the cards it holds")
        for one in set_check.named(names, sources):
            out.setdefault(str(one.record["name"]), {})[ticket] = None
    return {name: tuple(tickets) for name, tickets in out.items()}


def record(
    names: Sequence[str],
    day: int | None = None,
    batch: int | None = None,
    level: str | None = None,
    opened: Sequence[Sequence[str]] = (),
    sources: Sources = Sources(),
) -> list[Path]:
    """Measures the cards and writes their rows, each where the card has one already and else
    in the batch's file. Returns the files written."""
    if (day is None) != (batch is None):
        raise ValueError("give --day and --batch together")
    if day is None and not names:
        raise ValueError("name cards, or give --day and --batch")
    if day is not None and (not names or level is None):
        found_level, listed = epic_batch(day, cast(int, batch), sources.tickets)
        level = level or found_level
        names = names or listed
    # Here and above: `set_check` reaches the client's modules, which import this package.
    from .. import card, set_check

    store = card.Sources(store=sources.store, cards=sources.cards)
    cards = set_check.named(names, store)
    given = given_tickets(opened, store)
    if unknown := given.keys() - {str(one.record["name"]) for one in cards}:
        raise ValueError(f"--open names cards not recorded: {', '.join(unknown)}")

    packet_path = sources.packet or (
        paths.cache_root() / "set-check" / f"{paths.REPO.name}.json"
    )
    packet: Json = {}
    if packet_path.is_file():
        packet = json.loads(packet_path.read_text(encoding="utf-8"))
        written = packet_path.stat().st_mtime_ns
        if stale := [
            one.name
            for one in cards
            if one.name in cast(Json, packet["cards"])
            and one.path.stat().st_mtime_ns > written
        ]:
            raise ValueError(
                f"{packet_path} is older than the file of {', '.join(stale)}: "
                "run `just set check` on them again"
            )
    try:
        pairs = {str(p["card"]): p for p in sources.pairs([c.name for c in cards])}
    except (OSError, ValueError) as error:
        print(f"sprint record: no pairs: {error}", file=sys.stderr)
        pairs = {}

    files = _files(sources.root)
    held = {name: path for path, rows in files.items() for name in rows}
    changed: set[Path] = set()
    refused: list[str] = []
    for one in cards:
        name = str(one.record["name"])
        path = held.get(name)
        if path is None:
            if day is None:
                raise ValueError(f"{name} has no row yet: give --day and --batch")
            path = sources.root / FOLDER / f"day-{day:02}" / f"batch-{batch:02}.tsv"
        old = files.get(path, {}).get(name)
        read_at = level or (old.read if old else None)
        if read_at not in depth.LEVELS:
            raise ValueError(f"{name}: the level is not one of {depth.LEVELS}")
        found = pairs.get(one.name) or pairs.get(name)
        # Never an earlier row's tickets: they may be for something else, or closed by now.
        facts = (*measured(one.name, packet), paired(found))
        row = Row(name, read_at, *facts, given.get(name, ()))
        needs = owed(row, one.name, packet)
        if needs and not row.open:
            refused.append(f"{name}: {', '.join(needs)}")
        files.setdefault(path, {})[name] = row
        changed.add(path)
    if refused:
        raise ValueError(
            "nothing written. File a ticket and name it with --open <ticket> <card>... "
            "for:\n  " + "\n  ".join(refused)
        )
    for path in sorted(changed):
        path.parent.mkdir(parents=True, exist_ok=True)
        lines = [_line(files[path][name]) for name in sorted(files[path])]
        path.write_text(
            "\n".join(["\t".join(HEADER), *lines]) + "\n",
            encoding="utf-8",
            newline="\n",
        )
    return sorted(changed)


def run(args: argparse.Namespace) -> int:
    try:
        written = record(args.names, args.day, args.batch, args.level, args.open)
    except (ValueError, bugs.TicketError) as error:
        print(f"sprint record: {error}", file=sys.stderr)
        return 1
    for path in written:
        print(f"wrote {path.relative_to(paths.REPO).as_posix()}")
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "record", help="write what each card of a batch was given, and what is left"
    )
    p.add_argument("names", nargs="*", help="cards, instead of the epic's batch")
    p.add_argument("--day", type=int)
    p.add_argument("--batch", type=int)
    p.add_argument(
        "--level", choices=depth.LEVELS, help="the level read at, if not the epic's"
    )
    p.add_argument(
        "--open",
        action="append",
        default=[],
        nargs="+",
        metavar=("TICKET", "CARD"),
        help="a ticket and the cards of which it holds what is left",
    )
    p.set_defaults(func=run)
