"""Step 6 of the landing rule: of the card's scenarios that `vellum_scenario dump` exports, none
fails in XMage or in Forge, and at least one passes.

Every card goes to one oracle run, `vl oracle <names> --no-sim`, which holds the oracle lock.
Its summary lists only the scenarios that did not pass, so each scenario's status is read from
the full report file the summary names under `report`. A scenario that fails in either oracle
rejects the card (bucket `oracle:<engine>:failed`). One that passes in neither, because both
report it `unsupported` (`oracle:<engine>:<reason>`) or it is only `allowlisted`, is the debt
`oracle-gap`. A card of which no scenario passed in either oracle, or none was exported, is
rejected as `unconfirmed`: nobody has read a draft, so then nothing independent supports it.

A card whose own scenario dump panics is rejected (`oracle:crashed`, with the panic). `vl
oracle` finds it before it plays anything, by dumping the cards in halves (`split_runs.py`), then
plays every other card's scenarios together, and its report lists the card under `crashed`. A
run that panics later, with no report, names no card, so the step splits the cards in halves and
runs them again, and only a card whose own run panics is rejected. A run that fails in some
other way, with no report, rejects every card in it (`oracle:could not run`).

Each finding says whether the rule before 2026-12-15 would have passed the card (`old_rule`):
that asked only that one generated scenario pass in one oracle and none fail.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import TYPE_CHECKING, cast

from ... import card_check, card_store, paths
from ..report import UNCONFIRMED, InfrastructureError
from .generated import crash
from ...split_runs import split

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

Json = card_store.Json
ENGINES = ("xmage", "forge")


def command(names: list[str]) -> list[str]:
    return [sys.executable, "-m", "vellum_tools.cli", "oracle", *names, "--no-sim"]


def problems(card: str, by_engine: dict[str, list[Json]]) -> list[tuple[str, str]]:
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
                # The card's name would keep cards with one cause from grouping.
                reason = str(s.get("reason", "unsupported")).replace(card, "CARD")
                bucket = f"oracle:{engine}:{reason}"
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


def played(cards: list[Card], *, scenario_built: bool = False) -> Json | str:
    """The full report of one oracle run of the cards, or what the run said when it wrote
    none."""
    args = command([c.name for c in cards])
    if scenario_built:
        args.append("--scenario-built")
    result = card_check.command(args, paths.REPO)
    summary = card_check.oracle_summary(result.stdout)
    if summary is not None and "report" in summary:
        try:
            return cast(Json, json.loads(Path(str(summary["report"])).read_text()))
        except (OSError, ValueError):
            pass
    return crash(result.stdout + result.stderr)


class Oracles:
    name = "oracles"
    scenario_built = False

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        found = split(
            cards,
            lambda group: played(group, scenario_built=self.scenario_built),
            lambda error: "panicked at" in error,
        )
        for card, error in found.crashed:
            report.reject(card, "oracle", error, "oracle:crashed")
        if found.failed:
            raise InfrastructureError(
                self.name, "oracle:could not run", found.failed[0][1]
            )
        passed: set[str] = set()
        timing_totals: dict[str, float] = {}
        overlapped_runs = 0
        timed_runs = 0
        for group, full in found.finished:
            timings = full.get("timings")
            if isinstance(timings, dict):
                timed_runs += 1
                if timings.get("overlap") is True:
                    overlapped_runs += 1
                for key in (
                    "dump_seconds",
                    "lock_wait_seconds",
                    "playback_seconds",
                    "xmage_seconds",
                    "forge_seconds",
                ):
                    value = timings.get(key)
                    if isinstance(value, (int, float)) and not isinstance(value, bool):
                        timing_totals[key] = timing_totals.get(key, 0.0) + float(value)
            crashed = {
                str(c["card"]): str(c["error"])
                for c in cast(list[Json], full.get("crashed", []))
            }
            for card in group:
                if card.name in crashed:
                    report.reject(card, "oracle", crashed[card.name], "oracle:crashed")
            rest = [card for card in group if card.name not in crashed]
            passed |= {card.name for card in self.judged(rest, full, report)}
        if timed_runs:
            report.note(
                "oracles",
                {
                    **{key: round(val, 3) for key, val in timing_totals.items()},
                    "runs": timed_runs,
                    "overlapped_runs": overlapped_runs,
                },
            )
        return [c for c in cards if c.name in passed]

    def judged(self, cards: list[Card], full: Json, report: Report) -> list[Card]:
        """Reports each card whose scenarios the report says did not all pass. Returns the
        others."""
        if not cards:
            return []
        passed: list[Card] = []
        for card, by_engine in scenarios_of(cards, full):
            every = [s for scenarios in by_engine.values() for s in scenarios]
            found = problems(card.name, by_engine)
            earlier = old_rule(by_engine)
            for bucket, detail in found:
                report.reject(card, "oracle", detail, bucket, old_rule=earlier)
            if not any(s["status"] in ("pass", "fail") for s in every):
                said = (
                    "no scenario passed in either oracle"
                    if every
                    else "no scenario was exported"
                )
                report.reject(card, UNCONFIRMED, said, UNCONFIRMED)
            elif not found:
                passed.append(card)
        return passed


def scenarios_of(
    cards: list[Card], full: Json
) -> list[tuple[Card, dict[str, list[Json]]]]:
    """Each card with its scenarios in each engine, from a run's full report. A report that
    lacks an engine is a fault of the run, not of a card."""
    missing_engines = [
        engine
        for engine in ENGINES
        if not isinstance(full.get(engine), dict)
        or not isinstance(cast(Json, full[engine]).get("scenarios"), list)
    ]
    if missing_engines:
        raise InfrastructureError(
            STEP.name,
            "oracle:incomplete",
            f"oracle report missing engine(s): {', '.join(missing_engines)}",
        )
    engine_scenarios = {
        engine: cast(list[Json], cast(Json, full[engine])["scenarios"])
        for engine in ENGINES
    }
    card_names = {card.name for card in cards}
    present_engines = [
        engine
        for engine, scenarios in engine_scenarios.items()
        if any(s.get("card") in card_names for s in scenarios)
    ]
    empty_engines = [engine for engine in ENGINES if engine not in present_engines]
    if present_engines and empty_engines:
        raise InfrastructureError(
            STEP.name,
            "oracle:incomplete",
            f"oracle report has no scenarios from {', '.join(empty_engines)}",
        )
    return [
        (
            card,
            {
                engine: [s for s in scenarios if s["card"] == card.name]
                for engine, scenarios in engine_scenarios.items()
            },
        )
        for card in cards
    ]


STEP = Oracles()
