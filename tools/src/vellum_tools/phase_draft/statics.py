"""Static abilities, and the effects that grant one for a while.

A static ability's `affected` names objects for as long as the ability applies, never a
target: `static_objects` reads it ("Creatures you control" is every creature you control,
"Other Merfolk" every Merfolk but this one, "Enchanted creature" the permanent this is
attached to). Each of a continuous effect's modifications is read by the `MODIFICATIONS`
registry, and the list is then folded by `MODIFICATION_FOLDS`: Phase writes "+1/+1" as an
`AddPower` and an `AddToughness`, and "base power and toughness 4/4" as a `SetPower` and a
`SetToughness`, which Vellum says as one modification each.
"""

from __future__ import annotations

import re
from functools import cache
from typing import cast

from .. import catalogs
from .amounts import condition as read_condition
from .build import Ability, Build
from .compose import ability as read_ability
from .ability_conditions import gate, gated
from .node import COLORS, TYPES, Json, Node, Unsupported, items, node_kind, number, tag
from .oracle_order import oracle_order
from .registry import (
    CONDITIONS,
    DURATIONS,
    GATES,
    GRANTED_KEYWORDS,
    MODIFICATION_FOLDS,
    MODIFICATIONS,
    SELF_SUBJECTS,
    CONDITIONED_STATIC_MODES,
    STATIC_MODES,
    duration_key,
)
from .rider import STILL_A
from .subtypes import drop_implied_type
from .targets import filter_of, objects_of, target
from .triggers import triggered

__all__ = [
    "MODIFICATIONS",
    "STATIC_MODES",
    "effect_objects",
    "effect_until",
    "generic_effect",
    "layer_condition",
    "modification",
    "modifications",
    "static",
    "static_objects",
    "subtype_filter",
]

# Static modes whose reader reads the `condition` itself, into its `LayerSpec`.
LAYERED_MODES: frozenset[str] = frozenset({"Continuous"})
# "can't attack unless ...": Phase writes the condition that lifts the rule, not the one
# under which it applies, so a condition beside "unless" is refused.
UNLESS: re.Pattern[str] = re.compile(r"\bunless\b", re.IGNORECASE)
# The keywords a continuous effect grants that are `Keywords` flags, by Phase's name in
# CamelCase (`FirstStrike` for `FIRST_STRIKE`). Changeling is left out: its flag only
# shows the word, and granting it would make no creature every creature type.
FLAGS: frozenset[str] = frozenset(
    {
        "BANDING",
        "DEATHTOUCH",
        "DEFENDER",
        "DEVOID",
        "DOUBLE_STRIKE",
        "FEAR",
        "FIRST_STRIKE",
        "FLANKING",
        "FLASH",
        "FLYING",
        "HASTE",
        "HEXPROOF",
        "HORSEMANSHIP",
        "INDESTRUCTIBLE",
        "INFECT",
        "INTIMIDATE",
        "LIFELINK",
        "MENACE",
        "PHASING",
        "REACH",
        "SHADOW",
        "SHROUD",
        "SKULK",
        "TRAMPLE",
        "VIGILANCE",
        "WITHER",
    }
)
# Phase's `{"Landwalk": "<basic land type>"}`.
LANDWALK: dict[str, str] = {
    land: f"{land.upper()}WALK"
    for land in ("Plains", "Island", "Swamp", "Mountain", "Forest")
}
# Placeholders for one side of a base power and toughness, which `pair_pt` joins.
SET_SIDE: re.Pattern[str] = re.compile(r"\$Set(Power|Toughness)\((-?\d+)\)")
MODIFY_PT: re.Pattern[str] = re.compile(r"Modification::ModifyPt\((-?\d+), (-?\d+)\)")
# One side of a signed change by an amount, as `AddDynamicPower` and `AddDynamicToughness`
# write it: the other side is `Amount::Fixed(0)`.
POWER_BY: re.Pattern[str] = re.compile(
    r"Modification::pt_by\(&(.+), &Amount::Fixed\(0\), PtSigns::(Plus|Minus)\)"
)
TOUGHNESS_BY: re.Pattern[str] = re.compile(
    r"Modification::pt_by\(&Amount::Fixed\(0\), &(.+), PtSigns::(Plus|Minus)\)"
)
SIGNS: dict[tuple[bool, bool], str] = {
    (False, False): "Plus",
    (True, True): "Minus",
    (False, True): "PlusMinus",
    (True, False): "MinusPlus",
}
KEYWORDS_PART: re.Pattern[str] = re.compile(r"Modification::AddKeywords\((.+)\)")
TYPES_PART: re.Pattern[str] = re.compile(r"Modification::AddTypes\((.+)\)")
# An effect's Oracle text that says the permanent with the ability changes.
NAMES_THIS: re.Pattern[str] = re.compile(
    r"(?:~|\b[Tt]his \w+) (?:gains|gets|has|can't|doesn't|loses|becomes|attacks)\b"
)
# The permanents an Aura or Equipment's static ability is about.
ATTACHED: frozenset[str] = frozenset({"EnchantedBy", "EquippedBy"})


