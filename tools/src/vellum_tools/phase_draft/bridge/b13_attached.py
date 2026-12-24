"""What an Aura or Equipment does to the permanent it is attached to.

Phase names that permanent as a `Typed` filter with an `EnchantedBy` or `EquippedBy`
property. Vellum says it as `Objects::AttachedTo`. A quality the face's own "Enchant" or
"Equip" line does not already promise ("as long as enchanted creature is white") is a
`Condition::Is` of the host.

A sentence with two bans ("can't attack or block, and its activated abilities can't be
activated.") reaches Vellum as two rule changes in one paragraph.

The other readers only accept a bare enchanted or equipped creature, so this module wraps
them and hands them that form once it has read the rest.
"""

from __future__ import annotations

import re

from ..build import Ability, Build, Target
from ..node import TYPES, Node, Unsupported, items, tag
from ..registry import (
    CONDITIONED_STATIC_MODES,
    EFFECTS,
    GENERIC_EFFECT_MODES,
    MODIFICATIONS,
    PROPERTIES,
    STATIC_LISTS,
    STATIC_MODES,
    TARGETS,
    AbilityReader,
    Reader,
    TargetReader,
)
from ..target_counts import TargetCounts
from ..targets import type_filter

# Imported so that the readers wrapped below are registered first.
from . import b2_chosen, b7_statics, b8_attack_or_block

assert b2_chosen and b7_statics and b8_attack_or_block

ATTACHED: frozenset[str] = frozenset({"EnchantedBy", "EquippedBy"})
# One host: "enchanted creatures you control" is every such creature, not this one's host.
SINGULAR: re.Pattern[str] = re.compile(
    r"\b(?:enchanted|equipped) (?:creature|permanent|land|artifact|enchantment"
    r"|planeswalker|wall|Forest|Island|Swamp|Mountain|Plains)\b",
    re.IGNORECASE,
)
ENCHANT: re.Pattern[str] = re.compile(r"^Enchant (\w+)\b(?!,| or\b| and\b)")
# The form of the host that the readers wrapped here already accept.
BARE: dict[str, object] = {
    "type": "Typed",
    "type_filters": ["Creature"],
    "controller": None,
    "properties": [{"type": "EnchantedBy"}],
}
HOST = "Objects::AttachedTo"
BANS: re.Pattern[str] = re.compile(
    r"Enchanted (?:creature|permanent) (?P<first>can't attack or block|can't attack"
    r"|can't block|doesn't untap during its controller's untap step)"
    r"(?P<second>,? and its activated abilities can't be activated)?\."
)
BAN_MODES: dict[str, tuple[frozenset[str], ...]] = {
    "can't attack or block": (
        frozenset({"CantAttack", "CantBlock"}),
        frozenset({"CantAttackOrBlock"}),
    ),
    "can't attack": (frozenset({"CantAttack"}),),
    "can't block": (frozenset({"CantBlock"}),),
    "doesn't untap during its controller's untap step": (frozenset({"CantUntap"}),),
}
GOVERNED: dict[str, str] = {
    "can't attack or block": f"Governed::AttackOrBlock({HOST})",
    "can't attack": (
        f"Governed::Attack {{ attackers: {HOST}, unless_defender_controls: None }}"
    ),
    "can't block": f"Governed::Block({HOST})",
    "doesn't untap during its controller's untap step": (
        f"Governed::UntapInUntapStep({HOST})"
    ),
}


def is_attached(value: object) -> bool:
    return (
        isinstance(value, dict)
        and value.get("type") == "Typed"
        and any(tag(p) in ATTACHED for p in items(value.get("properties", [])))
    )


def promised(build: Build) -> str | None:
    """The one card type the face's own text says its host has, if it says one."""
    card_type = build.card_type if isinstance(build.card_type, dict) else {}
    if "Equipment" in (card_type.get("subtypes") or []):
        return "Creature"
    lines = [line for line in build.oracle_lines if line.startswith("Enchant ")]
    if not lines:
        # A bestow card has no "Enchant" line, and only enchants a creature.
        return "Creature"
    found = ENCHANT.match(lines[0])
    return found[1].capitalize() if found else None


