"""Attack triggers that count the creatures declared as attackers.

Phase writes the count as the trigger's `condition`, keyed here by `"<mode>+<condition type>"`
(`TRIGGER_QUALIFIERS`):

- `Attacks+MinCoAttackers { minimum m }`: "Whenever this creature and at least m other
  creatures attack" with `valid_card` `SelfRef`, or "Whenever equipped creature and at least m
  other creatures attack" with `AttachedTo`: `Trigger::attacks_with(<subject>,
  Declared::at_least(m + 1), Players::You)`. Phase drops the battalion ability word from the
  trigger's `description`, so the reader finds it on the face's Oracle line that ends with the
  description, "Battalion — [description]", and adds `.battalion()`. Any other `valid_card` is
  rejected: Vellum names a creature by filter only for "attacks alone".
- `YouAttack+AttackersDeclaredMin { scope: "You", minimum m }` with no `valid_card`: "Whenever
  you attack with m or more creatures", `Trigger::attack_with(Players::You, creature(),
  Declared::at_least(m))`. Another scope is rejected.
- `YouAttack+MinCoAttackers { minimum m }` with a creature `valid_card`: Argent Dais's
  "Whenever two or more creatures attack", any player's attack,
  `Trigger::attack_with(Players::EachPlayer, creature(), Declared::at_least(m + 1))`, only for
  that exact opening; "two or more creatures you control attack a player" is rejected.

Phase drops For Mirrodin! entirely (Glimmer Lens's JSON has only `Equip` among its keywords and
no enters trigger), so no reader here can draft it.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..compose import ability
from ..node import Node, Unsupported
from ..registry import TRIGGER_QUALIFIERS

# The subject of `Attacks+MinCoAttackers`, by Phase's `valid_card` type, and how its Oracle
# text opens.
# A legendary creature's text names it ("Whenever Arthur and at least one other creature
# attack"), which Vellum renders from `Subject::This` too.
SUBJECTS: dict[str, tuple[str, str]] = {
    "SelfRef": (
        "Subject::This",
        r"Whenever (?:this creature|~|[A-Z][^,.]*?) and at least ",
    ),
    "AttachedTo": ("Subject::AttachedTo", r"Whenever equipped creature and at least "),
}

NUMBERS: tuple[str, ...] = (
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
)

# Phase's creature filter with no controller, as Argent Dais's `valid_card`.
ANY_CREATURE: dict[str, object] = {
    "type": "Typed",
    "type_filters": ["Creature"],
    "controller": None,
    "properties": [],
}
# Phase's "you" as the attacking player of Armasaur Guide's `valid_target`.
YOU_ATTACKING: dict[str, object] = {
    "type": "Typed",
    "type_filters": [],
    "controller": "You",
    "properties": [],
}


def common(node: Node, batched: bool) -> None:
    """The fields of an attack trigger that say nothing here, at their only accepted values."""
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    node.expect("constraint", None)
    node.expect("batched", batched)
    node.take("description")


def number(n: int) -> str:
    """A count as Oracle text spells it."""
    if not 0 <= n < len(NUMBERS):
        raise Unsupported("condition.minimum: out of range", "condition.minimum")
    return NUMBERS[n]


def minimum(node: Node) -> int:
    """The condition's `minimum`, its only other field than `type` (and `scope`)."""
    condition = Node(node.take("condition"), "condition")
    condition.take("type")
    value = condition.take("minimum")
    scope = condition.fields.get("scope")
    if scope is not None:
        condition.take("scope")
        if scope != "You":
            raise Unsupported(
                f"condition.scope: unsupported value {scope!r}", "condition.scope"
            )
    condition.finish()
    if not isinstance(value, int) or isinstance(value, bool) or not 1 <= value <= 30:
        raise Unsupported("condition.minimum: expected 1 to 30", "condition.minimum")
    return value


def is_battalion(build: Build) -> bool:
    """Whether the face's Oracle line of this trigger starts with the battalion word."""
    return f"Battalion — {build.description}" in build.oracle_lines


def with_others(node: Node, build: Build) -> list[Ability]:
    """`Attacks+MinCoAttackers`: "Whenever [this creature] and at least N other creatures
    attack"."""
    common(node, False)
    node.expect("valid_target", None)
    valid_card = node.take("valid_card")
    kind = valid_card.get("type") if isinstance(valid_card, dict) else None
    if valid_card != {"type": kind} or kind not in SUBJECTS:
        raise Unsupported(
            "trigger.valid_card: only this or equipped creature counts other attackers",
            f"valid_card:{kind}@MinCoAttackers",
        )
    subject, opening = SUBJECTS[str(kind)]
    others = minimum(node)
    creatures = "creature" if others == 1 else "creatures"
    words = f"{opening}{number(others)} other {creatures} attack, "
    if re.match(words, build.description) is None:
        raise Unsupported(
            "trigger.description: unexpected wording", "description@MinCoAttackers"
        )
    if subject == "Subject::This" and others == 2:
        trigger = "Trigger::BATTALION"
    else:
        trigger = (
            f"Trigger::attacks_with({subject}, Declared::at_least({others + 1}),"
            " Players::You)"
        )
    builder = f"Ability::triggered(&{trigger})"
    if is_battalion(build):
        builder += ".battalion()"
    return [ability(node.take("execute"), build, builder)]


def you_attack_with(node: Node, build: Build) -> list[Ability]:
    """`YouAttack+AttackersDeclaredMin`: "Whenever you attack with N or more creatures"."""
    common(node, True)
    node.expect("valid_card", None)
    node.expect("valid_target", YOU_ATTACKING)
    count = minimum(node)
    words = f"Whenever you attack with {number(count)} or more creatures, "
    if not build.description.startswith(words):
        raise Unsupported(
            "trigger.description: unexpected wording",
            "description@AttackersDeclaredMin",
        )
    trigger = (
        f"Trigger::attack_with(Players::You, creature(), Declared::at_least({count}))"
    )
    return [ability(node.take("execute"), build, f"Ability::triggered(&{trigger})")]


def creatures_attack(node: Node, build: Build) -> list[Ability]:
    """`YouAttack+MinCoAttackers`: "Whenever N or more creatures attack", any player's."""
    common(node, True)
    node.expect("valid_card", ANY_CREATURE)
    node.expect("valid_target", None)
    count = minimum(node) + 1
    words = f"Whenever {number(count)} or more creatures attack, "
    if not build.description.startswith(words):
        raise Unsupported(
            "trigger.description: unexpected wording",
            "description@YouAttack+MinCoAttackers",
        )
    trigger = (
        "Trigger::attack_with(Players::EachPlayer, creature(),"
        f" Declared::at_least({count}))"
    )
    return [ability(node.take("execute"), build, f"Ability::triggered(&{trigger})")]


TRIGGER_QUALIFIERS.register("Attacks+MinCoAttackers", with_others)
TRIGGER_QUALIFIERS.register("YouAttack+AttackersDeclaredMin", you_attack_with)
TRIGGER_QUALIFIERS.register("YouAttack+MinCoAttackers", creatures_attack)
