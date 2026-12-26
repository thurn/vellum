"""Phase's conditions about the zone a spell was cast from, how often an ability resolved,
damage dealt by the source, commanders, permanents anyone controls, and attack taxes.

Each reader asks the Oracle text (`build.description`) to say what the node says, because
Phase's nodes drop words, and refuses any other wording.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import (
    CONDITIONS,
    GATES,
    PROPERTIES,
    STATIC_LISTS,
    TRIGGER_QUALIFIERS,
)
from ..statics_rules import quiet, rule
from ..targets import filter_of, take_another
from .. import triggers
from . import b2_tallies

# The zones "if you cast it from [a zone]" names, with the words that name each.
CAST_ZONES: dict[str, str] = {
    "Hand": "your hand",
    "Graveyard": r"(?:a|your) graveyard",
    "Exile": "exile",
}
ORDINALS: dict[int, str] = {1: "first", 2: "second", 3: "third", 4: "fourth"}
DAMAGED_BY_THIS = "VellumDealtDamageBySource"
ON_BATTLEFIELD = {"type": "InZone", "zone": "Battlefield"}
ATTACK_TAX: re.Pattern[str] = re.compile(
    r"^creatures can't attack you(?P<walkers> or planeswalkers you control)? unless "
    r"their controller pays \{(?P<amount>\d+)\} for each "
    r"(?(walkers)of those creatures|creature they control that's attacking you)\.$",
    re.IGNORECASE,
)


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def said(pattern: str, build: Build, kind: str) -> None:
    if not re.search(pattern, build.description, re.IGNORECASE):
        raise reject(f"{kind}@text", f"unexpected wording {build.description!r}")


def at_least_one(filters: list[str], other: bool = False) -> str:
    """Whether a permanent on the battlefield passes every one of `filters`."""
    either = (
        filters[0] if len(filters) == 1 else f"Filter::All(&[{', '.join(filters)}])"
    )
    objects = f"Objects::All {{ zone: Zone::Battlefield, filter: {either} }}"
    if other:
        objects = f"Objects::Other(&{objects})"
    return (
        f"Condition::Compare(Amount::Count(&{objects}), "
        "Comparison::AtLeast, Amount::Fixed(1))"
    )


def was_cast(node: Node, build: Build) -> str:
    """`WasCast`: "if you cast it", and with a `zone`, "if you cast it from your hand" or "if
    this spell was cast from a graveyard". Phase's `controller` and `owner` say "you", which
    the text must say too."""
    zone = node.take("zone")
    controller, owner = node.take("controller"), node.take("owner")
    if zone is None:
        if controller is not None or owner is not None:
            raise reject("condition:WasCast.controller", "a player with no zone")
        return "Condition::Cast(Objects::This)"
    if not isinstance(zone, str) or zone not in CAST_ZONES:
        raise reject("condition.zone", f"unsupported zone {zone!r}")
    words = CAST_ZONES[zone]
    if (controller, owner) == ("You", "You"):
        said(rf"\byou cast (?:it|this spell|~) from {words}\b", build, "condition.zone")
    elif (controller, owner) == (None, None):
        other = r"|from anywhere other than your hand" if zone == "Hand" else ""
        said(
            rf"\b(?:was cast|you cast (?:it|this spell|~)) (?:from {words}{other})\b",
            build,
            "condition.zone",
        )
    else:
        raise reject("condition:WasCast.controller", "one of controller and owner")
    return f"Condition::CastFrom(Objects::This, Zone::{zone})"


def times_resolved(node: Node, build: Build) -> str:
    """ "If this is the third time this ability has resolved this turn." Phase's `tally` of
    activations is another count, which no amount keeps."""
    kind = "condition:AbilityUseCountThisTurn"
    tally = node.take("tally")
    if tally is not None:
        raise reject(f"{kind}.tally:{tally}", "no amount counts it")
    times = node.take("n")
    if not isinstance(times, int) or times not in ORDINALS:
        raise reject(f"{kind}.n", f"unsupported number {times!r}")
    said(rf"\b{ORDINALS[times]} time\b", build, kind)
    said(r"\bresolved this turn\b", build, kind)
    return (
        "Condition::Compare(Amount::TimesResolvedThisTurn, Comparison::Equal, "
        f"Amount::Fixed({times}))"
    )


def controls_commander(node: Node, build: Build) -> str:
    """ "You control your commander" (lieutenant) and "you control a commander"."""
    kind = "condition:ControlsCommander"
    ownership = node.take("ownership")
    filters = ["Filter::Commander"]
    if ownership == "Own":
        said(r"\byou control your commander\b", build, kind)
        filters.append("Filter::Owned(&Players::You)")
    elif ownership == "Any":
        said(r"\byou control a commander\b", build, kind)
    else:
        raise reject(f"{kind}.ownership", f"unsupported ownership {ownership!r}")
    filters.append("Filter::Whose(&Players::You)")
    return at_least_one(filters)


def present_of_others(filter_node: Node, build: Build) -> str:
    """`IsPresent` of a `Typed` filter whose controller is not you: "an opponent controls a
    white permanent", or a permanent of anyone's "on the battlefield"."""
    kind = "condition:IsPresent"
    controller = filter_node.fields.get("controller")
    if controller == "Opponent":
        said(r"\ban opponent controls an? ", build, f"{kind}.filter")
    elif controller is None:
        said(
            r"\b(?:is on the battlefield|there(?:'s| is) an? |is attacking you"
            r"|any player controls an? )",
            build,
            f"{kind}.filter",
        )
    else:
        raise reject(f"{kind}.filter.controller", f"unsupported {controller!r}")
    other = take_another(filter_node)
    properties = items(filter_node.fields.get("properties", []))
    if any(tag(p) in ("EnchantedBy", "EquippedBy") for p in properties):
        raise reject(f"{kind}.filter.properties", "asked of the attached permanent")
    filter_node.fields["properties"] = [p for p in properties if p != ON_BATTLEFIELD]
    expression = filter_of(filter_node, build)
    filter_node.finish()
    return at_least_one([expression], other)


