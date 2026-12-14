"""Readers for batched discard triggers ("Whenever you discard one or more cards") and
"until your next end step" (`Duration::UntilYourNextEndStep`).

Phase tags a batched discard trigger as `mode: "DiscardedAll"` with `batched: true` and
`valid_target` naming the discarding player (`Controller`/`You`, `Opponent`, or `Any`).
Phase drops card-type qualifiers such as "artifact cards" or "nonland cards" from
`valid_card`, so this reader accepts only the exact unqualified wording ("one or more
cards"). Inside its effect, `EventContextAmount` is `Amount::Carried` ("that many").
Effects that refer to the discarded cards (`TriggeredCards`, `ParentTarget`) are rejected
by the target registry because batched discard triggers do not carry the discarded
objects.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported
from ..registry import DURATIONS, QUANTITIES, TRIGGERS

# Maps Phase's `valid_target` tag to `(Vellum Players, exact trigger clause)`.
DISCARDERS: dict[str, tuple[str, str]] = {
    "Controller": ("Players::You", "Whenever you discard one or more cards"),
    "You": ("Players::You", "Whenever you discard one or more cards"),
    "Opponent": (
        "Players::EachOpponent",
        "Whenever an opponent discards one or more cards",
    ),
    "Any": ("Players::EachPlayer", "Whenever a player discards one or more cards"),
    "EachPlayer": (
        "Players::EachPlayer",
        "Whenever a player discards one or more cards",
    ),
}

BATCHED_DISCARD_OPENING: re.Pattern[str] = re.compile(
    r"^Whenever (?:you discard|an opponent discards|a player discards)"
    r" one or more cards(?: for the first time each turn)?, "
)


def discarded_all(node: Node, build: Build) -> list[Ability]:
    """ "Whenever [player] discard(s) one or more cards" (`Trigger::discards(..).batched()`)."""
    if node.take("batched") is not True:
        raise Unsupported(
            "trigger.DiscardedAll: unbatched trigger is not supported",
            "trigger:DiscardedAll.unbatched",
        )
    node.expect("valid_card", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    target = node.take("valid_target")
    if not isinstance(target, dict) or len(target) != 1:
        raise Unsupported(
            f"trigger.DiscardedAll: unsupported player {target!r}",
            "trigger:DiscardedAll.valid_target",
        )
    tag = target.get("type")
    if not isinstance(tag, str) or tag not in DISCARDERS:
        raise Unsupported(
            f"trigger.DiscardedAll: unsupported player {target!r}",
            "trigger:DiscardedAll.valid_target",
        )
    players, clause = DISCARDERS[tag]
    if not (
        build.description.startswith(f"{clause}, ")
        or build.description.startswith(f"{clause} for the first time each turn, ")
    ):
        raise Unsupported(
            "trigger.DiscardedAll: unsupported wording",
            "trigger:DiscardedAll.wording",
        )
    head = f"Ability::triggered(&Trigger::discards({players}).batched())"
    return [ability(node.take("execute"), build, head)]


def event_context_amount(node: Node, build: Build) -> str:
    """`EventContextAmount` ("that many") inside a batched discard trigger."""
    if BATCHED_DISCARD_OPENING.match(build.description):
        return "Amount::Carried"
    raise Unsupported(
        "qty: EventContextAmount outside a batched discard trigger",
        "qty:EventContextAmount",
    )


def until_your_next_end_step(value: object, build: Build) -> str:
    return "Duration::UntilYourNextEndStep"


TRIGGERS.register("DiscardedAll", discarded_all)
QUANTITIES.register("EventContextAmount", event_context_amount)
DURATIONS.register("UntilYourNextEndStep", until_your_next_end_step)
