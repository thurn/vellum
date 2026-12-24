"""Abilities activated outside the battlefield, and the keyword an ability belongs to.

`activation_zone` is `Graveyard` ("return this card from your graveyard to the
battlefield"), which `Build.graveyard_zone` writes as `.in_graveyard()`, or `Hand`, which is
`.in_hand()`.

`ability_tag` names the keyword of an ability. Each keyword's builder says more than its
cost and effect, so the reader checks that Phase's node says the same and no other:

- Channel is `Ability::channel`, a Hand ability with no tag whose line says "Channel —".
- Power-up (`.power_up()`) is activated once, and costs the permanent's mana cost less on
  the turn it entered, which Phase writes as `cost_reduction`.
- Exhaust (`.exhaust()`) is activated once.
- Boast (`.boast()`) is activated once each turn, after the creature attacked.
- An equip with a cost other than mana is an ordinary ability that attaches itself to a
  creature you control as a sorcery, which the engine knows as equip by its shape.

Any other tag has no builder here and is rejected.

`consumes_source` marks a Hand ability whose cost takes the card out of the hand, which the
cost itself says. The same module reads "Return this card from your graveyard to the
battlefield", tapped or with counters, as the instruction of such an ability.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Link
from ..effects_players import counter_name
from ..node import Json, Node, Unsupported, fixed, items, tag
from ..registry import ABILITY_FIELDS, EFFECTS, OnAbility, Reader

# The restrictions that Phase lists for a keyword, which its builder says itself.
ONCE: Json = {"type": "OnlyOnce"}
BOAST: tuple[object, ...] = (
    {"type": "OnlyOnceEachTurn"},
    {
        "type": "RequiresCondition",
        "data": {"condition": {"type": "SourceAttackedThisTurn"}},
    },
)
# The cost reduction that power-up is (CR 702.193a).
POWER_UP_REDUCTION: Json = {
    "amount_per": 1,
    "count": {"type": "Ref", "qty": {"type": "SelfManaValue"}},
    "condition": {"type": "SourceEnteredThisTurn"},
}
SELF: Json = {"type": "SelfRef"}
EQUIP_EFFECT: Json = {
    "type": "Attach",
    "target": {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": "You",
        "properties": [],
    },
    "selection": {"at_resolution": {}},
}
# The cost of channel as `costs.cost` writes it: mana and discarding the card itself.
CHANNEL_COST: re.Pattern[str] = re.compile(r"Cost::of\((.+), &\[CostPart::DISCARD\]\)")


def activated_link(field: str, link: Link) -> Json:
    """The ability node, which must be an activated ability and no link of a chain."""
    if link.later or link.trigger or link.kind != "Activated":
        raise Unsupported(
            f"ability.{field}: expected an activated ability",
            f"ability.{field}@not-activated",
        )
    assert isinstance(link.raw, dict)
    return link.raw


def says(node: Json, keyword: str) -> bool:
    return str(node.get("description")).startswith(f"{keyword} \N{EM DASH}")


def channel(payment: str) -> str:
    found = CHANNEL_COST.fullmatch(payment)
    if found is None:
        raise Unsupported(
            "ability.activation_zone: channel's cost is mana and discarding the card",
            "ability.activation_zone@Channel",
        )
    return f"Ability::channel({found[1]})"


def zone(value: object, build: Build, link: Link) -> OnAbility | None:
    node = activated_link("activation_zone", link)
    if value == "Graveyard":
        # `Build.graveyard_zone` writes `.in_graveyard()` and rejects a cost that only a
        # permanent can pay.
        build.in_graveyard = True
        return None
    if value != "Hand":
        raise Unsupported(
            f"ability.activation_zone: unsupported {value!r}",
            f"ability.activation_zone:{value}",
        )
    if says(node, "Channel"):
        return OnAbility(builder=channel)
    return OnAbility(suffix=".in_hand()")


def refused(name: object) -> Unsupported:
    return Unsupported(
        f"ability.ability_tag: {name} does not match its builder",
        f"ability.ability_tag:{name}",
    )


def keyword(value: object, build: Build, link: Link) -> OnAbility | None:
    node = activated_link("ability_tag", link)
    name = tag(value)
    if value != {"type": name}:
        raise refused(name)
    if name == "PowerUp":
        if not says(node, "Power-up") or node.get("cost_reduction") != (
            POWER_UP_REDUCTION
        ):
            raise refused(name)
        return OnAbility(suffix=".power_up()", covers=(ONCE,))
    if name == "Exhaust":
        if not says(node, "Exhaust") or node.get("cost_reduction") is not None:
            raise refused(name)
        return OnAbility(suffix=".exhaust()", covers=(ONCE,))
    if name == "Boast":
        if not says(node, "Boast"):
            raise refused(name)
        return OnAbility(suffix=".boast()", covers=BOAST)
    if name == "Equip":
        # A mana equip is the face's `Equip` keyword (`shapes.equip`).
        if (
            tag(node.get("cost")) == "Mana"
            or node.get("effect") != EQUIP_EFFECT
            or node.get("sub_ability") is not None
            or node.get("activation_restrictions") != [{"type": "AsSorcery"}]
            or not str(node.get("description")).startswith("Equip\N{EM DASH}")
        ):
            raise refused(name)
        return None
    raise refused(name)


def consumes(value: object, build: Build, link: Link) -> None:
    node = activated_link("consumes_source", link)
    cost = node.get("cost")
    parts = cast(Json, cost).get("costs") if tag(cost) == "Composite" else [cost]
    takes_itself = any(
        isinstance(part, dict)
        and (
            (part.get("type") == "Discard" and part.get("self_ref") is True)
            or (part.get("type") == "Exile" and part.get("filter") == SELF)
        )
        for part in items(parts)
    )
    if value is not True or node.get("activation_zone") != "Hand" or not takes_itself:
        raise Unsupported(
            "ability.consumes_source: the cost does not take the card from the hand",
            "ability.consumes_source",
        )


def return_itself(code: Node, build: Build) -> str:
    """ "Return this card from your graveyard to the battlefield [tapped] [with a +1/+1
    counter on it]", of an activated ability."""
    scope = build.scope
    if scope.duration is not None or scope.all_players or scope.up_to:
        raise Unsupported(
            "ability.duration: unsupported on a return from the graveyard",
            "effect:ChangeZone.graveyard_scope",
        )
    code.expect("origin", "Graveyard", required=True)
    code.expect("destination", "Battlefield", required=True)
    code.expect("target", SELF, required=True)
    for flag in ("owner_library", "enter_transformed", "enters_attacking"):
        code.expect(flag, False)
    tapped = code.take("enter_tapped", False)
    if type(tapped) is not bool:
        raise Unsupported(
            "effect.enter_tapped: expected a boolean", code.field_kind("enter_tapped")
        )
    counters: list[str] = []
    for entry in items(code.take("enter_with_counters", [])):
        pair = items(entry)
        if len(pair) != 2:
            raise Unsupported(
                "effect.enter_with_counters: expected a kind and a count",
                code.field_kind("enter_with_counters"),
            )
        counters.append(f"({counter_name(pair[0])}, {fixed(pair[1])})")
    if not tapped and not counters:
        return "return_to_battlefield(this())"
    return (
        "put_onto_battlefield(&PutOnto { objects: this(), under: None, "
        f"tapped: {str(tapped).lower()}, linked: false, attacking: None, "
        f"counters: &[{', '.join(counters)}], changed: &[], attacking_if: None }})"
    )