def yours_either(filter_node: Node) -> bool:
    """Whether `filter_node` is an `Or` whose every branch says you control it, which
    `b13_conds.present_either` reads."""
    if filter_node.fields.get("type") != "Or":
        return False
    branches = filter_node.fields.get("filters")
    return isinstance(branches, list) and all(
        isinstance(b, dict) and b.get("controller") == "You" for b in branches
    )


def damaged_by_this(node: Node, build: Build) -> str:
    return "Filter::DealtDamageByThisThisTurn"


def dies_after_damage(node: Node, build: Build) -> list[Ability]:
    """ "Whenever a creature dealt damage by ~ this turn dies": Phase's intervening "if"
    `DealtDamageBySourceThisTurn` narrows which creature's death triggers it, so it is part
    of the trigger's filter."""
    kind = "condition:DealtDamageBySourceThisTurn"
    # The description names the card as it is printed, or by the first part of its name.
    names = ["~", "this creature", build.card_name, build.card_name.split(",")[0]]
    source = "|".join(re.escape(name) for name in names if name)
    said(rf"\bcreature dealt damage by (?:{source}) this turn dies\b", build, kind)
    condition = Node(node.take("condition"), kind)
    condition.take("type")
    condition.finish()
    watched = Node(node.fields.get("valid_card"), f"{kind}.valid_card")
    watched.expect("type", "Typed", required=True)
    valid = dict(node.fields["valid_card"])  # type: ignore[arg-type]
    properties = items(valid.get("properties", []))
    valid["properties"] = [*properties, {"type": DAMAGED_BY_THIS}]
    result = triggers.read(
        {"mode": "ChangesZone", **node.fields, "valid_card": valid}, build
    )
    node.fields.clear()
    return result


def attack_tax(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """ "Creatures can't attack you unless their controller pays {2} for each creature they
    control that's attacking you." `Governed::AttackCost` taxes attacks on a player, and
    `AttackCostWithPlaneswalkers` on the player's planeswalkers too. A tax that costs {X}
    or taxes one creature is refused."""
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for index, original in enumerate(nodes):
        if original.fields.get("mode") != "CantAttack":
            continue
        if tag(original.fields.get("condition")) != "UnlessPay":
            continue
        description = str(original.fields.get("description") or "")
        found = ATTACK_TAX.match(description)
        if not found:
            continue
        amount = int(found["amount"])
        walkers = found["walkers"] is not None
        expected_condition = {
            "type": "UnlessPay",
            "cost": {"type": "Cost", "shards": [], "generic": amount},
            "scaling": {"type": "PerAffectedCreature"},
            "defended": "PlayerOrPlaneswalker" if walkers else "Player",
        }
        condition = dict(original.fields["condition"])  # type: ignore[arg-type]
        cost = condition.get("cost")
        if isinstance(cost, dict):
            condition["cost"] = {"shards": [], **cost}
        if condition != expected_condition:
            continue
        node = Node(dict(original.fields), "static")
        for key in ("mode", "condition", "description"):
            node.take(key)
        affected = node.take("affected")
        if affected not in (
            {
                "type": "Typed",
                "type_filters": ["Creature"],
                "controller": controller,
                "properties": [],
            }
            for controller in (None, "Opponent")
        ):
            continue
        build.description = description
        quiet(node, "CantAttack")
        node.finish()
        name = "AttackCostWithPlaneswalkers" if walkers else "AttackCost"
        governed = f"Governed::{name}(ManaCost::generic({amount}))"
        drafted.append(Ability(f"Ability::rule_change(&{rule(governed, 'AsUsual')})"))
        consumed.add(index)
    return (consumed, drafted) if consumed else None


CONDITIONS.register("AbilityUseCountThisTurn", times_resolved)
CONDITIONS.register("ControlsCommander", controls_commander)
GATES.register("ControlsCommander", b2_tallies.gate(controls_commander))
PROPERTIES.register(DAMAGED_BY_THIS, damaged_by_this)
TRIGGER_QUALIFIERS.register(
    "ChangesZone+DealtDamageBySourceThisTurn", dies_after_damage
)
STATIC_LISTS.add(attack_tax)
