"""`card ingest`: card files drafted from Phase's parse that land when every step of the
landing rule passes, with no agent reading them (driver.py)."""

from __future__ import annotations

import argparse

# `driver` is imported when the command runs, so that `client.corpus` can import `marker`
# without loading the drafter and every step.


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "ingest",
        help="write the cards Phase drafts completely and keep those the landing rule passes",
    )
    p.add_argument(
        "--crate",
        action="append",
        required=True,
        help="a card crate whose cards to ingest, e.g. cards_1993 (repeatable)",
    )
    p.add_argument("--limit", type=int, help="at most this many cards")
    p.add_argument(
        "--dry-run",
        action="store_true",
        help="draft and report which cards have a complete draft; write no card file",
    )
    p.add_argument(
        "--measure",
        action="store_true",
        help="run every step on every card, then delete every file the run wrote",
    )
    p.add_argument(
        "--report",
        help="where to write the JSON report; a name with no / is a file in the cache's phase/ directory (default ingest-<crates>.json there)",
    )
    p.set_defaults(func=run)
    m = commands.add_parser(
        "ingest-merge",
        help="combine the reports of ingest runs over disjoint crates into one report",
    )
    m.add_argument(
        "--report",
        required=True,
        help="where to write the merged report; a name with no / is a file in the cache's phase/ directory",
    )
    m.add_argument(
        "reports",
        nargs="+",
        help="the shard reports, from one Phase release and commit",
    )
    m.set_defaults(func=merge)


def run(args: argparse.Namespace) -> int:
    from . import driver

    return driver.ingest(args)


def merge(args: argparse.Namespace) -> int:
    from . import driver

    return driver.merge(args)
