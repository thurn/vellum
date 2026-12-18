"""Step 8 of the landing rule: random games that include the card raise no invariant.

Not built yet: it passes every card and says so."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


class Fuzz:
    name = "fuzz"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        print(f"{self.name}: not built yet", flush=True)
        return cards


STEP = Fuzz()
