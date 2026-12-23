"""The `client-corpus` exploration adapter, with one resumable check per card crate."""

from __future__ import annotations

import json
import subprocess
import sys
from dataclasses import replace
from pathlib import Path

from ..client import corpus
from ..system import exe
from . import Listed, Result, listed, report
from .recording_references import GENERATOR
from .rust import asked

FAMILY = "client-corpus"
COVERAGE_FAMILY = "client-corpus-coverage"
# The scheduled sweep alone checks the signatures of these crates.
WITHOUT_COVERAGE: frozenset[str] = frozenset({"cards_2008"})


def verdict(crate: str, sweep: corpus.Sweep) -> str:
    """The failure the scheduled sweep reports for a crate, or "" when it passes.

    A signature missing from the corpus fails the crate's `client-corpus-coverage` check, so the
    sweep only prints it. The sweep has still replayed that recording and reports its interface
    faults. A sweep must pass all of its crates on one commit, and cards land every hour, so on
    December 23, 2026 a few missing names had kept it from passing for over a day.
    """
    if crate in WITHOUT_COVERAGE or not sweep.missing:
        return sweep.message()
    print(
        f"{crate}: {COVERAGE_FAMILY} reports {len(sweep.missing)} missing signature(s)",
        file=sys.stderr,
    )
    return replace(sweep, missing=[]).message()


def main(arguments: list[str], debug: Path) -> int:
    match arguments:
        case ["list"]:
            listed(Listed(f"{FAMILY}:{crate}") for crate in corpus.crates())
            return 0
        case ["next"]:
            for part in corpus.parts(corpus.crates()):
                print(
                    json.dumps(
                        {"check": f"{FAMILY}:{part.crate}", "digest": part.digest}
                    ),
                    flush=True,
                )
            return 0
        case ["run", *checks]:
            failed = False
            try:
                parts = corpus.parts(asked(FAMILY, checks))
                for part, sweep in corpus.sweep(
                    parts, exe(debug / "client"), exe(debug / "record")
                ):
                    message = verdict(part.crate, sweep)
                    report(
                        [
                            Result(
                                f"{FAMILY}:{part.crate}",
                                "fail" if message else "pass",
                                message,
                            )
                        ]
                    )
                    failed |= bool(message)
            except (OSError, ValueError, subprocess.CalledProcessError) as error:
                print(f"{FAMILY}: {error}", file=sys.stderr)
                return 1
            return int(failed)
        case _:
            print(f"usage: {FAMILY} list | next | run <check>...", file=sys.stderr)
            return 1


def coverage_list() -> list[Listed]:
    """List landing-gate checks for card crate and scenario generator changes.

    A generator edit can add a `generated-N-...` recording to any card without touching its
    crate. In December 2026 one added a Spell Snare recording the corpus lacked, and only the
    daily sweep found it.
    """
    return [
        Listed(
            f"{COVERAGE_FAMILY}:{crate}", [f"engine/cards/{crate}/**", f"{GENERATOR}**"]
        )
        for crate in corpus.crates()
        if crate not in WITHOUT_COVERAGE
    ]


def coverage_main(arguments: list[str], debug: Path) -> int:
    match arguments:
        case ["list"]:
            listed(coverage_list())
            return 0
        case ["run", *checks]:
            failed = False
            try:
                for crate, sweep in corpus.coverage(
                    [c.removeprefix(f"{COVERAGE_FAMILY}:") for c in checks],
                    exe(debug / "client"),
                    exe(debug / "record"),
                ):
                    message = sweep.message()
                    report(
                        [
                            Result(
                                f"{COVERAGE_FAMILY}:{crate}",
                                "fail" if message else "pass",
                                message,
                            )
                        ]
                    )
                    failed |= bool(message)
            except (OSError, ValueError, subprocess.CalledProcessError) as error:
                print(f"{COVERAGE_FAMILY}: {error}", file=sys.stderr)
                return 1
            return int(failed)
        case _:
            print(f"usage: {COVERAGE_FAMILY} list | run <check>...", file=sys.stderr)
            return 1
