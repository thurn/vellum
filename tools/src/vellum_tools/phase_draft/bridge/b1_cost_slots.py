"""Equip with a quality, kicker with a cost other than mana, and "the top N cards".

Equip: Phase lists each equip ability as `{"Equip": <Cost>}` in `keywords`, in Oracle order,
and drops the quality, so "Equip Human {1}" and "Equip {1}" give the same node. Phase also
spells each out as an `Activated` `Attach` ability, which the keyword reader drops: every
`Attach` ability of the keyword's cost, so two keywords of one cost drop both. The
reader pairs each keyword with the face's next "Equip" Oracle line, in order: "Equip {cost}"
is `Ability::equip`, "Equip <one creature subtype> {cost}" and "Equip legendary creature
{cost}" are `Ability::equip_quality` with a target declared as a card-local static, and any
other line is rejected as `Equip:quality`.

Kicker: a mana kicker is `{"Kicker": <Cost>}`, a `CastingOption::Kicker` with no other
parts. Phase drops a kicker that is not mana, such as Vicious Offering's "Kicker—Sacrifice
a creature.", from every node. The face's Oracle lines are then read for it, with a
whitelist of exact lines, when a condition asks whether the spell was kicked; any other
"Kicker—" line is rejected as `Kicker:non-mana`.

"If this spell was kicked, ... instead" is a sub-ability with the condition
`AdditionalCostPaidInstead`, which replaces the instruction before it. Phase reads Vicious
Offering's "that creature gets -5/-5" as a `PumpAll` of every creature; a `PumpAll` of the
same filter as the `Pump` before it is read as that creature only where the sentence says
"that creature". Other shapes are rejected.

`ExileTop`: "exile the top N cards of your library", whose count is read through the amount
registry. An X defined in the text ("where X is ...") rather than announced is rejected as
`ExileTop.count:X-in-text`: Memorial Vault is written by hand.
"""

from __future__ import annotations

import copy
import re
from collections.abc import Callable
from typing import cast

from .. import compose
from ..amounts import amount
from ..build import Ability, Build
from ..costs import mana_cost
from ..effects import effect
from ..node import Json, Node, Unsupported
from ..registry import EFFECTS, FOLDS, KEYWORDS
from . import b14_words

# "Equip <Subtype> {cost}" and "Equip legendary creature {cost}".
EQUIP_LINE: re.Pattern[str] = re.compile(
    r"^Equip (?:(?P<quality>[A-Za-z' -]+?) )?(?P<cost>(?:\{[^}]+\})+)$"
)

# The creature subtypes an "Equip [quality]" line names that Vellum's `Subtype` spells as
# the line does.
SUBTYPES: frozenset[str] = frozenset(
    {
        "Human",
        "Elf",
        "Dwarf",
        "Goblin",
        "Knight",
        "Warrior",
        "Wizard",
        "Soldier",
        "Cleric",
        "Rogue",
        "Samurai",
        "Ninja",
        "Pirate",
        "Vampire",
        "Zombie",
        "Dragon",
        "Halfling",
    }
)

# The kickers that are not mana that a face's Oracle line may name: the line and the part.
NON_MANA_KICKERS: dict[str, str] = {
    "Kicker—Sacrifice a creature.": "Types::CREATURE",
    "Kicker—Sacrifice an artifact.": "Types::ARTIFACT",
    "Kicker—Sacrifice a land.": "Types::LAND",
}

INSTEAD = {"type": "AdditionalCostPaidInstead"}
# Readers of an "instead" chain that no shape of `kicked_instead` reads, given the chain
# and the kicked condition: the effect, or None to decline.
OTHER_INSTEAD: list[Callable[[list[Node], str, Build], str | None]] = []

# The fields of a whole Phase ability node, with the values that say nothing.
ABILITY_DEFAULTS: Json = {
    "kind": "Spell",
    "cost": None,
    "sub_ability": None,
    "duration": None,
    "description": None,
    "target_prompt": None,
    "sorcery_speed": False,
    "condition": None,
    "optional_targeting": False,
    "optional": False,
    "forward_result": False,
}


def equip_lines(build: Build) -> list[str]:
    return [line for line in build.oracle_lines if line.startswith("Equip ")]