def static(value: object, build: Build) -> Ability:
    """The ability a `static_abilities` entry becomes, by its `mode`.

    A condition Vellum states as an ability modifier is read by `GATES`. Any other is a
    `Condition`: a continuous effect's reader puts it in its `LayerSpec`
    (`layer_condition`), and a rule change applies `only_if` it holds."""
    node = Node(value, "static")
    mode = node.fields.get("mode")
    # A mode with fields is a one-key object, `{"CantBeBlockedBy": {...}}`: its reader is
    # registered under the tag and takes `mode` itself to read the fields.
    tag_ = next(iter(mode)) if isinstance(mode, dict) and len(mode) == 1 else mode
    if tag_ not in STATIC_MODES and tag_ not in CONDITIONED_STATIC_MODES:
        raise Unsupported(
            f"static_abilities: unsupported {mode!r}", node_kind("static", mode)
        )
    if tag_ == mode:
        node.take("mode")
    description = node.take("description")
    build.description = description if isinstance(description, str) else ""
    if tag_ in CONDITIONED_STATIC_MODES:
        conditioned = CONDITIONED_STATIC_MODES.reader(tag_)(node, build)
        node.finish()
        return conditioned
    condition = node.fields.get("condition")
    gated_by = None
    rule_condition = None
    layered = tag_ in LAYERED_MODES
    if condition is None or (
        tag(condition) in GATES and not (layered and tag(condition) in CONDITIONS)
    ):
        gated_by = node.take("condition")
        if gated_by is not None:
            gate(gated_by, "static")
    elif not layered:
        unless(build.description)
        rule_condition = read_condition(node.take("condition"), build)
    result = STATIC_MODES.reader(tag_)(node, build)
    node.finish()
    builder = result.builder
    if rule_condition is not None:
        if not builder.startswith("Ability::rule_change("):
            raise Unsupported(
                f"static.condition: {condition!r} on a {tag_} ability",
                "static.condition",
            )
        builder += f".only_if(&{rule_condition})"
    builder = gated(gated_by, build, builder)
    # `Ability::only_if` panics on a continuous effect, which says its condition in its
    # `LayerSpec`.
    if builder.startswith("Ability::static_ability(") and ".only_if(" in builder:
        raise Unsupported(
            f"static.condition: {condition!r} gates a continuous effect",
            "static.condition@layer",
        )
    return Ability(builder, result.effects, result.targets)


def unless(description: str) -> None:
    if UNLESS.search(description):
        raise Unsupported(
            "static.condition: the condition lifts the rule", "static.condition@unless"
        )


def layer_condition(node: Node, build: Build) -> str:
    """The `LayerSpec.condition` of a continuous static ability's own `condition`."""
    value = node.take("condition")
    if value is None:
        return "None"
    unless(build.description)
    return f"Some({read_condition(value, build)})"


@cache
def subtype_variants() -> dict[str, str]:
    """Each subtype's Rust variant by its catalog name, spelled as `vellum_card_build`
    spells it."""
    entries = catalogs.load()["catalogs"]
    names = (
        name
        for category in catalogs.SUBTYPES
        for name in items(entries.get(category, []))  # type: ignore[union-attr]
        if isinstance(name, str)
    )
    return {
        name: "".join(
            word[:1].upper() + word[1:]
            for word in (
                re.sub(r"[^a-zA-Z0-9]", "", w) for w in re.split(r"[ -]", name)
            )
        )
        for name in names
    }


