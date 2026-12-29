"""Run the requested oracle checks and write their Ignite results."""

from __future__ import annotations

import json
import subprocess
import sys
import threading
from collections.abc import Mapping, Sequence
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import cast
from urllib.parse import quote_plus, unquote_plus

from .. import oracle_exports, oracle_runner, oracles
from . import oracle_seeds

ENGINES = ("xmage", "forge")
GENERATED: str = oracle_seeds.GENERATED

# Characters that stay as they are in a check name; `+` and `/` are escaped.
SAFE = "!$&'()*,;:=@"


def check_name(family: str, entry: Mapping[str, object], engine: str) -> str:
    """The check that plays `entry` in `engine`."""
    card, name = cast(str, entry["card"]), cast(str, entry["name"])
    if family == "oracle-generated":
        source, _, seed = name.partition(" ")
        if card == GENERATED and source in oracle_seeds.SEED_SOURCES:
            prefix = "" if source == GENERATED else f"{source.lower()}-"
            return f"{family}:{prefix}{seed}/{engine}"
        # The replay command joins these arguments as shell words.
        return f"{family}:card-{quote_plus(card)}/{quote_plus(name)}/{engine}"
    return (
        f"{family}:{quote_plus(card, safe=SAFE)}/{quote_plus(name, safe=SAFE)}/{engine}"
    )


def parse_name(check: str) -> tuple[str, str, str]:
    """The card, scenario and engine a check names."""
    family, _, rest = check.partition(":")
    parts = rest.split("/")
    if family == "oracle-generated" and parts[-1] in ENGINES:
        if len(parts) == 3 and parts[0].startswith("card-"):
            card = unquote_plus(parts[0].removeprefix("card-"))
            if card and parts[1]:
                return card, unquote_plus(parts[1]), parts[2]
        if len(parts) == 2:
            prefix, dashed, seed = parts[0].partition("-")
            source = prefix.capitalize() if dashed else GENERATED
            if not dashed:
                seed = prefix
            if (
                source in oracle_seeds.SEED_SOURCES
                and (not dashed or prefix in {"pair", "window"})
                and seed.isascii()
                and seed.isdecimal()
                and int(seed) < 2**64
            ):
                return GENERATED, f"{source} {int(seed)}", parts[1]
    if family in {"oracle", "oracle-nightly"} and len(parts) == 3:
        return unquote_plus(parts[0]), unquote_plus(parts[1]), parts[2]
    raise ValueError(f"not a check of the oracle families: {check!r}")


# The longest message a result carries.
MESSAGE_LIMIT = 300


def clip(text: str) -> str:
    text = " ".join(text.split())
    return text if len(text) <= MESSAGE_LIMIT else text[: MESSAGE_LIMIT - 1] + "…"


def verdict(scenario: Mapping[str, object], stale_gap: bool) -> dict[str, str]:
    """The result line's outcome and message for one engine's report of a scenario."""
    status = scenario["status"]
    if stale_gap:
        return {
            "outcome": "pass",
            "message": "the scenario no longer fails here, so its entry in "
            "data/oracle-exporter-gaps.json is stale",
        }
    if status == "pass":
        if scenario.get("stale_allowlist"):
            return {
                "outcome": "pass",
                "message": "the scenario passes, so its entry in "
                "data/oracle-divergences.json or data/oracle-unconfirmed.json is stale",
            }
        return {"outcome": "pass"}
    if status == "allowlisted":
        return {
            "outcome": "pass",
            "message": clip(
                f"known divergence ({scenario.get('cr', '')}): {scenario['reason']}"
            ),
        }
    failure = scenario.get("failure") or scenario.get("failures")
    if status == "unsupported" and not failure:
        # An exporter that cannot express a scenario has no comparison to report.
        # Ignite has no skipped outcome, so keep the explanation on a passing result.
        reason = scenario.get("reason")
        if not isinstance(reason, str) or not reason.strip():
            return {"outcome": "fail", "message": "unsupported without an explanation"}
        return {"outcome": "pass", "message": clip(f"unsupported: {reason}")}
    if isinstance(failure, list):
        failure = "; ".join(str(f) for f in cast(list[object], failure))
    return {"outcome": "fail", "message": clip(str(failure or "failed"))}


