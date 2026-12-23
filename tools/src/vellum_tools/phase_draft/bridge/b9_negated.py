"""Phase's `Not` condition, a wrapper around another condition.

The inner condition is read by its own registered reader and wrapped in `Condition::Not`,
so a `Not` around a condition with no reader reports that condition's node kind. The
exceptions, where Oracle wording needs another form of the same test:

- "Fewer than" or "less than": `not (a >= b)` is `a < b`, so the comparison is inverted.
- "You control no [permanents]": `not (count >= 1)` is `count == 0`.
- "An opponent has N or more cards in their graveyard" is the most any opponent has,
  `Amount::Most`, which the registered `GraveyardSize` reader (yours only) does not read.
- "{W} was spent": Phase wraps the color in a `ManaSymbol`, which is unwrapped for the
  registered `ManaColorSpent` reader.
- An untapped source is `Condition::Is(this(), Filter::Not(&Filter::Tapped))`, "if this
  creature is untapped".
- `EffectOutcome { OptionalEffectPerformed }`, "if you don't": `Not(Did)`, only on a later
  link of a chain, where there is an instruction before.
- `MinCoAttackers { minimum 1 }` on an `Attacks` trigger is "attacks alone", which Vellum
  says in the trigger event (`Trigger::attacks_alone`) and not as a condition.
"""

from __future__ import annotations

import re

from ..amounts import condition as read_condition
from ..build import Ability, Build
from ..node import Node, Unsupported, number, tag
from ..registry import CONDITIONS, GATES, TRIGGER_QUALIFIERS, TRIGGERS
from ..triggers import read_trigger

UNTAPPED = "Condition::Is(this(), Filter::Not(&Filter::Tapped))"
DID_NOT = "Condition::Not(&Condition::Did)"
ALONE: dict[str, object] = {"type": "MinCoAttackers", "minimum": 1}
FEWER: re.Pattern[str] = re.compile(r"\b(?:fewer|less) than\b", re.IGNORECASE)
NONE_OF: re.Pattern[str] = re.compile(
    r"\b(?:you control|(?:an )?opponent controls) no\b|\bno opponent controls\b",
    re.IGNORECASE,
)
AT_LEAST = ", Comparison::AtLeast, "
OPPONENT_GRAVEYARD: re.Pattern[str] = re.compile(
    r"\ban opponent has \w+ or more cards in their graveyard\b"
)
# Phase's graveyard of the opponent who has the most cards.
MOST_OPPONENT: dict[str, object] = {
    "type": "Ref",
    "qty": {
        "type": "GraveyardSize",
        "player": {"type": "Opponent", "aggregate": "Max"},
    },
}
CONTROLS_ONE: re.Pattern[str] = re.compile(
    r"Condition::Compare\((?P<count>Amount::Count\(.+\)), Comparison::AtLeast, "
    r"Amount::Fixed\(1\)\)"
)


def opponent_graveyard(value: object, build: Build) -> str | None:
    """The comparison "an opponent has N or more cards in their graveyard", or None for
    any other condition."""
    if tag(value) != "QuantityComparison":
        return None
    node = Node(value, "condition:Not.condition")
    if node.fields.get("lhs") != MOST_OPPONENT:
        return None
    node.take("type")
    node.take("lhs")
    node.expect("comparator", "GE", required=True)
    count = Node(node.take("rhs"), "condition:Not.condition.rhs")
    count.expect("type", "Fixed", required=True)
    cards = number(count.take("value"), 1)
    count.finish()
    node.finish()
    if not OPPONENT_GRAVEYARD.search(build.description):
        raise Unsupported(
            "Not: the wording does not name an opponent's graveyard",
            "condition:Not.condition:GraveyardSize@wording",
        )
    return (
        "Condition::Compare(Amount::Most(Players::EachOpponent, "
        "&Amount::Count(&graveyard_of(&you()))), Comparison::AtLeast, "
        f"Amount::Fixed({cards}))"
    )


def spent_color(value: object) -> object:
    """A `ManaColorSpent` whose color is a `ManaSymbol`, with the bare color name."""
    if tag(value) != "ManaColorSpent":
        return value
    node = Node(value, "condition:Not.condition")
    color = node.fields.get("color")
    if tag(color) != "ManaSymbol":
        return value
    symbol = Node(color, "condition:Not.condition.color")
    symbol.take("type")
    name = symbol.take("color")
    symbol.finish()
    return {**node.fields, "color": name}


def negation(value: object, build: Build) -> str:
    """The `Condition` expression that holds when the condition `value` does not."""
    if value == {"type": "SourceIsTapped"}:
        return UNTAPPED
    if tag(value) == "EffectOutcome":
        node = Node(value, "condition:Not.condition")
        node.take("type")
        node.expect("signal", "OptionalEffectPerformed", required=True)
        node.finish()
        return DID_NOT
    expression = opponent_graveyard(value, build)
    if expression is None:
        expression = read_condition(spent_color(value), build)
    text = build.description
    one = CONTROLS_ONE.fullmatch(expression)
    if one is not None and NONE_OF.search(text):
        return (
            f"Condition::Compare({one['count']}, Comparison::Equal, Amount::Fixed(0))"
        )
    if (
        expression.startswith("Condition::Compare(")
        and expression.count(AT_LEAST) == 1
        and expression.count("Comparison::") == 1
        and FEWER.search(text)
    ):
        return expression.replace(AT_LEAST, ", Comparison::LessThan, ")
    return f"Condition::Not(&{expression})"


def negated(node: Node, build: Build) -> str:
    """`condition:Not`."""
    return negation(node.take("condition"), build)


def gate(node: Node, build: Build, expression: str) -> str:
    """`Not` as the intervening "if" or the gate of a whole ability: `.only_if(&..)`."""
    node.take("type")
    value = node.take("condition")
    if tag(value) == "EffectOutcome":
        # A whole ability has no instruction before it to have done nothing.
        raise Unsupported(
            "Not: an outcome with no instruction before it",
            "condition:Not.condition:EffectOutcome@gate",
        )
    result = negation(value, build)
    node.finish()
    return f"{expression}.only_if(&{result})"


def lifted_ban(value: object, build: Build) -> str:
    """The condition under which a ban written "unless [condition]" holds. Phase gives
    either the condition that lifts the ban or that condition inside a `Not`."""
    if tag(value) == "Not":
        return read_condition(value, build)
    return f"Condition::Not(&{read_condition(value, build)})"


def attacks(node: Node, build: Build) -> list[Ability]:
    """`Attacks+Not`. "Attacks alone" is left to the `Attacks` reader, which builds the
    trigger from the description; any other condition is an intervening "if"."""
    condition = node.fields.get("condition")
    if isinstance(condition, dict) and condition.get("condition") == ALONE:
        description = node.fields.get("description")
        if not isinstance(description, str) or " attacks alone, " not in description:
            raise Unsupported(
                "Not: MinCoAttackers without 'attacks alone'",
                "description@MinCoAttackers",
            )
        outer_condition = Node(node.take("condition"), "condition")
        outer_condition.take("type")
        outer_condition.take("condition")
        outer_condition.finish()
    outer = build.trigger_mode, build.trigger_card
    build.trigger_mode = "Attacks"
    build.trigger_card = node.fields.get("valid_card")
    try:
        return read_trigger(node, build, TRIGGERS.reader("Attacks"), "Attacks")
    finally:
        build.trigger_mode, build.trigger_card = outer
        build.trigger_once = False


CONDITIONS.register("Not", negated)
GATES.register("Not", gate)
TRIGGER_QUALIFIERS.register("Attacks+Not", attacks)
