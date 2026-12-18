"""Step 7 of the landing rule: the card's spec moments play from both seats, and its
recordings pass the interface rules in one desktop and one phone window.

Not built yet: it passes every card and says so."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


class Ui:
    name = "ui"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        print(f"{self.name}: not built yet", flush=True)
        return cards


STEP = Ui()
