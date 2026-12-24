"""Copies of permanents and spells (CR 707): Phase's `CopySpell`, the "except" clauses of
`CopyTokenOf`, and `BecomeCopy`.

- `CopySpell` of a targeted instant, sorcery or other spell, of a targeted ability you
  control, or of the spell a cast trigger is about.
- A token copy whose "except" clause `CopyChange` can say.
- `BecomeCopy` when the text says which permanent becomes the copy and the copied one is
  still on the battlefield. `b3_durations_copy` reads the shapes this module does not.

`CopyChange` cannot add a card type ("it's an artifact in addition to its other types"),
and "except it has this ability" needs the ability to grant itself; both are rejected.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import DURATIONS, EFFECTS, Reader, duration_key
from ..targets import filter_of, target

# These register the readers this module wraps, and sort after it.
from . import b3_defender_waiver, b3_durations_copy, b5_arrival  # noqa: F401
from .b13_replexec import COPY, copy_changes
from .b7_conditions_state import single_word_subtypes

COLORS = ("White", "Blue", "Black", "Red", "Green")
SPELL_TYPES = ("Instant", "Sorcery")
# The text that says which permanent becomes the copy when Phase names none: the one with
# the ability, by its kind, by "it", or by the card's name.
ITSELF = (
    r"(?:\bthis (?:artifact|creature|enchantment|land|permanent)|~|\bhave (?P<it>it)|"
    r"(?:{names})) becomes? a copy of\b"
)
ENTERING: re.Pattern[str] = re.compile(r"^(?:[^—]*— )?Whenever [^,]+ enters,", re.I)
DURATION_WORDS: dict[str, str] = {
    "Duration::EndOfTurn": "until end of turn",
    "Duration::UntilYourNextTurn": "until your next turn",
}


def refuse(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", f"effect:{kind}@{why}")


def changes_of(value: object) -> list[str]:
    """The `CopyChange`s of Phase's `additional_modifications`, in its order."""
    values = items(value if value is not None else [])
    by_type: dict[str, list[Json]] = {}
    for entry in values:
        if isinstance(entry, dict):
            by_type.setdefault(str(tag(entry)), []).append(cast(Json, entry))
    changes: list[str] = []
    plain: list[object] = []
    for entry in values:
        kind = tag(entry)
        node = Node(entry, COPY)
        if kind == "SetPower":
            toughness = by_type.get("SetToughness", [])
            power = cast(Json, entry).get("value")
            other = toughness[0].get("value") if len(toughness) == 1 else None
            if not isinstance(power, int) or not isinstance(other, int):
                raise Unsupported(f"{COPY}: SetPower alone", f"{COPY}:SetPower")
            changes.append(f"CopyChange::PowerToughness({power}, {other})")
        elif kind == "SetToughness" and "SetPower" in by_type:
            continue
        elif kind == "SetColor":
            node.take("type")
            colors = items(node.take("colors"))
            node.finish()
            if not colors or any(color not in COLORS for color in colors):
                raise Unsupported(f"{COPY}: colors", f"{COPY}:SetColor")
            words = [f"Colors::{str(color).upper()}" for color in colors]
            union = words[0] + "".join(f".union({word})" for word in words[1:])
            changes.append(f"CopyChange::Colors(vellum_card::ColorWords::new({union}))")
        elif kind == "SetName":
            node.take("type")
            name = node.take("name")
            node.finish()
            if not isinstance(name, str) or '"' in name or "\\" in name:
                raise Unsupported(f"{COPY}: name", f"{COPY}:SetName")
            changes.append(f'CopyChange::Name("{name}")')
        elif kind == "RemoveAllSubtypes":
            # "It's a 1/1 green Frog": the Frog is its only creature type (CR 205.1a).
            added = by_type.get("AddSubtype", [])
            node.expect("type", "RemoveAllSubtypes")
            node.expect("set", "Creature", required=True)
            node.finish()
            name = added[0].get("subtype") if len(added) == 1 else None
            variant = (
                single_word_subtypes().get(name.casefold())
                if isinstance(name, str)
                else None
            )
            if variant is None:
                raise Unsupported(f"{COPY}: subtypes", f"{COPY}:RemoveAllSubtypes")
            changes.append(f"CopyChange::CreatureType(Subtype::{variant})")
        elif kind == "AddSubtype" and "RemoveAllSubtypes" in by_type:
            continue
        else:
            plain.append(entry)
            changes.extend(copy_changes([entry]))
    if len([entry for entry in plain if tag(entry) == "AddKeyword"]) > 1:
        raise Unsupported(f"{COPY}: several keywords", f"{COPY}:AddKeyword")
    return changes


