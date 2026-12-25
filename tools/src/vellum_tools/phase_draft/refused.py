"""Vocabulary that is only legal in some places, checked on the assembled face.

A definition's `check` (`vellum_card`'s `check` module) runs as the card crate compiles, so a
draft it refuses fails the whole build step with no node kind. The readers that write these
spellings cannot tell where their expression ends up, so the face's abilities are checked here.
"""

from __future__ import annotations

import re
from collections.abc import Iterator

from .node import Unsupported

# A stat of a target compared with a computed amount. The check allows "equal to", and these
# amounts, which the rules read as targets are chosen (`check/target_amounts.rs`).
AMOUNT_LIMIT: re.Pattern[str] = re.compile(
    r"Comparison::(?!Equal\b)\w+,\s*StatValue::Amount\(&(?!"
    r"Amount::ManaSpent\(Objects::This\)|"
    r"Amount::ManaValue\(Objects::TriggeredOn\)|"
    r"Amount::Counters\(Objects::This,)"
)


def calls(expression: str, opening: str) -> Iterator[str]:
    """The argument text of each call in `expression` whose start matches `opening`, a
    pattern that ends at the call's `(`."""
    for found in re.finditer(opening, expression):
        depth = 1
        end = found.end()
        while depth and end < len(expression):
            depth += {"(": 1, ")": -1}.get(expression[end], 0)
            end += 1
        yield expression[found.end() : end - 1]


def check(expression: str) -> None:
    """Raises `Unsupported` for an ability that `check` refuses where it stands."""
    if (
        re.match(r"Ability::\w*mana\w*\(", expression)
        and ".as_a_sorcery()" in expression
    ):
        raise Unsupported(
            "ability: a mana ability is not activated as a sorcery",
            "ability.restriction:AsSorcery@Mana",
        )
    if re.search(r"\bcards_in\(Zone::(Exile|Stack)\b", expression):
        raise Unsupported(
            "objects: `Objects::InZoneOf` holds no cards of exile or the stack",
            "set:InZoneOf@zone",
        )
    for spec in calls(expression, r"\bTargetSpec::\w+\("):
        if AMOUNT_LIMIT.search(spec):
            raise Unsupported(
                "target: nothing evaluates the amount a stat is compared with",
                "target:StatValue.Amount",
            )
    for mode in calls(expression, r"\bMode::new\("):
        if "TargetSpec::exactly_x(" in mode:
            raise Unsupported(
                "modal: nothing limits a mode's X to the legal targets",
                "modal.mode@exactly_x",
            )