def subtype_filter(value: object, kind: str) -> str:
    """The `Filter` of a `{"Subtype": "<name>"}` type filter."""
    name = value.get("Subtype") if isinstance(value, dict) and len(value) == 1 else None
    variant = subtype_variants().get(name) if isinstance(name, str) else None
    if variant is None:
        raise Unsupported(f"{kind}: unsupported subtype {value!r}", f"{kind}.subtype")
    return f"Filter::Subtype(Subtype::{variant})"


def permanent_filter(node: Node, build: Build, kind: str) -> str:
    """The `Filter` of a `Typed` node read as permanents, with its subtypes."""
    if items(node.fields.get("type_filters", [])):
        drop_implied_type(node, build.description)
    types = items(node.fields.get("type_filters", []))
    subtypes = [
        subtype_filter(t, kind) for t in types if isinstance(t, dict) and "Subtype" in t
    ]
    node.fields["type_filters"] = [
        t for t in types if not (isinstance(t, dict) and "Subtype" in t)
    ]
    commanders = {"type": "IsCommander"} in items(node.fields.get("properties", []))
    if not subtypes and not node.fields["type_filters"] and not commanders:
        raise Unsupported(f"{kind}: no permanent type", f"{kind}.type_filters")
    if any(tag(p) == "InZone" for p in items(node.fields.get("properties", []))):
        raise Unsupported(f"{kind}: a zone", f"{kind}.InZone")
    base = filter_of(node, build)
    if base.startswith("Filter::All(&[") and base.endswith("])") and subtypes:
        base = base[len("Filter::All(&[") : -len("])")]
    parts = ([] if base == "Filter::Any" else [base]) + subtypes
    return parts[0] if len(parts) == 1 else f"Filter::All(&[{', '.join(parts)}])"


def every_one(node: Node, description: str) -> None:
    """ "All Slivers" is every Sliver, where Phase also asks for a creature: drops that."""
    types = items(node.fields.get("type_filters", []))
    if len(types) != 2 or types[0] != "Creature" or tag(types[1]) == "Non":
        return
    entry = types[1]
    named = cast(Json, entry).get("Subtype") if isinstance(entry, dict) else None
    if isinstance(named, str) and re.search(rf"\b[Aa]ll {named}s\b", description):
        node.fields["type_filters"] = types[1:]


def static_objects(value: object, build: Build) -> str:
    """The `Objects` a static ability's `affected` names, all the time and never a target:
    `SelfRef` is the permanent itself, a `Typed` filter the permanents it accepts (less
    this one for `Another`), and an enchanted or equipped creature what this is attached
    to."""
    # Imported here: the bridge module imports this one.
    from .bridge.b14_casting import lords, on_battlefield

    node = Node(on_battlefield(value), "static affected")
    kind = node.take("type")
    if kind == "And":
        return lords(value, build)
    if kind == "SelfRef":
        node.finish()
        return "Objects::This"
    if kind != "Typed":
        raise Unsupported(
            f"static affected: unsupported {kind!r}", node_kind("static_affected", kind)
        )
    properties = items(node.fields.get("properties", []))
    if any(tag(p) in ATTACHED for p in properties):
        if (
            len(properties) != 1
            or node.take("type_filters") != ["Creature"]
            or node.take("controller") is not None
        ):
            raise Unsupported(
                "static affected: an attached permanent with other qualities",
                "static_affected.attached",
            )
        node.take("properties")
        node.finish()
        return "Objects::AttachedTo"
    every_one(node, build.description)
    other = {"type": "Another"} in properties
    node.fields["properties"] = [p for p in properties if p != {"type": "Another"}]
    objects = f"permanents({permanent_filter(node, build, 'static_affected')})"
    node.finish()
    return f"Objects::Other(&{objects})" if other else objects


