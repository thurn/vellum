"""Read the face's casting restriction, including the timing words Phase can omit."""

from __future__ import annotations

from .. import amounts
from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import CARD_FIELDS
from .b5_turn_points import during

PREFIX = "Cast this spell only "
POINTS: dict[str, tuple[str, str]] = {
    "DeclareAttackersStep": (
        "during the declare attackers step",
        during(None, "Step(TurnStep::DeclareAttackers)"),
    ),
    "DuringCombat": ("during combat", during(None, "Phase(TurnPhase::Combat)")),
    "BeforeBlockersDeclared": (
        "before blockers are declared",
        during(None, "BeforeStep(TurnStep::DeclareBlockers)"),
    ),
    "DuringOpponentsUpkeep": (
        "during an opponent's upkeep",
        during("EachOpponent", "Step(TurnStep::Upkeep)"),
    ),
    "DuringYourEndStep": ("during your end step", during("You", "Step(TurnStep::End)")),
}


def required(value: object, build: Build) -> tuple[str, str]:
    kind = tag(value)
    node = Node(value, "condition")
    node.take("type")
    if kind == "CreatureDiedThisTurn":
        raise Unsupported("unsupported cast condition", f"condition:{kind}")
    if kind == "BeenAttackedThisStep":
        node.finish()
        return (
            "if you've been attacked this step",
            "Condition::BeenAttackedThisStep(Players::You)",
        )
    if kind == "YouCastSpellCountAtLeast":
        count = node.take("count")
        if type(count) is not int or count != 1:
            raise Unsupported("expected one other spell", "condition.count")
        node.finish()
        return (
            "if you've cast another spell this turn",
            "Condition::Compare(Amount::SpellsCast(Players::You), Comparison::AtLeast, Amount::Fixed(1))",
        )
    # Other readers validate their own wording against the whole restriction.
    return "", amounts.condition(value, build)


def part(value: object, build: Build) -> tuple[str, str]:
    node = Node(value, "casting_restrictions")
    kind = node.take("type")
    if kind == "RequiresCondition":
        data = Node(node.take("data"), "casting_restrictions.data")
        raw = data.take("condition")
        data.finish()
        node.finish()
        if not tag(raw):
            raise Unsupported(
                "missing cast condition", "casting_restrictions.data.condition"
            )
        return required(raw, build)
    if not isinstance(kind, str) or kind not in POINTS:
        raise Unsupported("unsupported timing", f"casting_restrictions:{kind}")
    node.finish()
    return POINTS[kind]


def restrictions(value: object, build: Build) -> list[tuple[str, Ability]]:
    lines = [line for line in build.oracle_lines if line.startswith(PREFIX)]
    if len(lines) != 1:
        raise Unsupported(
            "expected one casting restriction", "card.casting_restrictions"
        )
    line = lines[0]
    previous = build.description
    build.description = line
    try:
        parts = [part(raw, build) for raw in items(value)]
    finally:
        build.description = previous
    # DuringCombat alone can also mean "during combat after blockers are declared".
    # A card-level node has no description, so compare the corresponding Oracle line.
    words = [phrase for phrase, _ in parts]
    if words == [""]:
        matches = line.startswith(PREFIX + "if ")
    else:
        join = (
            " "
            if words == ["during combat", "before blockers are declared"]
            else " and only "
        )
        matches = bool(words) and all(words) and line == PREFIX + join.join(words) + "."
    if not matches:
        raise Unsupported("incomplete casting restriction", "card.casting_restrictions")
    expressions = [expression for _, expression in parts]
    condition = (
        expressions[0]
        if len(parts) == 1
        else f"Condition::All(&[{', '.join(expressions)}])"
    )
    build.cast_condition = (line, condition)
    return []


CARD_FIELDS.register("casting_restrictions", restrictions)
