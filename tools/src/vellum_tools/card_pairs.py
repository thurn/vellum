"""`just card pairs`: plays cards' scenarios as paired games, with alike tokens in one slot and
in a slot each, and prints where the two games differ and a line for each card
(`vellum_scenario pairs`)."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

from . import card_check, paths

# `ignite run`'s status for a run that is still going when it returns.
STILL_RUNNING = 5


DESCRIPTION = """\
Each card gets a line that begins with its result. Only "alike, in so many pairs" counts as
tested: "no pair possible" and "failed" mean that the card, or some board of it, was not."""


def over_the_pool(every: int, report: Path) -> list[str]:
    """The command that plays each `every`-th card, run through Ignite for a grant of cores
    unless this is already one of its runs."""
    play = [card_check.SCENARIO, "pairs", "--report", str(report)]
    play += ["--every", str(every)]
    if "IGNITE_HANDLE" in os.environ or shutil.which("ignite") is None:
        return play
    return ["ignite", "run", "--class", "batch", "--grows", "--", *play]


def run(args: argparse.Namespace) -> int:
    if bool(args.names) == bool(args.every):
        print("card pairs: name cards, or give --every <n>", file=sys.stderr)
        return 2
    built = card_check.build()
    if built.status != "pass":
        print(built.output, file=sys.stderr)
        return 1
    env = paths.run_env()
    flags = ["--json"] if args.json else []
    if args.names:
        play = [card_check.SCENARIO, "pairs", *flags, *args.names]
        return subprocess.run(play, cwd=paths.ENGINE, env=env, check=False).returncode
    # A file, since `ignite run` shows only the end of what a command prints.
    # `ignite run` drops a `--json` of the command it runs, so the file's name asks for JSON.
    suffix = "json" if args.json else "txt"
    report = paths.RUN_TARGET / f"card-pairs-every-{args.every}.{suffix}"
    report.unlink(missing_ok=True)
    status = subprocess.run(
        over_the_pool(args.every, report), cwd=paths.ENGINE, env=env, check=False
    ).returncode
    if report.exists():
        found = report.read_text(encoding="utf-8")
        print(found, end="")
        # `ignite run` exits 2 however its command failed.
        return 1 if differs(found, args.json) else 0
    elif status == STILL_RUNNING:
        print(f"card pairs: still playing; the differences will be in {report}")
    return status


def differs(report: str, as_json: bool) -> bool:
    """Whether a finished run's report holds a difference."""
    if as_json:
        return any(card["differs"] for card in json.loads(report))
    return not report.rstrip().endswith(" 0 differences")


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "pairs",
        help="play cards' scenarios with alike tokens in one slot and in a slot each",
        description=DESCRIPTION,
    )
    p.add_argument("names", nargs="*", help="the cards' names")
    p.add_argument("--every", type=int, help="play each n-th card instead")
    p.add_argument("--json", action="store_true", help="print a list in JSON instead")
    p.set_defaults(func=run)
