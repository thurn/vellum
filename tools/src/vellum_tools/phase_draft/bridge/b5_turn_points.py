"""When in a turn an ability may be activated: `Condition::During` and its `TurnPoint`.

Each `activation_restrictions` kind below limits the ability expression it is given. A
list of restrictions becomes one `Condition::All`, except that "during your turn" before
"before attackers are declared" names whose turn it is in the same `During`, and
`AsSorcery` and `DuringYourTurn` alone stay the ability's timing. Trigger constraints
that say where in the turn an event counts (`OnlyDuringYourMainPhase`) limit the
triggered ability the same way.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported
from ..registry import CONSTRAINTS, RESTRICTIONS, RestrictionReader

YOUR_TURN = ".during_your_turn()"
SORCERY = ".as_a_sorcery()"
# The last condition an earlier restriction added to the expression.
ONLY_IF: re.Pattern[str] = re.compile(r"\.only_if\(&(Condition::.*)\)\Z", re.DOTALL)
ANYONES = "Condition::During { turn: None, "


def during(turn: str | None, point: str) -> str:
    whose = f"Some(Players::{turn})" if turn else "None"
    return f"Condition::During {{ turn: {whose}, point: TurnPoint::{point} }}"


def limited(expression: str, condition: str) -> str:
    """The expression with `condition` added to any condition it already has."""
    found = ONLY_IF.search(expression)
    if found is None:
        return f"{expression}.only_if(&{condition})"
    earlier = found.group(1)
    if earlier.startswith("Condition::All(&[") and earlier.endswith("])"):
        joined = f"{earlier[: -len('])')]}, {condition}])"
    else:
        joined = f"Condition::All(&[{earlier}, {condition}])"
    return f"{expression[: found.start()]}.only_if(&{joined})"


def at(turn: str | None, point: str) -> RestrictionReader:
    def reader(node: Node, expression: str) -> str:
        return limited(expression, during(turn, point))

    return reader


def before(step: str) -> RestrictionReader:
    """ "Before attackers are declared", of your turn when "during your turn" came first."""

    def reader(node: Node, expression: str) -> str:
        if expression.endswith(YOUR_TURN):
            return limited(
                expression[: -len(YOUR_TURN)],
                during("You", f"BeforeStep(TurnStep::{step})"),
            )
        return limited(expression, during(None, f"BeforeStep(TurnStep::{step})"))

    return reader


def your_turn(node: Node, expression: str) -> str:
    """ "During your turn": the ability's timing, or whose turn an earlier "before" asks."""
    found = ONLY_IF.search(expression)
    if found is not None and found.group(1).startswith(
        ANYONES + "point: TurnPoint::BeforeStep"
    ):
        mine = found.group(1).replace("turn: None", "turn: Some(Players::You)", 1)
        return f"{expression[: found.start()]}.only_if(&{mine})"
    if YOUR_TURN in expression or SORCERY in expression:
        return expression
    return expression + YOUR_TURN


def as_a_sorcery(node: Node, expression: str) -> str:
    if SORCERY in expression:
        return expression
    if expression.endswith(YOUR_TURN):
        expression = expression[: -len(YOUR_TURN)]
    return expression + SORCERY


def main_phase(node: Node, build: Build, expression: str) -> str:
    """ "Whenever you cast an instant spell during your main phase": part of the event."""
    if ONLY_IF.search(expression) is not None:
        raise Unsupported("constraint: a trigger with a condition already")
    return f"{expression}.triggers_while(&{during('You', 'Phase(TurnPhase::Main)')})"


for _key, _reader in (
    ("DuringYourUpkeep", at("You", "Step(TurnStep::Upkeep)")),
    ("DuringCombat", at(None, "Phase(TurnPhase::Combat)")),
    ("BeforeAttackersDeclared", before("DeclareAttackers")),
    ("DuringYourTurn", your_turn),
    ("AsSorcery", as_a_sorcery),
):
    RESTRICTIONS.register(_key, _reader)

CONSTRAINTS.register("OnlyDuringYourMainPhase", main_phase)
