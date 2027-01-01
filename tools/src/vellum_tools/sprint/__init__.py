"""`just sprint`: the commands of the Proven Sprint, which raises the quality of every
card that landed provisionally, a day's family of mechanics at a time.

`calendar.py` reads `data/proven-sprint.json` and says which day owns each provisional card.
Each other subcommand is a module beside it with a `register(commands)`.
"""

from __future__ import annotations

import argparse
import sys

from .. import bugs
from . import calendar, depth, evidence, gallery, outcomes, plan, report, spellings

HEADINGS: tuple[str, ...] = (
    "Day",
    "Ends",
    "Family",
    "Mechanics that lead the day",
    "Cards that carry them",
    "Cards",
)


def leads(day: calendar.Day) -> str:
    """The day's mechanics, then the themes it fills up with."""
    themes = ", ".join(theme for theme in day.themes if theme != calendar.NONE)
    return ", ".join(day.mechanics) + (f"; then {themes}" if themes else "")


def table(schedule: tuple[calendar.Day, ...], placed: calendar.Placement) -> str:
    rows = [
        (
            str(day.number),
            f"{day.ends:%b} {day.ends.day}",
            day.family,
            leads(day),
            str(placed.carriers[day.number]),
            str(len(placed.cards[day.number])),
        )
        for day in schedule
    ]
    lines = [HEADINGS, *rows]
    widths = [max(len(line[i]) for line in lines) for i in range(len(HEADINGS))]
    return "\n".join(
        "  ".join(cell.ljust(width) for cell, width in zip(line, widths)).rstrip()
        for line in lines
    )


def run_days(args: argparse.Namespace) -> int:
    schedule = calendar.days()
    try:
        held = plan.filed()
    except bugs.TicketError as error:
        print(f"sprint days: {error}", file=sys.stderr)
        return 1
    records = calendar.provisional_cards()
    placed = calendar.placement(
        records, schedule, depth.read().level, lists=held.lists, held=held.cards
    )
    print(table(schedule, placed))
    print(f"\n{len(records)} provisional cards")
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = sub.add_parser("sprint", help="the Proven Sprint's calendar and tools")
    commands = parser.add_subparsers(dest="sprint_command", required=True)
    days = commands.add_parser("days", help="each day, its mechanics and its cards")
    days.set_defaults(func=run_days)
    for module in (evidence, gallery, outcomes, plan, report, spellings):
        module.register(commands)
