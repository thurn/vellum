"""Counters that a spell or ability distributes among untargeted permanents as it resolves."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

from .card_facts import Cards, Json

PURPOSE = "distribute-counters"
KINDS = ("DistributeCounters", "DistributeCountersBy")


def _distribution(cards: Cards, stack: Sequence[Json]) -> Json | None:
    """The distribution of counters that the top of `stack` does, if it does one."""
    if not stack:
        return None
    name = cast(str, stack[-1]["name"])
    return next((i for kind in KINDS if (i := cards.instruction(name, kind))), None)


def chooses_some(cards: Cards, stack: Sequence[Json], action: Json) -> bool:
    """Whether `action` says yes to Vellum's question of whether to distribute any counters
    at all. An oracle asks only which permanents get them, so the shares answer it."""
    found = _distribution(cards, stack)
    return (
        found is not None
        and not found.get("may")
        and action.get("action") == "Answer"
        and cast(Json, action.get("pick", {})).get("pick") == "Yes"
    )


def shares(
    cards: Cards, stack: Sequence[Json], later: Sequence[Json]
) -> list[Json] | None:
    """The `card` and `count` of each share that resolving the top of `stack` puts, from the
    trace entries `later` than the Resolve, or None if it distributes nothing.

    Vellum asks for no share that has only one possible size, and an oracle asks for all of
    them, so the answers alone do not say how the counters were divided. The counters are put
    together after the last question, so they are in the first entry that has any."""
    if _distribution(cards, stack) is None:
        return None
    for position in later:
        if put := cast("list[Json]", position.get("counters", [])):
            return put
        if position.get("kind") == "Priority":
            break
    return []


def add_shares(step: Json, cards: Cards, trace: Sequence[Json], index: int) -> None:
    """Gives a Resolve step for Forge the shares its harness divides the counters by. A scenario
    exported without a trace of its positions has none to give."""
    if step["op"] == "resolve" and index < len(trace):
        stack = cast("list[Json]", trace[index].get("stack", []))
        put = shares(cards, stack, trace[index + 1 :])
        if put is not None:
            step["counters"] = put


def replays_share(steps: Sequence[Json], purpose: object) -> bool:
    """Whether an answer for `purpose` gives a share that the Resolve step before it holds."""
    last = next((s for s in reversed(steps) if s["op"] != "assert"), None)
    return purpose == PURPOSE and last is not None and "counters" in last
