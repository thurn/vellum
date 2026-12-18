"""Step 6 of the landing rule: every scenario of the card that `vellum_scenario dump` exports
passes in XMage or in Forge, and none fails in either.

Every card goes to one oracle run, `vl oracle <names> --no-sim`, which holds the oracle lock.
Its summary lists only the scenarios that did not pass, so each scenario's status is read from
the full report file the summary names under `report`. A scenario that fails in either oracle
rejects the card (bucket `oracle:<engine>:failed`). So does one that passes in neither, because
both report it `unsupported` (`oracle:<engine>:<reason>`) or it is only `allowlisted`. A card
with no exported scenario is rejected too.

Each rejection says whether the rule before 2026-12-15 would have passed the card (`old_rule`):
that asked only that one generated scenario pass in one oracle and none fail.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import TYPE_CHECKING, cast

from ... import card_check, card_store, paths
from .generated import crash

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

Json = card_store.Json
ENGINES = ("xmage", "forge")


def command(names: list[str]) -> list[str]:
    return [sys.executable, "-m", "vellum_tools.cli", "oracle", *names, "--no-sim"]


def problems(by_engine: dict[str, list[Json]]) -> list[tuple[str, str]]:
    """Each bucket the card's scenarios fall in, with what was found there, by scenario."""
    names = sorted({str(s["name"]) for found in by_engine.values() for s in found})
    out: dict[str, list[str]] = {}
    for name in names:
        seen = {
            engine: s
            for engine, found in by_engine.items()
            for s in found
            if s["name"] == name
        }
        statuses = {engine: str(s["status"]) for engine, s in seen.items()}
        for engine, s in seen.items():
            if s["status"] == "fail":
                why = s.get("failure") or s.get("failures") or "failed"
                out.setdefault(f"oracle:{engine}:failed", []).append(f"{name}: {why}")
        if "pass" in statuses.values() or "fail" in statuses.values():
            continue
        for engine in ENGINES:
            s = seen.get(engine)
            if s is None:
                bucket = f"oracle:{engine}:not played"
            elif s["status"] == "unsupported":
                bucket = f"oracle:{engine}:{s.get('reason', 'unsupported')}"
            else:
                bucket = f"oracle:{engine}:{s['status']}"
            out.setdefault(bucket, []).append(name)
    return [(bucket, "\n".join(found)) for bucket, found in out.items()]


def old_rule(by_engine: dict[str, list[Json]]) -> bool:
    """Whether a generated scenario passed in one oracle and none failed."""
    every = [s for found in by_engine.values() for s in found]
    return any(
        s.get("generated") is True and s["status"] == "pass" for s in every
    ) and (not any(s["status"] == "fail" for s in every))


class Oracles:
    name = "oracles"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        result = card_check.command(command([c.name for c in cards]), paths.REPO)
        summary = card_check.oracle_summary(result.stdout)
        full: Json | None = None
        if summary is not None and "report" in summary:
            try:
                full = cast(Json, json.loads(Path(str(summary["report"])).read_text()))
            except (OSError, ValueError):
                full = None
        if full is None:
            error = crash(result.stdout + result.stderr)
            for card in cards:
                report.reject(card, "oracle", error, "oracle:could not run")
            return []
        passed: list[Card] = []
        for card in cards:
            by_engine = {
                engine: [
                    s
                    for s in cast(list[Json], cast(Json, full[engine])["scenarios"])
                    if s["card"] == card.name
                ]
                for engine in ENGINES
                if engine in full
            }
            if not any(by_engine.values()):
                report.reject(
                    card, "oracle", "no scenario was exported", "oracle:no scenarios"
                )
                continue
            found = problems(by_engine)
            if not found:
                passed.append(card)
                continue
            earlier = old_rule(by_engine)
            for bucket, detail in found:
                report.reject(card, "oracle", detail, bucket, old_rule=earlier)
        return passed


STEP = Oracles()