def host_condition(value: object, build: Build) -> str | None:
    """The `Condition` the host must meet for an attached `affected`, or None."""
    node = Node(value, "static_affected")
    node.expect("type", "Typed", required=True)
    node.expect("controller", None)
    if not SINGULAR.search(build.description):
        raise Unsupported(
            "static affected: not one enchanted or equipped permanent",
            "static_affected.attached@plural",
        )
    filters: list[str] = []
    for entry in items(node.take("type_filters")):
        if entry == "Permanent" or entry == promised(build):
            continue
        filters.append(type_filter(entry, "Permanent", True, targeted=False))
    for prop in items(node.take("properties")):
        if tag(prop) in ATTACHED:
            continue
        inner = Node(prop, "target property")
        key = inner.take("type")
        if key not in PROPERTIES:
            raise Unsupported(
                f"static affected: an attached permanent with {key!r}",
                f"static_affected.attached:{key}",
            )
        filters.append(PROPERTIES.reader(key)(inner, build))
        inner.finish()
    node.finish()
    filters = [f for f in filters if f]
    if not filters:
        return None
    one = filters[0] if len(filters) == 1 else f"Filter::All(&[{', '.join(filters)}])"
    return f"Condition::Is({HOST}, {one})"


def on_host(previous: AbilityReader) -> AbilityReader:
    """A `Continuous` static ability about the host, whatever else the host must be."""

    def read(node: Node, build: Build) -> Ability:
        value = node.fields.get("affected")
        ruled = [tag(m) for m in items(node.fields.get("modifications", []))]
        if not is_attached(value) or "SetBasicLandType" in ruled:
            return previous(node, build)
        condition = host_condition(value, build)
        node.fields["affected"] = BARE
        result = previous(node, build)
        if condition is None:
            return result
        unconditional = "condition: None, modifications:"
        if result.builder.count(unconditional) != 1:
            raise Unsupported(
                "static affected: a host condition beside another condition",
                "static_affected.attached@condition",
            )
        builder = result.builder.replace(
            unconditional, f"condition: Some({condition}), modifications:"
        )
        return Ability(builder, result.effects, result.targets)

    return read


def ban(players: str, what: str) -> str:
    return (
        f"Ability::rule_change(&RuleChange {{ players: Players::{players}, "
        f"what: {what}, when: When::Never }})"
    )


def quiet(node: Node) -> None:
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    node.expect("modifications", [])


def bare_host(node: Node, build: Build) -> None:
    """Takes an `affected` that is the host and nothing more."""
    if host_condition(node.take("affected"), build) is not None:
        raise Unsupported(
            "static affected: a ban on a host with other qualities",
            "static_affected.attached@ban",
        )


def host_ban(phrase: str, previous: AbilityReader) -> AbilityReader:
    def read(node: Node, build: Build) -> Ability:
        if not is_attached(node.fields.get("affected")):
            return previous(node, build)
        text = build.description
        if phrase not in text or "unless" in text:
            raise Unsupported(
                f"static affected: the text does not say {phrase!r}",
                "static_affected.attached@text",
            )
        node.expect("condition", None)
        quiet(node)
        bare_host(node, build)
        return Ability(ban("You", GOVERNED[phrase]))

    return read


def activation_ban(node: Node, build: Build) -> Ability:
    """ "Enchanted creature's activated abilities can't be activated." """
    kind = "static_abilities:CantBeActivated"
    mode = Node(node.take("mode"), "static.mode")
    fields = Node(mode.take("CantBeActivated"), kind)
    mode.finish()
    fields.expect("who", "AllPlayers", required=True)
    fields.expect("kind", None)
    source = fields.take("source_filter")
    exemption = fields.take("exemption")
    fields.finish()
    if not is_attached(source) or source != node.fields.get("affected"):
        raise Unsupported(f"{kind}: not the host's abilities", f"{kind}.source_filter")
    if exemption not in ("None", "ManaAbilities"):
        raise Unsupported(f"{kind}: exemption {exemption!r}", f"{kind}.exemption")
    if "activated abilities can't be activated" not in build.description:
        raise Unsupported(f"{kind}: unsupported wording", f"{kind}.wording")
    quiet(node)
    bare_host(node, build)
    mana = "true" if exemption == "None" else "false"
    return Ability(
        ban(
            "EachPlayer",
            f"Governed::ActivateAbilities {{ sources: AbilitySources::AttachedTo, "
            f"mana_abilities: {mana} }}",
        )
    )


def mode_of(node: Node) -> str:
    mode = node.fields.get("mode")
    if isinstance(mode, dict) and len(mode) == 1:
        return next(iter(mode))
    return str(mode)


