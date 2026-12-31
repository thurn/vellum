"""The summary of an oracle's results: one status per scenario, with the listed disagreements
(`data/oracle-divergences.json`, the oracle's rules bugs, and `data/oracle-unconfirmed.json`)
taken out of the failures."""

from __future__ import annotations

import functools
import json
import re
from collections.abc import Callable, Iterable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from . import oracle_lists

JsonObject = dict[str, object]


@dataclass(frozen=True)
class Divergence:
    """A known disagreement with an oracle, with the rule that Vellum follows. A rules bug of
    the oracle names the `code` at fault; an unconfirmed one has a `kind` instead."""

    oracle: str
    card: str
    scenario: str
    cr: str
    reason: str
    code: str = ""
    kind: str = ""


def match_key(card: object, scenario: object) -> str:
    """What an entry and the scenario it names have in common: "card / scenario", a
    generated scenario without its number."""
    return f"{card} / {oracle_lists.unnumbered(str(scenario))}"


def divergences(path: Path, oracle: str) -> dict[str, Divergence]:
    """The allowlist's entries for `oracle`, by `match_key`."""
    found = [Divergence(**e) for e in oracle_lists.entries(path)]
    return {match_key(d.card, d.scenario): d for d in found if d.oracle == oracle}


def keep_live_entries(scenarios: Sequence[JsonObject]) -> None:
    """Unmarks `stale_allowlist` where another scenario that the same entry matches still
    fails: an entry is stale only when none of them does."""
    live = {
        match_key(s["card"], s["name"])
        for s in scenarios
        if s["status"] == "allowlisted"
    }
    for s in scenarios:
        if match_key(s["card"], s["name"]) in live:
            s.pop("stale_allowlist", None)


def database_fault(
    failures: Iterable[str | None], implemented: Callable[[], set[str]]
) -> str | None:
    """The first of XMage's failure messages that shows that it could not load its card
    database, which is a fault of the machine and no verdict on any scenario. A card XMage
    cannot find counts only when `implemented` (read only then) says XMage has it: otherwise
    the scenario named a card wrongly."""
    cards = functools.cache(implemented)
    for failure in filter(None, failures):
        if "can't find card names in database" in failure or (
            'expansionDao" is null' in failure
        ):
            return failure
        missing = re.search(r"Couldn't find a card: (.+)", failure)
        if missing and missing[1].strip() in cards():
            return failure
    return None


def summarize(
    results: Sequence[JsonObject],
    skipped: Sequence[JsonObject],
    allowed: Mapping[str, Divergence],
) -> JsonObject:
    """One status per scenario (pass, fail, allowlisted, unsupported) and their counts. A
    scenario on the allowlist that passes is reported too: its entry is stale."""
    scenarios: list[JsonObject] = []
    for r in results:
        entry: JsonObject = {"card": r["card"], "name": r["name"]}
        divergence = allowed.get(match_key(r["card"], r["name"]))
        if r["status"] == "unsupported":
            entry["status"] = "unsupported"
            entry["reason"] = r["reason"]
        elif r["status"] == "pass":
            entry["status"] = "pass"
            if divergence is not None:
                entry["stale_allowlist"] = True
        elif divergence is not None:
            entry["status"] = "allowlisted"
            entry["cr"] = divergence.cr
            entry["reason"] = divergence.reason
        else:
            entry["status"] = "fail"
            entry["failures"] = r["failures"]
        if "failure_kind" in r:
            entry["failure_kind"] = r["failure_kind"]
        scenarios.append(entry)
    for u in skipped:
        scenarios.append(
            {
                "card": u["card"],
                "name": u["name"],
                "status": "unsupported",
                "reason": u["reason"],
            }
        )
    keep_live_entries(scenarios)
    counts = {
        status: sum(1 for e in scenarios if e["status"] == status)
        for status in ("pass", "fail", "allowlisted", "unsupported")
    }
    stale = sum(1 for e in scenarios if e.get("stale_allowlist"))
    return {**counts, "stale_allowlist": stale, "scenarios": scenarios}


def attention(summary: JsonObject) -> list[JsonObject]:
    """The scenarios of a summary that need a look: all but the clean passes."""
    scenarios = cast(list[JsonObject], summary["scenarios"])
    return [s for s in scenarios if s["status"] != "pass" or s.get("stale_allowlist")]
