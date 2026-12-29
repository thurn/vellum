"""XMage's questions for "starting with you, each player may pay any amount of mana". Its
`ManaUtil.playerPaysXGenericMana` asks every player for X, also one who can pay nothing, whom
Vellum doesn't ask."""

from __future__ import annotations

from dataclasses import replace
from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_optional import optional_answer

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def joins(exporter: Exporter, p: Position) -> bool:
    """Whether the object on top of the stack has the players pay mana together."""
    return bool(p.stack) and (
        exporter.cards.instruction(cast(str, p.stack[-1]["name"]), "JoinMana")
        is not None
    )


def resolving(exporter: Exporter, p: Position) -> None:
    """Answers zero for each player whom Vellum won't ask as the object on top resolves."""
    if not joins(exporter, p):
        return
    asked = set()
    for action in exporter.actions[exporter.index + 1 :]:
        if action["action"] != "Answer":
            break
        asked.add(exporter.player(action["player"]))
    for who in exporter.names:
        if who not in asked:
            exporter.emit(optional_answer(exporter, who, p, "X=0"))


def share(paid: Position, before: int, amount: int) -> Position:
    """The part of `paid` that made `amount` mana after the first `before`. Vellum records the
    taps of every player who pays together, in the order they paid."""
    taps: list[str] = []
    mana: list[Json] = []
    made = 0
    for tap, unit in zip(paid.taps, paid.mana, strict=True):
        if before <= made < before + amount:
            taps.append(tap)
            mana.append(unit)
        made += cast(int, unit["amount"])
    return replace(paid, taps=taps, mana=mana)


def answer(exporter: Exporter, who: str, p: Position, amount: int) -> bool:
    """Queues the amount `who` pays and the mana they pay it with, if the object on top has the
    players pay together."""
    if not joins(exporter, p):
        return False
    exporter.emit(f'setChoice({who}, "X={amount}");')
    if amount == 0:
        return True
    first = exporter.index
    while first and exporter.trace[first - 1].purpose == "pay-up-to":
        first -= 1
    before = sum(
        cast(int, cast(Json, action["pick"])["n"])
        for action in exporter.actions[first : exporter.index]
    )
    after = exporter.index + 1
    while after < len(exporter.trace) and exporter.trace[after].purpose == "pay-up-to":
        after += 1
    if after < len(exporter.trace):
        paid = exporter.trace[after]
        if len(paid.taps) == len(paid.mana):
            paid = share(paid, before, amount)
        exporter.payments.float_for_unless(exporter, who, p, [paid])
    return True
