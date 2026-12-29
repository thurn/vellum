"""Reproduce one exploration check and print a smaller scenario as Rust source."""

from __future__ import annotations

import argparse
import functools
import json
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import cast
from urllib.parse import unquote_plus

from . import oracle_exports, oracle_shrink, oracles, paths, system
from .ignite import oracle_findings, oracle_seeds

Entry = dict[str, object]


@dataclass(frozen=True)
class Check:
    card: str
    scenario: str
    engine: str
    dump_args: tuple[str, ...] = ()


def parse_check(check: str) -> Check:
    parts = check.removeprefix("oracle-generated:").split("/")
    engine = parts[-1]
    if check.startswith("oracle-generated:") and engine in {"forge", "xmage"}:
        if len(parts) == 3 and parts[0].startswith("card-"):
            card = unquote_plus(parts[0].removeprefix("card-"))
            if card and parts[1]:
                return Check(card, unquote_plus(parts[1]), engine)
        if len(parts) == 2:
            source, dashed, seed = parts[0].partition("-")
            if not dashed:
                source, seed = "generated", source
            titles = {"generated": "Generated", "pair": "Pair", "window": "Window"}
            if (
                source in titles
                and seed.isascii()
                and seed.isdecimal()
                and int(seed) < 2**64
            ):
                return Check(
                    "Generated",
                    f"{titles[source]} {int(seed)}",
                    engine,
                    (
                        f"--{source if source == 'generated' else source + 's'}",
                        "1",
                        "--seed",
                        seed,
                    ),
                )
    raise ValueError(f"expected an oracle-generated check name, got {check!r}")


@dataclass(frozen=True)
class Replay:
    entry: Entry
    action_count: int
    source: str


class Dump:
    def __init__(self, check: Check, work: Path) -> None:
        binary = system.exe(paths.RUN_TARGET / "debug" / "vellum_scenario")
        names = work / "names"
        names.write_text(f"{check.card} / {check.scenario}\n", encoding="utf-8")
        self.edits: Path = work / "edits"
        self.command: list[str] = [
            str(binary),
            "dump",
            "--checkpoints",
            "--names",
            str(names),
            "--shrink",
            str(self.edits),
            *check.dump_args,
        ]

    def replay(self, edits: list[oracle_shrink.Edit | None]) -> list[Replay]:
        if not edits:
            return []
        self.edits.write_text(
            "".join(
                json.dumps([None, [], [], []] if e is None else [e.actions, *e.omitted])
                + "\n"
                for e in edits
            ),
            encoding="utf-8",
        )
        result = subprocess.run(self.command, capture_output=True, check=False)
        if result.returncode:
            raise ValueError(result.stderr.decode(errors="replace").strip())
        return [Replay(**json.loads(line)) for line in result.stdout.splitlines()]


def zone_sizes(entry: Entry) -> list[int]:
    setup = cast(Entry, entry["setup"])
    players = cast(list[dict[str, list[object]]], setup["players"])
    shared = cast(dict[str, list[object]], setup.get("shared", {}))
    sizes = [sum(len(p[zone]) for p in players) for zone in oracle_shrink.ZONES]
    sizes[-1] += len(shared.get("graveyard", []))
    return sizes


def verify(
    check: Check,
    dump: Dump,
    work: Path,
    original: Replay,
    edits: list[oracle_shrink.Edit],
) -> list[oracle_shrink.Verdict]:
    entries: list[Entry] = []
    verdicts: list[oracle_shrink.Verdict] = []
    pending: dict[str, tuple[int, Replay]] = {}
    original_edit = oracle_shrink.Edit(original.action_count)
    changed = iter(dump.replay([edit for edit in edits if edit != original_edit]))
    for i, edit in enumerate(edits):
        replay = original if edit == original_edit else next(changed)
        if crash := replay.entry.get("crash"):
            verdicts.append(oracle_shrink.Verdict("a Vellum crash", str(crash)))
            continue
        if failure := replay.entry.get("failure"):
            verdicts.append(
                oracle_shrink.Verdict("a Vellum script fault", str(failure))
            )
            continue
        # Keep the original name for its allowlist lookup. Every other name must be unique
        # so the harness can return a separate result for each candidate.
        entry = dict(replay.entry)
        if edit != original_edit:
            entry["name"] = f"{check.scenario} (shrink {i})"
        label = oracle_exports.label(entry)
        pending[label] = (i, replay)
        entries.append(entry)
        verdicts.append(oracle_shrink.Verdict("no oracle verdict", label))
    if not entries:
        return verdicts

    xmage = check.engine == "xmage"
    exports = oracle_exports.Exports.prepare(
        entries if xmage else [],
        oracles.checkout(oracles.XMAGE),
        forge_entries=[] if xmage else entries,
        classify_failures=True,
    )
    log = work / f"{check.engine}.log"
    with oracles.locked():
        result = (
            oracles.check_xmage(exports, log)
            if xmage
            else oracles.check_forge(exports, work, log)
        )
    oracles.apply_gaps(check.engine, result)
    for report in cast(list[Entry], result["scenarios"]):
        i, replay = pending[oracle_exports.label(report)]
        status = str(report["status"])
        outcome = {"outcome": status}
        oracle_findings.record(outcome, report)
        kind = outcome.get("kind", status)
        message = outcome.get("message", str(report.get("reason", status)))
        signature = (
            oracle_findings.signature(message, original.entry, check.engine)
            if kind == "disagreement"
            else ""
        )
        verdicts[i] = oracle_shrink.Verdict(kind, message, replay.source, signature)
    return verdicts


def command(args: argparse.Namespace) -> int:
    try:
        check = parse_check(args.check)
        oracles.require_built(
            (oracles.XMAGE if check.engine == "xmage" else oracles.FORGE,)
        )
        with tempfile.TemporaryDirectory(prefix="vellum-oracle-shrink-") as tmp:
            work = Path(tmp)
            oracles.run(
                paths.CLI_BUILD,
                work / "build.log",
                paths.ENGINE,
                True,
                **paths.run_target_vars(),
            )
            dump = Dump(check, work)
            (original,) = dump.replay([None])
            if crash := original.entry.get("crash"):
                raise ValueError(f"the original scenario crashes in Vellum: {crash}")
            original_sizes = zone_sizes(original.entry)
            edit, verdict = oracle_shrink.shrink(
                original.action_count,
                original_sizes,
                functools.partial(verify, check, dump, work, original),
                oracle_seeds.CHUNK,
            )
    except (
        ValueError,
        RuntimeError,
        OSError,
        oracles.StepFailed,
        subprocess.CalledProcessError,
    ) as e:
        print(f"oracle-shrink: {e}", file=sys.stderr)
        return 1
    print(verdict.source, end="")
    print(f"{check.engine}: [disagreement] {verdict.message}", file=sys.stderr)
    permanents, hand, graveyard = map(len, edit.omitted)
    print(
        f"Removed {original.action_count - edit.actions} actions, {permanents} permanents, "
        f"{hand} hand cards, and {graveyard} graveyard cards.",
        file=sys.stderr,
    )
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = sub.add_parser("oracle-shrink", help=__doc__)
    parser.add_argument("check", help="failing oracle-generated check name")
    parser.set_defaults(func=command)
