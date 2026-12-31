"""`just card xmage-tests <folder>`: play XMage's tests in Vellum and record which were
examined.

It parses the `@Test` methods of a folder of the XMage checkout (`xmage_test_parse`), plays
them with `vellum_scenario timed`, and compares them with the folder's ledger,
`data/xmage-tests/<folder>.json` (`data/AGENTS.md`). A test of a subfolder may be recorded in
that subfolder's ledger instead. `--add` writes the entries that need no
reading: a test that agrees and shows no new pair of cards, and one that Vellum could not take.
It exits 1 while a test has no entry or a stale one, so a folder's ledger is complete when it
exits 0.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from collections import Counter
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass, field
from pathlib import Path
from types import MappingProxyType
from typing import cast

from . import card_recall, oracles, paths, rulings, system, xmage_test_parse
from .card_store import Json
from .xmage_test_format import Record

OUTCOMES = (
    "agrees",
    "disagrees",
    "unanswered",
    "unmatched_ability",
    "leftover",
    "unplayable",
    "panicked",
)
# The outcomes of a test that Vellum could not take, which the ledger records as `unsupported`.
_NOT_TAKEN = ("unanswered", "unmatched_ability", "unplayable")

Player = Callable[[Sequence[Record]], list[Json]]


def play(binary: Path, records: Sequence[Record]) -> list[Json]:
    """A report for each record. A test that kills the process is reported as `panicked`, and
    the ones after it are played by a new process."""
    reports: list[Json] = []
    while len(reports) < len(records):
        rest = records[len(reports) :]
        ran = subprocess.run(
            [str(binary), "timed"],
            input="".join(json.dumps(record) + "\n" for record in rest),
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        answered = [json.loads(line) for line in ran.stdout.splitlines()]
        reports.extend(cast(list[Json], answered))
        if ran.returncode == 0:
            if len(answered) != len(rest):
                raise ValueError("vellum_scenario timed skipped a test")
        elif ran.returncode == 1 and not answered:
            # The player's own refusal of a record. A panic or a crash ends another way.
            raise ValueError(f"vellum_scenario timed: {ran.stderr.strip()[-2000:]}")
        else:
            reports.append(
                {
                    "id": rest[len(answered)]["id"],
                    "outcome": "panicked",
                    "reason": f"the player process ended with {ran.returncode}",
                }
            )
    return reports


def disposition(report: Json) -> Json | None:
    """The entry `report` needs no reading for, without its hash, or None."""
    outcome = str(report["outcome"])
    if outcome == "agrees" and not report.get("new_pair"):
        return {"passes": True}
    if outcome in _NOT_TAKEN:
        reason = str(report.get("reason") or outcome)
        if outcome != "unplayable":
            reason = f"{outcome}: {reason}"
        return {"unsupported": reason}
    return None


@dataclass
class Compared:
    """A folder's ledger after a run: what it lacks, by test id."""

    ledger: dict[str, object]
    missing: list[str] = field(default_factory=list)
    # The test changed since its entry was written, or is gone.
    stale: list[str] = field(default_factory=list)


def compare(
    ledger: dict[str, object],
    folder: str,
    records: Sequence[Record],
    reports: Sequence[Json],
    *,
    add: bool,
    elsewhere: Mapping[str, object] = MappingProxyType({}),
) -> Compared:
    """`ledger` against the tests of `folder`. `elsewhere` holds the entries of its subfolders'
    ledgers, and a test with a fresh one needs none here. With `add`, writes the entries that
    need no reading. An entry that a person or agent wrote changes only when its hash is stale.
    """
    entries = dict(ledger)
    result = Compared(entries)
    for record, report in zip(records, reports, strict=True):
        key, hash_ = record["id"], record["hash"]
        old = cast(Json | None, entries.get(key))
        fresh = old is not None and old.get("hash") == hash_
        written = old is None or bool(old.keys() & rulings.XMAGE_WRITTEN)
        other = cast(Json | None, elsewhere.get(key))
        if other is not None and other.get("hash") == hash_ and written and not fresh:
            # Recorded in a subfolder's ledger. A stale entry of the command's own goes.
            if add:
                entries.pop(key, None)
                continue
            if old is None:
                continue
        if add and (written or not fresh):
            new = disposition(report)
            if new is not None:
                entries[key] = {"hash": hash_, **new}
                continue
            if written:
                # The command's own entry no longer holds, so the test needs reading.
                entries.pop(key, None)
                old, fresh = None, False
        if old is None:
            result.missing.append(key)
        elif not fresh:
            result.stale.append(key)
    # Another folder with the same last name shares the file, so only this one's can be gone.
    known = {record["id"] for record in records}
    for key in [k for k in entries if k.startswith(f"{folder}/") and k not in known]:
        if add and cast(Json, entries[key]).keys() & rulings.XMAGE_WRITTEN:
            del entries[key]
        else:
            result.stale.append(key)
    return result


def subfolder_entries(
    data: Path, folder: str, records: Sequence[Record]
) -> dict[str, object]:
    """The entries for `records` in the ledgers of `folder`'s subfolders. A test's ledger there
    is the one named for the directory that holds its file."""
    ledgers: dict[str, list[str]] = {}
    for record in records:
        key = record["id"]
        directory = Path(key.split("::")[0]).parent
        if directory.as_posix() != folder and directory.name != Path(folder).name:
            ledgers.setdefault(directory.name, []).append(key)
    found: dict[str, object] = {}
    for name, keys in ledgers.items():
        path = data / f"{name}.json"
        if path.is_file():
            entries = rulings.load(path, "test id")
            found.update((key, entries[key]) for key in keys if key in entries)
    return found


