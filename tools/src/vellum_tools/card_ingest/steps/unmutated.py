"""Step 4 of the landing rule: every node of the definition that a game can read has at
least one mutant.

Not built yet: it passes every card and says so."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


class Unmutated:
    name = "unmutated"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        print(f"{self.name}: not built yet", flush=True)
        return cards


STEP = Unmutated()
