"""Effects on every permanent that matches, and "shuffle it into its owner's library".

A group is not a target (CR 115.1a), so none of these readers adds a TargetSpec for the
permanents it affects.

- `BounceAll`: "Return all [permanents] to their owners' hands."
- `TapAll`: "Tap all [permanents]." (`shapes` writes Phase's `SetTapState` of scope `All`
  as `TapAll`.)
- `PumpAll` by an amount: "All creatures get -X/-X until end of turn, where X is ...",
  as `Modification::ModifyPtBy`. `PumpAll` of fixed numbers keeps the older reader.
- `DestroyAll` and `Regenerate` of a group Phase writes as `Or` or as a bare filter:
  "Destroy all artifacts, creatures, and enchantments" and "Regenerate each creature you
  control". The older readers take these for a target.
- `ChangeZone` with `owner_library`: "[its owner] shuffles [it] into their library", which
  Vellum says with `Effect::ShuffleInto` (CR 701.24a).

A group is one `Typed` filter or an `Or` of them. "[Permanents] target player controls"
adds the player's TargetSpec and is `permanents_controlled_by`.

Phase writes a move to the owner's library with a `Shuffle` link after it, which
`merged_owner_shuffle` folds into the move before the chain is read.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build
from ..effects import affected, targeted, unsupported
from ..library_shuffle import MERGED
from ..node import Json, Node, Unsupported, items, tag
from ..registry import DURATIONS, EFFECTS, Reader, duration_key
from ..targets import all_of, any_of, take_another, target, typed_filters
from .b1_signed_pt import SIGNS, side_of

TARGET: re.Pattern[str] = re.compile(r"\btargets?\b", re.IGNORECASE)
EVERY: re.Pattern[str] = re.compile(r"\b(?:all|each)\b", re.IGNORECASE)
# Phase's `actor` of a move that the object's owner makes.
OWNER: dict[str, object] = {"Player": {"player": {"type": "Owner"}}}


# The player a group's controller names, as the target Phase would write for it.
TARGETED: dict[str, dict[str, object]] = {
    "TargetPlayer": {"type": "Player"},
    "TargetOpponent": {
        "type": "Typed",
        "type_filters": [],
        "controller": "Opponent",
        "properties": [],
    },
}
# The owner who shuffles, by the `target` of the move before the shuffle.
SHUFFLERS: dict[str, str] = {"SelfRef": "Owner", "Typed": "ParentTargetOwner"}


def merged_owner_shuffle(body: Node, child: object) -> object:
    """The link after `body`'s: `child`, or what follows it when `child` is the owner's
    shuffle after the move `body` makes, which `body` then records."""
    moved = tag(body.fields.get("target"))
    if (
        body.fields.get("type") != "ChangeZone"
        or body.fields.get("destination") != "Library"
        or body.fields.get("owner_library") is not True
        or body.fields.get("library_shuffle") != {"type": "TerminalShuffle"}
        or moved not in SHUFFLERS
        or not isinstance(child, dict)
    ):
        return child
    link = dict(cast(Json, child))
    after = link.pop("sub_ability", None)
    if link.pop("sub_link", "SequentialSibling") != "SequentialSibling":
        return child
    # Each of these fields says nothing at this value.
    for key in ("cost", "duration", "description", "target_prompt", "condition"):
        if link.get(key) is None:
            link.pop(key, None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        if link.get(key) is False:
            link.pop(key, None)
    if link != {
        "kind": "Spell",
        "effect": {"type": "Shuffle", "target": {"type": SHUFFLERS[moved]}},
    }:
        return child
    body.fields["library_shuffle"] = MERGED
    return after


# Words that refer back to the group, or to a choice made before it. A later link reads "those
# creatures" as a target, and Phase drops "of that color" from the filter.
REFERS_BACK: re.Pattern[str] = re.compile(r"\b(?:those|them|of that)\b", re.IGNORECASE)
# A keyword the group gains, which Phase drops from a pump by an amount. Gaining life is not one.
GAINS: re.Pattern[str] = re.compile(r"\bgains? (?!(?:\d+|X) life\b)", re.IGNORECASE)
YOU_CONTROL: re.Pattern[str] = re.compile(r"\byou control\b", re.IGNORECASE)


def reject(kind: str, field: str, detail: str) -> Unsupported:
    label = f"effect:{kind}.{field}"
    return Unsupported(f"{label}: {detail}", label)


def one_filter(value: object, build: Build, kind: str) -> tuple[list[str], bool]:
    """The filters of a `Typed` group, which all must hold, and whether it leaves out the permanent with the
    ability ("all other creatures")."""
    node = Node(value, f"{kind}.target")
    if node.take("type") != "Typed":
        raise reject(kind, "target", "expected a Typed filter")
    # A filter with no type is one Phase could not read.
    if not items(node.fields.get("type_filters")):
        raise reject(kind, "target.type_filters", "no type")
    other = take_another(node)
    # Phase drops an exception after "other", so the Oracle text is checked for it.
    if other and re.search(r"\bexcept\b", build.description):
        raise reject(kind, "target.properties", "Another with an exception")
    # Phase writes "that player controls" as yours.
    if node.fields.get("controller") == "You" and not YOU_CONTROL.search(
        build.description
    ):
        raise reject(kind, "target.controller", "the sentence does not say you control")
    _, filters = typed_filters(node, build)
    node.finish()
    return filters, other


def controlled(value: Json, build: Build, kind: str) -> str:
    """The permanents "target player controls" or "target opponent controls"."""
    player = target(dict(TARGETED[str(value["controller"])]), build)
    filters, other = one_filter({**value, "controller": None}, build, kind)
    if other or not player.spec:
        raise reject(kind, "target.controller", "another of a player's permanents")
    build.add_target(player.spec)
    return f"permanents_controlled_by(&{player.players}, {all_of(filters)})"


def group(value: object, build: Build, kind: str) -> str:
    """The `Objects` of every permanent the `target` of an effect on a group matches."""
    if REFERS_BACK.search(build.description):
        raise reject(kind, "target", "a sentence that refers back")
    if tag(value) != "Or":
        if str(cast(Json, value).get("controller")) in TARGETED:
            return controlled(cast(Json, value), build, kind)
        filters, other = one_filter(value, build, kind)
        objects = f"permanents({all_of(filters)})"
        return f"Objects::Other(&{objects})" if other else objects
    node = Node(value, f"{kind}.target")
    node.take("type")
    members = [one_filter(item, build, kind) for item in items(node.take("filters"))]
    node.finish()
    if len(members) < 2 or any(other for _, other in members):
        raise reject(kind, "target.filters", "expected two or more plain filters")
    return f"permanents({any_of([filters for filters, _ in members])})"


def on_group(kind: str, code: Node, build: Build) -> str:
    """The group of an effect that lasts no time and has no other players to act."""
    if build.scope.duration is not None or build.scope.all_players or build.scope.up_to:
        raise reject(kind, "scope", "a duration, each player or up to")
    if TARGET.search(build.description) and tag(code.fields.get("target")) == "Or":
        raise reject(kind, "target", "a sentence that names a target")
    return group(code.take("target"), build, kind)


def bounce_all(code: Node, build: Build) -> str:
    code.expect("destination", None)
    return f"return_to_hand({on_group('BounceAll', code, build)})"


def tap_all(code: Node, build: Build) -> str:
    return f"Effect::Tap({on_group('TapAll', code, build)})"


def every_one(code: Node, build: Build) -> bool:
    """Whether the sentence says "all" or "each" and names no target."""
    text = build.description
    return bool(EVERY.search(text)) and not TARGET.search(text)


def destroy_group(older: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if tag(code.fields.get("target")) != "Or" or not every_one(code, build):
            return older(code, build)
        objects = on_group("DestroyAll", code, build)
        no_regeneration = code.take("cant_regenerate", False)
        if type(no_regeneration) is not bool:
            raise reject("DestroyAll", "cant_regenerate", "expected a boolean")
        builder = "destroy_without_regeneration" if no_regeneration else "destroy"
        return f"{builder}({objects})"

    return read


def regenerate_group(older: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if tag(code.fields.get("target")) not in ("Typed", "Or") or not every_one(
            code, build
        ):
            return older(code, build)
        return f"regenerate({on_group('Regenerate', code, build)})"

    return read


def pump_side(value: object, build: Build, zero_lowers: bool) -> tuple[str, bool]:
    """A side of a `PumpAll`. A side of 0 is written "-0" or "+0", which only the Oracle
    text says."""
    amount, lowers = side_of(value, build)
    return amount, zero_lowers if amount == "Amount::Fixed(0)" else lowers


def pump_group(older: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if all(tag(code.fields.get(key)) == "Fixed" for key in ("power", "toughness")):
            return older(code, build)
        scope = build.scope
        if scope.keyword or scope.up_to or scope.all_players:
            raise reject("PumpAll", "scope", "a keyword, each player or up to")
        key = duration_key(scope.duration)
        if key not in DURATIONS:
            raise unsupported("PumpAll")
        if GAINS.search(build.description):
            raise reject("PumpAll", "keyword", "the sentence grants one")
        objects = group(code.take("target"), build, "PumpAll")
        # The amounts may not read the group as "its".
        build.subject = None
        power, lowers_power = pump_side(
            code.take("power"), build, "-0/" in build.description
        )
        toughness, lowers_toughness = pump_side(
            code.take("toughness"), build, "/-0" in build.description
        )
        signs = SIGNS[(lowers_power, lowers_toughness)]
        if signs in ("Plus", "Minus"):
            builder = f"Modification::{signs.lower()}_pt_by(&{power}, &{toughness})"
        else:
            builder = f"Modification::pt_by(&{power}, &{toughness}, PtSigns::{signs})"
        until = DURATIONS.reader(key)(scope.duration, build)
        return f"modify({objects}, &[{builder}], {until})"

    return read


def shuffle_into_library(older: Reader) -> Reader:
    """A `ChangeZone` to the owner's library with its shuffle folded in. A move without one
    puts the card somewhere in the library, which this does not read."""

    def read(code: Node, build: Build) -> str:
        if code.fields.get("owner_library") is not True:
            return older(code, build)
        code.take("owner_library")
        actor = code.take("actor")
        if actor is not None and cast(Json, actor) != OWNER:
            raise reject("ChangeZone", "actor", "not the owner")
        code.expect("origin", None)
        code.expect("destination", "Library", required=True)
        code.expect("library_shuffle", MERGED, required=True)
        for flag in ("enter_transformed", "enter_tapped", "enters_attacking"):
            code.expect(flag, False)
        code.expect("under_your_control", False)
        subject = affected(code, build, "ChangeZone")
        if build.scope.duration is not None or build.scope.all_players:
            raise reject("ChangeZone", "owner_library", "a duration or each player")
        if not subject.objects or subject.kind == "Spell":
            raise reject("ChangeZone", "owner_library", "expected a permanent")
        if subject.spec:
            build.moved = "left"
        return targeted(
            build,
            subject,
            f"shuffle_into(Players::OwnerOf({subject.objects}), {subject.objects})",
        )

    return read


EFFECTS.register("BounceAll", bounce_all)
EFFECTS.register("TapAll", tap_all)
# The family modules registered these: each reader here goes in front.
EFFECTS.readers["DestroyAll"] = destroy_group(EFFECTS.reader("DestroyAll"))
EFFECTS.readers["Regenerate"] = regenerate_group(EFFECTS.reader("Regenerate"))
EFFECTS.readers["PumpAll"] = pump_group(EFFECTS.reader("PumpAll"))
EFFECTS.readers["ChangeZone"] = shuffle_into_library(EFFECTS.reader("ChangeZone"))
