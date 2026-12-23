"""A look whose cards Vellum puts into the hand without asking, as its trace records it."""

from __future__ import annotations

from dataclasses import dataclass
from typing import cast

from .card_facts import Json


@dataclass(frozen=True)
class AutomaticTake:
    source: str
    player: int
    cards: list[str]
    after_forced: int

    @staticmethod
    def of(record: Json) -> AutomaticTake:
        return AutomaticTake(
            source=cast(str, record["source"]),
            player=cast(int, record["player"]),
            cards=cast(list[str], record["cards"]),
            after_forced=cast(int, record["after_forced"]),
        )
