"""Step 1 of the landing rule: the card file compiles.

It builds `vellum_scenario` with the `scenarios` feature once, as the later steps run it. A
compile error names its file: the card of that file is rejected, its file deleted and the binary
built again. The build runs with `--keep-going`, so one round reports the errors of every card
crate, not just the first crate that fails. The loop has no round limit: each round that blames a
card deletes its file, so the files run out. A build that fails with an error naming no file of a
selected card rejects every card left as `build:unattributed`, since no later step can run.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

from ... import card_check

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

COMMAND: list[str] = [
    "cargo",
    "build",
    "--keep-going",
    "--quiet",
    "-p",
    "vellum_cards",
    "--features",
    "scenarios",
    "--bin",
    "vellum_scenario",
]

# Where rustc says an error is: `  --> cards/cards_1993/lea/bad_card.rs:4:9`.
LOCATION: re.Pattern[str] = re.compile(r"^\s*--> (\S+?\.rs):\d+")
# rustc's error code: `error[E0425]: cannot find value ...`.
CODE: re.Pattern[str] = re.compile(r"^error\[(E\d+)\]")


def blamed(output: str, cards: list[Card]) -> dict[Card, str]:
    """The cards among `cards` whose file an error of `output` names, each with that error's
    first line."""
    found: dict[Card, str] = {}
    error: str | None = None
    for line in output.splitlines():
        if line.startswith("error"):
            error = line.strip()
        elif line.startswith("warning"):
            error = None
        elif error is not None and (where := LOCATION.match(line)) is not None:
            named = where.group(1).replace("\\", "/")
            for card in cards:
                if card not in found and named.endswith(
                    f"{card.path.parent.name}/{card.path.name}"
                ):
                    found[card] = error
    return found


def bucket(error: str) -> str:
    code = CODE.match(error)
    return f"build:{code.group(1) if code else 'error'}"


class Build:
    name = "build"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        alive = list(cards)
        output = ""
        while True:
            if not alive:
                return []
            result = card_check.command(COMMAND)
            if result.returncode == 0:
                return alive
            output = result.stdout + result.stderr
            named = blamed(output, alive)
            if not named:
                break
            for card, error in named.items():
                report.reject(card, "build", error, bucket(error))
                card.remove()
            alive = [c for c in alive if c not in named]
        error = card_check.first_error(output)
        for card in alive:
            report.reject(card, "build", error, "build:unattributed")
            card.remove()
        return []


STEP = Build()
