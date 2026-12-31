"""`just card pairs`: plays cards' scenarios as paired games, with alike tokens in one slot and
in a slot each, and prints where the two games differ (`vellum_scenario pairs`)."""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

from . import card_check, paths

# `ignite run`'s status for a run that is still going when it returns.
STILL_RUNNING = 5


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
    if args.names:
        play = [card_check.SCENARIO, "pairs", *args.names]
        return subprocess.run(play, cwd=paths.ENGINE, env=env, check=False).returncode
    # A file, since `ignite run` shows only the end of what a command prints.
    report = paths.RUN_TARGET / f"card-pairs-every-{args.every}.txt"
    report.unlink(missing_ok=True)
    status = subprocess.run(
        over_the_pool(args.every, report), cwd=paths.ENGINE, env=env, check=False
    ).returncode
    if report.exists():
        found = report.read_text(encoding="utf-8")
        print(found, end="")
        # `ignite run` exits 2 however its command failed.
        return 0 if found.rstrip().endswith(" 0 differences") else 1
    elif status == STILL_RUNNING:
        print(f"card pairs: still playing; the differences will be in {report}")
    return status


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "pairs",
        help="play cards' scenarios with alike tokens in one slot and in a slot each",
    )
    p.add_argument("names", nargs="*", help="the cards' names")
    p.add_argument("--every", type=int, help="play each n-th card instead")
    p.set_defaults(func=run)
