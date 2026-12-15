"""`vl console`: run debug console commands against a live app or an offline saved replay.

- `vl console [--pid N] <command line>` sends one command over the running app's console socket.
- `vl console [--pid N]` opens an interactive terminal prompt with history, ghost text, Tab
  completion, and Ctrl+R reverse search, sharing `console_history.txt` with the app.
- `vl console --save <file> <command>...` runs `Game` commands offline through `vellum_cli`.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

from . import paths, system
from .client import live
from .console_editor import prompt


def _send_command(path: Path, line: str, *, use_ansi: bool) -> tuple[bool, str]:
    verb = "run-ansi" if use_ansi else "run"
    return live.request(path, f"{verb} {line}")


def run_repl(path: Path) -> int:
    """Use the app's editor on a terminal and accept plain command lines on a pipe."""
    ansi = sys.stdout.isatty()
    result = 0
    try:
        if sys.stdin.isatty() and ansi:
            return prompt(path, lambda line: _send_command(path, line, use_ansi=True))
        for raw in sys.stdin:
            line = raw.rstrip("\r\n")
            if not line.strip():
                continue
            accepted, body = _send_command(path, line, use_ansi=ansi)
            if not accepted:
                result = 1
            if body:
                print(body, file=sys.stdout if accepted else sys.stderr)
    except (OSError, ValueError) as error:
        print(f"console: {error}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130
    return result


def run_live_command(
    command: list[str],
    pid: int | None = None,
    *,
    folder: Path | None = None,
) -> int:
    """Sends a console command line to the running app's console socket."""
    try:
        path = live.choose(folder or live.socket_dir(), pid)
    except ValueError as error:
        print(f"console: {error}", file=sys.stderr)
        return 2
    line = " ".join(command)
    try:
        accepted, body = _send_command(path, line, use_ansi=sys.stdout.isatty())
    except OSError as error:
        print(
            f"console: the app at {path} did not answer within {live.LIMIT_S:.0f} s: {error}",
            file=sys.stderr,
        )
        return 1
    if not accepted:
        print(body or "error", file=sys.stderr)
        return 1
    if body:
        print(body)
    return 0


def run_live_compat(what: str, action: str | None, pid: int | None) -> int:
    """Compatibility entry point for `just client live <tree|png|do|quit>`."""
    if (what == "do") != (action is not None):
        print(
            "live: `do` takes an action, and `tree`, `png` and `quit` take none",
            file=sys.stderr,
        )
        return 2
    try:
        path = live.choose(live.socket_dir(), pid)
    except ValueError as error:
        print(f"live: {error}", file=sys.stderr)
        return 2
    line = f"do {action}" if what == "do" else what
    try:
        accepted, body = live.request(path, line)
    except OSError as error:
        print(
            f"live: the app at {path} did not answer within {live.LIMIT_S:.0f} s: {error}",
            file=sys.stderr,
        )
        return 1
    if not accepted:
        print(f"live: {body}", file=sys.stderr)
        return 1
    print(body if what in ("tree", "png") else "done")
    return 0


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
    pid: int | None = getattr(args, "pid", None)
    if args.save:
        if pid is not None:
            print("console: --pid and --save cannot be used together", file=sys.stderr)
            return 2
        if not command:
            print("console: missing command line to run", file=sys.stderr)
            return 2
        return run_save(Path(args.save), command)
    if command:
        return run_live_command(command, pid)
    try:
        path = live.choose(live.socket_dir(), pid)
    except ValueError as error:
        print(f"console: {error}", file=sys.stderr)
        return 2
    return run_repl(path)


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "console",
        help="run debug console commands against a running app or a saved replay",
    )
    p.add_argument(
        "--pid",
        type=int,
        default=None,
        help="process id of the running app, when several are running",
    )
    p.add_argument(
        "--save",
        metavar="FILE",
        help="run Game commands against the saved replay FILE and write an edited copy beside it",
    )
    p.add_argument(
        "command",
        nargs=argparse.REMAINDER,
        help="console command line to run (omit for an interactive prompt)",
    )
    p.set_defaults(func=run)