def report(
    family: str,
    engine: str,
    result: dict[str, object],
    wanted: Mapping[str, set[str]],
) -> list[dict[str, str]]:
    """The result lines of one engine's summary, for the checks named. Exporter gaps are
    applied first, as `vl oracle` applies them."""
    stale = set(oracles.apply_gaps(engine, result))
    out: list[dict[str, str]] = []
    for s in cast(list[dict[str, object]], result["scenarios"]):
        label = oracle_exports.label(s)
        if engine in wanted.get(label, set()):
            outcome = verdict(s, label in stale)
            if family == "oracle-generated":
                from . import oracle_findings

                oracle_findings.record(outcome, s)
            out.append({"check": check_name(family, s, engine), **outcome})
    return out


def append(results: Path, found: Sequence[Mapping[str, str]]) -> None:
    with results.open("a") as out:
        for line in found:
            out.write(json.dumps(line) + "\n")


def chunk_outcome(
    family: str,
    engine: str,
    entries: Sequence[Mapping[str, object]],
    wanted: Mapping[str, set[str]],
    outcome: str,
    error: Exception,
) -> list[dict[str, str]]:
    """The chunk-wide outcome for each requested check of the affected engine."""
    message = clip(str(error))
    classification = (
        {"kind": "crash"} if family == "oracle-generated" and outcome == "fail" else {}
    )
    return [
        {
            "check": check_name(family, e, engine),
            "outcome": outcome,
            "message": message,
            **classification,
        }
        for e in entries
        if engine in wanted.get(oracle_exports.label(e), set())
    ]


def play(
    family: str,
    names: Sequence[str],
    entries: list[oracle_seeds.Entry],
    wanted: Mapping[str, set[str]],
    by_engine: Mapping[str, list[oracle_seeds.Entry]],
    exports: oracle_exports.Exports,
    results: Path,
) -> None:
    generated: bool = family == "oracle-generated"
    results_lock: threading.Lock = threading.Lock()
    batch: list[dict[str, str]] = []
    published: set[str] = set()

    def run_engine(engine: str, part: list[dict[str, object]], number: int) -> None:
        suffix = f"-{number}" if number else ""
        mine = exports.only(part) if len(part) < len(by_engine[engine]) else exports
        try:
            if engine == "xmage":
                log = oracles.log_dir() / f"ignite-xmage{suffix}.log"
                log.write_text("")
                result = oracles.check_xmage(mine, log)
            else:
                work: Path = oracles.root() / f"ignite{suffix}"
                work.mkdir(exist_ok=True)
                log = oracles.log_dir() / f"forge-oracle{suffix}.log"
                result = oracles.check_forge(mine, work, log)
        except oracle_runner.HarnessCompileError as e:
            print(f"oracle: {engine}: {e}", file=sys.stderr)
            found = chunk_outcome(family, engine, part, wanted, "fail", e)
        except (
            oracles.StepFailed,
            RuntimeError,
            subprocess.CalledProcessError,
        ) as e:
            print(f"oracle: {engine}: {e}", file=sys.stderr)
            if not generated:
                return
            # A missing build or database can be retried. A harness that threw failed.
            outcome = (
                "fail" if isinstance(e, oracle_runner.HarnessCrash) else "incomplete"
            )
            found = chunk_outcome(family, engine, part, wanted, outcome, e)
        else:
            found = report(family, engine, result, wanted)
        with results_lock:
            if generated:
                from . import oracle_findings

                batch.extend(found)
                # Passes and crashes do not depend on another chunk. Keep their
                # results if a later chunk is interrupted.
                ready = [
                    row["check"]
                    for row in found
                    if row.get("kind") not in ("script", "disagreement")
                ]
                append(results, oracle_findings.finish(ready, found, {}))
                published.update(ready)
            else:
                append(results, found)

    width = oracle_seeds.lanes()
    # Start XMage first. A retry can need different chunks for each engine.
    runs: list[tuple[str, list[oracle_seeds.Entry], int]] = []
    for engine, selected_entries in by_engine.items():
        if selected_entries:
            parts = (
                oracle_seeds.chunks(selected_entries, width)
                if generated
                else [selected_entries]
            )
            runs.extend((engine, part, i) for i, part in enumerate(parts))
    try:
        with oracles.locked():
            if width == 1 or len(runs) == 1:
                for run in runs:
                    run_engine(*run)
            else:
                with ThreadPoolExecutor(max_workers=width) as pool:
                    for future in [pool.submit(run_engine, *run) for run in runs]:
                        future.result()
    finally:
        if generated:
            from . import oracle_findings

            by_check = {
                check_name(family, e, ENGINES[0]).rsplit("/", 1)[0]: e for e in entries
            }
            pending = [name for name in names if name not in published]
            append(results, oracle_findings.finish(pending, batch, by_check))
