"""The changes of a copy's "except" clause that add to what is copied (CR 707.9).

- "It's an artifact in addition to its other types": `AddCardTypes`.
- "Its name is ..." and "it's 7/5": `Name` and `PowerToughness`.
- "It has this ability": `Has`, with the ability itself in the face's grants. The ability is
  not yet written while its exception is read, so the exception names `SELF` until
  `granted_self`, which runs once the face's abilities are all drafted.
- "It has "..."": `Has`, with the quoted ability in the face's grants.
- "They have vigilance and menace", which Phase lists as a token copy's `extra_keywords`:
  `AddKeywords`.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, node_kind, number, tag
from ..registry import COPY_CHANGES, EFFECTS, FACE_FINISHERS, Reader
from ..statics import grant_ability, grant_trigger

# `b13_copies` registers the `CopyTokenOf` reader this module wraps.
from . import b13_copies as _copies  # noqa: F401
from .b5_arrival import SIMPLE_KEYWORDS

COPY = "replacement.execute.effect.additional_modifications"
CARD_TYPES = ("Artifact", "Creature", "Enchantment", "Land", "Planeswalker")
SELF = "$SELF"
HAS_SELF = f"CopyChange::Has(GrantIx::new({SELF}))"
GRANT: re.Pattern[str] = re.compile(r"Modification::grant\((\d+)\)")


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{COPY}: {why}", node_kind(COPY, kind))


def of_type(clause: list[object], kind: str) -> list[Json]:
    return [cast(Json, entry) for entry in clause if tag(entry) == kind]


def set_power(node: Node, build: Build, clause: list[object]) -> str:
    power = number(node.take("value"), 0, 127)
    others = of_type(clause, "SetToughness")
    toughness = others[0].get("value") if len(others) == 1 else None
    if type(toughness) is not int:
        raise reject("SetPower", "SetPower alone")
    return f"CopyChange::PowerToughness({power}, {toughness})"


def set_toughness(node: Node, build: Build, clause: list[object]) -> None:
    number(node.take("value"), 0, 127)
    if len(of_type(clause, "SetPower")) != 1:
        raise reject("SetToughness", "SetToughness alone")


def set_name(node: Node, build: Build, clause: list[object]) -> str:
    name = node.take("name")
    if not isinstance(name, str) or '"' in name or "\\" in name:
        raise reject("SetName", "name")
    return f'CopyChange::Name("{name}")'


def add_type(node: Node, build: Build, clause: list[object]) -> str | None:
    """Every card type the clause adds, as one change where the first stands."""
    here = node.take("core_type")
    added = [entry.get("core_type") for entry in of_type(clause, "AddType")]
    if here not in CARD_TYPES or any(kind not in CARD_TYPES for kind in added):
        raise reject("AddType", f"card type {here!r}")
    if here != added[0]:
        return None
    first, *rest = [f"Types::{str(kind).upper()}" for kind in added]
    union = first + "".join(f".union({kind})" for kind in rest)
    return f"CopyChange::AddCardTypes({union})"


def has_itself(node: Node, build: Build, field: str, kind: str) -> str:
    number(node.take(field), 0, 255)
    if "this ability" not in build.description.lower():
        raise reject(kind, "the text does not say 'this ability'")
    return HAS_SELF


def retain_trigger(node: Node, build: Build, clause: list[object]) -> str:
    return has_itself(
        node, build, "source_trigger_index", "RetainPrintedTriggerFromSource"
    )


def retain_ability(node: Node, build: Build, clause: list[object]) -> str:
    return has_itself(
        node, build, "source_ability_index", "RetainPrintedAbilityFromSource"
    )


def has_granted(modification: str) -> str:
    found = GRANT.fullmatch(modification)
    assert found is not None
    return f"CopyChange::Has(GrantIx::new({found[1]}))"


def quoted_ability(node: Node, build: Build, clause: list[object]) -> str:
    if '"' not in build.description:
        raise reject("GrantAbility", "the text quotes no ability")
    return has_granted(grant_ability(node, build))


def quoted_trigger(node: Node, build: Build, clause: list[object]) -> str:
    if '"' not in build.description:
        raise reject("GrantTrigger", "the text quotes no ability")
    return has_granted(grant_trigger(node, build))


# The type of the modification this module makes of Phase's `extra_keywords`.
EXTRA = "ExtraKeywords"


def extra_keywords(node: Node, build: Build, clause: list[object]) -> str:
    """The keywords of "except ... and they have [keywords]" (CR 707.9a)."""
    words: list[str] = []
    for word in items(node.take("keywords")):
        spelled = re.sub(r"(?<!^)(?=[A-Z])", " ", str(word)).lower()
        if not isinstance(word, str) or spelled not in SIMPLE_KEYWORDS:
            raise reject(EXTRA, f"keyword {word!r}")
        said = rf"\bexcept\b[^.]*\b(?:have|has)\b[^.]*\b{spelled}\b"
        if not re.search(said, build.description, re.I):
            raise reject(EXTRA, f"the exception does not say {spelled!r}")
        words.append(f"Keywords::{SIMPLE_KEYWORDS[spelled]}")
    if not words:
        raise reject(EXTRA, "no keywords")
    union = words[0] + "".join(f".union({word})" for word in words[1:])
    return f"CopyChange::AddKeywords({union})"


token_before: Reader = EFFECTS.reader("CopyTokenOf")


def copy_token(code: Node, build: Build) -> str:
    if "extra_keywords" in code.fields:
        modifications = items(code.fields.get("additional_modifications", []))
        if any(tag(entry) == "AddKeyword" for entry in modifications):
            raise reject("AddKeyword", "keywords listed in two places")
        keywords = code.take("extra_keywords")
        code.fields["additional_modifications"] = [
            *modifications,
            {"type": EXTRA, "keywords": keywords},
        ]
    return token_before(code, build)


def granted_self(face: Json, abilities: list[Ability], build: Build) -> list[Ability]:
    """Lists in the face's grants each ability whose own exception gives it to the copy."""
    for index, exception in enumerate(build.excepts):
        if HAS_SELF not in exception:
            continue
        named = re.compile(rf"ExceptIx::new\({index}\)")
        holders = [
            text
            for at, ability in enumerate(abilities)
            if named.search(text := ability.expression(at))
        ]
        if len(holders) != 1:
            raise reject("RetainPrintedAbilityFromSource", "no one ability has it")
        build.excepts[index] = exception.replace(SELF, str(len(build.grants)))
        build.grants.append(holders[0])
    return abilities


for key, reader in (
    ("SetPower", set_power),
    ("SetToughness", set_toughness),
    ("SetName", set_name),
    ("AddType", add_type),
    ("RetainPrintedTriggerFromSource", retain_trigger),
    ("RetainPrintedAbilityFromSource", retain_ability),
    ("GrantAbility", quoted_ability),
    ("GrantTrigger", quoted_trigger),
    (EXTRA, extra_keywords),
):
    COPY_CHANGES.register(key, reader)
EFFECTS.readers["CopyTokenOf"] = copy_token
FACE_FINISHERS.add(granted_self)
