"""Power and toughness whose Phase `scope` names the object they belong to.

The older reader accepts a scope only when `amounts.source_object` guesses the same object.
These scopes are read from what they say instead:

- `Source` is the permanent the ability is on, `Objects::This`, whatever else the ability
  names. A dead source is read as it last existed (CR 608.2h).
- `Target` is the one object target.
- `Demonstrative` ("that creature's power") is the object the trigger names.
- `Anaphoric` ("its power") is the one object the words before it name: the trigger's
  object, which is this permanent when the trigger is about itself, or an earlier target;
  with neither, this permanent.

Every other scope keeps the older reader. A scope that two objects could satisfy is
rejected.

It also reads "That creature deals damage equal to its power to this creature", a
`DealDamage` whose `damage_source` is the ability's one target and whose recipient is this
permanent (Karplusan Yeti), as `DamageInstruction::DealDamageFrom`.
"""

from __future__ import annotations

import re

from ..amounts import PAID, object_targets, scoped_stat
from ..build import Build
from ..node import Node, Unsupported, tag
from ..registry import EFFECTS, QUANTITIES, Reader

# Trigger modes that name exactly one object. A damage, block or crew event names two.
ONE_OBJECT_EVENTS: frozenset[str] = frozenset(
    {
        "ChangesZone",
        "LeavesBattlefield",
        "Attacks",
        "SpellCast",
        "TurnFaceUp",
        "Taps",
        "Untaps",
        "EntersOrAttacks",
    }
)
NO_OBJECT_EVENTS: frozenset[str] = frozenset({"", "Phase"})
# Earlier instructions that give "its" nothing new to name. After any other one (a
# sacrifice, a reveal, a new token) the words may mean what that instruction acted on.
NAMES_NOTHING_NEW: frozenset[str] = frozenset(
    {"DealDamage", "Destroy", "GainLife", "LoseLife", "Pump", "PutCounter"}
)
SELF_REF = {"type": "SelfRef"}


ITS_POWER = {"type": "Ref", "qty": {"type": "Power", "scope": {"type": "Anaphoric"}}}
BITES_BACK: re.Pattern[str] = re.compile(
    r"\bThat creature deals damage equal to its power to (?:~|this creature)\.",
    re.IGNORECASE,
)


def target_of(ix: int, build: Build) -> str:
    build.uses.add("use vellum_card::SpecIx;")
    return f"Objects::Target(SpecIx::new({ix}))"


def source(build: Build) -> str | None:
    # A spell that is not on the battlefield has no power, so Phase dropped an object.
    if build.is_spell and not build.trigger_mode and not build.cost_types:
        return None
    return "Objects::This"


def target(build: Build) -> str | None:
    paid = any(cost in PAID for cost in build.cost_types)
    targets = object_targets(build, pending_counts=not paid)
    return target_of(targets[0], build) if len(targets) == 1 else None


def demonstrative(build: Build) -> str | None:
    paid = any(cost in PAID for cost in build.cost_types)
    if paid or build.chain or object_targets(build):
        return None
    if build.trigger_mode not in ONE_OBJECT_EVENTS:
        return None
    return "Objects::TriggeredOn"


def anaphoric(build: Build) -> str | None:
    if any(cost in PAID for cost in build.cost_types):
        return None
    if any(step not in NAMES_NOTHING_NEW for step in build.chain):
        return None
    targets = object_targets(build, pending_counts=False)
    # A target of the effect being read may be the recipient or the object "its" means.
    if object_targets(build) != targets:
        return None
    mode = build.trigger_mode
    if mode in ONE_OBJECT_EVENTS:
        if targets:
            return None
        return (
            "Objects::This"
            if build.trigger_card == SELF_REF
            else "Objects::TriggeredOn"
        )
    if mode not in NO_OBJECT_EVENTS or len(targets) > 1:
        return None
    return target_of(targets[0], build) if targets else source(build)


SCOPES = {
    "Source": source,
    "Target": target,
    "Demonstrative": demonstrative,
    "Anaphoric": anaphoric,
}


def named_stat(name: str, older: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        scope = node.fields.get("scope")
        kind = tag(scope)
        if kind not in SCOPES or scope != {"type": kind}:
            return older(node, build)
        node.take("scope")
        subject = SCOPES[kind](build)
        if subject is None:
            raise Unsupported(
                f"qty:{name}.scope: the instruction does not identify one object",
                f"qty:{name}.scope",
            )
        return f"Amount::{name}({subject})"

    return read


def bites_back(older: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        if (
            node.fields.get("damage_source") != "Target"
            or node.fields.get("target") != SELF_REF
        ):
            return older(node, build)
        if build.targets != ["TargetSpec::creature()"] or not BITES_BACK.search(
            build.description
        ):
            raise Unsupported(
                "effect:DealDamage.damage_source: not the one target creature",
                "effect:DealDamage.damage_source@back",
            )
        node.take("damage_source")
        node.take("target")
        node.expect("amount", ITS_POWER, required=True)
        return (
            "damage_from(target(), &Recipients::Permanents(this()), "
            "Amount::Power(target()))"
        )

    return read


EFFECTS.readers["DealDamage"] = bites_back(EFFECTS.reader("DealDamage"))
for _name in ("Power", "Toughness"):
    QUANTITIES.readers[_name] = named_stat(_name, scoped_stat(_name, _name))
