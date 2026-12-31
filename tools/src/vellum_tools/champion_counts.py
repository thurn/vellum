"""The champion benchmark's counts and the per-deck report (docs/benchmarking.md).

`lucca_counts` counts the champion's decisions under Callgrind, one benchmark per pairing of the
Lucca decks in its `decide` group, and reports the engine steps those decisions spent, as
`lucca_steps` does from a native run. The gate is the sum of the `decide` group. A deck's instructions per step are the sum of
counts over the pairings that contain it divided by the sum of their steps, and a mirror (a deck
against itself) counts once.
"""

from __future__ import annotations

import json
import statistics
from dataclasses import dataclass

COUNTS_BENCH = "lucca_counts"
STEPS_BENCH = "lucca_steps"
# The gated benchmark: every benchmark of the `decide` group, summed.
GATED = f"{COUNTS_BENCH}::decide::*"
DECIDE_PREFIX = f"{COUNTS_BENCH}::decide::"
# The tracked, ungated benchmarks: Dandân's decisions and four-player Commander's.
TRACKED = {
    "champion-dandan": f"{COUNTS_BENCH}::dandan::shared_deck::forgetful_fish",
    "champion-commander": f"{COUNTS_BENCH}::commander::free_for_all::four_players",
}


# Lucca dispatches these filters to disjoint runtime corpus files. Everything else
# the harness measures (including the deck lists and card data) is in the executable.
# Fingerprint each built binary once, even if several workloads use it. Add any
# new files the harness reads at runtime to the corresponding workload's inputs.
WORKLOAD_KEYS = """\
import hashlib
import json
import os
import sys
from pathlib import Path

scope, tools, *workloads = sys.argv[1:]
corpus = Path("crates/vellum_bench/corpus")
executables = {}
environment = {
    name: value for name, value in os.environ.items()
    if name.startswith("GUNGRAUN_") and name != "GUNGRAUN_HOME"
}

def digest(path):
    with open(path, "rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def fingerprint(tag, binary, benchmark):
    if tag == "rollouts" and benchmark == "lucca_counts::decide::*":
        files = sorted((corpus / "lucca").glob("*.json"))
    elif tag == "champion-dandan" and benchmark == "lucca_counts::dandan::shared_deck::forgetful_fish":
        files = [corpus / "dandan.json"]
    elif tag == "champion-commander" and benchmark == "lucca_counts::commander::free_for_all::four_players":
        files = [corpus / "commander.json"]
    else:
        return "-"
    if not files:
        return "-"
    try:
        measured = [(str(path), digest(path)) for path in files]
        if binary not in executables:
            executables[binary] = digest(binary)
    except OSError:
        return "-"
    inputs = [scope, tools, benchmark, executables[binary], measured, environment]
    return hashlib.sha256(json.dumps(inputs, sort_keys=True).encode()).hexdigest()

# Keep one entry per workload, including those whose inputs could not be hashed.
args = zip(workloads[::3], workloads[1::3], workloads[2::3], strict=True)
print(" ".join(fingerprint(tag, binary, benchmark) for tag, binary, benchmark in args))
"""


def benchmark_id(pairing: str) -> str:
    """The Gungraun benchmark id of the pairing `a--b`: each deck key's hyphens become
    underscores and the two keys are joined by one underscore (`lucca_counts.rs`)."""
    return "_".join(deck.replace("-", "_") for deck in pairing.split("--"))


def instructions(summary: dict[str, object]) -> int | None:
    """The `Ir` count of one Gungraun JSON summary."""
    for profile in summary.get("profiles", []):  # type: ignore[attr-defined]
        if profile.get("tool") == "Callgrind":
            return int(profile["data"]["total"]["metrics"]["Ir"]["values"]["new"])
    return None


def summaries(stdout: str) -> list[dict[str, object]]:
    found = []
    for line in stdout.splitlines():
        if line.startswith("{"):
            try:
                found.append(json.loads(line))
            except json.JSONDecodeError:
                continue
    return found


def decide_counts(stdout: str) -> dict[str, int]:
    """The count of each benchmark of the `decide` group, by Gungraun's benchmark id."""
    counts: dict[str, int] = {}
    for summary in summaries(stdout):
        path = f"{summary.get('module_path')}::"
        if not path.startswith(DECIDE_PREFIX):
            continue
        n = instructions(summary)
        if n is not None:
            counts[str(summary.get("id"))] = n
    return counts


def steps_by_pairing(stdout: str) -> dict[str, int]:
    """The steps each pairing's decisions spent, from the JSON lines of the counts
    (`{"pairing": "a--b", "steps": n}`, `dandan` for the shared-deck game and `commander`
    for four-player Commander)."""
    steps: dict[str, int] = {}
    for summary in summaries(stdout):
        if "pairing" in summary and "steps" in summary:
            steps[str(summary["pairing"])] = int(summary["steps"])  # type: ignore[call-overload]
    return steps


@dataclass(frozen=True)
class DeckRow:
    deck: str
    instructions: int
    steps: int

    @property
    def per_step(self) -> float:
        return self.instructions / self.steps


def deck_rows(counts: dict[str, int], steps: dict[str, int]) -> list[DeckRow]:
    """Each deck's instructions and steps over the pairings that contain it. A pairing whose
    count or steps are missing is left out of every deck's sums, and a mirror counts once.
    """
    totals: dict[str, list[int]] = {}
    for pairing, n_steps in steps.items():
        if pairing in ("dandan", "commander"):
            continue
        count = counts.get(benchmark_id(pairing))
        if count is None:
            continue
        for deck in dict.fromkeys(pairing.split("--")):
            row = totals.setdefault(deck, [0, 0])
            row[0] += count
            row[1] += n_steps
    return [DeckRow(deck, ir, n) for deck, (ir, n) in sorted(totals.items()) if n > 0]


def median_ratio(rows: list[DeckRow]) -> dict[str, float]:
    """Each deck's instructions per step over the median of all the decks'."""
    if not rows:
        return {}
    median = statistics.median(row.per_step for row in rows)
    return {row.deck: row.per_step / median for row in rows}


def table(rows: list[DeckRow]) -> list[str]:
    """The per-deck report: instructions per step and the ratio to the median."""
    ratios = median_ratio(rows)
    width = max((len(row.deck) for row in rows), default=4)
    lines = [f"{'deck':<{width}}  {'instructions/step':>18}  {'vs median':>9}"]
    for row in sorted(rows, key=lambda r: -r.per_step):
        lines.append(
            f"{row.deck:<{width}}  {row.per_step:>18,.0f}  {ratios[row.deck]:>8.2f}x"
        )
    return lines


def per_step_by_deck(counts: dict[str, int], steps: dict[str, int]) -> dict[str, float]:
    return {row.deck: row.per_step for row in deck_rows(counts, steps)}


def detail(decks: dict[str, float]) -> str:
    """The per-deck table on one line, for a check result's message."""
    rows = [DeckRow(deck, round(value * 1000), 1000) for deck, value in decks.items()]
    ratios = median_ratio(rows)
    cells = [
        f"{row.deck} {row.per_step:,.0f} ({ratios[row.deck]:.2f}x)"
        for row in sorted(rows, key=lambda r: -r.per_step)
    ]
    return f"instructions per step: {', '.join(cells)}"
