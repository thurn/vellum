"""Readers for player counters: "you get {E}{E}" (`GainEnergy`) and a poison, rad or
experience counter that one player gets (`GivePlayerCounter`).

Both check the Oracle text for who gets the counters and how many, since Phase can drop a
player ("its controller gets {E}"). A `GivePlayerCounter` under a `player_scope` stays
with `b14_scope`'s reader.
"""

from __future__ import annotations

import re

from ..amounts import amount
from ..build import Build
from ..effects import affected, targeted
from ..node import Node, Unsupported, fixed, tag
from ..registry import EFFECTS, Reader
from .b14_scope import NUMBERS, PLAYER_COUNTERS

# How the Oracle text names the player of each Phase target, before "get(s)".
GETTERS: dict[str, str] = {
    "Controller": r"\byou get",
    "Player": r"\btarget player gets",
    "DeclaredPlayer": r"\btarget (?:player|opponent)\b[^.]*?\bgets",
    "DefendingPlayer": r"\bdefending player gets",
    "TriggeringPlayer": r"\bthat player gets",
    "ParentTargetController": r"\bits controller gets",
}
NUMBER_WORDS: dict[int, str] = dict(
    enumerate("two three four five six seven eight nine ten".split(), start=2)
)
# Another player's "get", which `GainEnergy` has no field to say.
THEIR_ENERGY: re.Pattern[str] = re.compile(
    r"\b(?:each (?:player|opponent)|they|players|your opponents)\b[^.]*?\bget\b", re.I
)


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def energy_words(count: int) -> str:
    """ "{E}{E}", or a number word with one symbol ("eight {E}")."""
    repeated = r"(?:\{E\}){" + str(count) + r"}(?!\{E\})"
    word = NUMBER_WORDS.get(count)
    return rf"(?:{repeated}|{word} \{{E\}})" if word else repeated


def gain_energy(code: Node, build: Build) -> str:
    """ "You get {E}{E}" (CR 107.14)."""
    scope = build.scope
    if scope.all_players or scope.duration is not None or scope.up_to:
        raise reject("effect:GainEnergy@subject", "not the controller")
    value = code.take("amount")
    text = build.description
    if THEIR_ENERGY.search(text):
        raise reject("effect:GainEnergy@wording", "another player gets energy")
    if tag(value) == "Fixed":
        count = fixed(value, 1, 255)
        if not re.search(rf"\bget {energy_words(count)}", text, re.I):
            raise reject("effect:GainEnergy@wording", "the text differs")
        return f"add_player_counters(you(), CounterKind::Energy, {count})"
    worded = r"\bget (?:that many \{E\}|an amount of \{E\}|\{E\}\s+for each)"
    if not re.search(worded, text, re.I):
        raise reject("effect:GainEnergy@wording", "no computed number")
    return (
        "Effect::AddPlayerCounters { player: you(), kind: CounterKind::Energy, "
        f"count: {amount(value, build)} }}"
    )


def one_player(scoped: Reader) -> Reader:
    """ "Defending player gets a poison counter"; a scope's players stay with `scoped`."""

    def read(code: Node, build: Build) -> str:
        if build.scope.all_players:
            return scoped(code, build)
        getter = GETTERS.get(tag(code.fields.get("target")) or "")
        if getter is None:
            raise reject("effect:GivePlayerCounter.target", "no such player")
        kind = code.take("counter_kind")
        if not isinstance(kind, str) or kind not in PLAYER_COUNTERS:
            raise reject(
                "effect:GivePlayerCounter.counter_kind", f"unsupported {kind!r}"
            )
        count = fixed(code.take("count"), 1, 5)
        worded = rf"{getter} {NUMBERS[count]} {PLAYER_COUNTERS[kind]} counters?\b"
        if not re.search(worded, build.description, re.I):
            raise reject("effect:GivePlayerCounter@wording", "the text differs")
        subject = affected(code, build, "GivePlayerCounter")
        if not subject.players:
            raise reject("effect:GivePlayerCounter.target", "not a player")
        return targeted(
            build,
            subject,
            f"add_player_counters({subject.players}, CounterKind::{kind}, {count})",
        )

    return read


def may_pay_energy(count: int) -> tuple[str, str]:
    """The `CostPart` and the Oracle words of "you may pay {E}{E}"."""
    return f"CostPart::PayCounters(CounterKind::Energy, {count})", "{E}" * count


EFFECTS.register("GainEnergy", gain_energy)
EFFECTS.readers["GivePlayerCounter"] = one_player(EFFECTS.reader("GivePlayerCounter"))