def modification(value: object, build: Build) -> str:
    """The `Modification` expression of a static ability's modification."""
    node = Node(value, "modification")
    result = MODIFICATIONS.reader(node.take("type"))(node, build)
    node.finish()
    return result


def modifications(values: list[object], build: Build, description: str) -> list[str]:
    """The `Modification` expressions of one continuous effect's modifications, folded by
    each reader of `MODIFICATION_FOLDS` with `description`, the Oracle text of its ability.
    """
    result = [modification(value, build) for value in values]
    for fold in MODIFICATION_FOLDS:
        result = fold(result, description)
    leftover = next((part for part in result if SET_SIDE.search(part)), None)
    if leftover is not None:
        side = SET_SIDE.search(leftover)
        assert side is not None
        raise Unsupported(
            f"modification: Set{side.group(1)} without its other side",
            f"modification:Set{side.group(1)}@alone",
        )
    return oracle_order(result, description)


def add_power(node: Node, build: Build) -> str:
    return f"Modification::ModifyPt({number(node.take('value'), -127, 127)}, 0)"


def add_toughness(node: Node, build: Build) -> str:
    return f"Modification::ModifyPt(0, {number(node.take('value'), -127, 127)})"


def set_side(side: str):  # type: ignore[no-untyped-def]
    """`SetPower` or `SetToughness` outside a characteristic-defining ability: one side of
    a base power and toughness (layer 7b), which `pair_pt` joins with the other."""

    def read(node: Node, build: Build) -> str:
        return f"$Set{side}({number(node.take('value'), 0, 255)})"

    return read


def add_keyword(node: Node, build: Build) -> str:
    """`AddKeyword` of a keyword that is a `Keywords` flag."""
    keyword = node.take("keyword")
    if isinstance(keyword, str) and keyword in GRANTED_KEYWORDS:
        return GRANTED_KEYWORDS.reader(keyword)(None, build)
    if isinstance(keyword, str):
        name = re.sub(r"(?<!^)(?=[A-Z])", "_", keyword).upper()
        if name in FLAGS:
            return f"Modification::AddKeywords(Keywords::{name})"
        raise Unsupported(
            f"AddKeyword: unsupported {keyword!r}", f"AddKeyword:{keyword}"
        )
    if isinstance(keyword, dict) and len(keyword) == 1:
        key = next(iter(keyword))
        land = keyword[key]
        if key == "Landwalk" and isinstance(land, str) and land in LANDWALK:
            return f"Modification::AddKeywords(Keywords::{LANDWALK[land]})"
        if key in GRANTED_KEYWORDS:
            return GRANTED_KEYWORDS.reader(key)(land, build)
        raise Unsupported(f"AddKeyword: unsupported {keyword!r}", f"AddKeyword:{key}")
    raise Unsupported(f"AddKeyword: unsupported {keyword!r}", "AddKeyword")


def add_type(node: Node, build: Build) -> str:
    core = node.take("core_type")
    if not isinstance(core, str) or core not in TYPES:
        raise Unsupported(f"AddType: unsupported {core!r}", f"AddType:{core}")
    return f"Modification::AddTypes({TYPES[core]})"


ADDITION: re.Pattern[str] = re.compile(r"\bin addition to\b", re.IGNORECASE)
BECOMES: re.Pattern[str] = re.compile(r"\bbecomes?\b", re.IGNORECASE)
ARTIFACT_CREATURE: re.Pattern[str] = re.compile(r"\bartifact creature\b", re.IGNORECASE)
COLORLESS: re.Pattern[str] = re.compile(r"\bcolorless\b", re.IGNORECASE)


def becomes(text: str) -> bool:
    """Whether the text says a new type or color replaces the old one."""
    # Imported here because the bridge module imports this one.
    from .bridge.b13_abilities import becomes_without_abilities

    return bool(BECOMES.search(text)) or becomes_without_abilities(text)


@cache
def catalog_names(category: str) -> frozenset[str]:
    entries = catalogs.load()["catalogs"]
    return frozenset(
        name for name in items(entries.get(category, [])) if isinstance(name, str)  # type: ignore[union-attr]
    )


