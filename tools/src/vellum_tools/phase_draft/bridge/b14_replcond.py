"""When and for whom a replacement effect applies, for the shapes b13_replcond refuses:
"enters tapped unless you control two or more basic lands", "If you control two or more
other lands, this land enters tapped", "If a creature an opponent controls would die, exile
it instead", "Creatures and nonbasic lands your opponents control enter tapped", and a
replacement of what happens to "other" permanents.

Each wraps the reader registered before it for its event and takes only the shapes it reads.
"""

from __future__ import annotations

from typing import cast

from ..amounts import condition
from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, node_kind, number
from ..registry import REPLACEMENTS
from .b13_replcond import (
    TAP_SELF,
    body,
    effect_type,
    filtered,
    said,
    unless_control,
    yours_without_another,
)

# Imported for its registrations, whose readers this module wraps.
from . import b13_replexec as _previous  # noqa: F401

BASIC: Json = {"type": "HasSupertype", "value": "Basic"}
ON_BATTLEFIELD: Json = {"type": "InZone", "zone": "Battlefield"}
ANOTHER: Json = {"type": "Another"}


def reject(what: str, why: str) -> Unsupported:
    return Unsupported(f"{what}: {why}", what)


def properties(value: object) -> list[object]:
    if not isinstance(value, dict):
        return []
    return items(cast(Json, value).get("properties", []))


def without(value: object, unwanted: Json) -> Json:
    node = dict(cast(Json, value))
    node["properties"] = [p for p in properties(node) if p != unwanted]
    return node


def tapped_self(node: Node) -> None:
    code = body(node.take("execute"))
    if code.fields != TAP_SELF:
        raise reject("replacement.execute.effect", "not only 'enters tapped'")


def basic_lands(node: Node, build: Build) -> Ability:
    """ "Unless you control two or more basic lands". The entering land is nonbasic, so
    whether "other" lands are meant makes no difference."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    test = Node(node.take("condition"), "replacement.condition")
    test.expect("type", "UnlessControlsCountMatching", required=True)
    least = number(test.take("minimum"), 2, 255)
    lands = yours_without_another(test.take("filter"), build, another=False)
    test.finish()
    tapped_self(node)
    if " basic lands." not in text:
        raise reject("replacement.description", "not 'basic lands'")
    build.description = ""
    return Ability(unless_control(least, lands))


def tapped_if_others(node: Node, build: Build) -> Ability:
    """ "If you control two or more other lands, this land enters tapped"."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    test = Node(node.take("condition"), "replacement.condition")
    test.expect("type", "IfControlsMatching", required=True)
    least = number(test.take("minimum"), 1, 255)
    matching = test.take("filter")
    test.finish()
    tapped_self(node)
    if not text.startswith("If you control ") or ANOTHER not in properties(matching):
        raise reject("replacement.description", "not 'if you control other ...'")
    compared = condition(
        {
            "type": "QuantityComparison",
            "lhs": {
                "type": "Ref",
                "qty": {"type": "ObjectCount", "filter": matching},
            },
            "comparator": "GE",
            "rhs": {"type": "Fixed", "value": least},
        },
        build,
    )
    build.description = ""
    return Ability(
        f"Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&{compared})"
    )


def dies_to_exile(node: Node, build: Build) -> Ability:
    """ "If a creature an opponent controls would die, exile it instead" (CR 700.4: "dies"
    is put into a graveyard from the battlefield)."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("condition", None)
    node.expect("destination_zone", "Graveyard", required=True)
    text = said(node, build)
    if not (
        text.startswith("If a ") and text.endswith(" would die, exile it instead.")
    ):
        raise reject("replacement.description", "not 'would die, exile it instead'")
    code = body(node.take("execute"))
    code.expect("type", "ChangeZone", required=True)
    code.expect("origin", None)
    code.expect("destination", "Exile", required=True)
    code.expect("target", {"type": "SelfRef"}, required=True)
    for key in ("owner_library", "enter_transformed", "enter_tapped"):
        code.expect(key, False)
    code.expect("enters_attacking", False)
    code.finish()
    subject = node.take("valid_card")
    if ON_BATTLEFIELD not in properties(subject):
        raise reject("replacement.valid_card", "not from the battlefield")
    objects = filtered(without(subject, ON_BATTLEFIELD), build, other=False)
    parts = [objects]
    if objects.startswith("Filter::All(&["):
        parts = [objects.removeprefix("Filter::All(&[").removesuffix("])")]
    build.description = ""
    return Ability(
        "Ability::replacing(&Replacement::put_into(&Filter::All(&["
        f"{', '.join(parts)}, Filter::InZone(Zone::Battlefield)]), "
        "Zone::Graveyard, Zone::Exile))"
    )


def either_enter_tapped(node: Node, build: Build) -> Ability:
    """ "Creatures and nonbasic lands your opponents control enter tapped"."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("condition", None)
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    tapped_self(node)
    subject = Node(node.take("valid_card"), "replacement.valid_card")
    subject.expect("type", "Or", required=True)
    branches = items(subject.take("filters"))
    subject.finish()
    if len(branches) < 2 or not text.endswith(" enter tapped."):
        raise reject("replacement.valid_card:Or", "not 'these and those enter tapped'")
    each = [filtered(branch, build, other=False) for branch in branches]
    build.description = ""
    return Ability(
        "Ability::replacing(&Replacement::enter_tapped("
        f"&Filter::AnyOf(&[{', '.join(each)}])))"
    )


def condition_type(node: Node) -> object:
    test = node.fields.get("condition")
    return cast(Json, test).get("type") if isinstance(test, dict) else None


def precise(previous: object, node: Node, build: Build) -> Ability:
    """Runs `previous`, naming the condition in the node kind of a refused one."""
    kind = condition_type(node)
    try:
        return previous(node, build)  # type: ignore[operator]
    except Unsupported as error:
        refused = "unsupported value" in str(error)
        if error.node_kind == "replacement.condition" and refused and kind:
            raise Unsupported(str(error), node_kind("replacement.condition", kind))
        raise


def moved(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        kind = condition_type(node)
        if kind == "UnlessControlsCountMatching":
            test = cast(Json, node.fields["condition"])
            if BASIC in properties(test.get("filter")) and ANOTHER not in properties(
                test.get("filter")
            ):
                return basic_lands(node, build)
        if kind == "IfControlsMatching" and effect_type(node) == "Tap":
            return tapped_if_others(node, build)
        subject = node.fields.get("valid_card")
        if (
            kind is None
            and effect_type(node) == "ChangeZone"
            and ON_BATTLEFIELD in properties(subject)
        ):
            return dies_to_exile(node, build)
        return precise(previous, node, build)

    return read


def change_zone(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        subject = node.fields.get("valid_card")
        if (
            isinstance(subject, dict)
            and cast(Json, subject).get("type") == "Or"
            and effect_type(node) == "Tap"
            and node.fields.get("condition") is None
        ):
            saved, targets = dict(node.fields), list(build.targets)
            try:
                return previous(node, build)  # type: ignore[operator]
            except Unsupported:
                node.fields.clear()
                node.fields.update(saved)
                build.targets = targets
                return either_enter_tapped(node, build)
        return precise(previous, node, build)

    return read


REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]
REPLACEMENTS.readers["ChangeZone"] = change_zone(REPLACEMENTS.readers["ChangeZone"])  # type: ignore[assignment]
