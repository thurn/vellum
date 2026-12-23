"""Phase's `CantAttackOrBlock` static mode as `Governed::AttackOrBlock`: "Enchanted creature
can't attack or block." on an Aura, "Equipped creature can't attack or block." on an
Equipment, and "This creature can't attack or block [unless <condition>]." on a creature.

- Phase writes `affected: SelfRef` for every subject, so the subject comes from the
  description and is checked against the card's types: "~" or "This creature" is
  `Objects::This` on a creature card, "Enchanted creature" is `Objects::AttachedTo` on an
  Aura whose Oracle text has "Enchant creature", and "Equipped creature" is
  `Objects::AttachedTo` on an Equipment.
- The description must be exactly that sentence. Any other word is rejected: Phase drops
  "alone" from "This creature can't attack or block alone." and the second clause from
  "..., and its activated abilities can't be activated." without a trace in the JSON.
- `condition` is null, or, with "unless <clause>", the condition that lifts the ban. That
  one is read through `CONDITIONS` and negated: `.only_if(&Condition::Not(&..))`. Phase
  sometimes gives the negated condition itself (see `b9_negated.lifted_ban`). A
  condition without "unless", or "unless" without a condition, is rejected.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported
from ..registry import CONDITIONED_STATIC_MODES
from ..statics_rules import quiet, rule
from .b9_negated import lifted_ban

SENTENCE: re.Pattern[str] = re.compile(
    r"^(?P<subject>~|This creature|Enchanted creature|Equipped creature) can't attack or "
    r"block(?: unless (?P<unless>[^.,;]+))?\.$"
)


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"static.CantAttackOrBlock: {why}", f"CantAttackOrBlock.{kind}")


def card_types(build: Build) -> tuple[list[object], list[object]]:
    """The card's core types and subtypes, as Phase lists them."""
    card_type = build.card_type if isinstance(build.card_type, dict) else {}
    core = card_type.get("core_types")
    subtypes = card_type.get("subtypes")
    return (
        core if isinstance(core, list) else [],
        subtypes if isinstance(subtypes, list) else [],
    )


def subject(words: str, build: Build) -> str:
    """The `Objects` the description's subject names, if the card's types allow it."""
    core, subtypes = card_types(build)
    if words in ("~", "This creature"):
        if "Creature" not in core:
            raise reject(
                "subject", "a creature's own ban on a card that is no creature"
            )
        return "Objects::This"
    if words == "Enchanted creature":
        if "Aura" not in subtypes or "Enchant creature" not in build.oracle_lines:
            raise reject(
                "subject", "an enchanted creature on a card that enchants none"
            )
        return "Objects::AttachedTo"
    if "Equipment" not in subtypes:
        raise reject("subject", "an equipped creature on a card that is no Equipment")
    return "Objects::AttachedTo"


def cant_attack_or_block(node: Node, build: Build) -> Ability:
    """ "[Subject] can't attack or block [unless <condition>]." """
    quiet(node, "CantAttackOrBlock")
    node.expect("affected", {"type": "SelfRef"}, required=True)
    found = SENTENCE.match(build.description)
    if found is None:
        raise reject("description", "wording the rule does not say")
    objects = subject(found["subject"], build)
    condition = node.take("condition")
    if (condition is None) != (found["unless"] is None):
        raise reject("condition", "a condition the wording does not name as 'unless'")
    builder = (
        f"Ability::rule_change(&{rule(f'Governed::AttackOrBlock({objects})', 'Never')})"
    )
    if condition is not None:
        builder += f".only_if(&{lifted_ban(condition, build)})"
    return Ability(builder)


CONDITIONED_STATIC_MODES.register("CantAttackOrBlock", cant_attack_or_block)