def keeps_subtypes(description: str) -> bool:
    """Whether the text is "becomes a 4/4 Elemental creature. It's still a land", which keeps
    every subtype the land had (CR 205.1b): "This rule applies to effects ... that state that
    something is 'still a [type, supertype, or subtype].'" "Becomes a Golem artifact creature"
    replaces the creature types."""
    return bool(STILL_A.search(description)) and not ARTIFACT_CREATURE.search(
        description
    )


def add_subtype(node: Node, build: Build) -> str:
    """`AddSubtype`: Phase uses it both for "is a Dragon in addition to its other types"
    (an addition, CR 205.1b) and for "becomes a Dragon" (which replaces the creature types
    when the effect also sets the creature type, CR 205.1a). The effect's text says which;
    when it says neither, the reader refuses. "It's still a
    land" makes a becoming an addition (`keeps_subtypes`). A basic land type replaces the land types and
    the abilities they give (CR 305.7), which no modification here says."""
    name = node.take("subtype")
    variant = subtype_variants().get(name) if isinstance(name, str) else None
    if variant is None:
        raise Unsupported(f"AddSubtype: unsupported {name!r}", "AddSubtype:subtype")
    if name in catalog_names("land-types"):
        raise Unsupported(f"AddSubtype: land type {name!r}", "AddSubtype:land-type")
    if ADDITION.search(build.description) or (
        keeps_subtypes(build.description) and name in catalog_names("creature-types")
    ):
        return f"Modification::AddSubtype(Subtype::{variant})"
    if becomes(build.description) and name in catalog_names("creature-types"):
        return f"Modification::SetSubtype(Subtype::{variant})"
    raise Unsupported(
        f"AddSubtype: the text says neither an addition nor a becoming: "
        f"{build.description!r}",
        "AddSubtype@text",
    )


def set_color(node: Node, build: Build) -> str:
    """`SetColor`: the colors an effect makes the permanent, or adds to its own when the
    text says "in addition to its other colors" (CR 105.3). An empty list is colorless
    only when the text says so; Phase writes it for nothing else here."""
    colors = node.take("colors")
    if not isinstance(colors, list) or any(
        not isinstance(c, str) or c not in COLORS or c == "Colorless" for c in colors
    ):
        raise Unsupported(f"SetColor: unsupported {colors!r}", "SetColor.colors")
    addition = bool(ADDITION.search(build.description))
    if not colors:
        if addition or not COLORLESS.search(build.description):
            raise Unsupported(
                "SetColor: no colors the text calls colorless", "SetColor@empty"
            )
        return "Modification::SetColors(Colors::NONE)"
    if not addition and not becomes(build.description):
        raise Unsupported(
            f"SetColor: the text says neither an addition nor a becoming: "
            f"{build.description!r}",
            "SetColor@text",
        )
    flags = union([f"Colors::{c.upper()}" for c in colors])
    return f"Modification::{'AddColors' if addition else 'SetColors'}({flags})"


def hoisted(build: Build, read: object) -> str:
    """`Modification::grant(n)` of the ability `read` builds, hoisted into the face's
    `.grants(..)`. The granted ability is read on its own: the targets and wording of the
    ability around it are restored after, and one that would hoist anything else (a
    delayed trigger, a token) is refused, since its indexes would count the granting
    face's lists."""
    targets, description, scope = list(build.targets), build.description, build.scope
    before = build.mark(named=False)
    try:
        ability = read()  # type: ignore[operator]
    finally:
        build.targets, build.description, build.scope = targets, description, scope
    # A token constant or a card-local static is named, not counted, so the granted
    # ability may add one.
    if build.mark(named=False) != before:
        raise Unsupported("grant: hoists more than its ability", "grant.hoists")
    build.grants.append(ability.expression())
    return f"Modification::grant({len(build.grants) - 1})"


def grant_ability(node: Node, build: Build) -> str:
    definition = node.take("definition")
    return hoisted(build, lambda: read_ability(definition, build))


def grant_trigger(node: Node, build: Build) -> str:
    trigger = node.take("trigger")
    return hoisted(build, lambda: triggered(trigger, build))


def union(flags: list[str]) -> str:
    return flags[0] + "".join(f".union({flag})" for flag in flags[1:])


