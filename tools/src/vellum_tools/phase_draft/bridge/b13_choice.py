"""Objects chosen as an ability resolves, which are never targets (CR 608.2d).

Phase marks such an object with `target_choice_timing` `Resolution` on the ability, or with
`selection` `at_resolution` on the effect: "return a creature you control to its owner's
hand", "you may exile a creature card from your graveyard". The reader drafts the choice,
`choose` (`may_choose` for "you may", `choose_at_random` for "at random"), and then the
instruction on `those()`. A free cast is `may_cast_free` of the set, which is the choice.
"""

from __future__ import annotations

import json
from typing import cast

from ..ability_conditions import SUB_CONDITIONS
from ..amounts import amount
from ..build import Build, Link
from ..node import Json, Node, Unsupported, items, tag
from ..registry import ABILITY_FIELDS, EFFECT_CHOICES, Reader, Wrapper
from ..targets import take_another, typed_filters
from .b13_chain import may_span
from .b14_counters import chooses_nothing

AT_RESOLUTION: tuple[object, ...] = ("at_resolution", {"at_resolution": {}})
# The effects read here. Another effect with `target_choice_timing` is refused; one with
# only `selection` is left to its own reader, which must read that field.
KINDS = ("Bounce", "ChangeZone", "PutCounter", "CastFromZone")
COUNTERS = {"P1P1": "PlusOne", "M1M1": "MinusOne", "loyalty": "Loyalty"}
OWNERS = {"You": "you()", "Opponent": "each_opponent()"}
MOVES_FROM_GRAVEYARD = {
    "Hand": ("return_to_hand(those())", "Hand"),
    "Battlefield": ("return_to_battlefield(those())", "Battlefield"),
    "Exile": ("exile(those())", ""),
}


def refused(why: str, what: str) -> Unsupported:
    return Unsupported(f"choice: {why}", f"choice@{what}")


def unchanged(expression: str) -> str:
    return expression


def at_resolution(value: object, build: Build, link: Link) -> Wrapper:
    if value != "Resolution":
        raise Unsupported(
            f"ability.target_choice_timing: unsupported value {value!r}",
            "ability.target_choice_timing",
        )
    build.at_resolution = True
    # A wrapper that changes nothing still keeps a fold from reading the link as a target.
    return unchanged


def at_random(value: object, build: Build, link: Link) -> Wrapper:
    if value != {"type": "Random"}:
        raise Unsupported(
            "ability.target_selection_mode: unsupported value",
            "ability.target_selection_mode",
        )
    build.random_choice = True
    return unchanged


def choice(kind: str, code: Node, build: Build) -> Reader | None:
    """This module's reader of an effect whose objects are chosen as it resolves."""
    marked = build.at_resolution
    random: bool = build.random_choice
    build.at_resolution = build.random_choice = False
    if not marked and code.fields.get("selection") not in AT_RESOLUTION:
        if random:
            raise refused("a random target", "random_target")
        return None
    if (
        marked
        and not random
        and kind == "MultiplyCounter"
        and chooses_nothing(code, build)
    ):
        return None
    if kind not in KINDS:
        if marked or random:
            raise Unsupported(
                f"ability.target_choice_timing: unsupported on {kind}",
                f"ability.target_choice_timing@{kind}",
            )
        return None
    if code.fields.get("selection") in AT_RESOLUTION:
        code.take("selection")

    def read(code: Node, build: Build) -> str:
        return chosen(kind, random, code, build)

    return read


def check_chain(build: Build) -> None:
    """A later link's `ParentTarget` would be the chosen object, which compose would read as
    an earlier target; and only an "If you do" link is covered by the choice's "you may".
    """
    following = build.chain_after
    if following is None:
        return
    if "ParentTarget" in json.dumps(following):
        raise refused("a later link names the chosen object", "parent_target")
    if build.optional:
        # A later sentence of its own is outside the "may".
        if (
            tag(cast(Json, following).get("condition")) not in SUB_CONDITIONS
            and may_span(build.description, following) != 0
        ):
            raise Unsupported(
                "ability.optional: the chain after an optional choice",
                "ability.optional@chain",
            )


def owned_by(node: Node) -> str | None:
    """Takes who controls or owns the chosen objects off a `Typed` node: a `Players`
    expression, or None when the node does not say."""
    said: set[str] = set()
    controller = node.take("controller")
    if controller is not None:
        said.add(str(controller))
    properties = items(node.fields.get("properties", []))
    kept: list[object] = []
    for prop in properties:
        if isinstance(prop, dict) and prop.get("type") == "Owned":
            owned = Node(prop, "target property")
            owned.take("type")
            said.add(str(owned.take("controller")))
            owned.finish()
        else:
            kept.append(prop)
    node.fields["properties"] = kept
    if len(said) > 1 or not said <= set(OWNERS):
        raise refused(f"objects of {sorted(said)}", "controller")
    return OWNERS[said.pop()] if said else None


def members(value: object) -> list[Node]:
    node = Node(value, "target")
    kind = node.take("type")
    if kind == "Typed":
        return [node]
    if kind != "Or":
        raise refused(f"a {kind} set", f"set:{kind}")
    parts = [Node(member, "target") for member in items(node.take("filters"))]
    node.finish()
    for part in parts:
        part.expect("type", "Typed", required=True)
    return parts


