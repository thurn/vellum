"""Step 3 of the landing rule: no ability of the draft differs from an audited card's ability
with the same text.

When the drafter takes a clause from Phase and an audited card file (one without the marker
line) says the same clause as its only ability, the draft records an `Audit`
(`draft.Audit`). Two expressions that render the same words can still play differently, and
the render comparison cannot see that, so this step compares their values: every card's pairs
go to one `vellum_scenario same` process, which compares the two abilities as `Debug` prints
them. A card with any pair that differs is rejected as `disagrees`, in the bucket
`disagrees:<clause text>`.
"""

from __future__ import annotations

import json
import tempfile
from pathlib import Path
from typing import TYPE_CHECKING, cast

from ... import card_check, card_store
from ..report import InfrastructureError

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

Json = card_store.Json

# Clauses that mean different things on different cards, such as "its power", which can name
# different objects, mapped to why the step does not compare them. Keyed by the clause as
# `draft.clauses` normalises it. An entry is added only for a measured bucket of cards.
CONTEXTUAL: dict[str, str] = {}


def command(pairs: Path) -> list[str]:
    return [
        "cargo",
        "run",
        "--quiet",
        "-p",
        "vellum_cards",
        "--features",
        "scenarios",
        "--bin",
        "vellum_scenario",
        "--",
        "same",
        str(pairs),
    ]


def pairs(cards: list[Card]) -> list[Json]:
    """The pairs `same` compares: each audit of each card whose clause is not contextual."""
    found: list[Json] = []
    for card in cards:
        for audit in card.draft.audits:
            if audit.text not in CONTEXTUAL:
                found.append(
                    {"card": card.name, "ability": audit.ability, "audited": audit.card}
                )
    return found


class Agree:
    name = "agree"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        compared = pairs(cards)
        report.note(
            "agree",
            {
                "audits": len(compared),
                "cards": len({str(pair["card"]) for pair in compared}),
            },
        )
        if not compared:
            return list(cards)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "pairs.json"
            path.write_text(json.dumps(compared), encoding="utf-8")
            result = card_check.command(command(path))
        if result.returncode != 0:
            error = card_check.first_error(result.stdout + result.stderr)
            raise InfrastructureError(self.name, "disagrees:failed", error)
        answers: dict[tuple[str, int], Json] = {}
        try:
            for line in result.stdout.splitlines():
                if line.startswith("{"):
                    entry = cast(Json, json.loads(line))
                    if not isinstance(entry["same"], bool):
                        raise ValueError("missing agreement verdict")
                    answers[(str(entry["card"]), cast(int, entry["ability"]))] = entry
        except (KeyError, TypeError, ValueError) as error:
            raise InfrastructureError(
                self.name, "disagrees:failed", str(error)
            ) from error
        passed: list[Card] = []
        for card in cards:
            agrees = True
            for audit in card.draft.audits:
                if audit.text in CONTEXTUAL:
                    continue
                entry = answers.get((card.name, audit.ability))
                if entry is None:
                    raise InfrastructureError(
                        self.name,
                        "disagrees:no-answer",
                        f"`same` printed no line for {card.name} ability {audit.ability}",
                    )
                if not entry["same"]:
                    detail = (
                        f"{audit.text}\n"
                        f"draft: {entry['draft_debug']}\n"
                        f"{audit.card}: {entry['audited_debug']}"
                    )
                    report.reject(
                        card,
                        "disagrees",
                        detail,
                        f"disagrees:{audit.text}",
                        audited=audit.card,
                    )
                    agrees = False
            if agrees:
                passed.append(card)
        return passed


STEP = Agree()
