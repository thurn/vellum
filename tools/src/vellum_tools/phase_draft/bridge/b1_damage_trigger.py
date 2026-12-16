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
is rejected as `target:ParentTarget@DamageDone`. Under an ability with one target it is
`Objects::Target(0)` for the listed wordings (`SAME_PERMANENT`), and every other use is
`target:ParentTarget@<gap>` (`GAPS`), so that the coverage report says what is missing.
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


# The Oracle texts in which `ParentTarget` is the one target of the ability, still on the
# battlefield: counters on it and then more on, an untap of, or a phase out of "it" or "that
# creature". Each frame names no second target, no condition and no replacement.
SAME_PERMANENT: re.Pattern[str] = re.compile(
    r"^(?:Put [^.]*? counters? on target [^.]*"
    r"|[^.]*? deals \d+ damage to target creature)"
    r"\. (?:Untap it|It phases out|Put an? [^.]*? counter on that creature)\.$"
    r"|^Put an? [^.]*? counter and an? [^.]*? counter on target creature\.$"
)

# Why a `ParentTarget` that the frames above do not read cannot be said yet, each as the
# `@<gap>` of its kind, in the order they are tried.
GAPS: tuple[tuple[str, re.Pattern[str]], ...] = (
    # Phase names only the first of two targets, and the effect of the second clause acts
    # on the other one ("It deals damage equal to its power to target creature").
    ("SecondTarget", re.compile(r"\btarget\b.*\btarget\b", re.I | re.DOTALL)),
    # A replacement ("if that creature would die this turn, exile it instead").
    ("Replacement", re.compile(r"\b(?:would|instead)\b")),
    # The object moved in an earlier clause, so it is a new object now (CR 400.7).
    (
        "Moved",
        re.compile(r"\b(?:exile|return|countered|destroy|dies|sacrifice)\b", re.I),
    ),
    # The controller or owner of the object, whose last known information is needed.
    ("Controller", re.compile(r"\b(?:controller|owner)\b")),
    # A condition on a later clause ("If a creature dealt damage this way ...").
    ("Conditional", re.compile(r"\bif\b", re.I)),
)


def parent_target(node: Node, build: Build, up_to: int) -> Target:
    """`ParentTarget`: the damaged creature of a creature-recipient damage trigger, or the one
    target of the ability when its text is a listed frame. Every other use is rejected as
    `target:ParentTarget@<what is missing>`."""
    text = build.description
    if TO_A_CREATURE.match(text):
        return Target(objects="that_card()")
    if DEALS_DAMAGE.match(text):
        raise Unsupported(
            "target: ParentTarget of a damage trigger without a creature recipient",
            "target:ParentTarget@DamageDone",
        )
    if len(build.targets) == 1 and SAME_PERMANENT.match(text):
        return Target(objects="target()")
    if not text:
        raise Unsupported(
            "target.type: unsupported value 'ParentTarget'", "target:ParentTarget"
        )
    if not build.targets:
        gap = "NoTarget"
    else:
        gap = next((name for name, found in GAPS if found.search(text)), "Unlisted")
    raise Unsupported(
        f"target: ParentTarget the reader cannot say ({gap})",
        f"target:ParentTarget@{gap}",
    )


TRIGGERS.register("DamageDone", damage_done)
TARGETS.register("ParentTarget", parent_target)
