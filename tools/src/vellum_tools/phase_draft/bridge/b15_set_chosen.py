"""A color, creature type or basic land type chosen as an ability resolves, which a
permanent then becomes.

Phase writes the choice as a `Choose` link and the change as a modification that reads the
last choice (`AddChosenColor`, `AddChosenSubtype`, `SetChosenBasicLandType`). Oracle text
says it in two ways, and Vellum's `Modification::Chosen` in a resolving effect says both:

- "becomes the color of your choice": the modification asks as its effect begins (CR 608.2d),
  so the `Choose` link adds no instruction.
- "Choose a basic land type. Each land you control becomes that type": `choose_value`, whose
  answer the modification reads.

"The color or colors of your choice" has no vocabulary, and neither has a color that a spell
on the stack becomes for a while. Both are refused.
"""

from __future__ import annotations

import json
import re

from ..build import Build
from ..node import Node, Unsupported, tag
from ..registry import EFFECTS, FOLDS, MODIFICATION_FOLDS, MODIFICATIONS, Reader
from . import b9_set_creature_types, b13_persist, b14_entry

# The choice's `ChosenKind` name by Phase's `choice_type`, with what Oracle text calls it
# where the change itself asks, and where the change reads a choice made before it.
KINDS: dict[str, tuple[str, str]] = {
    "Color": ("color", "color"),
    "CreatureType": ("creature type", "type"),
    "BasicLandType": ("basic land type", "type"),
}
# The modifications that read the choice, and the kinds each can stand for. Phase writes the
# `kind` of `AddChosenSubtype` as a basic land type on some creature types, so the choice's
# own `choice_type` says which it is.
READS: dict[str, tuple[str, ...]] = {
    "AddChosenColor": ("Color",),
    "AddChosenSubtype": ("CreatureType", "BasicLandType"),
    "SetChosenBasicLandType": ("BasicLandType",),
}
BECOMES: re.Pattern[str] = re.compile(
    r"\bbecomes? (?:the (?P<asked>[a-z ]+?) of your choice"
    r"|(?:that|the chosen) (?P<read>color|type))"
    r"(?P<added> in addition to (?:its|their) other (?:types|colors))?"
    r"(?= until end of turn|\.|$)",
    re.IGNORECASE,
)
# The key of `vars(build)` that holds the kind chosen while the links after it are read.
CHOSE = "chosen_on_resolution"
ON_THE_STACK = ('"StackSpell"', '"StackAbility"', '"Stack"')


def refused(kind: str, why: str) -> Unsupported:
    """`kind` is the modification's node kind, with the part of it that is unsupported."""
    return Unsupported(f"chosen on resolution: {why}", kind)


def reader_of_choice(value: object) -> str | None:
    """The one modification in the links `value` that reads the choice, or None when none
    does, several do, or something else reads it too."""
    text = json.dumps(value)
    found = [name for name in READS for _ in range(text.count(f'"{name}"'))]
    return found[0] if len(found) == 1 and text.count("Chosen") == 1 else None


def says(build: Build, kind: str) -> re.Match[str] | None:
    """How the ability's text says that something becomes the chosen value of `kind`: in one
    place, and by that kind's name."""
    said = list(BECOMES.finditer(build.description))
    if len(said) != 1:
        return None
    asked, read = KINDS[kind]
    match = said[0]
    words = match["asked"] or match["read"]
    return match if words.lower() == (asked if match["asked"] else read) else None


