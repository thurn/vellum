"""A mana ability's instructions after its mana, read with `Ability::mana_then`, and the
limit on what its mana is spent on, read as a `ManaRestriction`.

Phase names a spending limit by a tag and a type word, so the limit is read only when the
Oracle sentence says those words and nothing more. A sentence that says more, such as a
limit Phase dropped, is rejected."""

from __future__ import annotations

import re
from dataclasses import dataclass

from ..build import Build
from ..node import (
    TYPES,
    Node,
    Unsupported,
    fixed,
    items,
    node_kind,
    tag,
)
from ..subtypes import subtype_variants

ADD_MANA: re.Pattern[str] = re.compile(
    r"Ability::(?:tap_for_mana\((?P<tap>.*)\)|mana\((?P<rest>.*)\))"
)
SPEND: re.Pattern[str] = re.compile(
    r"(Spend this mana only [^.]*|This mana can't be spent [^.]*)\."
)
# A call of a function, and not of a tuple variant such as `Filter::Types(..)`.
CALL: re.Pattern[str] = re.compile(r"(?<![\w])(?:[A-Za-z]+::)*[a-z_]+\(")
SPELL_TYPES: dict[str, str] = TYPES | {
    "Instant": "Types::INSTANT",
    "Sorcery": "Types::SORCERY",
}


def with_rider(mana: str, child: object, build: Build) -> str:
    """The mana ability `mana` with the instruction after it, `child`, such as "This land
    deals 1 damage to you."."""
    from ..compose import ability

    if child is None:
        return mana
    found = ADD_MANA.fullmatch(mana)
    if found is None:
        raise Unsupported(
            "ability.sub_ability: after mana that no `ManaSet` says",
            "ability.sub_ability@Mana:mana_of",
        )
    if found["tap"] is not None:
        cost, produces = "Cost::TAP", found["tap"]
    else:
        cost, produces = split_arguments(found["rest"])
    node = Node(child, "mana sub_ability")
    if node.fields.get("kind") != "Spell":
        raise Unsupported(
            "ability.sub_ability: not an instruction", "ability.sub_ability@Mana"
        )
    condition = node.fields.get("condition")
    if tag(condition) == "ConditionInstead":
        # "Add {C}. If you control .., add {C}{C} instead" replaces the mana, which a
        # sequence that adds it first cannot say.
        raise Unsupported(
            "ability.sub_ability: mana added instead",
            "ability.sub_ability@Mana:ConditionInstead",
        )
    targets = len(build.targets)
    if (
        tag(node.fields.get("effect")) == "DealDamage"
        and tag(Node(node.fields["effect"], "effect").fields.get("target"))
        == "Controller"
    ):
        after: tuple[str, ...] = (damage_to_you(node, build),)
    else:
        after = ability(child, build, parent=True).effects
    if len(build.targets) != targets or not after:
        raise Unsupported(
            "ability.sub_ability: a mana ability has no targets",
            "ability.sub_ability@Mana:targets",
        )
    body = ", ".join((f"add_mana(you(), {produces})", *after))
    return f"Ability::mana_then({cost}, &sequence(&[{body}]))"