def record_results(
    path: Path,
    folder: str,
    records: Sequence[Record],
    reports: Sequence[Json],
    *,
    add: bool,
) -> Compared:
    """`compare` with the ledger file at `path`, which `add` rewrites under its lock."""
    elsewhere = subfolder_entries(path.parent, folder, records)
    if not add:
        ledger = rulings.load(path, "test id") if path.is_file() else {}
        return compare(ledger, folder, records, reports, add=False, elsewhere=elsewhere)
    path.parent.mkdir(parents=True, exist_ok=True)
    with system.file_lock(paths.cache_root() / f"xmage-tests-{path.stem}.lock"):
        ledger = rulings.load(path, "test id") if path.is_file() else {}
        result = compare(
            ledger, folder, records, reports, add=True, elsewhere=elsewhere
        )
        if result.ledger != ledger:
            rulings.save(path, result.ledger)
    return result


def detail(report: Json) -> str:
    """What someone reading the test needs first."""
    lines = [f"{report['id']}: {report['outcome']}"]
    if reason := report.get("reason"):
        lines.append(f"  {reason}")
    for failed in cast(list[Json], report.get("failed", [])):
        lines.append(
            f"  check {failed['check']} {failed['kind']}: expected "
            f"{json.dumps(failed['expected'])}, found {failed['found']}"
        )
    for name in ("skipped", "skipped_checks", "unused", "load_bearing"):
        if value := report.get(name):
            lines.append(f"  {name}: {json.dumps(value)}")
    if report.get("new_pair"):
        lines.append("  new pair: no hand-written scenario names two of these")
    return "\n".join(lines)


def summary(records: Sequence[Record], reports: Sequence[Json]) -> str:
    counts = Counter(str(report["outcome"]) for report in reports)
    supported = [
        str(report["outcome"])
        for record, report in zip(records, reports, strict=True)
        if not record.get("unsupported")
    ]
    refused = sum(outcome in _NOT_TAKEN for outcome in supported)
    lines = [f"{outcome}: {counts[outcome]}" for outcome in OUTCOMES]
    lines.append(
        f"{len(records)} tests, {len(supported)} of them supported by the parser; "
        f"{refused} of those are {', '.join(_NOT_TAKEN)}"
    )
    return "\n".join(lines)


def show(record: Record, report: Json) -> str:
    source = report.pop("source", None)
    parts = [
        json.dumps(record, indent=2, ensure_ascii=False),
        json.dumps(report, indent=2, ensure_ascii=False),
    ]
    if source:
        parts.append(str(source))
    return "\n\n".join(parts)


def run(
    folder: str,
    *,
    checkout: Path,
    data: Path,
    player: Player,
    add: bool = False,
    test: str | None = None,
) -> int:
    started = time.monotonic()
    folder = folder.strip("/")
    records = list(xmage_test_parse.folder(checkout, folder))
    if test is not None:
        records = [r for r in records if test in (r["id"], r["id"].split("::")[-1])]
    if not records:
        print(f"card xmage-tests: no such test in {folder}", file=sys.stderr)
        return 2
    reports = player(records)
    if test is not None:
        for record, report in zip(records, reports, strict=True):
            print(show(record, report))
        return 0
    path = data / f"{Path(folder).name}.json"
    result = record_results(path, folder, records, reports, add=add)
    print(summary(records, reports))
    unread = {*result.missing, *result.stale}
    for report in reports:
        if report["id"] in unread and disposition(report) is None:
            print(detail(report))
    for name, keys in (("missing", result.missing), ("stale", result.stale)):
        if keys:
            print(f"{len(keys)} {name} in {path.name}, for example {keys[0]}")
    print(f"took {time.monotonic() - started:.0f} s")
    return 1 if unread else 0


def run_command(args: argparse.Namespace) -> int:
    checkout = oracles.checkout(oracles.XMAGE)
    if not (checkout / xmage_test_parse.TESTS).is_dir():
        print(
            "card xmage-tests: no XMage checkout; run `just oracle-setup`",
            file=sys.stderr,
        )
        return 2
    try:
        binary = card_recall.build_scenario()
        return run(
            args.folder,
            checkout=checkout,
            data=paths.REPO / rulings.XMAGE_TESTS,
            player=lambda records: play(binary, records),
            add=args.add,
            test=args.test,
        )
    except (card_recall.Unavailable, ValueError, OSError) as error:
        print(f"card xmage-tests: {error}", file=sys.stderr)
        return 2


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "xmage-tests",
        help="play a folder of XMage's tests in Vellum and check its ledger",
    )
    p.add_argument("folder", help="below org/mage/test/, e.g. cards/copy")
    modes = p.add_mutually_exclusive_group()
    modes.add_argument(
        "--add", action="store_true", help="write the entries that need no reading"
    )
    modes.add_argument(
        "--test", help="print one test's record, report and Rust source instead"
    )
    p.set_defaults(func=run_command)