def chosen_change(chain: list[Node], build: Build) -> str | None:
    """A choice and the change that reads it, at the head of an ability."""
    head = chain[0].fields.get("effect")
    if not isinstance(head, dict) or tag(head) != "Choose":
        return None
    kind = head.get("choice_type")
    link = chain[1].fields
    if (
        not isinstance(kind, str)
        or kind not in KINDS
        or set(head) - {"type", "choice_type", "persist"}
        or tag(link.get("effect")) != "GenericEffect"
        or link.get("condition") is not None
        or link.get("optional")
    ):
        return None
    modification = reader_of_choice(link)
    match = says(build, kind)
    if modification is None or match is None or kind not in READS[modification]:
        return None
    # Imported here: `compose` imports the registries that this module fills.
    from ..compose import ability

    vars(build)[CHOSE] = kind
    try:
        effects = ability(dict(link), build, parent=True).effects
    finally:
        vars(build).pop(CHOSE, None)
    parts: list[str] = (
        [] if match["asked"] else [f"choose_value(you(), ChosenKind::{kind})"]
    )
    parts.extend(effects)
    return parts[0] if len(parts) == 1 else f"sequence(&[{', '.join(parts)}])"


def choose(code: Node, build: Build) -> str:
    """The same after other instructions: "draw a card, then choose a color. [This] becomes
    the chosen color"."""
    kind = code.fields.get("choice_type")
    if isinstance(kind, str) and kind in KINDS:
        modification = reader_of_choice(build.chain_after)
        match = says(build, kind)
        if modification and match and match["read"] and kind in READS[modification]:
            code.take("choice_type")
            code.take("persist")
            vars(build)[CHOSE] = kind
            return f"choose_value(you(), ChosenKind::{kind})"
    return PREVIOUS(code, build)


def becomes_chosen(name: str, previous: Reader) -> Reader:
    """The reader of the modification `name`: the value this resolution chose, or `previous`
    for the value a permanent chose as it entered."""

    def read(node: Node, build: Build) -> str:
        kind = vars(build).get(CHOSE)
        if kind is None:
            return previous(node, build)
        match = says(build, kind)
        if match is None or kind not in READS[name]:
            raise refused(f"modification:{name}", "another wording")
        added = match["added"] is not None
        if name == "AddChosenColor":
            node.expect("mode", "Add" if added else "Set")
        elif name == "AddChosenSubtype":
            node.take("kind")
            # A basic land type that replaces the others is `SetChosenBasicLandType`.
            if kind == "BasicLandType" and not added:
                raise refused(f"modification:{name}@set", "an addition the text sets")
        elif added:
            raise refused(f"modification:{name}@added", "a type the text adds")
        return chosen(kind, added)

    return read


def chosen(kind: str, added: bool) -> str:
    replaces = "false" if added else "true"
    return f"Modification::Chosen {{ kind: ChosenKind::{kind}, set: {replaces} }}"


def replaces_creature_types(parts: list[str], description: str) -> list[str]:
    """Phase removes every creature type before the chosen one that replaces them
    (CR 205.1a), which `set: true` says alone."""
    removal = b9_set_creature_types.REMOVAL
    if chosen("CreatureType", False) in parts:
        if parts != [removal, chosen("CreatureType", False)]:
            raise refused("modification:AddChosenSubtype@set", "other parts")
        return parts[1:]
    if removal in parts and chosen("CreatureType", True) in parts:
        raise refused("modification:AddChosenSubtype@added", "a removal")
    return parts


def generic_effect(code: Node, build: Build) -> str:
    """Refuses a spell on the stack, whose own color no effect that ends changes."""
    if CHOSE in vars(build):
        text = json.dumps(code.fields)
        if any(word in text for word in ON_THE_STACK):
            raise refused("modification:AddChosenColor@spell", "a spell's color")
    return GENERIC(code, build)


assert (
    b13_persist is not None and b14_entry is not None
)  # they registered these readers
PREVIOUS: Reader = EFFECTS.readers["Choose"]
GENERIC: Reader = EFFECTS.readers["GenericEffect"]
EFFECTS.readers["Choose"] = choose
EFFECTS.readers["GenericEffect"] = generic_effect
for _name in READS:
    MODIFICATIONS.readers[_name] = becomes_chosen(_name, MODIFICATIONS.reader(_name))
FOLDS.readers.insert(0, chosen_change)
MODIFICATION_FOLDS.readers.insert(0, replaces_creature_types)
