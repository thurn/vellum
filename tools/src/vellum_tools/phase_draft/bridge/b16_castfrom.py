""" "You may cast target instant card from your graveyard": a permission to cast a targeted
graveyard card as the ability resolves (CR 608.2g), and the "exile it instead" sentence that
may follow it (CR 614.1a).

The family reader takes only the cards an earlier exile named. Here the card is a target, and
Phase writes the replacement sentence as a second link that moves the card to exile, which
the permission's own terms say instead.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build
from ..node import Node, Unsupported, items
from ..registry import EFFECTS, Reader
from ..targets import target

EXILED_INSTEAD: re.Pattern[str] = re.compile(
    r"\bif that spell would be put into (?:your|a) graveyard, exile it instead\b", re.I
)
MOVED_TO_EXILE: dict[str, object] = {
    "type": "ChangeZone",
    "origin": None,
    "destination": "Exile",
    "target": {"type": "ParentTarget"},
    "owner_library": False,
    "enter_transformed": False,
    "enter_tapped": False,
    "enters_attacking": False,
}


def reject(what: str, why: str) -> Unsupported:
    return Unsupported(f"{what}: {why}", what)


def graveyard_card(value: object) -> list[object] | None:
    """The properties of a `Typed` target in a graveyard, or None for any other node."""
    if not isinstance(value, dict) or value.get("type") != "Typed":
        return None
    properties = items(cast(dict[str, object], value).get("properties", []))
    zone = {"type": "InZone", "zone": "Graveyard"}
    return properties if zone in properties else None


def limit_of(properties: list[object]) -> list[object]:
    """The mana value limits of a target, in the shape of the effect's `constraint`. The
    drafter writes a `Cmc` property's comparator into its type ("CmcLE")."""
    return [
        {
            "type": "ManaValue",
            "data": {"comparator": p["type"][3:], "value": p.get("value")},
        }
        for p in (cast(dict[str, str], p) for p in properties if isinstance(p, dict))
        if p["type"].startswith("Cmc")
    ]


def exile_rider(build: Build) -> bool:
    """Takes the link that spells out "exile it instead", if it is next."""
    link = build.chain_after
    if not isinstance(link, dict):
        return False
    link = cast(dict[str, object], link)
    if (
        link.get("effect") != MOVED_TO_EXILE
        or link.get("condition") is not None
        or link.get("sub_ability") is not None
        or EXILED_INSTEAD.search(build.description) is None
    ):
        raise reject("effect:CastFromZone@rider", "an unread link after the permission")
    build.chain_after = None
    return True


def cast_target(older: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        properties = graveyard_card(code.fields.get("target"))
        if properties is None:
            return older(code, build)
        mode = code.take("mode")
        free = code.take("without_paying_mana_cost")
        # An offer as an ability resolves can only say "cast" (`CastTerms::played` is a
        # lasting permission's).
        if mode != "Cast" or type(free) is not bool:
            raise reject("CastFromZone.mode", "expected a cast")
        constraint = code.take("constraint", None)
        if constraint is not None and [constraint] != limit_of(properties):
            raise reject("effect.constraint", "not the target's own limit")
        if code.take("driver", "DuringResolution") != "DuringResolution":
            raise reject("CastFromZone.driver", "expected a cast as it resolves")
        if build.scope.duration is not None:
            raise reject("CastFromZone.duration", "a permission that lasts")
        words = r"\byou may cast (?:up to one )?target\b"
        if not build.optional or re.search(words, build.description, re.I) is None:
            raise reject(
                "effect:CastFromZone@wording", "not a permission you are given"
            )
        subject = target(code.take("target"), build)
        if subject.kind != "GraveyardCard" or build.targets:
            raise reject("effect:CastFromZone@target", "not one graveyard card")
        build.add_target(subject.spec)
        terms = "CastTerms::FREE" if free else "CastTerms::PLAIN"
        if exile_rider(build):
            terms += ".exiled_instead()"
        # The permission is the "may".
        build.may_by_other = True
        if "." in terms:
            terms = f"const {{ {terms} }}"
        return f"may_cast_on(you(), {subject.objects}, &{terms})"

    return read


EFFECTS.readers["CastFromZone"] = cast_target(EFFECTS.reader("CastFromZone"))
