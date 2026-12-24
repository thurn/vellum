"""`card ingest`: card files drafted from Phase's parse that land when every step of the
landing rule lets them in, with no agent reading them (driver.py)."""

from __future__ import annotations

import argparse
import json
from pathlib import Path

# `driver` is imported when the command runs, so that `client.corpus` can import `marker`
# without loading the drafter and every step.


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "ingest",
        help="write the cards Phase drafts completely and keep those the landing rule lets in",
        epilog=(
            "For a sharded measurement, the coordinator chooses one commit with "
            "git rev-parse HEAD in the checkout to measure. Check out that commit "
            "in every shard's clean tree and pass the same full hash to each command, "
            "for example: just card ingest --measure --expect-start-commit FULL_COMMIT "
            "--crate cards_1993 --report shard-1.json. Give each shard disjoint "
            "crates and its own report path. Combine the reports with card ingest-merge."
        ),
    )
    selection = p.add_mutually_exclusive_group(required=True)
    selection.add_argument(
        "--crate",
        action="append",
        help="a card crate whose cards to ingest, e.g. cards_1993 (repeatable)",
    )
    selection.add_argument(
        "--manifest",
        metavar="FILE",
        help="JSON file of sorted unique card names to ingest instead of --crate",
    )
    p.add_argument(
        "--checkpoint",
        metavar="KEY",
        help=(
            "save or resume verification of one manifest under $VELLUM_CACHE/phase; "
            "omit --report for a fresh cache report on each attempt and see the printed output paths"
        ),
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
        "--expect-start-commit",
        metavar="COMMIT",
        help="with --measure, require this full Git commit hash before starting the run",
    )
    p.add_argument(
        "--report",
        help=(
            "where to write the JSON report; a bare filename goes in $VELLUM_CACHE/phase "
            "(ordinary crate runs default to ingest-<crates>.json there). "
            "With --checkpoint, explicit paths must be canonical and free of symlinks"
        ),
    )
    p.set_defaults(func=run)
    m = commands.add_parser(
        "ingest-merge",
        help="combine ingest reports over disjoint crate sets or card manifests",
        epilog=(
            "To export a JSON array of selected engine names to a landing manifest, run "
            "just card ingest-merge --manifest measured.json --report ./merged.json "
            "--landing-selection selected-engines.json --landing-manifest landing.json "
            "shard-1.json shard-2.json. Use landing.json with just card ingest --manifest."
        ),
    )
    m.add_argument(
        "--report",
        required=True,
        help="where to write the merged report; a name with no / is a file in the cache's phase/ directory",
    )
    m.add_argument(
        "--manifest",
        metavar="FILE",
        help="JSON file of all expected card names across manifest shards",
    )
    m.add_argument(
        "--landing-selection",
        metavar="FILE",
        type=Path,
        help="JSON array of exact engine names selected from the measurement",
    )
    m.add_argument(
        "--landing-manifest",
        metavar="FILE",
        type=Path,
        help="write the corresponding sorted JSON array of store names",
    )
    m.add_argument(
        "reports",
        nargs="+",
        help="the shard reports, from one Phase release and commit",
    )
    m.set_defaults(func=merge)
    g = commands.add_parser(
        "ingest-manifest",
        help="partition eligible complete drafts into explicit manifests without verification",
    )
    g.add_argument(
        "--out",
        required=True,
        help="output JSON file (for one manifest) or directory (for partitioned manifests)",
    )
    g.add_argument(
        "--report",
        action="append",
        default=[],
        help="restrict to cards from this ingest report (repeatable)",
    )
    g.add_argument(
        "--outcome",
        action="append",
        default=[],
        help="with --report, keep only cards with this outcome (repeatable)",
    )
    g.add_argument(
        "--crate",
        action="append",
        default=[],
        help="restrict to cards in this crate (repeatable)",
    )
    g.add_argument(
        "--batch-size",
        type=int,
        help="partition eligible cards into deterministic manifests of at most this size",
    )
    g.add_argument(
        "--limit",
        type=int,
        help="take at most this many eligible cards before partitioning",
    )
    g.set_defaults(func=manifest)


def run(args: argparse.Namespace) -> int:
    from . import driver

    return driver.ingest(args)


def merge(args: argparse.Namespace) -> int:
    from ..system import write_atomic_text
    from . import driver, report
    from .selection import load_manifest

    try:
        selection, output = args.landing_selection, args.landing_manifest
        if (selection is None) != (output is None):
            raise ValueError(
                "--landing-selection and --landing-manifest are required together"
            )
        shards = [Path(path) for path in args.reports]
        manifest = Path(args.manifest) if args.manifest is not None else None
        expected = load_manifest(manifest) if manifest is not None else None
        combined = report.merge(
            [report.load(path) for path in shards], expected_names=expected
        )
        destination = driver.destination_of(args.report, combined.crates)
        if selection is None or output is None:
            return driver.finish(combined, destination)
        names = report.landing_manifest(
            combined, json.loads(selection.read_text(encoding="utf-8"))
        )
        inputs = [selection, *shards, *(report.summary_path(path) for path in shards)]
        if manifest is not None:
            inputs.append(manifest)
        for path in (destination, report.summary_path(destination), output):
            for used in inputs:
                if path.resolve() == used.resolve() or (
                    path.exists() and used.exists() and path.samefile(used)
                ):
                    raise ValueError(
                        f"merge output {path} overlaps another path: {used}"
                    )
            inputs.append(path)
        result = driver.finish(combined, destination, allow_fallback=False)
        write_atomic_text(output, json.dumps(names, indent=1) + "\n")
        print(f"card ingest-merge: wrote {output} with {len(names)} store names")
        return result
    except (OSError, ValueError, TypeError, KeyError, AttributeError) as error:
        print(f"card ingest-merge: {error}")
        return 1


def manifest(args: argparse.Namespace) -> int:
    from . import selection

    return selection.manifest(args)