def joined(parts: list[str], pattern: re.Pattern[str], variant: str) -> list[str]:
    """The parts `pattern` matches as one `Modification::<variant>` of their union, where
    the first stood."""
    found = [pattern.fullmatch(part) for part in parts]
    sets = [m.group(1) for m in found if m is not None]
    if len(sets) < 2:
        return parts
    at = next(i for i, m in enumerate(found) if m is not None)
    kept = [part for part, m in zip(parts, found, strict=True) if m is None]
    return kept[:at] + [f"Modification::{variant}({union(sets)})"] + kept[at:]


def pair_pt(parts: list[str], description: str) -> list[str]:
    """One effect's changes to power and toughness as one modification each: the fixed
    ones summed into one `ModifyPt`, a power and a toughness by an amount into one
    `pt_by`, and a base power and a base toughness into one `SetBasePt`. The granted
    keywords and types are joined into one union each."""
    parts = joined(parts, KEYWORDS_PART, "AddKeywords")
    parts = joined(parts, TYPES_PART, "AddTypes")
    fixed = [MODIFY_PT.fullmatch(part) for part in parts]
    if sum(m is not None for m in fixed) > 1:
        power = sum(int(m.group(1)) for m in fixed if m is not None)
        toughness = sum(int(m.group(2)) for m in fixed if m is not None)
        at = next(i for i, m in enumerate(fixed) if m is not None)
        kept = [part for part, m in zip(parts, fixed, strict=True) if m is None]
        parts = (
            kept[:at] + [f"Modification::ModifyPt({power}, {toughness})"] + kept[at:]
        )
    powers = [i for i, part in enumerate(parts) if POWER_BY.fullmatch(part)]
    toughnesses = [i for i, part in enumerate(parts) if TOUGHNESS_BY.fullmatch(part)]
    if len(powers) == 1 and len(toughnesses) == 1:
        p = POWER_BY.fullmatch(parts[powers[0]])
        t = TOUGHNESS_BY.fullmatch(parts[toughnesses[0]])
        assert p is not None and t is not None
        signs = SIGNS[(p.group(2) == "Minus", t.group(2) == "Minus")]
        both = f"Modification::pt_by(&{p.group(1)}, &{t.group(1)}, PtSigns::{signs})"
        at = min(powers[0], toughnesses[0])
        kept = [
            part for i, part in enumerate(parts) if i not in (powers[0], toughnesses[0])
        ]
        parts = kept[:at] + [both] + kept[at:]
    sides = {
        m.group(1): (i, m.group(2))
        for i, part in enumerate(parts)
        if (m := SET_SIDE.fullmatch(part))
    }
    if len(sides) == 2 and sum(bool(SET_SIDE.fullmatch(part)) for part in parts) == 2:
        (pi, power), (ti, toughness) = sides["Power"], sides["Toughness"]
        both = f"Modification::SetBasePt(&Amount::Fixed({power}), &Amount::Fixed({toughness}))"
        at = min(pi, ti)
        kept = [part for i, part in enumerate(parts) if i not in (pi, ti)]
        parts = kept[:at] + [both] + kept[at:]
    return parts


def effect_objects(code: Node, grant: Node, build: Build) -> str:
    """The `Objects` an effect that grants a static ability for a while applies to: the
    effect's own target when the ability is about its parent's target, this permanent,
    or the permanents a filter accepts as the effect begins."""
    affected = grant.take("affected")
    aimed = code.take("target")
    if aimed is not None:
        if affected != {"type": "ParentTarget"}:
            raise Unsupported(
                "generic static.affected: a target and another subject",
                "generic_static.affected",
            )
        result = target(aimed, build, build.scope.up_to)
        if not result.objects:
            raise Unsupported("generic static: target names no objects")
        if result.spec:
            build.add_target(result.spec)
        return result.objects
    if tag(affected) == "Typed":
        node = Node(affected, "generic affected")
        node.take("type")
        properties = items(node.fields.get("properties", []))
        other = {"type": "Another"} in properties
        node.fields["properties"] = [p for p in properties if p != {"type": "Another"}]
        objects = f"permanents({permanent_filter(node, build, 'generic_affected')})"
        node.finish()
        return f"Objects::Other(&{objects})" if other else objects
    if tag(affected) == "SelfRef" and not (
        NAMES_THIS.search(build.description)
        or names_by_short_name(build)
        or any(names(build.description) for names in SELF_SUBJECTS)
    ):
        # Phase writes "it" in a sub-ability as `SelfRef` too: Kashi-Tribe Warriors's
        # "tap that creature and it doesn't untap" is about the damaged creature.
        raise Unsupported(
            "generic static.affected: SelfRef the text does not name",
            "generic_static.affected@SelfRef",
        )
    return objects_of(affected, build)


