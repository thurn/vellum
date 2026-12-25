"""Spells that target a given object: "Whenever you cast a spell that targets this
creature" (heroic, `Filter::Targets`).

Phase reads such a trigger as mode `SpellCast` with `valid_target` `Controller` (the
caster, "you") and a `valid_card` `Typed` filter whose properties hold `Targets` (or
`TargetsOnly`) with the filter of what the spell targets. This module reads:

- the `Targets` property: an inner `SelfRef` is `targets_this()`, a `Typed` inner filter is
  `Filter::Targets` of the permanents it accepts, and any other inner filter is refused
  (`properties:Targets`);
- the `TargetsOnly` property, the same with `only: true`, accepted only where the Oracle
  text says "targets only", and Phase's `HasSingleTarget` beside it, which says the same
  thing again and is accepted only where the text says "targets only a single";
- a `SpellCast` trigger whose spell filter has one of those properties, for "you". The
  face's Oracle line starting "Heroic — " adds `.heroic()`;
- a plain `SpellCast` trigger: "Whenever you cast / a player casts / an opponent casts" a
  spell described by a quality, a card type or subtype, or a list joined by "or", read
  from the description and checked against Phase's `valid_card` and `valid_target`.
  Phase can omit the filter for "colorless" and "multicolored".
  A phrasing the vocabulary has no filter for is refused with a kind that names the gap,
  `trigger:SpellCast@<what is missing>`; an optional ("you may") trigger is refused with
  the field kind `trigger.optional`, as the other trigger readers do; a disagreement between words and node keeps
  the bare `trigger:SpellCast`.
"""

from __future__ import annotations

import re
from collections.abc import Mapping, Sequence

from ..build import Ability, Build
from ..compose import ability
from ..node import COLORS, Node, Unsupported, node_kind
from ..registry import PROPERTIES, TRIGGERS
from ..targets import STACK, filter_of

# The properties that ask what a spell targets.
TARGETS_KEYS = ("Targets", "TargetsOnly")


def targets_filter(node: Node, build: Build, only: bool) -> str:
    """`Filter::Targets` of the property's inner `filter`."""
    key = "TargetsOnly" if only else "Targets"
    inner = node.take("filter")
    kind = inner.get("type") if isinstance(inner, dict) else None
    if inner == {"type": "SelfRef"}:
        if only:
            raise Unsupported(
                "target property.filter: 'targets only' this object",
                f"properties:{key}",
            )
        return "targets_this()"
    if kind != "Typed" or not isinstance(inner, dict):
        raise Unsupported(
            f"target property.filter: unsupported value {kind!r}", f"properties:{key}"
        )
    permanents = filter_of(Node(dict(inner), "target property filter"), build)
    return (
        "Filter::Targets { what: &Recipients::Permanents(Objects::All { "
        f"zone: Zone::Battlefield, filter: {permanents} }}), "
        f"only: {'true' if only else 'false'} }}"
    )


def targets(node: Node, build: Build) -> str:
    return targets_filter(node, build, False)


def targets_only(node: Node, build: Build) -> str:
    if "targets only" not in build.description:
        raise Unsupported(
            "target property: TargetsOnly without 'targets only'",
            "properties:TargetsOnly",
        )
    return targets_filter(node, build, True)


def has_single_target(node: Node, build: Build) -> str:
    """Phase's second word for "targets only a single", which `TargetsOnly` already says."""
    if "targets only a single" not in build.description:
        raise Unsupported(
            "target property.type: unsupported value 'HasSingleTarget'",
            node_kind("target_property", "HasSingleTarget"),
        )
    return ""


def asks_what_it_targets(valid_card: object) -> bool:
    """Whether a `Typed` spell filter has a `Targets` or `TargetsOnly` property."""
    if not isinstance(valid_card, dict) or valid_card.get("type") != "Typed":
        return False
    properties = valid_card.get("properties")
    return isinstance(properties, list) and any(
        isinstance(p, dict) and p.get("type") in TARGETS_KEYS for p in properties
    )


def is_heroic(build: Build) -> bool:
    """Whether the face's Oracle line of this trigger starts with the heroic word."""
    return f"Heroic — {build.description}" in build.oracle_lines