def exception(value: object, build: Build) -> str | None:
    """The `ExceptIx` of the face's exception that says `value`, or None for none."""
    changes = changes_of(value)
    if not changes:
        return None
    if any("ColorWords::" in change for change in changes):
        build.uses.add("use vellum_card::ColorWords;")
    build.excepts.append(f"CopyException(&[{', '.join(changes)}])")
    return f"ExceptIx::new({len(build.excepts) - 1})"


def spell_member(value: object) -> Json | None:
    """The `Typed` filter of a spell target, which Phase spells `And[StackSpell, Typed]`,
    or `Typed` with the stack as its zone."""
    if not isinstance(value, dict):
        return None
    node = cast(Json, value)
    if tag(node) == "And":
        parts = items(node.get("filters", []))
        if len(parts) != 2 or parts[0] != {"type": "StackSpell"}:
            return None
        return cast(Json, parts[1]) if tag(parts[1]) == "Typed" else None
    properties = items(node.get("properties", []))
    on_stack: Json = {"type": "InZone", "zone": "Stack"}
    if tag(node) != "Typed" or on_stack not in properties:
        return None
    return {**node, "properties": [held for held in properties if held != on_stack]}


def typed(value: Json, build: Build) -> str:
    node = Node(value, "target")
    node.take("type")
    result = filter_of(node, build)
    node.finish()
    return result


def spell_filter(value: object, build: Build) -> str | None:
    """The filter of "target [instant or sorcery] spell [you control] ..."."""
    single = spell_member(value)
    if single is not None:
        return typed(single, build)
    if not isinstance(value, dict) or tag(value) != "Or":
        return None
    members = [
        spell_member(part) for part in items(cast(Json, value).get("filters", []))
    ]
    if len(members) != 2 or members[0] is None or members[1] is None:
        return None
    first, second = cast(Json, members[0]), cast(Json, members[1])
    types = (first.get("type_filters"), second.get("type_filters"))
    if types != ([SPELL_TYPES[0]], [SPELL_TYPES[1]]):
        return None
    rest = {key: held for key, held in first.items() if key != "type_filters"}
    if rest != {key: held for key, held in second.items() if key != "type_filters"}:
        return None
    others = typed({**first, "type_filters": []}, build)
    if others == "Filter::Any":
        return "instant_or_sorcery()"
    inner = others.removeprefix("Filter::All(&[").removesuffix("])")
    inner = inner if others.startswith("Filter::All(") else others
    return f"Filter::All(&[instant_or_sorcery(), {inner}])"


# Phase's `kind` of a targeted ability: the `TargetKind` and the words that name it.
ABILITIES: dict[object, tuple[str, str]] = {
    None: ("Ability", "activated or triggered ability"),
    "Triggered": ("TriggeredAbility", "triggered ability"),
}


def ability_spec(value: Json, build: Build) -> str:
    """ "Target [activated or] triggered ability you control"."""
    held = value.get("kind")
    kind, words = ABILITIES.get(held, ("", ""))
    expected: Json = {"type": "StackAbility", "controller": "You"}
    if held is not None:
        expected["kind"] = held
    said = f"copy target {words} you control"
    if not kind or value != expected or said not in build.description.lower():
        raise refuse("CopySpell", "StackAbility")
    return f"TargetSpec::one(TargetKind::{kind}, Filter::Whose(&Players::You))"


