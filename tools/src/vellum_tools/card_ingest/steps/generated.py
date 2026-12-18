"""Step 5 of the landing rule: the card has generated scenarios, and they kill every mutant of
its definition in a way an oracle could see (`Seen::ByOracles` in
`engine/crates/vellum_cards/src/mutation.rs`).

Every card goes to one `vellum_scenario generated` process, which prints a line of JSON per
card. A card with no generated scenarios is rejected as `no-scenarios`. One with a surviving
mutant is rejected as `generated`, once for each kind of node that survived
(`generated:Amount`), so the buckets count the vocabulary each kind of failure comes from.
"""

from __future__ import annotations

import json
from typing import TYPE_CHECKING, cast

from ... import card_check, card_store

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


def lines(stdout: str) -> dict[str, Json]:
    """Each card's report among what the command printed, by card name."""
    found: dict[str, Json] = {}
    for line in stdout.splitlines():
        if line.startswith("{"):
            entry = cast(Json, json.loads(line))
            found[str(entry["card"])] = entry
    return found


class Generated:
    name = "generated"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        result = card_check.command(command([c.name for c in cards]))
        found = lines(result.stdout)
        error = card_check.first_error(result.stdout + result.stderr)
        passed: list[Card] = []
        for card in cards:
            entry = found.get(card.name)
            if entry is None:
                report.reject(card, "generated", error, "generated:no-report")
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