def equip(value: object, build: Build) -> Ability:
    """One `{"Equip": <Cost>}`: its Oracle line is the face's next "Equip" line not yet
    read, whose cost must be the keyword's."""
    mana = mana_cost(value)
    # Each equip keyword read before this one left a drop marked `equip`.
    used = [
        str(line)
        for drop in build.drops
        if (line := getattr(drop, "equip", None)) is not None
    ]
    lines = equip_lines(build)
    if len(used) >= len(lines):
        raise Unsupported("keyword Equip: no Oracle line left", "keyword:Equip")
    line = b14_words.equip_line(lines, mana, used) or lines[len(used)]
    build.description = line
    match = EQUIP_LINE.match(line)
    if match is None:
        raise Unsupported(f"Equip: unsupported line {line!r}", "Equip:quality")
    quality = match.group("quality")
    raw: Json = cast(Json, value)

    def drop(field: str, node: Json) -> bool:
        effect_node = node.get("effect")
        payment = node.get("cost")
        return (
            field == "abilities"
            and node.get("kind") == "Activated"
            and isinstance(effect_node, dict)
            and cast(Json, effect_node).get("type") == "Attach"
            and isinstance(payment, dict)
            and cast(Json, payment).get("cost") == raw
        )

    setattr(drop, "equip", line)
    build.drops.append(drop)
    if quality is None:
        return Ability(f"Ability::equip({mana})")
    if quality == "legendary creature":
        part = "Filter::Supertypes(Supertypes::LEGENDARY)"
        name = "LEGENDARY_CREATURE"
    elif quality in SUBTYPES:
        part = f"Filter::Subtype(Subtype::{quality})"
        name = f"{quality.upper()}_YOU_CONTROL"
    else:
        raise Unsupported(f"Equip: unsupported quality {quality!r}", "Equip:quality")
    build.statics.append(
        f'/// "Equip {quality}": a {quality} you control.\n'
        f"static {name}: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[\n"
        "    Filter::Types(Types::CREATURE),\n"
        "    Filter::Whose(&Players::You),\n"
        f"    {part},\n"
        "]))];"
    )
    return Ability(f"Ability::equip_quality(&{name}, {mana})")


def kicker(value: object, build: Build) -> None:
    """A mana kicker, `{"Kicker": <Cost>}`. An {X} kicker's "X can't be 0" is not in the
    node, so a kicker of {X} is rejected."""
    node = Node(value, "keyword:Kicker.cost")
    if "X" in cast(list[object], node.fields.get("shards") or []):
        raise Unsupported("keyword Kicker: an {X} kicker", "keyword:Kicker.X")
    cost = mana_cost(value)
    # Phase reads "Kicker {2}{U} and/or {2}{R}" as one kicker of {4}{R}: the line must
    # say exactly the one cost.
    symbols = cost.removeprefix('mana("').removesuffix('")')
    line = f"Kicker {'{0}' if cost == 'ManaCost::NONE' else symbols}"
    if line not in build.oracle_lines:
        raise Unsupported("keyword Kicker: no Oracle line", "keyword:Kicker")
    build.description = line
    build.casting.append(
        f"CastingOption::Kicker {{ cost: {cost}, min_x: 0, parts: &[] }}"
    )
    return None


def kicked(build: Build) -> str:
    """`Condition::Paid(CastingKind::Kicker)`, once the face has a kicker: one read from
    `keywords`, or one Phase dropped whose Oracle line is in `NON_MANA_KICKERS`."""
    if not any(option.startswith("CastingOption::Kicker") for option in build.casting):
        lines = [line for line in build.oracle_lines if line.startswith("Kicker—")]
        if len(lines) != 1:
            raise Unsupported(
                "condition: kicked, with no kicker", "condition:AdditionalCostPaid"
            )
        if lines[0] not in NON_MANA_KICKERS:
            raise Unsupported(
                f"Kicker: unsupported line {lines[0]!r}", "Kicker:non-mana"
            )
        types = NON_MANA_KICKERS[lines[0]]
        build.casting.append(
            "CastingOption::Kicker { cost: ManaCost::NONE, min_x: 0, parts: "
            f"&[CostPart::sacrifice(Filter::Types({types}))] }}"
        )
    return "Condition::Paid(CastingKind::Kicker)"


def whole(link: Node) -> Json:
    """A chain link as a whole ability node, its `sub_ability` cut off."""
    raw: Json = dict(ABILITY_DEFAULTS)
    raw.update(copy.deepcopy(link.fields))
    raw["sub_ability"] = None
    return raw


def nested(links: list[Node]) -> Json:
    """`links` as one ability node, each the `sub_ability` of the one before."""
    nodes = [whole(link) for link in links]
    for parent, child in zip(nodes, nodes[1:]):
        parent["sub_ability"] = child
    return nodes[0]


def instruction_fields(link: Node) -> tuple[object, Json, object, object]:
    """The condition, effect, duration and sentence of an "instead" sub-ability, every
    other field of which must say nothing."""
    link.expect("kind", "Spell")
    link.expect("cost", None)
    link.expect("sub_ability", None)
    link.expect("target_prompt", None)
    link.expect("sorcery_speed", False)
    link.expect("optional_targeting", False)
    link.expect("optional", False)
    link.expect("forward_result", False)
    condition = link.take("condition")
    other = cast(Json, link.take("effect"))
    duration = link.take("duration")
    sentence = link.take("description")
    link.finish()
    return condition, other, duration, sentence


def drop_repeated_targets(build: Build, start: int, middle: int, kind: str) -> None:
    """An alternative acts on its instruction's targets: the specs read for it, from
    `middle` on, must repeat the instruction's, from `start` to `middle`, and go."""
    if build.targets[middle:] != build.targets[start:middle]:
        raise Unsupported("instead: not the same target", kind)
    del build.targets[middle:]


