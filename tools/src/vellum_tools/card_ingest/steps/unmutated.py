"""Step 4 of the landing rule: every node of the definition that a game can read has at
least one mutant.

`vellum_scenario generated` lists under `"unmutated"` each node of the card that no mutant
changes, as `"<node>: <what>"`, and `"unvisited: <kind> x<n>"` for nodes of a kind the
mutation code never reached (`unmutated` in
`engine/crates/vellum_cards/src/mutation/neighbours.rs`). A card with any entry owes `proof`. It
is reported as `unmutated`, once for each `what`, so the buckets
(`unmutated:Players::ThatPlayer`) count the vocabulary that has no neighbours yet.

It reads the lines of the `generated` step's run (`generated.results`). A card that crashed
that run is rejected here as `generated` does, since its file is gone.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from ..report import InfrastructureError
from . import generated

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


def what(entry: str) -> str:
    """The bucket of one entry: its `what`, or `unvisited:<kind>`."""
    if entry.startswith("unvisited: "):
        return "unvisited:" + re.sub(r" x\d+$", "", entry.removeprefix("unvisited: "))
    return entry.rsplit(": ", 1)[-1]


class Unmutated:
    name = "unmutated"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        done = generated.results(cards, step=self.name)
        passed: list[Card] = []
        for card in cards:
            if card in done.crashed:
                report.reject(
                    card, "generated", done.crashed[card], "generated:crashed"
                )
                continue
            entry = done.found.get(card.name)
            if entry is None:
                raise InfrastructureError(
                    self.name,
                    "generated:no-report",
                    done.error or f"missing generated report for {card.name}",
                )
            entries = cast(list[str], entry.get("unmutated", []))
            by_what: dict[str, list[str]] = {}
            for line in entries:
                by_what.setdefault(what(line), []).append(line)
            for named, lines in by_what.items():
                report.reject(card, "unmutated", "; ".join(lines), f"unmutated:{named}")
            if not entries:
                passed.append(card)
        return passed


STEP = Unmutated()
