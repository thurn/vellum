"""The `client-corpus` exploration adapter, with one check per batch of cards."""

from __future__ import annotations

import hashlib
import subprocess
import sys
from collections.abc import Iterator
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
    """The failure the scheduled sweep reports for a batch, or "" when it passes.

    A signature missing from the corpus fails the crate's `client-corpus-coverage` check, so the
    sweep only prints it. The sweep has still replayed that recording and reports its interface
    faults.
    """
    if crate in WITHOUT_COVERAGE or not sweep.missing:
        return sweep.message()
    print(
        f"{crate}: {COVERAGE_FAMILY} reports {len(sweep.missing)} missing signature(s)",
        file=sys.stderr,
    )
    return replace(sweep, missing=[]).message()


def _batches(found: corpus.Cards) -> Iterator[tuple[str, str, list[str]]]:
    """Group the entire inventory so the check names stay put as the draft sample changes."""
    for crate in sorted(found.audited.keys() | found.drafts.keys()):
        cards = found.audited.get(crate, []) + found.drafts.get(crate, [])
        for index, batch in enumerate(corpus.chunks(cards), 1):
            yield f"{crate}/{index:04d}", crate, batch


def _parts(found: corpus.Cards) -> dict[str, corpus.Part]:
    crates = {
        part.crate: part
        for part in corpus.parts(found.audited.keys() | found.drafts.keys())
    }
    audited = {name for cards in found.audited.values() for name in cards}
    parts: dict[str, corpus.Part] = {}
    for check, crate, batch in _batches(found):
        parent = crates[crate]
        cards = tuple(
            name for name in batch if name in audited or corpus.sampled(parent, name)
        )
        digest = hashlib.sha256(f"{parent.digest}\0{check}".encode()).hexdigest()
        parts[check] = corpus.Part(crate, digest, cards)
    return parts


def main(arguments: list[str], debug: Path) -> int:
    match arguments:
        case ["list"]:
            listed(
                Listed(f"{FAMILY}:{name}")
                for name, _, _ in _batches(corpus.cards_by_crate())
            )
            return 0
        case ["next"]:
            listed(
                Listed(f"{FAMILY}:{name}", digest=part.digest)
                for name, part in _parts(corpus.cards_by_crate()).items()
            )
            return 0
        case ["run", *checks]:
            failed = False
            names = asked(FAMILY, checks)
            try:
                found = corpus.cards_by_crate(
                    {name.partition("/")[0] for name in names}
                )
                available = _parts(found)
                for name in names:
                    if name not in available:
                        raise ValueError(f"unknown batch: {name}")
                parts = (available[name] for name in names)
                results = corpus.sweep(
                    parts, exe(debug / "client"), exe(debug / "record"), found=found
                )
                for name, (part, sweep) in zip(names, results, strict=True):
                    message = verdict(part.crate, sweep)
                    report(
                        [
                            Result(
                                f"{FAMILY}:{name}",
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
            wanted = [c.removeprefix(f"{COVERAGE_FAMILY}:") for c in checks]
            unreported = list(wanted)
            try:
                for crate, sweep in corpus.coverage(
                    wanted,
                    exe(debug / "client"),
                    exe(debug / "record"),
                ):
                    message = sweep.message()
                    if new := corpus.unrecorded_among(sweep.missing):
                        message += (
                            f"\nThe corpus has no recording of: {', '.join(new[:20])}. "
                            "Any other card above has one, but not with this signature."
                        )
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
                    unreported.remove(crate)
            except (ValueError, subprocess.CalledProcessError) as error:
                # The same input fails the same way again, so this is a verdict: without one,
                # Ignite would run the check three times over.
                message = str(error)
                if isinstance(error, subprocess.CalledProcessError) and error.stderr:
                    message += f"\n{error.stderr.strip()}"
                print(f"{COVERAGE_FAMILY}: {message}", file=sys.stderr)
                report(
                    [
                        Result(f"{COVERAGE_FAMILY}:{crate}", "fail", message)
                        for crate in unreported
                    ]
                )
                return 1
            except OSError as error:
                print(f"{COVERAGE_FAMILY}: {error}", file=sys.stderr)
                return 1
            return int(failed)
        case _:
            print(f"usage: {COVERAGE_FAMILY} list | run <check>...", file=sys.stderr)
            return 1
