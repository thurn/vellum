"""Step 5 of the landing rule: the card has generated scenarios, and they kill every mutant of
its definition in a way an oracle could see (`Seen::ByOracles` in
`engine/crates/vellum_cards/src/mutation.rs`).

Every card goes to one `vellum_scenario generated` process, which prints a line of JSON per
card. A card with no generated scenarios is rejected as `no-scenarios`, and one with a scenario
that cannot be played as `generated:unplayable`. One with a surviving mutant owes `proof`. It is
reported as `generated`, once for each kind of node that survived (`generated:Amount`), so the
buckets count the vocabulary each kind of survivor comes from.

The process prints each card's line as it finishes, so when it crashes (a panic in the rules
engine on a draft) the first card without a line is the one that crashed it. That card is
rejected as `generated:crashed` and its file deleted, since the oracle dump would crash on it
too, and the rest run again in a new process.

The `unmutated` step, which comes first, reads the same lines: `results` runs the process once
for both.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from typing import TYPE_CHECKING, cast

from ... import card_check, card_store, progress
from ..report import InfrastructureError

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

Json = card_store.Json


def command(names: list[str]) -> list[str]:
    return [
        "cargo",
        "run",
        "--quiet",
        "-p",
        "vellum_cards",
        "--features",
        "scenarios",
        "--bin",
        "vellum_scenario",
        "--",
        "generated",
        *(arg for name in names for arg in ("--card", name)),
    ]


def crash(output: str) -> str:
    """What a crashed process said: its panic's place and message, else its error."""
    said = output.splitlines()
    for i, line in enumerate(said):
        if "panicked at" in line:
            return "\n".join(said[i : i + 2]).strip()
    return card_check.first_error(output)


def lines(stdout: str) -> dict[str, Json]:
    """Each card's report among what the command printed, by card name."""
    found: dict[str, Json] = {}
    for line in stdout.splitlines():
        if line.startswith("{"):
            entry = cast(Json, json.loads(line))
            found[str(entry["card"])] = entry
    return found


@dataclass
class Run:
    """What `vellum_scenario generated` printed for some cards."""

    cards: list[Card]
    # Each card's line, by card name.
    found: dict[str, Json]
    # What each card that crashed the process said. Its file is deleted.
    crashed: dict[Card, str]
    # The first error of the last process.
    error: str


# The last run, which a later step reuses when it covered every card that step is given.
_last: list[Run] = []


def results(cards: list[Card], step: str = "generated") -> Run:
    """The lines of `cards`, from the last run when that run covered them all."""
    if _last and all(any(c is d for d in _last[0].cards) for c in cards):
        return _last[0]
    _last.clear()
    found: dict[str, Json] = {}
    crashed: dict[Card, str] = {}
    error = ""
    remaining = list(cards)
    while remaining:
        progress.say(f"ingest generated: playing {len(remaining)} cards")
        result = card_check.command(command([c.name for c in remaining]))
        output = result.stdout + result.stderr
        try:
            found.update(lines(result.stdout))
        except (ValueError, KeyError) as parse_error:
            raise InfrastructureError(
                step,
                "generated:no-report",
                f"malformed generated output: {parse_error}",
            ) from parse_error
        error = card_check.first_error(output)
        missing = [c for c in remaining if c.name not in found]
        if not missing:
            # The generator exits with 1 for unplayable scenarios and prints
            # their failures. Any other unsuccessful exit lacks a full verdict.
            unplayable = any(found[c.name].get("failures") for c in remaining)
            if result.returncode != (1 if unplayable else 0):
                raise InfrastructureError(
                    step,
                    "generated:no-report",
                    error or f"unexpected generator exit {result.returncode}",
                )
            break
        if result.returncode == 0 or "panicked at" not in output:
            detail = (
                error
                or f"vellum_scenario generated omitted {len(missing)} card(s), first {missing[0].name}"
            )
            raise InfrastructureError(step, "generated:no-report", detail)
        crashed[missing[0]] = crash(output)
        missing[0].remove()
        remaining = missing[1:]
    _last[:] = [Run(list(cards), found, crashed, error)]
    return _last[0]


class Generated:
    name = "generated"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        done = results(cards)
        found, crashed, error = done.found, done.crashed, done.error
        passed: list[Card] = []
        for card in cards:
            entry = found.get(card.name)
            if card in crashed:
                report.reject(card, "generated", crashed[card], "generated:crashed")
            elif entry is None:
                raise InfrastructureError(
                    self.name,
                    "generated:no-report",
                    error or f"missing generated report for {card.name}",
                )
            elif "failures" in entry:
                failures = cast(list[str], entry["failures"])
                report.reject(
                    card, "generated", "\n".join(failures), "generated:unplayable"
                )
            elif not entry["generated"]:
                report.reject(
                    card, "no-scenarios", "no generated scenarios", "no-scenarios"
                )
            elif survivors := cast(list[str], entry["survivors"]):
                kinds = cast(dict[str, str], entry.get("kinds", {}))
                by_kind: dict[str, list[str]] = {}
                for survivor in survivors:
                    kind = kinds.get(survivor, "unknown")
                    by_kind.setdefault(kind, []).append(survivor)
                for kind, named in by_kind.items():
                    report.reject(
                        card, "generated", "; ".join(named), f"generated:{kind}"
                    )
            else:
                passed.append(card)
        return passed


STEP = Generated()