def damage_to_you(node: Node, build: Build) -> str:
    """ "This land deals 1 damage to you." (CR 605.1a), which the damage reader has no
    target for."""
    node.expect("kind", "Spell", required=True)
    for key in ("cost", "sub_ability", "duration", "target_prompt", "condition"):
        node.expect(key, None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        node.expect(key, False)
    node.take("description")
    node.take("sub_link")
    effect = Node(node.take("effect"), "mana sub_ability.effect")
    node.finish()
    effect.expect("type", "DealDamage", required=True)
    effect.expect("target", {"type": "Controller"}, required=True)
    amount = fixed(effect.take("amount"), 1, 255)
    effect.finish()
    if f"deals {amount} damage to you" not in build.description:
        raise Unsupported(
            "ability.sub_ability: the Oracle text does not say this damage",
            "ability.sub_ability@Mana:wording",
        )
    return f"deal_damage_to(you(), {amount})"


def split_arguments(text: str) -> tuple[str, str]:
    """The two arguments of a call, split at its one comma outside every bracket."""
    depth = 0
    for index, char in enumerate(text):
        depth += (char in "([{") - (char in ")]}")
        if char == "," and depth == 0:
            return text[:index], text[index + 1 :].strip()
    raise Unsupported("mana: a call with one argument", "ability.sub_ability@Mana")


@dataclass(frozen=True)
class Limit:
    """The fields of a `ManaRestriction`."""

    cast: str
    also: str = "AlsoPays::Nothing"
    spent_from: str = "ZoneSet::ALL"


def unsupported(what: str) -> Unsupported:
    return Unsupported(
        f"effect.restrictions: unsupported {what}",
        node_kind("effect.restrictions", what),
    )


def words_of(spell_type: str) -> tuple[list[str], str]:
    """The `Filter`s of a type phrase such as "Instant or Sorcery" or "Elf Creature", and a
    pattern of the words the Oracle sentence says it with."""
    alternatives = [a for a in re.split(r", or |, | or | and ", spell_type) if a]
    if not alternatives:
        raise unsupported("SpellType")
    subtypes = subtype_variants()
    filters: list[str] = []
    patterns: list[str] = []
    for alternative in alternatives:
        words = [alternative] if alternative in subtypes else alternative.split(" ")
        parts: list[str] = []
        for word in words:
            if word in SPELL_TYPES:
                parts.append(f"Filter::Types({SPELL_TYPES[word]})")
            elif word == "Legendary":
                parts.append("Filter::Supertypes(Supertypes::LEGENDARY)")
            elif word == "Colorless":
                parts.append("Filter::Colorless")
            elif word in subtypes:
                parts.append(f"Filter::Subtype(Subtype::{subtypes[word]})")
            else:
                raise unsupported("SpellType")
        filters.append(
            parts[0] if len(parts) == 1 else f"Filter::All(&[{', '.join(parts)}])"
        )
        patterns.append(" ".join(f"(?i:{re.escape(w)})" for w in words))
    return filters, "|".join(patterns)


def type_filter(filters: list[str]) -> str:
    if filters == [
        "Filter::Types(Types::INSTANT)",
        "Filter::Types(Types::SORCERY)",
    ]:
        return "instant_or_sorcery()"
    return (
        filters[0] if len(filters) == 1 else f"Filter::AnyOf(&[{', '.join(filters)}])"
    )


def says(sentence: str, pattern: str) -> re.Match[str]:
    found = re.fullmatch(pattern, sentence)
    if found is None:
        raise Unsupported(
            "effect.restrictions: the Oracle sentence says something else",
            "effect.restrictions@wording",
        )
    return found


def spell_words(words: str) -> str:
    """ "cast a creature spell", "cast instant and sorcery spells"."""
    one = f"(?:{words})"
    return (
        rf"Spend this mana only to cast (?:an? )?{one}"
        rf"(?:(?:,| or| and|, or) (?:an? )?{one})* spells?"
    )


def spell_type(value: object, sentence: str) -> Limit:
    if not isinstance(value, str):
        raise unsupported("SpellType")
    filters, words = words_of(value)
    says(sentence, spell_words(words))
    return Limit(type_filter(filters))


def spell_or_ability(value: object, sentence: str) -> Limit:
    node = Node(value, "effect.restrictions.SpellTypeOrAbilityActivation")
    word = node.take("spell_type")
    ability = node.take("ability")
    node.finish()
    if not isinstance(word, str):
        raise unsupported("SpellTypeOrAbilityActivation")
    filters, words = words_of(word)
    cast = type_filter(filters)
    if ability == "OfSpellType":
        # "abilities of Elementals" are permanents' (CR 109.2), and "of Elemental sources"
        # are those of cards in any zone too.
        found = says(
            sentence,
            spell_words(words)
            + r" (?:or|and) (?:to )?activate (?:an )?abilit(?:y|ies) of "
            rf"(?:an? )?(?:(?:{words})s?(?:, or |, | or )?)+(?P<sources> sources?)?",
        )
        maker = "AbilitiesOfSources" if found["sources"] else "AbilitiesOf"
        return Limit(cast, f"AlsoPays::{maker}(&{cast})")
    if ability == "Any":
        says(sentence, spell_words(words) + r" or (?:to )?activate an ability")
        return Limit(cast, "AlsoPays::AbilitiesOfSources(&Filter::Any)")
    raise unsupported("SpellTypeOrAbilityActivation.ability")


def limit_of(value: object, sentence: str) -> Limit:
    if value == "SpellOnly":
        says(sentence, r"Spend this mana only to cast spells")
        return Limit("Filter::Any")
    if value == "ActivateOnly":
        says(sentence, r"Spend this mana only to activate abilities")
        return Limit("Filter::AnyOf(&[])", "AlsoPays::AbilitiesOfSources(&Filter::Any)")
    if value == "ChosenCreatureType":
        says(
            sentence,
            r"Spend this mana only to cast a creature spell of the chosen type",
        )
        return Limit(
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Chosen(ChosenKind::CreatureType)])"
        )
    if isinstance(value, dict) and len(value) == 1:
        ((kind, data),) = value.items()
        if kind == "SpellType":
            return spell_type(data, sentence)
        if kind == "SpellTypeOrAbilityActivation":
            return spell_or_ability(data, sentence)
        if kind == "Any":
            return any_of(items(data), sentence)
        if kind == "SpellWithColorCount" and data == {"comparator": "GE", "count": 2}:
            says(
                sentence,
                r"Spend this mana only to cast (?:a )?multicolored spells?",
            )
            return Limit("Filter::Multicolored")
        if kind == "SpellFromZone" and data == {
            "polarity": "From",
            "zone": "Graveyard",
        }:
            says(
                sentence,
                r"Spend this mana only to cast (?:a )?spells? from your graveyard",
            )
            return Limit("Filter::Any", spent_from="ZoneSet::of(Zone::Graveyard)")
        raise unsupported(str(kind))
    raise unsupported(str(value))