def chosen_set(value: object, zone: str, build: Build) -> str:
    """The `Objects` to choose among, all in `zone`."""
    owners: set[str | None] = set()
    others: set[bool] = set()
    options: list[str] = []
    for part in members(value):
        properties = items(part.fields.get("properties", []))
        zones = [p for p in properties if tag(p) == "InZone"]
        if zone == "Battlefield":
            if zones:
                raise refused("a zone on a permanent", "zone")
        elif zones != [{"type": "InZone", "zone": zone}]:
            raise refused(f"objects outside the {zone}", "zone")
        owners.add(owned_by(part))
        others.add(take_another(part))
        # The `InZone` property stays for `typed_filters`, which reads "Permanent" of a
        # card in a zone as a permanent card. The set names the zone, so its filter goes.
        _, filters = typed_filters(part, build)
        filters = [f for f in filters if f != f"Filter::InZone(Zone::{zone})"]
        part.finish()
        options.append(
            f"Filter::All(&[{', '.join(filters)}])"
            if len(filters) > 1
            else (filters or ["Filter::Any"])[0]
        )
    if len(owners) != 1 or len(others) != 1 or not options:
        raise refused("the alternatives differ", "set:Or")
    owner, other = owners.pop(), others.pop()
    filter_code = (
        f"Filter::AnyOf(&[{', '.join(options)}])" if len(options) > 1 else options[0]
    )
    if owner is None and zone == "Battlefield":
        objects = f"permanents({filter_code})"
    else:
        players = owner or "each_player()"
        objects = f"cards_in(Zone::{zone}, &{players}, {filter_code})"
    return f"Objects::Other(&{objects})" if other else objects


def pick(objects: str, place: str, random: bool, build: Build) -> str:
    if random:
        if build.optional:
            raise refused("an optional random choice", "random_optional")
        return f"choose_at_random({objects})"
    builder = "choose"
    if build.optional:
        builder, build.chose_itself = "may_choose", True
    places = f".places(Place::{place}, Place::None)" if place else ""
    return f"{builder}(you(), {objects}, Prompt::new(Purpose::Choose).most(1){places})"


def chosen(kind: str, random: bool, code: Node, build: Build) -> str:
    if build.scope.all_players or build.scope.up_to is not None:
        raise refused("a choice for several players or of several", "several")
    if build.scope.duration is not None:
        raise refused("a duration", "duration")
    check_chain(build)
    if kind == "CastFromZone":
        return free_cast(random, code, build)
    if kind == "Bounce":
        code.expect("destination", None)
        objects = chosen_set(code.take("target"), "Battlefield", build)
        then, place = "return_to_hand(those())", "Hand"
    elif kind == "PutCounter":
        counter = code.take("counter_type")
        if counter not in COUNTERS:
            raise refused(f"a {counter} counter", "counter_type")
        count = code.take("count")
        objects = chosen_set(code.take("target"), "Battlefield", build)
        named = f"CounterKind::{COUNTERS[str(counter)]}"
        if isinstance(count, dict) and count.get("type") == "Fixed":
            then = f"add_counters(those(), {named}, {amount_number(count)})"
        else:
            then = (
                f"Effect::AddCounters {{ objects: those(), kind: {named}, "
                f"count: {amount(count, build)} }}"
            )
        place = ""
    else:
        origin = code.take("origin")
        # `shapes` drops the origin of a return to hand whose target says the graveyard.
        if origin not in (None, "Graveyard"):
            raise refused(f"a move from {origin}", "origin")
        for flag in (
            "owner_library",
            "enter_transformed",
            "under_your_control",
            "enter_tapped",
            "enters_attacking",
        ):
            code.expect(flag, False)
        destination = code.take("destination")
        if destination not in MOVES_FROM_GRAVEYARD:
            raise refused(f"a move to {destination}", "destination")
        then, place = MOVES_FROM_GRAVEYARD[str(destination)]
        objects = chosen_set(code.take("target"), "Graveyard", build)
        if destination == "Exile":
            build.moved = "exiled"
    return f"sequence(&[{pick(objects, place, random, build)}, {then}])"


def amount_number(value: object) -> int:
    number = cast(Json, value).get("value")
    if type(number) is not int or number < 1:
        raise refused("a count that is not a positive number", "count")
    return number


def free_cast(random: bool, code: Node, build: Build) -> str:
    """ "You may cast [a card] without paying its mana cost" as this resolves."""
    code.expect("mode", "Cast", required=True)
    code.expect("without_paying_mana_cost", True, required=True)
    code.expect("driver", "DuringResolution", required=True)
    if random or not build.optional:
        raise refused("a cast that is not a free choice", "cast")
    target = code.take("target")
    if target == {"type": "ExiledBySource"}:
        objects = "exiled_with_this()"
    else:
        objects = chosen_set(target, "Hand", build)
    build.chose_itself = True
    return f"may_cast_free(you(), {objects})"


ABILITY_FIELDS.register("target_choice_timing", at_resolution)
ABILITY_FIELDS.register("target_selection_mode", at_random)
EFFECT_CHOICES.add(choice)
