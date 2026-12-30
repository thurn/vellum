"""Commands for authoring independent Vellum modules."""

from __future__ import annotations

import argparse
import subprocess
import sys
from datetime import UTC, datetime
from pathlib import Path

from .. import git_changes
from . import commands, manifest, policy, regressions, sync


def new(args: argparse.Namespace) -> int:
    roles = manifest.ROLES if args.crate == "both" else (args.crate,)
    try:
        sync.scaffold(sync.ROOT, args.id, roles)
    except (OSError, ValueError) as error:
        print(f"module new: {error}", file=sys.stderr)
        return 1
    print(f"modules/{args.id}")
    return 0


def synchronize(args: argparse.Namespace) -> int:
    try:
        stale = sync.changes(sync.ROOT)
        if not args.check:
            sync.write(stale)
    except (OSError, ValueError) as error:
        print(f"module sync: {error}", file=sys.stderr)
        return 1
    for path in stale:
        relative = path.relative_to(sync.ROOT.parent).as_posix()
        if args.check:
            print(
                f"module sync: {relative} is stale. Run just module sync.",
                file=sys.stderr,
            )
        else:
            print(relative)
    return int(args.check and bool(stale))


def check(args: argparse.Namespace) -> int:
    try:
        commands.check(sync.ROOT.parent, args.id, base=args.base)
    except (
        git_changes.GitFailed,
        KeyError,
        OSError,
        ValueError,
        subprocess.CalledProcessError,
    ) as error:
        print(f"module check: {error}", file=sys.stderr)
        return 1
    return 0


def freeze(args: argparse.Namespace) -> int:
    try:
        destination = commands.freeze(sync.ROOT.parent, args.id, args.sample)
    except (OSError, ValueError) as error:
        print(f"module freeze: {error}", file=sys.stderr)
        return 1
    print(destination.relative_to(sync.ROOT.parent))
    return 0


def set_availability(args: argparse.Namespace) -> int:
    root = sync.ROOT.parent
    try:
        modules = manifest.discover(root / "modules")
        changed = policy.set_switched_off(
            root, modules, args.id, off=args.verb == "switch-off"
        )
    except (OSError, ValueError) as error:
        print(f"module {args.verb}: {error}", file=sys.stderr)
        return 1
    print(f"{policy.PATH} {'updated' if changed else 'already current'} for {args.id}")
    return 0


def schedule_switch_offs(_args: argparse.Namespace) -> int:
    try:
        regressions.schedule(sync.ROOT.parent, datetime.now(UTC))
    except (
        KeyError,
        OSError,
        TypeError,
        ValueError,
        subprocess.CalledProcessError,
    ) as error:
        print(f"module schedule-switch-offs: {error}", file=sys.stderr)
        return 1
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("module", help="author independent Vellum modules")
    subcommands = parser.add_subparsers(dest="verb", required=True)
    create = subcommands.add_parser("new", help="scaffold an unregistered module")
    create.add_argument("id", help="stable lowercase module id")
    create.add_argument("--crate", choices=("both", *manifest.ROLES), default="both")
    create.set_defaults(func=new)
    update = subcommands.add_parser(
        "sync", help="regenerate the rules and client registries"
    )
    update.add_argument(
        "--check", action="store_true", help="verify without writing any files"
    )
    update.set_defaults(func=synchronize)
    validate = subcommands.add_parser(
        "check", help="check one module's boundary, lint and tests"
    )
    validate.add_argument("id", help="stable lowercase module id")
    validate.add_argument(
        "--base", default="HEAD", help="compare save history with this commit"
    )
    validate.set_defaults(func=check)
    save = subcommands.add_parser("freeze", help="preserve a supplied save sample")
    save.add_argument("id", help="stable lowercase module id")
    save.add_argument("sample", type=Path, help="path to the save sample")
    save.set_defaults(func=freeze)
    for verb, description in (
        ("switch-off", "hide an outside module with a pending regression"),
        ("restore", "offer a repaired outside module again"),
    ):
        switch = subcommands.add_parser(verb, help=description)
        switch.add_argument("id", help="stable lowercase module id")
        switch.set_defaults(func=set_availability)
    schedule = subcommands.add_parser(
        "schedule-switch-offs",
        help="queue policy edits for overdue outside regressions",
    )
    schedule.set_defaults(func=schedule_switch_offs)
