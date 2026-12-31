"""`just sprint gallery`: not written yet."""

from __future__ import annotations

import argparse
import sys


def run(args: argparse.Namespace) -> int:
    print("sprint gallery is not written yet", file=sys.stderr)
    return 1


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("gallery", help="The Sunday gallery")
    parser.set_defaults(func=run)
