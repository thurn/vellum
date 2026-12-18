"""Step 3 of the landing rule: no ability of the draft differs from an audited card's
ability with the same text.

Not built yet: it passes every card and says so."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


class Agree:
    name = "agree"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        print(f"{self.name}: not built yet", flush=True)
        return cards


STEP = Agree()
