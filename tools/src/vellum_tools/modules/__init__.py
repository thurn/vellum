"""Commands for authoring independent Vellum modules."""

from __future__ import annotations

import argparse
import sys

from . import manifest, sync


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
