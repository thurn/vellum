"""Step 2 of the landing rule: the card's rendered rules text equals its Oracle text exactly
(`render_diff.compare`). Nothing the `card-text` check allows a card that someone read applies.
`just set check`, whose cards an agent wrote, passes `pins=True` and accepts that: the same words
in another phrasing, or an entry of `data/card-text-allowlist.json` (card_text.py). It keeps those
differences in `differing`, since a card that neither oracle confirms needs its exact text. Every
card renders in one call. A rejected card's
bucket is the first difference found, as `'removed' -> 'added'` words.

A card file that calls its card by another name, such as both faces' names for a double-faced
card, leaves the renderer without the card. That card alone is rejected, as `render:name`.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

from ... import card_check, card_text, render_diff
from ..report import InfrastructureError

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

# What `vellum_scenario render` prints before it stops at a name that no built card has.
UNKNOWN: re.Pattern[str] = re.compile(r'no card named "(.+)"')


class Render:
    name = "render"

    def __init__(self, pins: bool = False, scenario: list[str] | None = None) -> None:
        self.pins = pins
        self.scenario = scenario
        # The accepted cards whose text differs from their Oracle text, by name.
        self.differing: dict[str, render_diff.Diff] = {}
        # Every rendered card's comparison, by its name in the card store.
        self.compared: dict[str, render_diff.Diff] = {}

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
            unknown = UNKNOWN.search(found)
            named = [c for c in cards if unknown and c.name == unknown[1]]
            if named:
                report.reject(
                    named[0],
                    "render",
                    f"the file's `Card::` constant is not the one for {named[0].name!r}. "
                    "A double-faced card is named by its front face alone.",
                    "render:name",
                )
                rest = [c for c in cards if c is not named[0]]
                return self.run(rest, report, measure)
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
            self.compared[str(card.record["name"])] = diff
            if diff.matches:
                passed.append(card)
                continue
            if self.pins and card_text.accepted(str(card.record["name"]), diff, False):
                self.differing[card.name] = diff
                passed.append(card)
                continue
            reject(card, diff, report, self.pins)
        return passed


def reject(card: Card, diff: render_diff.Diff, report: Report, pins: bool) -> None:
    first = diff.causes[0] if diff.causes else "differs"
    detail = list(diff.lines)
    if pins:
        name = str(card.record["name"])
        detail.append(card_text.suggested(name, card_text.pins(diff, False)))
    report.reject(card, "render", "\n".join(detail), f"render:{first}")


STEP = Render()
