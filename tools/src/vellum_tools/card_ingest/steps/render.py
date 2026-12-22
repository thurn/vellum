"""Step 2 of the landing rule: the card's rendered rules text equals its Oracle text exactly
(`render_diff.compare`). No entry of `data/card-text-allowlist.json` applies: that list pins
the differences of cards someone read. `just set check`, whose cards an agent wrote, passes
`pins=True` and accepts them. Every card renders in one call. A rejected card's
bucket is the first difference found, as `'removed' -> 'added'` words."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ... import card_check, render_diff
from ..report import InfrastructureError

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


class Render:
    name = "render"

    def __init__(self, pins: bool = False, scenario: list[str] | None = None) -> None:
        self.pins = pins
        self.scenario = scenario

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        names = [c.name for c in cards]
        command = (
            [*self.scenario, "render", "--json", *names]
            if self.scenario
            else render_diff.render_command(names)
        )
        try:
            found = render_diff.parse(card_check.command(command))
        except (KeyError, TypeError, ValueError) as error:
            raise InfrastructureError(self.name, "render:failed", str(error)) from error
        if isinstance(found, str):
            raise InfrastructureError(self.name, "render:failed", found)
        by_name = dict(found)
        passed: list[Card] = []
        for card in cards:
            faces = by_name.get(card.name)
            if not faces:
                raise InfrastructureError(
                    self.name,
                    "render:missing",
                    f"the renderer printed no faces for {card.name}",
                )
            oracle = render_diff.oracle_faces(card.record)
            diff = render_diff.compare(card.name, oracle, faces)
            if diff.matches or (
                self.pins and card_check.pinned_reason(card.name, diff)
            ):
                passed.append(card)
                continue
            first = diff.causes[0] if diff.causes else "differs"
            report.reject(card, "render", "\n".join(diff.lines), f"render:{first}")
        return passed


STEP = Render()
