"""Phase's cleave: "Cleave [cost]" and the spell text in square brackets that it removes.

Phase lists cleave in `keywords` as `{"Cleave": <Cost>}` and keeps one spell ability whose
effect is the cleaved text, without the bracketed words, which survive only in the
ability's `description` ("Destroy all creatures [with mana value 2 or less]."). Vellum's
face lists both texts: ability 0 with the bracketed words and ability 1 without them, which
`CastingOption::cleave(<cost>, 1)` names.

The reader adds that option and a `Split` that rewrites the Phase spell ability into the two
nodes: a copy whose top-level effect target gains the Phase property each bracketed span
means, then the node as Phase wrote it. Only these exact spans are read, each into the
property Phase writes for the same words elsewhere:

- `[with mana value N or less]`: `{"type": "CmcLE", "value": {"type": "Fixed", "value": N}}`
- `[attacking]`: `{"type": "Attacking"}`
- `[you control]`: the target's `controller` becomes `"You"`
- `[nonland]`: the type filter `{"Non": "Land"}`

Any other span ("[that wasn't cast from its owner's hand]", for which Phase has no property,
"[Human]", "[reveal it,]"), two spans, a target that already has the property, a target
without a type filter (Phase drops "creature" from Fierce Retribution's), or a spell that is
not the face's first ability is rejected as `keyword:Cleave.bracket`.
"""

from __future__ import annotations

import copy
import re
from collections.abc import Callable

from ..build import Build
from ..costs import mana_cost
from ..node import Json, Node, Unsupported
from ..registry import KEYWORDS

NODE_KIND = "keyword:Cleave.bracket"
BRACKETS: re.Pattern[str] = re.compile(r"\[([^\]]*)\]")
MANA_VALUE: re.Pattern[str] = re.compile(r"with mana value (\d+) or less")


def reject(why: str) -> Unsupported:
    return Unsupported(f"keyword Cleave: {why}", NODE_KIND)


def add_property(prop: Json) -> Callable[[Json], None]:
    def change(target: Json) -> None:
        properties = target.get("properties")
        if not isinstance(properties, list):
            raise reject("a target without properties")
        if any(
            isinstance(p, dict) and p.get("type") == prop["type"] for p in properties
        ):
            raise reject(f"the target already has {prop['type']}")
        properties.append(prop)

    return change


def you_control(target: Json) -> None:
    if target.get("controller") is not None:
        raise reject("the target already has a controller")
    target["controller"] = "You"


def nonland(target: Json) -> None:
    filters = target.get("type_filters")
    if not isinstance(filters, list):
        raise reject("a target without type filters")
    if {"Non": "Land"} in filters:
        raise reject("the target is already nonland")
    filters.append({"Non": "Land"})


def change_for(span: str) -> Callable[[Json], None]:
    """How the target changes for the bracketed words `span`."""
    if span == "attacking":
        return add_property({"type": "Attacking"})
    if span == "you control":
        return you_control
    if span == "nonland":
        return nonland
    if (found := MANA_VALUE.fullmatch(span)) is not None:
        value = int(found.group(1))
        return add_property(
            {"type": "CmcLE", "value": {"type": "Fixed", "value": value}}
        )
    raise reject(f"unsupported bracketed words {span!r}")


def split(build: Build) -> Callable[[str, Json], list[Json] | None]:
    def rewrite(field_name: str, raw: Json) -> list[Json] | None:
        description = raw.get("description")
        if field_name != "abilities" or not isinstance(description, str):
            return None
        spans = BRACKETS.findall(description)
        if not spans:
            return None
        if len(spans) > 1:
            raise reject("more than one bracketed span")
        if raw.get("kind") != "Spell" or build.placed != 0:
            raise reject("the bracketed text is not the face's first spell ability")
        change = change_for(spans[0])
        bracketed = copy.deepcopy(raw)
        effect = bracketed.get("effect")
        target = effect.get("target") if isinstance(effect, dict) else None
        if not isinstance(target, dict) or target.get("type") != "Typed":
            raise reject("the bracketed words are not about the effect's target")
        if not target.get("type_filters"):
            raise reject("a target without a type")
        change(target)
        return [bracketed, raw]

    return rewrite


def cleave(value: object, build: Build) -> None:
    """Cleave, whose payload is the mana `Cost` paid rather than the mana cost."""
    node = Node(value, "keyword:Cleave.cost")
    if set(node.fields) - {"type", "generic", "shards"}:
        raise Unsupported(
            "keyword Cleave: a cost of more than mana", "keyword:Cleave.cost"
        )
    build.description = "Cleave"
    build.casting.append(f"CastingOption::cleave({mana_cost(value)}, 1)")
    build.splits.append(split(build))
    return None


KEYWORDS.register("Cleave", cleave)