# The spells a plain cast trigger reads, by the word before "spell" in its description: the
# `Filter` it becomes and the Phase `valid_card` that word comes with. Older parses
# of "colorless" and "multicolored" leave `valid_card` null.
SPELL_TYPES = {
    "creature": "CREATURE",
    "enchantment": "ENCHANTMENT",
    "artifact": "ARTIFACT",
    "instant": "INSTANT",
    "sorcery": "SORCERY",
}
CAST_PHRASE: re.Pattern[str] = re.compile(
    r"^(Whenever|When) (you cast|a player casts|an opponent casts) (.+)$"
)
PLAIN_SPELL: re.Pattern[str] = re.compile(r"^an? (?:([a-z]+(?: or [a-z]+)?) )?spell$")
# "a Merfolk spell", "a Spirit or Arcane spell", "an artifact or Aura spell": subtypes (capitalized)
# and card types (lowercase), alone or in an "or" list.
LISTED_SPELL: re.Pattern[str] = re.compile(r"^an? ([A-Za-z]+(?: or [A-Za-z]+)*) spell$")
# Spell phrasings the vocabulary has no filter for yet, each with the kind that names the gap.
GAPS: tuple[tuple[re.Pattern[str], str], ...] = (
    (re.compile(r"\bthat targets\b"), "spell that targets"),
    (re.compile(r"\bmana value\b|\{X\}"), "mana value of a spell"),
    (re.compile(r"\bfrom\b"), "zone a spell is cast from"),
    (re.compile(r"\bduring\b"), "turn a spell is cast in"),
    (re.compile(r"\bkicked\b|\bAdventure\b"), "spell quality"),
    (re.compile(r"\bor\b|[A-Z][a-z]+ spell"), "spell subtype or type list"),
)


def gap(reason: str) -> Unsupported:
    """A cast trigger this reader does not read, named by what is missing."""
    return Unsupported(
        f"trigger: SpellCast {reason}", node_kind("trigger", f"SpellCast@{reason}")
    )


def typed(
    valid_card: object, types: list[object], properties: Sequence[Mapping[str, object]]
) -> bool:
    return valid_card == {
        "type": "Typed",
        "type_filters": types,
        "controller": None,
        "properties": properties,
    }


def plain_spell(word: str | None, valid_card: object) -> str | None:
    """The `Filter` of a spell with at most one describing word ("a noncreature spell"),
    or None where Phase's `valid_card` says something else than the word does."""
    if word is None:
        return "Filter::Any" if valid_card is None else None
    if word == "colorless":
        if valid_card is None or typed(
            valid_card,
            ["Card"],
            [{"type": "ColorCount", "comparator": "EQ", "count": 0}],
        ):
            return "Filter::Colorless"
        return None
    if word == "multicolored":
        if valid_card is None or typed(
            valid_card, ["Card"], [{"type": "Multicolored"}]
        ):
            return "Filter::Multicolored"
        return None
    if word == "historic":
        historic = typed(valid_card, ["Card"], [{"type": "Historic"}])
        return "Filter::Historic" if historic else None
    if word == "instant or sorcery":
        both = [
            {"type": "Typed", "type_filters": [t], "controller": None, "properties": []}
            for t in ("Instant", "Sorcery")
        ]
        return (
            "instant_or_sorcery()"
            if valid_card == {"type": "Or", "filters": both}
            else None
        )
    if word == "noncreature":
        noncreature: list[object] = [{"Non": "Creature"}]
        # Phase sometimes includes "Card" as the base type of a noncreature spell.
        if typed(valid_card, noncreature, []) or typed(
            valid_card, ["Card", *noncreature], []
        ):
            return "noncreature()"
        return None
    if word in SPELL_TYPES:
        types: list[object] = [word.capitalize()]
        return (
            f"Filter::Types(Types::{SPELL_TYPES[word]})"
            if typed(valid_card, types, [])
            else None
        )
    color = word.capitalize()
    if color in COLORS and color != "Colorless":
        has_color = [{"type": "HasColor", "color": color}]
        if typed(valid_card, ["Card"], has_color):
            return f"Filter::Colors(Colors::{color.upper()})"
    return None


