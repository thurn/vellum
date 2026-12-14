"""`vl console --save <file> <command>...`: run debug console commands on a saved replay."""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

from . import paths, system


def run_save(save: Path, command: list[str]) -> int:
    """Build `vellum_cli` and run `console --save <save> <command>...`."""
    build = subprocess.run(
        paths.CLI_BUILD,
        cwd=paths.ENGINE,
        env=paths.run_env(),
    )
    if build.returncode != 0:
        return build.returncode
    binary = system.exe(paths.RUN_TARGET / "debug" / "vellum_cli")
    done = subprocess.run(
        [str(binary), "console", "--save", str(save), *command],
    )
    return done.returncode


def run(args: argparse.Namespace) -> int:
    """Entry point for `vl console`."""
    command: list[str] = list(args.command)
    if not args.save:
        print(
            "console: --save <file> is required for offline save mode",
            file=sys.stderr,
        )
        return 2
    if not command:
        print("console: missing command line to run", file=sys.stderr)
        return 2
    return run_save(Path(args.save), command)


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "console",
        help="run debug console commands against an offline saved replay",
    )
    p.add_argument(
        "--save",
        metavar="FILE",
        help="run Game commands against the saved replay FILE and write an edited copy beside it",
    )
    p.add_argument(
        "command",
        nargs=argparse.REMAINDER,
        help="console command line to run",
    )
    p.set_defaults(func=run)