def names_by_short_name(build: Build) -> bool:
    """Whether a sentence's subject is this card's name before any comma, as in "Kogla
    gains indestructible": a card's name in its own text means that card (CR 201.5)."""
    short = re.escape(build.card_name.split(",")[0])
    return bool(short) and bool(
        re.search(
            rf"(?:^|[.:,] ){short} (?:(?:gains|gets|has|becomes)\b"
            r"|and up to one other target creature can't)",
            build.description,
        )
    )


def effect_until(code: Node, build: Build, given: object = None) -> str:
    """The `Duration` of an effect that grants a static ability, its own or `given`,
    which must agree with its ability's."""
    own = code.take("duration", given)
    outer = build.scope.duration
    if own is not None and outer is not None and own != outer:
        raise Unsupported(
            f"GenericEffect.duration: {own!r} in an ability lasting {outer!r}",
            "GenericEffect.duration",
        )
    duration = own if own is not None else outer
    if duration is None:
        raise Unsupported("GenericEffect.duration: none", "GenericEffect.duration")
    return DURATIONS.reader(duration_key(duration))(duration, build)


# Words that state how long an effect lasts, which `Permanent` would drop.
STATED_DURATION: re.Pattern[str] = re.compile(
    r"\buntil\b|\bfor as long as\b|\bthis turn\b|\bend of (?:the )?turn\b|\bnext turn\b"
    r"|\bfor the rest\b|\bfor each\b",
    re.I,
)


def indefinite(value: object, build: Build) -> str:
    """Phase's `Permanent`: an effect whose text gives no end lasts for good (CR 611.2a:
    "If no duration is stated, it lasts until the end of the game."). A sentence that states one is rejected.
    """
    if not build.description or STATED_DURATION.search(build.description):
        raise Unsupported(
            "duration: Permanent in text that states a duration", "duration:Permanent"
        )
    return "Duration::Indefinite"


DURATIONS.register("Permanent", indefinite)


def generic_effect(code: Node, build: Build, duration: object = None) -> str:
    """Phase's `GenericEffect` of one `Continuous` static ability: `modify(..)` of the
    objects it names for the effect's duration, or `duration` when the node has none."""
    if build.scope.all_players:
        raise Unsupported(
            "GenericEffect: for each player", "GenericEffect.player_scope"
        )
    statics = items(code.take("static_abilities"))
    if len(statics) != 1:
        raise Unsupported("effect.static_abilities: expected one static ability")
    grant = Node(statics[0], "generic static")
    grant.expect("mode", "Continuous", required=True)
    objects = effect_objects(code, grant, build)
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    description = grant.take("description")
    parts = modifications(
        items(grant.take("modifications")),
        build,
        description if isinstance(description, str) else build.description,
    )
    grant.finish()
    if not parts:
        raise Unsupported("generic static.modifications: expected one")
    until = effect_until(code, build, duration)
    return f"modify({objects}, &[{', '.join(parts)}], {until})"


for _kind, _reader in (
    ("AddPower", add_power),
    ("AddToughness", add_toughness),
    ("SetPower", set_side("Power")),
    ("SetToughness", set_side("Toughness")),
    ("AddKeyword", add_keyword),
    ("AddType", add_type),
    ("AddSubtype", add_subtype),
    ("SetColor", set_color),
    ("GrantAbility", grant_ability),
    ("GrantTrigger", grant_trigger),
):
    MODIFICATIONS.register(_kind, _reader)
MODIFICATION_FOLDS.add(pair_pt)