def listed_spell(words: str, valid_card: object, build: Build) -> str | None:
    """The `Filter` of a spell described by one or more subtypes or card types joined by
    "or", or None where Phase's `valid_card` is not exactly one member per word."""
    names = words.split(" or ")
    members: list[object] = [valid_card]
    if len(names) > 1:
        alternatives = (
            valid_card.get("filters") if isinstance(valid_card, dict) else None
        )
        if not isinstance(alternatives, list) or valid_card != {
            "type": "Or",
            "filters": alternatives,
        }:
            return None
        members = alternatives
    if len(members) != len(names):
        return None
    filters: list[str] = []
    for name, member in zip(names, members):
        if name[0].isupper():
            expected: object = {"Subtype": name}
        elif name in SPELL_TYPES:
            expected = name.capitalize()
        else:
            return None
        if not typed(member, [expected], []):
            return None
        spell = {
            "type": "Typed",
            "type_filters": [expected],
            "controller": None,
            "properties": [STACK],
        }
        filters.append(filter_of(Node(spell, "trigger valid_card"), build))
    if len(filters) == 1:
        return filters[0]
    return f"Filter::AnyOf(&[{', '.join(filters)}])"


def cast_who(who: str, valid_target: object) -> str | None:
    """The `Players` of the caster, if Phase's `valid_target` agrees with the words."""
    if who == "you cast":
        return "Players::You" if valid_target == {"type": "Controller"} else None
    if who == "an opponent casts":
        opponent = {
            "type": "Typed",
            "type_filters": [],
            "controller": "Opponent",
            "properties": [],
        }
        return "Players::EachOpponent" if valid_target == opponent else None
    return "each_player()" if valid_target in (None, {"type": "Player"}) else None


def plain_cast(node: Node, build: Build) -> str:
    """Read an unqualified spell or one described by a quality, type or list of types."""
    matched = CAST_PHRASE.match(build.description.split(", ")[0])
    if not matched:
        raise Unsupported(
            "trigger.description: unexpected wording", "description@SpellCast"
        )
    phrase = matched.group(3)
    spell = PLAIN_SPELL.match(phrase)
    listed = LISTED_SPELL.match(phrase)
    if not spell and not listed:
        for pattern, reason in GAPS:
            if pattern.search(phrase):
                raise gap(reason)
        raise gap("spell phrasing")
    valid_card = node.take("valid_card")
    filter_code = plain_spell(spell.group(1), valid_card) if spell else None
    if filter_code is None and listed:
        filter_code = listed_spell(listed.group(1), valid_card, build)
    whose = cast_who(matched.group(2), node.take("valid_target"))
    if filter_code is None or whose is None:
        raise Unsupported(
            "trigger: SpellCast disagrees with its words",
            node_kind("trigger", "SpellCast"),
        )
    return f"Trigger::casts({whose}, {filter_code})"


def spell_cast(node: Node, build: Build) -> list[Ability]:
    """`SpellCast`: "Whenever you cast a spell that targets [something]", or a plain
    "Whenever [whose] cast a [word] spell"."""
    if node.fields.get("constraint") is not None:
        # Imported here: `b13_trigopt` imports this module's spell readers.
        from .b13_trigopt import limited_cast

        return limited_cast(node, build)
    valid_card = node.fields.get("valid_card")
    targets_it = asks_what_it_targets(valid_card)
    if targets_it and node.fields.get("valid_target") != {"type": "Controller"}:
        raise gap("spell that targets")
    for key, expected in (
        ("origin", None),
        ("destination", None),
        ("trigger_zones", ["Battlefield"]),
        ("phase", None),
        ("optional", False),
        ("damage_kind", "Any"),
        ("secondary", False),
        ("valid_source", None),
        ("batched", False),
        ("constraint", None),
        ("condition", None),
    ):
        node.expect(key, expected)
    if targets_it:
        node.take("valid_target")
        node.take("valid_card")
        assert isinstance(valid_card, dict)
        spell = dict(valid_card)
        # The filter is of a spell: Phase's "Card" type names any spell.
        spell["properties"] = [*spell.get("properties", []), STACK]
        if not build.description.startswith("Whenever you cast "):
            raise Unsupported(
                "trigger.description: unexpected wording", "description@SpellCast"
            )
        trigger = f"Trigger::casts(Players::You, {filter_of(Node(spell, 'trigger valid_card'), build)})"
    else:
        trigger = plain_cast(node, build)
    builder = f"Ability::triggered(&{trigger})"
    if is_heroic(build):
        builder += ".heroic()"
    return [ability(node.take("execute"), build, builder)]


PROPERTIES.register("Targets", targets)
PROPERTIES.register("TargetsOnly", targets_only)
PROPERTIES.register("HasSingleTarget", has_single_target)
TRIGGERS.register("SpellCast", spell_cast)
