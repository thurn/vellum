"""`just sprint spellings`: not written yet."""

from __future__ import annotations

import argparse
import sys


def run(args: argparse.Namespace) -> int:
    print("sprint spellings is not written yet", file=sys.stderr)
    return 1


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("spellings", help="The ways cards write the same idea")
    parser.set_defaults(func=run)
