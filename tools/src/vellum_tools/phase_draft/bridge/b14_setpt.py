"""A base power and toughness of an amount, or one side of it (layer 7b), and "discard any
number of cards".

Phase writes "has base power and toughness X/X" as `SetPowerDynamic` and
`SetToughnessDynamic`, and writes some fixed pairs twice. Each side is read into a
placeholder, and the fold joins them into `Modification::SetBasePt`, or into
`SetBasePower` or `SetBaseToughness` when the text names one side alone. A resolving effect
settles the amount as it begins (CR 608.2h).

"Its mana value" is Phase's `Recipient` scope. It is read of the one target of a resolving
effect, and of each affected permanent of a static ability; a resolving effect on several
permanents has no amount for it.
"""

from __future__ import annotations

import copy
import re
from typing import cast

from ..amounts import amount
from ..build import Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import (
    EFFECTS,
    GENERIC_EFFECT_HEADS,
    MODIFICATION_FOLDS,
    MODIFICATIONS,
    QUANTITIES,
    Reader,
)

SIDES = ("Power", "Toughness")
# The quantity `recipient_values` writes for the one target of a resolving effect.
TARGET_MANA_VALUE = "TargetManaValue"
ITS_MANA_VALUE: Json = {
    "type": "Ref",
    "qty": {"type": "ObjectManaValue", "scope": {"type": "Recipient"}},
}
# Up to the discarding player's whole hand: Phase names the player, or leaves it out where
# the translator reads the instruction for each player in turn.
WHOLE_HAND: tuple[object, ...] = tuple(
    {
        "type": "UpTo",
        "max": {"type": "Ref", "qty": {"type": "HandSize", **player}},
    }
    for player in ({}, {"player": {"type": "Controller"}})
)
PAID_X: Json = {"type": "Ref", "qty": {"type": "CostXPaid"}}
SIDE: re.Pattern[str] = re.compile(r"\$(?:Set|Dynamic)(Power|Toughness)\((.+)\)")
PAIR_WORDS: re.Pattern[str] = re.compile(
    r"\bpower and toughness\b|\b(?:[0-9]+|X)/(?:[0-9]+|X)\b"
)


def dynamic(side: str) -> Reader:
    def read(node: Node, build: Build) -> str:
        value = node.take("value")
        # Only `recipient_values` passes a `Recipient` scope through, for a static
        # ability, whose amount is read for each permanent it affects.
        if value == ITS_MANA_VALUE:
            return f"$Dynamic{side}(Amount::ManaValue(Objects::Those))"
        # The X of the activated ability's own {X} cost (CR 107.3a).
        if value == PAID_X and build.cost_has_x:
            return f"$Dynamic{side}(Amount::X)"
        return f"$Dynamic{side}({amount(value, build)})"

    return read


def target_mana_value(node: Node, build: Build) -> str:
    return "Amount::ManaValue(target())"


def recipient_values(code: Node, build: Build) -> str | None:
    """Rewrites "its mana value" of a resolving effect's one target, and refuses it of
    several permanents. Declines, so that the usual reader reads the effect."""
    statics = copy.deepcopy(code.fields.get("static_abilities"))
    if not isinstance(statics, list):
        return None
    changed = False
    for grant in cast(list[Json], statics):
        for modification in items(grant.get("modifications", [])):
            if tag(modification) not in ("SetPowerDynamic", "SetToughnessDynamic"):
                continue
            value = cast(Json, cast(Json, modification).get("value"))
            quantity = value.get("qty")
            if not isinstance(quantity, dict) or cast(Json, quantity).get("scope") != {
                "type": "Recipient"
            }:
                continue
            if (
                cast(Json, quantity).get("type") != "ObjectManaValue"
                or grant.get("affected") != {"type": "ParentTarget"}
                or code.fields.get("target") is None
                or build.scope.up_to is not None
            ):
                raise Unsupported(
                    "modification: an amount of each permanent a resolving effect "
                    "affects",
                    "modification:SetPowerDynamic@Recipient",
                )
            value["qty"] = {"type": TARGET_MANA_VALUE}
            changed = True
    if changed:
        code.fields["static_abilities"] = statics
    return None


def base_pt(parts: list[str], description: str) -> list[str]:
    """One effect's base power and toughness as one modification."""
    found = [SIDE.fullmatch(part) for part in parts]
    if not any(found):
        return parts
    values: dict[str, set[str]] = {side: set() for side in SIDES}
    dynamic_side: bool = any(part.startswith("$Dynamic") for part in parts)
    for match in found:
        if match is not None:
            value = match[2]
            if re.fullmatch(r"-?[0-9]+", value):
                value = f"Amount::Fixed({value})"
            values[match[1]].add(value)

    def refuse(why: str) -> list[str]:
        if not dynamic_side:
            return parts
        raise Unsupported(
            f"modification: a base power or toughness {why}",
            "modification:SetPowerDynamic.sides",
        )

    if any(len(v) > 1 for v in values.values()):
        return refuse("of two values")
    power, toughness = (next(iter(values[side]), None) for side in SIDES)
    text = description.lower()
    if power is not None and toughness is not None:
        both = f"Modification::SetBasePt(&{power}, &{toughness})"
    elif PAIR_WORDS.search(description):
        return refuse("whose other side Phase dropped")
    elif power is not None and "base power" in text:
        both = f"Modification::SetBasePower(&{power})"
    elif toughness is not None and "base toughness" in text:
        both = f"Modification::SetBaseToughness(&{toughness})"
    else:
        return refuse("that the text does not name")
    at = next(i for i, match in enumerate(found) if match is not None)
    kept = [part for part, match in zip(parts, found, strict=True) if match is None]
    return kept[:at] + [both] + kept[at:]


def discard_any_number(discard: Reader) -> Reader:
    """A `Discard` of up to the discarding player's whole hand is "discard any number of
    cards"; every other discard goes to `discard`."""

    def read(code: Node, build: Build) -> str:
        if (
            code.fields.get("count") in WHOLE_HAND
            and code.fields.get("target") in (None, {"type": "Controller"})
            and not code.fields.get("up_to")
            and "any number of cards" in build.description.lower()
        ):
            code.fields["count"] = 255
            code.fields["up_to"] = True
        return discard(code, build)

    return read


def every_creature_type(node: Node, build: Build) -> str:
    return "Modification::AddEveryCreatureType"


MODIFICATIONS.register("AddAllCreatureTypes", every_creature_type)
for _side in SIDES:
    MODIFICATIONS.register(f"Set{_side}Dynamic", dynamic(_side))
QUANTITIES.register(TARGET_MANA_VALUE, target_mana_value)
GENERIC_EFFECT_HEADS.add(recipient_values)
MODIFICATION_FOLDS.add(base_pt)
EFFECTS.readers["Discard"] = discard_any_number(EFFECTS.readers["Discard"])