def any_of(members: list[object], sentence: str) -> Limit:
    """A limit Phase lists as alternatives: spell types, with the abilities of the same
    type or any ability."""
    words_said: list[str] = []
    abilities: list[object] = []
    any_ability = False
    for member in members:
        if member == "ActivateOnly":
            any_ability = True
        elif isinstance(member, dict) and set(member) == {"SpellType"}:
            words_said.append(str(member["SpellType"]))
        elif isinstance(member, dict) and set(member) == {
            "SpellTypeOrAbilityActivation"
        }:
            abilities.append(member["SpellTypeOrAbilityActivation"])
        else:
            raise unsupported("Any")
    if len(abilities) == 1 and not any_ability:
        only = Node(abilities[0], "effect.restrictions.Any")
        if words_said != [only.fields.get("spell_type")]:
            raise unsupported("Any")
        return spell_or_ability(abilities[0], sentence)
    if abilities or not words_said:
        raise unsupported("Any")
    filters: list[str] = []
    patterns: list[str] = []
    for word in words_said:
        found, pattern = words_of(word)
        filters += found
        patterns.append(pattern)
    if any_ability:
        if len(patterns) != 1:
            raise unsupported("Any")
        says(
            sentence,
            r"Spend this mana only to activate an ability or cast (?:an? )?"
            rf"(?:{patterns[0]}) spells?",
        )
        return Limit(type_filter(filters), "AlsoPays::AbilitiesOfSources(&Filter::Any)")
    says(
        sentence,
        "Spend this mana only to cast "
        + " or ".join(rf"(?:an? )?(?:{p}) spells?" for p in patterns),
    )
    return Limit(type_filter(filters))


def with_spending_limit(mana: str, body: Node, build: Build) -> str:
    """The mana ability `mana` with its effect's `restrictions`, such as "Spend this mana
    only to cast an artifact spell."."""
    if "restrictions" not in body.fields:
        return mana
    restrictions = items(body.take("restrictions"))
    if not restrictions:
        raise Unsupported("effect.restrictions: an empty list", "effect.restrictions")
    if len(restrictions) != 1:
        raise unsupported("several")
    sentences = SPEND.findall(build.description)
    if len(sentences) != 1:
        raise Unsupported(
            "effect.restrictions: no one Oracle sentence says the limit",
            "effect.restrictions@wording",
        )
    limit = limit_of(restrictions[0], sentences[0])
    literal = (
        f"ManaRestriction {{ cast: {limit.cast}, from: {limit.spent_from}, "
        f"also: {limit.also}, rider: None }}"
    )
    # A literal of constants and variants can be borrowed for 'static where it stands, as a
    # granted ability needs. A call, such as `ZoneSet::of`, needs a `static`.
    if CALL.search(literal) is None:
        return f"{mana}.spent_only(&{literal})"
    name = f"SPENT_ONLY_{len(build.statics)}"
    build.statics.append(f"static {name}: ManaRestriction = {literal};")
    return f"{mana}.spent_only(&{name})"
