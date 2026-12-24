"""Creature types that replace the old ones: Phase writes "becomes a Bird" as
`RemoveAllSubtypes` of the creature types followed by the new subtypes, where Vellum
says `SetSubtype`, which replaces the subtypes of the same kind (CR 205.1a). Also the
duration Phase writes on an "enters" ability that does this, `WhileHostOnBattlefield`.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported
from ..registry import DURATIONS, MODIFICATION_FOLDS, MODIFICATIONS
from ..statics import ADDITION
from .b3_durations import REMAINS

# Stands where the removal stood until the fold replaces it and the types after it.
REMOVAL = "Modification::<remove creature types>"
SET: re.Pattern[str] = re.compile(r"Modification::SetSubtype\((Subtype::\w+)\)")


def remove_all_subtypes(node: Node, build: Build) -> str:
    kind = node.take("set")
    if kind != "Creature":
        raise Unsupported(
            f"RemoveAllSubtypes: unsupported set {kind!r}", "RemoveAllSubtypes.set"
        )
    return REMOVAL


def fold_removal(parts: list[str], description: str) -> list[str]:
    """The removal and the creature types that follow it as `SetSubtype` of the first and
    `AddSubtype` of each other one: a second `SetSubtype` would remove the first."""
    if REMOVAL not in parts:
        return parts
    at = parts.index(REMOVAL)
    before, after = parts[:at], parts[at + 1 :]
    count = 0
    while count < len(after) and SET.fullmatch(after[count]):
        count += 1
    # Phase removes the creature types of a land that is "still a land" too, which keeps every
    # subtype it had (`statics.keeps_subtypes`), so `add_subtype` writes an addition.
    if (
        after
        and after[0].startswith("Modification::AddSubtype(")
        and not ADDITION.search(description)
        and REMOVAL not in after
    ):
        return before + after
    # `add_subtype` writes `SetSubtype` only for a creature type the text says is becoming.
    if (
        not count
        or ADDITION.search(description)
        or REMOVAL in after
        or any("Subtype(" in part for part in before + after[count:])
    ):
        raise Unsupported(
            "RemoveAllSubtypes: no new creature type replaces the old ones",
            "RemoveAllSubtypes@alone",
        )
    added = [part.replace("SetSubtype", "AddSubtype") for part in after[1:count]]
    return before + after[:1] + added + after[count:]


def while_host_on_battlefield(value: object, build: Build) -> str:
    """ "For as long as [self] remains on the battlefield", and no other wording."""
    if not REMAINS.search(build.description or ""):
        raise Unsupported(
            "duration: WhileHostOnBattlefield with another wording",
            "duration:WhileHostOnBattlefield",
        )
    return "Duration::WhileSource(SourceBound::REMAINS)"


DURATIONS.register("WhileHostOnBattlefield", while_host_on_battlefield)
MODIFICATIONS.register("RemoveAllSubtypes", remove_all_subtypes)
MODIFICATION_FOLDS.add(fold_removal)
