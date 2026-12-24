"""An object's mana value, power and toughness, as an amount or as a limit.

Amounts: Phase says which object supplied a stat (`scope`), and the older readers refuse
the scopes they cannot place. Here the Oracle sentence has to name the object too:

- `Source`: "~'s power" or "its power", `Objects::This`.
- "That spell's mana value" or "power" in a cast trigger, `Objects::TriggeredOn`, whatever
  else the ability targets.
- "Its power" of the object that triggered the ability (`EventSource`).
- A sacrificed or discarded object: `Objects::Sacrificed`, `Objects::Paid` or `those()`.
- "That card's" or "that creature's" after an instruction on the one target.
- "Excess damage dealt this way": `Amount::ExcessDamage` of the damaged target.

Limits: a stat compared with anything but a number or the ability's X. "With power less
than ~'s power" is `StatValue::SourcePower`; any other is `StatValue::Amount`. The card
checks accept an amount in a target only for three amounts, and an exact match only in a
search, so every other such limit stays refused.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import OBJECT_EVENTS, amount, object_targets
from ..build import Build
from ..node import Json, Node, Unsupported, number, tag
from ..registry import CONDITIONS, EFFECTS, QUANTITIES, Reader
from ..targets import target
from .b13_refs import words

SCOPES: frozenset[str] = frozenset(
    {
        "Source",
        "EventSource",
        "CostPaidObject",
        "Demonstrative",
        "Anaphoric",
        "Target",
        "Recipient",
        "AmassedArmy",
    }
)
# The word Oracle uses for each Phase quantity's stat.
STAT_WORDS: dict[str, str] = {
    "Power": "power",
    "Toughness": "toughness",
    "ObjectManaValue": "mana value",
}
VARIANTS: dict[str, str] = {
    "Power": "Power",
    "Toughness": "Toughness",
    "ObjectManaValue": "ManaValue",
}
# Instructions that act on their target and name no other object for a later "that card".
ON_ONE_TARGET: frozenset[str] = frozenset(
    {
        "ChangeZone",
        "Tap",
        "Counter",
        "Destroy",
        "Bounce",
        "GainLife",
        "PutCounter",
        "PutAtLibraryPosition",
    }
)
# Instructions that show one card, which "that card" then names.
SHOWS_A_CARD: frozenset[str] = frozenset({"RevealTop", "ExileTop"})
NAMED: str = (
    r"\b(?:its|that (?:card|creature|spell|permanent|artifact)'s"
    r"|the (?:spell|artifact|creature)'s)"
)


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def says(build: Build, pattern: str) -> bool:
    return re.search(pattern, words(build), re.I) is not None


def of_the_one_target(build: Build, stat: str) -> str | None:
    """The target that "that card's [stat]" means, when the ability has one object target
    and no other instruction or cost names an object."""
    if not says(build, rf"{NAMED} {stat}\b"):
        return None
    # A counter's cost is read before its target is added: the spell is the one object.
    unless = rf"^counter target spell unless [^.]*\bwhere x is its {stat}\b"
    if not build.targets and not build.links and says(build, unless):
        return "target()"
    # "That card's" names the graveyard card, the first target, not a later recipient.
    if (
        len(object_targets(build)) == 2
        and says(build, rf"\bthat card's {stat}\b")
        and says(build, r"^return target [^.]*\bcard from your graveyard\b")
    ):
        return "nth_target(0)"
    if tag(build.trigger_card) not in (None, "SelfRef"):
        return None
    costs = build.cost_types
    if any(cost in ("Sacrifice", "Exile", "Discard") for cost in costs):
        return None
    if any(link[0] not in ON_ONE_TARGET for link in build.links):
        return None
    if len(object_targets(build)) != 1 or len(build.targets) > 1:
        return None
    return "target()"


def source_of(scope: object, stat: str, build: Build) -> str | None:
    """The `Objects` a scope names, or None when the words do not settle it."""
    kind = tag(scope)
    if kind not in SCOPES:
        return None
    mode = build.trigger_mode
    if kind == "Source":
        own = rf"(?:\bits|~'s|\bthis \w+'s) {stat}\b"
        if build.card_name:
            first = re.escape(build.card_name.split(",")[0])
            own = rf"(?:{own}|\b{first}(?:, [^'.]*)?'s {stat}\b)"
        return "Objects::This" if says(build, own) else None
    other = tag(build.trigger_card) not in (None, "SelfRef")
    if mode.startswith("SpellCast"):
        own = says(build, rf"\bif its {stat}\b") and not build.targets
        if own or says(build, rf"\bthat spell's {stat}\b"):
            return "Objects::TriggeredOn"
    if kind == "AmassedArmy":
        amassed = says(build, rf"\bamassed army's {stat}\b")
        return "those()" if amassed and "Amass" in build.chain else None
    if kind == "EventSource":
        named = says(build, rf"\b(?:its|that creature's) {stat}\b")
        if mode in OBJECT_EVENTS and other and named:
            return "Objects::TriggeredOn"
        return None
    if kind == "CostPaidObject":
        if says(build, rf"\bdiscarded card's {stat}\b"):
            if "Discard" in build.cost_types:
                build.uses.add("use vellum_card::CostAction;")
                return "Objects::Paid(CostAction::Discard)"
            steps = [link[0] for link in build.links]
            return "those()" if steps[-1:] == ["Discard"] else None
        theirs = says(build, rf"\bthat creature's {stat}\b")
        sacrifices = any(link[0] == "Sacrifice" for link in build.links)
        if mode == "ChangesZone" and other and theirs and not sacrifices:
            return "Objects::TriggeredOn"
        sacrificed = (
            rf"\b(?:sacrificed \w+'s|that creature's) {stat}\b"
            rf"|\b{stat} of the sacrificed\b"
        )
        if (
            "Sacrifice" not in build.cost_types
            and sacrifices
            and says(build, sacrificed)
        ):
            return "Objects::Sacrificed"
        return None
    if kind in ("Demonstrative", "Anaphoric", "Target", "Recipient"):
        shown = any(link[0] in SHOWS_A_CARD for link in build.links)
        if shown and not build.targets and says(build, rf"{NAMED} {stat}\b"):
            return "those()"
        return of_the_one_target(build, stat)
    return None


def placed_stat(name: str, older: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        fields = dict(node.fields)
        try:
            return older(node, build)
        except Unsupported:
            found = source_of(fields.get("scope"), STAT_WORDS[name], build)
            if found is None:
                raise
            node.fields.clear()
            node.fields.update(fields)
            node.take("scope")
            return f"Amount::{VARIANTS[name]}({found})"

    return read


def its_bite(older: Reader) -> Reader:
    """ "That creature deals damage equal to its power to target creature", of the creature
    that entered."""

    def read(code: Node, build: Build) -> str:
        said = r"\bthat creature deals damage equal to its power to target creature\b"
        if (
            code.fields.get("damage_source") != "TriggeringSource"
            or code.fields.get("amount")
            != {
                "type": "Ref",
                "qty": {"type": "Power", "scope": {"type": "EventSource"}},
            }
            or build.trigger_mode != "ChangesZone"
            or tag(build.trigger_card) in (None, "SelfRef")
            or build.targets
            or not says(build, said)
        ):
            return older(code, build)
        code.take("damage_source")
        code.take("amount")
        recipient = target(code.take("target"), build)
        if not recipient.spec or recipient.kind != "Permanent":
            raise reject("effect:DealDamage.damage_source", "not a permanent")
        build.add_target(recipient.spec)
        return (
            "damage_from(Objects::TriggeredOn, &Recipients::Permanents(target()), "
            "Amount::Power(Objects::TriggeredOn))"
        )

    return read


def excess_target(build: Build) -> str:
    """The `Objects` that "excess damage dealt this way" was dealt to."""
    kind = "qty:PreviousEffectAmount.channel"
    if not says(build, r"\bexcess damage\b"):
        raise reject(kind, "the text does not say excess damage")
    if "DealDamage" not in build.chain or "DamageAll" in build.chain:
        raise reject(kind, "no damage to one target came before")
    targets = object_targets(build, pending_counts=False)
    if not targets:
        raise reject(kind, "the damaged object is not a target")
    index = targets[-1]
    return "target()" if index == 0 else f"nth_target({index})"


def excess_amount(older: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        if node.fields.get("channel") != "Excess":
            return older(node, build)
        node.take("channel")
        return f"Amount::ExcessDamage({excess_target(build)})"

    return read


def excess_was_dealt(node: Node, build: Build) -> str:
    """`condition:PreviousEffectAmount`: "if excess damage was dealt this way"."""
    channel = node.take("channel", None)
    if channel != "Excess":
        raise reject("condition:PreviousEffectAmount", "not excess damage")
    if node.take("comparator") != "GT":
        raise reject("condition:PreviousEffectAmount.comparator", "expected more than")
    threshold = Node(node.take("rhs"), "condition.rhs")
    threshold.expect("type", "Fixed", required=True)
    number(threshold.take("value"), 0, 0)
    threshold.finish()
    return (
        f"Condition::Compare(Amount::ExcessDamage({excess_target(build)}), "
        "Comparison::AtLeast, Amount::Fixed(1))"
    )


def plain_offset(value: Json) -> tuple[object, int]:
    """A limit and the number Phase adds to it: "less than X" is X offset by -1."""
    if tag(value) != "Offset":
        return value, 0
    node = Node(value, "target property.value")
    node.take("type")
    inner = node.take("inner")
    offset = node.take("offset")
    node.finish()
    if type(offset) is not int:
        raise reject("properties.value:Offset.offset", f"unsupported {offset!r}")
    return inner, offset


def source_power(value: object) -> bool:
    return value == {
        "type": "Ref",
        "qty": {"type": "Power", "scope": {"type": "Source"}},
    }


def in_a_target(build: Build) -> bool:
    return says(
        build, r"\btarget\b[^.]*?\b(?:with|if its) (?:\w+ )?(?:power|toughness|mana)"
    )


def stat_limit(
    kind: str, stat: str, comparison: str, value: object, build: Build
) -> str:
    """The `Filter` of a `stat` compared with an amount."""
    inner, offset = plain_offset(cast(Json, value))
    cmp = comparison
    if (comparison, offset) == ("AtMost", -1):
        cmp = "LessThan"
    elif (comparison, offset) == ("AtLeast", 1):
        cmp = "MoreThan"
    elif offset and (comparison != "Equal" or offset < 0):
        raise reject(f"properties:{kind}@value", f"unsupported offset {offset}")
    if source_power(inner):
        spell = build.is_spell and not build.trigger_mode and not build.cost_types
        theirs = r"(?:~'s|\bthis \w+'s) power\b|\b(?:lesser|greater) power\b"
        if build.card_name:
            first = re.escape(build.card_name.split(",")[0])
            theirs = rf"{theirs}|\b{first}(?:, [^'.]*)?'s power\b"
        if spell or comparison == "Equal" or not says(build, theirs):
            raise reject(f"properties:{kind}@source-power", "no permanent's power")
        return f"Filter::stat(Stat::{stat}, Comparison::{cmp}, StatValue::SourcePower)"
    before = list(build.targets)
    if comparison == "Equal":
        limit = amount(value, build)
    else:
        limit = amount(inner, build)
    if build.targets != before:
        raise reject(f"properties:{kind}@target-amount", "the limit adds a target")
    if cmp == "MoreThan":
        # A filter takes no "more than" an amount, so it is at least one more.
        cmp, limit = "AtLeast", f"Amount::Plus(1, &{limit})"
    allowed = limit.startswith("Amount::Counters(Objects::This,") or limit in (
        "Amount::ManaValue(Objects::TriggeredOn)",
        "Amount::ManaSpent(Objects::This)",
    )
    if in_a_target(build) and not allowed:
        raise reject(f"properties:{kind}@target-amount", "not an amount of a target")
    searching = says(build, r"\bsearch(?:es)? (?:your|their) library\b")
    if cmp == "Equal" and not (searching or (in_a_target(build) and allowed)):
        raise reject(
            f"properties:{kind}@equal-amount", "an exact match outside a search"
        )
    return f"Filter::stat(Stat::{stat}, Comparison::{cmp}, StatValue::Amount(&{limit}))"


for _name in STAT_WORDS:
    QUANTITIES.readers[_name] = placed_stat(_name, QUANTITIES.reader(_name))
QUANTITIES.readers["PreviousEffectAmount"] = excess_amount(
    QUANTITIES.reader("PreviousEffectAmount")
)
CONDITIONS.register("PreviousEffectAmount", excess_was_dealt)
EFFECTS.readers["DealDamage"] = its_bite(EFFECTS.reader("DealDamage"))
