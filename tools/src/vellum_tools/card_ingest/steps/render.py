"""Step 2 of the landing rule: the card's rendered rules text equals its Oracle text exactly
(`render_diff.compare`). No entry of `data/card-text-allowlist.json` applies: that list pins
the differences of cards someone read. Every card renders in one call. A rejected card's
bucket is the first difference found, as `'removed' -> 'added'` words."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ... import card_check, render_diff

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report


class Render:
    name = "render"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        command = render_diff.render_command([c.name for c in cards])
        found = render_diff.parse(card_check.command(command))
        if isinstance(found, str):
            for card in cards:
                report.reject(card, "render", found, "render:failed")
            return []
        by_name = dict(found)
        passed: list[Card] = []
        for card in cards:
            faces = by_name.get(card.name)
            if faces is None:
                report.reject(
                    card, "render", "the renderer printed no faces", "render:missing"
                )
                continue
            oracle = render_diff.oracle_faces(card.record)
            diff = render_diff.compare(card.name, oracle, faces)
            if diff.matches:
                passed.append(card)
                continue
            first = diff.causes[0] if diff.causes else "differs"
            report.reject(card, "render", "\n".join(diff.lines), f"render:{first}")
        return passed


STEP = Render()
