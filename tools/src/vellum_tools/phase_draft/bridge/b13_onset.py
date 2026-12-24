"""Phase's `instruction_join` and `entry_onset`, two marks on how an instruction stands to
the ones before it.

`instruction_join: "ListSlot"` marks an instruction that shares its sentence, and its verb,
with the one before it: "destroy target creature and target land", "exile it and all other
creatures with the same name", "put a +1/+1 counter on each creature you control and a
loyalty counter on each planeswalker you control". One instruction moves all of them at once,
so two links that destroy, return or exile are written as one over `Objects::And`. Counters
and taps stay one instruction each, since nothing can happen between them that either reads
(CR 704.3 checks state-based actions only when a player would get priority). Every other pair
is `Unsupported`.

`entry_onset: "WithEntry"` marks a continuous effect that starts together with what it
follows: "Return target creature card to the battlefield. It's a Skeleton in addition to its
other types." After a permanent entering, that decides what it enters as (CR 614.12), which
`sequence` does not say, so it is `Unsupported`. With nothing entering before it, it changes
nothing.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Link
from ..node import Json, Unsupported
from ..registry import ABILITY_FIELDS, JOINS

# Instructions that put a permanent onto the battlefield, whatever their destination.
ENTERING: frozenset[str] = frozenset(
    {"Token", "CopyTokenOf", "ReturnAsAura", "Amass", "Investigate", "Incubate"}
)
# The effects whose two instructions of one sentence are written as they are.
APART: tuple[frozenset[str], ...] = (
    frozenset({"PutCounter", "PutCounterAll"}),
    frozenset({"SetTapState", "SetTapStateAll"}),
)
# The effects that move permanents, which one instruction must do at once.
TOGETHER: frozenset[str] = frozenset(
    {"Destroy", "DestroyAll", "Bounce", "BounceAll", "ChangeZone", "ChangeZoneAll"}
)
MOVE: re.Pattern[str] = re.compile(
    r"(?P<verb>destroy|destroy_without_regeneration|exile|return_to_hand)"
    r"\((?P<objects>.*)\)"
)


def refuse(kind: str) -> Unsupported:
    return Unsupported(
        f"ability.instruction_join: cannot join {kind}",
        f"ability.instruction_join@{kind}",
    )


def instruction_join(value: object, build: Build, link: Link) -> None:
    """Checks the field alone; `list_slot` writes what it changes, beside the link before."""
    if value != "ListSlot" or not link.later:
        raise refuse("value")


def list_slot(
    before: str, kind: object, child: object, following: tuple[str, ...]
) -> tuple[str, ...]:
    """The effects of a link of `kind`, drafted as `before`, and of the `child` that joins
    it, drafted as `following`."""
    joined = cast(Json, cast(Json, child).get("effect") or {}).get("type")
    if any(kind in family and joined in family for family in APART):
        return (before, *following)
    if kind not in TOGETHER or joined not in TOGETHER:
        raise refuse(str(joined))
    first = MOVE.fullmatch(before)
    second = MOVE.fullmatch(following[0]) if following else None
    if first is None or second is None or first["verb"] != second["verb"]:
        raise refuse("verb")
    objects = f"Objects::And(&{first['objects']}, &{second['objects']})"
    return (f"{first['verb']}({objects})", *following[1:])


def entry_onset(value: object, build: Build, link: Link) -> None:
    if value != "WithEntry":
        raise Unsupported(
            "ability.entry_onset: unsupported value", "ability.entry_onset@value"
        )
    if link.later and any(
        kind in ENTERING or destination == "Battlefield"
        for kind, _, destination in build.links
    ):
        raise Unsupported(
            "ability.entry_onset: a permanent enters with the effect",
            "ability.entry_onset@entering",
        )


ABILITY_FIELDS.register("instruction_join", instruction_join)
ABILITY_FIELDS.register("entry_onset", entry_onset)
JOINS.register("ListSlot", list_slot)
