"""Phase's `DamageDone` trigger on the source side: "whenever this creature deals combat
damage to a creature", "deals damage", "deals combat damage to a player", "deals damage to an
opponent", read as `TriggerEvent::DealsDamage { dealing, to }`.

- `damage_kind`: `Any` is `Dealing::Any`, `CombatOnly` `Dealing::Combat` and
  `NoncombatOnly` `Dealing::Noncombat`.
- `valid_source`: only `SelfRef`, the permanent with the ability (`Subject::This`).
- `valid_target`: `Player` is `DealtTo::Player` for each player, a `Typed` opponent with no
  types `DealtTo::Player` for each opponent, and a `Typed` creature with no controller or
  properties `DealtTo::Permanent(creature)`.
- A null `valid_target` drops the recipient, so it is decided from the trigger's Oracle text,
  by exact phrasing only: "deals damage," "deals combat damage," and "deals noncombat
  damage," are `DealtTo::Anything`, and "deals combat damage to a creature," and "deals damage
  to a creature," are `DealtTo::Permanent(creature)`. Any other wording is rejected as
  `DamageDone.valid_target:null`.

Phase writes the damaged creature of the effect ("destroy that creature") as `ParentTarget`.
Under a creature recipient that is `Objects::TriggeredOn`. Under any other damage trigger it
is rejected as `target:ParentTarget@DamageDone`, and elsewhere as `target:ParentTarget`, as
before this reader.
"""

from __future__ import annotations

import re

from ..build import Ability, Build, Target
from ..compose import ability
from ..node import Node, Unsupported, tag
from ..registry import TARGETS, TRIGGERS

DEALING: dict[str, tuple[str, str]] = {
    # Phase's damage kind: the `Dealing` variant, and the words of the Oracle text.
    "Any": ("Any", ""),
    "CombatOnly": ("Combat", "combat "),
    "NoncombatOnly": ("Noncombat", "noncombat "),
}

CREATURE = "DealtTo::Permanent(&creature())"

# Each (dealing, recipient, whose) with a constant of its own.
CONSTANTS: dict[tuple[str, str, str], str] = {
    ("Any", "DealtTo::Anything", ""): "DEALS_DAMAGE",
    ("Combat", "DealtTo::Anything", ""): "DEALS_COMBAT_DAMAGE",
    ("Combat", CREATURE, ""): "DEALS_COMBAT_DAMAGE_TO_A_CREATURE",
    ("Combat", "DealtTo::Player", ""): "DEALS_COMBAT_DAMAGE_TO_A_PLAYER",
    ("Any", "DealtTo::Player", ""): "DEALS_DAMAGE_TO_A_PLAYER",
    ("Any", "DealtTo::Player", "Players::EachOpponent"): "DEALS_DAMAGE_TO_AN_OPPONENT",
}

# The subject of a `SelfRef` trigger: "this creature", or the card's name.
SUBJECT = r"Whenever (?:this creature|[A-Z][^,]*?) deals "

# The opening of a creature-recipient trigger, which a `ParentTarget` may name.
TO_A_CREATURE: re.Pattern[str] = re.compile(
    SUBJECT + r"(?:combat )?damage to a creature, "
)
# The opening of any source-side damage trigger.
DEALS_DAMAGE: re.Pattern[str] = re.compile(SUBJECT + r"(?:\w+ )?damage\b")


def recipient(node: Node, build: Build, words: str) -> tuple[str, str]:
    """The `DealtTo` of a trigger and the players its `whose` names, from `valid_target`, or
    from the Oracle text when Phase left it null."""
    value = node.take("valid_target")
    text = build.description
    if value is None:
        if re.match(f"{SUBJECT}{words}damage, ", text):
            return "DealtTo::Anything", ""
        if words != "noncombat " and re.match(
            f"{SUBJECT}{words}damage to a creature, ", text
        ):
            return CREATURE, ""
        raise Unsupported(
            "trigger.DamageDone: a recipient the wording does not say",
            "DamageDone.valid_target:null",
        )
    target = Node(value, "valid_target")
    kind = target.take("type")
    if kind == "Player":
        target.finish()
        to, whose, noun = "DealtTo::Player", "", "a player"
    elif kind == "Typed":
        filters = target.take("type_filters")
        controller = target.take("controller")
        target.expect("properties", [])
        target.finish()
        if filters == [] and controller == "Opponent":
            to, whose, noun = "DealtTo::Player", "Players::EachOpponent", "an opponent"
        elif filters == ["Creature"] and controller is None:
            to, whose, noun = CREATURE, "", "a creature"
        else:
            raise Unsupported(
                "trigger.DamageDone: an unsupported typed recipient",
                "DamageDone.valid_target:Typed",
            )
    else:
        raise Unsupported(
            f"trigger.DamageDone: unsupported recipient {kind!r}",
            f"DamageDone.valid_target:{kind}",
        )
    if not re.match(f"{SUBJECT}{words}damage to {noun}, ", text):
        raise Unsupported(
            "trigger.DamageDone: wording that differs from the recipient",
            "DamageDone.wording",
        )
    return to, whose


def damage_done(node: Node, build: Build) -> list[Ability]:
    """A source-side damage trigger of the permanent with the ability."""
    node.expect("valid_card", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("secondary", False)
    node.expect("batched", False)
    source = node.take("valid_source")
    if source != {"type": "SelfRef"}:
        raise Unsupported(
            "trigger.DamageDone: a source other than this permanent",
            f"DamageDone.valid_source:{tag(source) or 'null'}",
        )
    damage_kind = node.take("damage_kind")
    if damage_kind not in DEALING:
        raise Unsupported(
            f"trigger.DamageDone: unsupported damage kind {damage_kind!r}",
            "DamageDone.damage_kind",
        )
    dealing, words = DEALING[str(damage_kind)]
    to, whose = recipient(node, build, words)
    constant = CONSTANTS.get((dealing, to, whose))
    if constant is not None:
        head = f"Ability::triggered(&Trigger::{constant})"
    else:
        build.uses.add("use vellum_card::{Dealing, DealtTo, Subject};")
        trigger = f"Trigger::deals_damage(Subject::This, Dealing::{dealing}, {to})"
        if whose:
            trigger = f"{trigger}.whose({whose})"
        head = f"Ability::triggered(&{trigger})"
    return [ability(node.take("execute"), build, head)]


def parent_target(node: Node, build: Build, up_to: int) -> Target:
    """`ParentTarget`: the damaged creature of a creature-recipient damage trigger."""
    if TO_A_CREATURE.match(build.description):
        return Target(objects="that_card()")
    if DEALS_DAMAGE.match(build.description):
        raise Unsupported(
            "target: ParentTarget of a damage trigger without a creature recipient",
            "target:ParentTarget@DamageDone",
        )
    raise Unsupported(
        "target.type: unsupported value 'ParentTarget'", "target:ParentTarget"
    )


TRIGGERS.register("DamageDone", damage_done)
TARGETS.register("ParentTarget", parent_target)