def paired_bans(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """The static abilities Phase splits one sentence of bans on the host into."""
    sentences: dict[str, list[int]] = {}
    for index, node in enumerate(nodes):
        text = node.fields.get("description")
        if (
            isinstance(text, str)
            and BANS.fullmatch(text)
            and is_attached(node.fields.get("affected"))
            and node.fields.get("condition") is None
        ):
            sentences.setdefault(text, []).append(index)
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for text, indexes in sentences.items():
        found = BANS.fullmatch(text)
        assert found is not None
        modes = {mode_of(nodes[index]) for index in indexes}
        activation = "CantBeActivated" in modes
        modes.discard("CantBeActivated")
        if len(indexes) < 2:
            continue
        if activation != (found["second"] is not None) or (
            frozenset(modes) not in BAN_MODES[found["first"]]
        ):
            continue
        build.description = text
        parts = [ban("You", GOVERNED[found["first"]])]
        for index in indexes:
            node = Node(dict(nodes[index].fields), "static")
            node.take("description")
            node.take("condition")
            if mode_of(node) == "CantBeActivated":
                second = activation_ban(node, build).builder
                parts.append(second + ".in_paragraph_before()")
            else:
                node.take("mode")
                quiet(node)
                bare_host(node, build)
            node.finish()
        consumed.update(indexes)
        drafted.extend(Ability(part) for part in parts)
    return (consumed, drafted) if consumed else None


def control(node: Node, build: Build) -> str:
    """ "You control enchanted permanent." """
    if not build.description.startswith("You control enchanted "):
        raise Unsupported(
            "modification: ChangeController outside an Aura's control",
            "modification:ChangeController",
        )
    return "Modification::Control"


def host_typed(previous: TargetReader) -> TargetReader:
    """ "Enchanted permanent" in an effect, which names no card type."""

    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        properties = items(node.fields.get("properties", []))
        if (
            not up_to
            and node.fields.get("type_filters") == ["Permanent"]
            and node.fields.get("controller") is None
            and len(properties) == 1
            and tag(properties[0]) in ATTACHED
            and SINGULAR.search(build.description)
        ):
            for key in ("type_filters", "properties", "controller"):
                node.take(key)
            return Target(objects=HOST, kind="Permanent")
        return previous(node, build, up_to)

    return read


def bare_attached(value: object) -> bool:
    """Whether a target is the host alone, of a type the attachment reader accepts."""
    if not is_attached(value):
        return False
    assert isinstance(value, dict)
    properties = items(value.get("properties", []))
    types = items(value.get("type_filters", []))
    return (
        len(properties) == 1
        and value.get("controller") is None
        and all(isinstance(t, str) and (t in TYPES or t == "Permanent") for t in types)
    )


def pump_host(previous: Reader) -> Reader:
    """Phase's `PumpAll` of the one host is a `Pump` of it."""

    def read(code: Node, build: Build) -> str:
        if bare_attached(code.fields.get("target")):
            return EFFECTS.reader("Pump")(code, build)
        return previous(code, build)

    return read


def host_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    return Target(objects=HOST, kind="Permanent")


def grant_to_host(previous: Reader) -> Reader:
    """An effect that gives the host something for a while."""

    def read(code: Node, build: Build) -> str:
        statics = items(code.fields.get("static_abilities", []))
        only = statics[0] if len(statics) == 1 else None
        if isinstance(only, dict):
            value = only.get("affected")
            if code.fields.get("target") is None and bare_attached(value):
                if SINGULAR.search(build.description):
                    grant = {**only, "affected": {"type": "AttachedTo"}}
                    code.fields["static_abilities"] = [grant]
        return previous(code, build)

    return read


STATIC_MODES.readers["Continuous"] = on_host(STATIC_MODES.readers["Continuous"])
for _mode, _phrase in (
    ("CantAttack", "can't attack"),
    ("CantBlock", "can't block"),
    ("CantUntap", "doesn't untap during its controller's untap step"),
):
    STATIC_MODES.readers[_mode] = host_ban(_phrase, STATIC_MODES.readers[_mode])
STATIC_MODES.register("CantBeActivated", activation_ban)
CONDITIONED_STATIC_MODES.readers["CantAttackOrBlock"] = host_ban(
    "can't attack or block", CONDITIONED_STATIC_MODES.readers["CantAttackOrBlock"]
)
STATIC_LISTS.add(paired_bans)
MODIFICATIONS.register("ChangeController", control)
TARGETS.readers["Typed"] = host_typed(TARGETS.readers["Typed"])
TARGETS.register("AttachedTo", host_target)
EFFECTS.readers["PumpAll"] = pump_host(EFFECTS.readers["PumpAll"])
GENERIC_EFFECT_MODES.readers["Continuous"] = grant_to_host(
    GENERIC_EFFECT_MODES.readers["Continuous"]
)