def graveyard_return(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if (
            build.cost_types
            and build.in_graveyard
            and code.fields.get("origin") == "Graveyard"
            and code.fields.get("destination") == "Battlefield"
            and code.fields.get("target") == SELF
        ):
            return return_itself(code, build)
        return previous(code, build)

    return read


def equips(previous: Reader) -> Reader:
    """The effect of "Equip—[cost]", whose `Attach` names no attachment: this Equipment,
    attached to target creature you control (CR 702.6a)."""

    def read(code: Node, build: Build) -> str:
        unread = {k: v for k, v in EQUIP_EFFECT.items() if k != "type"}
        if (
            build.cost_types
            and build.description.startswith("Equip\N{EM DASH}")
            and code.fields == unread
        ):
            for field in unread:
                code.take(field)
            build.add_target("TargetSpec::permanent(creature_you_control())")
            return "attach(this(), target())"
        return previous(code, build)

    return read


def reduction(value: object, build: Build, link: Link) -> None:
    """Power-up's own reduction, which `.power_up()` says."""
    node = activated_link("cost_reduction", link)
    if node.get("ability_tag") != {"type": "PowerUp"} or value != POWER_UP_REDUCTION:
        raise Unsupported(
            "ability.cost_reduction: unsupported outside power-up",
            "ability.cost_reduction",
        )


ABILITY_FIELDS.register("activation_zone", zone)
ABILITY_FIELDS.register("ability_tag", keyword)
ABILITY_FIELDS.register("cost_reduction", reduction)
ABILITY_FIELDS.register("consumes_source", consumes)
EFFECTS.readers["ChangeZone"] = graveyard_return(EFFECTS.reader("ChangeZone"))
EFFECTS.readers["Attach"] = equips(EFFECTS.reader("Attach"))