def kicked_instead(chain: list[Node], build: Build) -> str | None:
    """ "[Instruction]. If this spell was kicked, [alternative] instead." as
    `if_else(Condition::Paid(CastingKind::Kicker), &<alternative>, &<instruction>)`."""
    at = [
        index
        for index, link in enumerate(chain)
        if link.fields.get("condition") == INSTEAD
    ]
    if not at:
        return None
    if len(at) != 1 or at[0] == 0:
        raise Unsupported(
            "AdditionalCostPaidInstead: unsupported chain",
            "condition:AdditionalCostPaidInstead",
        )
    condition = kicked(build)
    description = build.description
    base, alternative = chain[: at[0]], chain[at[0] :]
    base_effect = cast(Json, base[0].fields.get("effect"))
    alt_effect = cast(Json, alternative[0].fields.get("effect"))
    # Vicious Offering: "Target creature gets -2/-2 until end of turn. If this spell was
    # kicked, that creature gets -5/-5 until end of turn instead."
    if (
        len(base) == 1
        and len(alternative) == 1
        and base_effect.get("type") == "Pump"
        and alt_effect.get("type") == "PumpAll"
        and alt_effect.get("target") == base_effect.get("target")
        and "kicked, that creature gets" in description
    ):
        first_node = base[0]
        first = effect(
            Node(copy.deepcopy(first_node.take("effect")), "effect"),
            build,
            first_node.take("duration"),
        )
        first_node.finish()
        _, other, alt_duration, sentence = instruction_fields(alternative[0])
        if sentence is not None:
            raise Unsupported(
                "AdditionalCostPaidInstead: a sentence on the alternative",
                "condition:AdditionalCostPaidInstead",
            )
        that = copy.deepcopy(other)
        that["type"] = "Pump"
        # Read with the instruction's target, whose spec the reader adds again: the
        # alternative's "that creature" is that one target, so the second spec goes.
        specs = len(build.targets)
        second = effect(Node(that, "effect"), build, alt_duration)
        if len(build.targets) == specs:
            raise Unsupported(
                "AdditionalCostPaidInstead: not the same target",
                "condition:AdditionalCostPaidInstead",
            )
        drop_repeated_targets(
            build, specs - 1, specs, "condition:AdditionalCostPaidInstead"
        )
        build.description = description
        return f"if_else({condition}, &{second}, &{first})"
    if (
        any(link.fields.get("duration") is not None for link in chain)
        or "instead " not in description
    ):
        for reader in OTHER_INSTEAD:
            found = reader(chain, condition, build)
            if found is not None:
                return found
        raise Unsupported(
            "AdditionalCostPaidInstead: unsupported alternative",
            "condition:AdditionalCostPaidInstead",
        )
    # Primal Growth: "..., then shuffle. If this spell was kicked, instead search ...":
    # two whole instructions of no target.
    first = compose.ability(nested(base), build)
    alt = Node(nested(alternative), "ability")
    alt.fields["condition"] = None
    second = compose.ability(alt.fields, build)
    build.description = description
    if first.targets or second.targets:
        raise Unsupported(
            "AdditionalCostPaidInstead: a target in a whole alternative",
            "condition:AdditionalCostPaidInstead",
        )
    return (
        f"if_else({condition}, &{sequence(second.effects)}, &{sequence(first.effects)})"
    )


def sequence(effects: tuple[str, ...]) -> str:
    return effects[0] if len(effects) == 1 else f"sequence(&[{', '.join(effects)}])"


def exile_top(node: Node, build: Build) -> str:
    """ "Exile the top N cards of your library"."""
    player = node.take("player")
    if player != {"type": "Controller"}:
        raise Unsupported(f"ExileTop: player {player!r}", "ExileTop.player")
    count = node.take("count")
    if (
        isinstance(count, dict)
        and cast(Json, count).get("type") == "Ref"
        and isinstance(cast(Json, count).get("qty"), dict)
        and cast(Json, cast(Json, count)["qty"]).get("type") == "Variable"
    ):
        ref = Node(count, "ExileTop.count")
        ref.expect("type", "Ref")
        qty = Node(ref.take("qty"), "ExileTop.count.qty")
        ref.finish()
        qty.expect("type", "Variable")
        name = qty.take("name")
        qty.finish()
        if name != "X":
            raise Unsupported(f"ExileTop: variable {name!r}", f"ExileTop.count:{name}")
        if "where X is" in build.description:
            raise Unsupported(
                "ExileTop: X defined in the text", "ExileTop.count:X-in-text"
            )
        if not build.has_x:
            raise Unsupported("ExileTop: X with no {X}", "ExileTop.count:X")
        return "exile(top_of_library_amount(&you(), &Amount::X))"
    counted = amount(count, build)
    fixed = re.fullmatch(r"Amount::Fixed\((\d+)\)", counted)
    if fixed is not None and int(fixed.group(1)) <= 20:
        return f"exile(top_of_library(&you(), {fixed.group(1)}))"
    raise Unsupported(f"ExileTop: count {counted}", "ExileTop.count")


KEYWORDS.register("Equip", equip)
KEYWORDS.register("Kicker", kicker)
FOLDS.add(kicked_instead)
EFFECTS.register("ExileTop", exile_top)