def copied_spell(value: object, build: Build) -> str:
    """The `Objects` of what a `CopySpell` copies."""
    if value == {"type": "TriggeringSource"}:
        if build.trigger_mode != "SpellCast":
            raise refuse("CopySpell", "TriggeringSource")
        return "Objects::TriggeredOn"
    if tag(value) == "StackAbility":
        spec = ability_spec(cast(Json, value), build)
    else:
        held = spell_filter(value, build)
        if held is None:
            raise refuse("CopySpell", "target")
        spec = f"TargetSpec::one(TargetKind::Spell, {held})"
    index = build.add_target(spec)
    return "target()" if index == 0 else f"nth_target({index})"


def copy_spell(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.up_to or scope.all_players:
        raise refuse("CopySpell", "scope")
    spells = copied_spell(code.take("target"), build)
    retarget = code.take("retarget")
    code.expect("starting_loyalty_from_casualty_sacrifice", False)
    choose = "new targets" in build.description
    if retarget != {"type": "MayChooseNewTargets" if choose else "KeepOriginalTargets"}:
        raise refuse("CopySpell", "retarget")
    except_ix = exception(code.take("additional_modifications"), build)
    if (except_ix is None) == ("except" in build.description.lower()):
        raise refuse("CopySpell", "except")
    keeping = "" if choose else "_keeping_targets"
    if except_ix is None:
        return f"copy_spell{keeping}({spells})"
    return f"copy_spell_except{keeping}({spells}, {except_ix})"


token_before: Reader = EFFECTS.reader("CopyTokenOf")


def copy_token(code: Node, build: Build) -> str:
    modifications = code.take("additional_modifications")
    made = token_before(code, build)
    except_ix = exception(modifications, build)
    if except_ix is None:
        return made
    if made.startswith("create_copy(you(), "):
        inner = made.removeprefix("create_copy(").removesuffix(")")
        return f"create_copy_except({inner}, {except_ix})"
    if ", None, " not in made:
        raise refuse("CopyTokenOf", "except")
    return made.replace(", None, ", f", Some({except_ix}), ", 1)


def copied_permanent(value: object, build: Build) -> str | None:
    """Whether what is copied is named by a shape this module reads, as `Objects`. A
    "that creature" is read only while the creature is on the battlefield: an engine copy
    of a permanent that has left does nothing."""
    if value == {"type": "ParentTarget"}:
        if len(build.targets) == 1 and not build.moved:
            return "target()"
        if not build.targets and ENTERING.match(build.description):
            return "Objects::TriggeredOn"
        return None
    return "" if tag(value) in ("Typed", "Or") else None


def without_another(value: object) -> object:
    """`value` without the `Another` property of its `Typed` filters."""
    if isinstance(value, list):
        return [without_another(item) for item in cast(list[object], value)]
    if not isinstance(value, dict):
        return value
    return {
        key: (
            [p for p in items(held) if p != {"type": "Another"}]
            if key == "properties"
            else without_another(held)
        )
        for key, held in cast(Json, value).items()
    }


def added_target(value: object, build: Build) -> str:
    # "Another target", after the permanent that becomes the copy, is a second object
    # than that target (CR 115.3).
    second = bool(build.targets) and "another target" in build.description.lower()
    found = target(without_another(value) if second else value, build)
    if not found.spec or found.objects != "target()":
        raise refuse("BecomeCopy", "target")
    spec = f"{found.spec}.distinct()" if second else found.spec
    counts = build.scope.up_to
    if counts is not None:
        head = "TargetSpec::one("
        if (counts.least, counts.most) != (0, 1) or not spec.startswith(head):
            raise refuse("BecomeCopy", "count")
        spec = "TargetSpec::up_to_one(" + spec.removeprefix(head)
    index = build.add_target(spec)
    return "target()" if index == 0 else f"nth_target({index})"


def said_of_itself(build: Build) -> re.Match[str] | None:
    face = build.card_name.split(" // ")[0]
    names = "|".join(re.escape(name) for name in (face, face.split(",")[0]) if name)
    return re.search(ITSELF.format(names=names or "~"), build.description, re.I)


become_before: Reader = EFFECTS.reader("BecomeCopy")


def become_copy(code: Node, build: Build) -> str:
    """ "[Objects] become a copy of [object] [duration][, except ...]"."""
    fields = code.fields
    text = build.description
    recipient = fields.get("recipient")
    held = fields.get("duration")
    until = "Duration::Indefinite"
    if held != "Permanent":
        key = duration_key(held)
        if key not in DURATIONS:
            return become_before(code, build)
        until = DURATIONS.reader(key)(held, build)
    said = [word for word in DURATION_WORDS.values() if word in text.lower()]
    wanted = [DURATION_WORDS[until]] if until in DURATION_WORDS else []
    itself = said_of_itself(build)
    if recipient is None:
        if itself is None or (
            itself["it"] and build.trigger_card != {"type": "SelfRef"}
        ):
            return become_before(code, build)
    elif tag(recipient) not in ("Target", "Untargeted") or set(
        cast(Json, recipient)
    ) != {"type", "filter"}:
        return become_before(code, build)
    of = fields.get("target")
    known = copied_permanent(of, build)
    if said != wanted or (
        until != "Duration::Indefinite" and until not in DURATION_WORDS
    ):
        return become_before(code, build)
    # Phase drops some "except" clauses altogether.
    excepted = bool(fields.get("additional_modifications"))
    if known is None or excepted != ("except" in text.lower()):
        return become_before(code, build)
    if build.scope.duration not in (None, held):
        raise refuse("BecomeCopy", "scope")

    code.take("duration")
    code.take("recipient")
    code.take("target")
    if recipient is None:
        objects = "this()"
    elif tag(recipient) == "Target":
        objects = added_target(cast(Json, recipient)["filter"], build)
    else:
        subject = cast(Json, cast(Json, recipient)["filter"])
        if tag(subject) != "Typed" or '"DistinctFrom"' in str(subject):
            raise refuse("BecomeCopy", "recipient")
        if re.search(r"\bother\b", text, re.I):
            raise refuse("BecomeCopy", "other")
        objects = f"permanents({typed(subject, build)})"
    copied = known or added_target(of, build)
    except_ix = exception(code.take("additional_modifications"), build)
    if except_ix is None:
        return f"become_copy({objects}, {copied}, {until})"
    if until == "Duration::Indefinite":
        return f"become_copy_except({objects}, {copied}, {except_ix})"
    return (
        f"Effect::BecomeCopy {{ objects: {objects}, of: {copied}, "
        f"except: Some({except_ix}), duration: {until} }}"
    )


generic_before: Reader = EFFECTS.reader("GenericEffect")


def generic_on_created(code: Node, build: Build) -> str:
    """ "That token gains haste": Phase's static ability affects `LastCreated`, which the
    generic reader takes as the effect's target, spelled `ParentTarget`."""
    created = {"type": "LastCreated"}
    statics = items(code.fields.get("static_abilities", []))
    if code.fields.get("target") == created and all(
        isinstance(entry, dict) and cast(Json, entry).get("affected") == created
        for entry in statics
    ):
        code.fields["static_abilities"] = [
            {**cast(Json, entry), "affected": {"type": "ParentTarget"}}
            for entry in statics
        ]
    return generic_before(code, build)


bounce_before: Reader = EFFECTS.reader("Bounce")


def bounce(code: Node, build: Build) -> str:
    """ "Copy target spell, then return it to its owner's hand": "it" is the spell that
    was copied, still the ability's one target."""
    if (
        build.links
        and build.links[-1][0] == "CopySpell"
        and len(build.targets) == 1
        and code.fields.get("target") == {"type": "ParentTarget"}
        and "then return it to its owner's hand" in build.description
    ):
        code.take("target")
        code.expect("destination", None)
        return "return_to_hand(target())"
    return bounce_before(code, build)


EFFECTS.register("CopySpell", copy_spell)
EFFECTS.readers["Bounce"] = bounce
EFFECTS.readers["GenericEffect"] = generic_on_created
EFFECTS.readers["CopyTokenOf"] = copy_token
EFFECTS.readers["BecomeCopy"] = become_copy
