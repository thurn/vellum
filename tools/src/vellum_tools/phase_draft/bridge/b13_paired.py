"""Static abilities over two groups, and over a soulbond pair.

Phase names two groups as an `Or` of `Typed` filters. The layers read one set only, so
Vellum says the groups as one filter: the permanents it accepts, the cards and spells it
accepts wherever they are (`Objects::Everywhere`), or the quality an Aura's or Equipment's
host must have.

"Both creatures have vigilance" of soulbond is Phase's `SourceOrPaired`, which is
`Objects::Pair` while this creature is paired.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import MODIFICATIONS, STATIC_MODES, AbilityReader, Reader
from ..statics import layer_condition, modifications
from ..targets import typed_filters

# Imported so that the reader wrapped below is registered, and wrapped, first.
from . import b13_attached

SELF: dict[str, object] = {"type": "SelfRef"}
PAIRED_WORDS: re.Pattern[str] = re.compile(
    r"^As long as [^\"]+? is paired with (?:another|a) creature, "
)
# The zones of Phase's "cards you own that aren't on the battlefield".
ELSEWHERE: frozenset[str] = frozenset(
    {"Library", "Hand", "Graveyard", "Stack", "Exile", "Command"}
)


def reject(why: str, kind: str) -> Unsupported:
    return Unsupported(f"static affected: {why}", f"static_affected:{kind}")


def every(filters: list[str]) -> str:
    if not filters:
        return "Filter::Any"
    return filters[0] if len(filters) == 1 else f"Filter::All(&[{', '.join(filters)}])"


def either(members: list[list[str]]) -> list[str]:
    """The filters of "any of these members", with what all of them ask said once."""
    shared = [f for f in members[0] if all(f in member for member in members)]
    rest = [[f for f in member if f not in shared] for member in members]
    if any(not member for member in rest):
        return shared
    return [f"Filter::AnyOf(&[{', '.join(every(member) for member in rest)}])", *shared]


class Member:
    """One `Typed` member of an `Or`."""

    def __init__(self, value: object, build: Build) -> None:
        node = Node(value, "static_affected")
        node.expect("type", "Typed", required=True)
        properties = items(node.fields.get("properties", []))
        self.attached: str = next(
            (str(tag(p)) for p in properties if tag(p) in b13_attached.ATTACHED),
            "",
        )
        self.other: bool = {"type": "Another"} in properties
        self.zone: str = ""
        rest: list[object] = []
        for prop in properties:
            if tag(prop) in b13_attached.ATTACHED or tag(prop) == "Another":
                continue
            if isinstance(prop, dict) and prop.get("type") == "InZone":
                self.zone = str(prop.get("zone"))
                if self.zone != "Stack":
                    rest.append(prop)
                continue
            rest.append(prop)
        node.fields["properties"] = rest
        _, filters = typed_filters(node, build)
        node.finish()
        self.filters: list[str] = filters


def not_on_battlefield(value: object) -> bool:
    """Whether a member is "cards you own that aren't on the battlefield"."""
    if not isinstance(value, dict) or value.get("controller") is not None:
        return False
    properties = items(value.get("properties", []))
    return (
        len(properties) == 3
        and {"type": "Owned", "controller": "You"} in properties
        and {"type": "RepresentedByCard"} in properties
        and any(
            isinstance(p, dict)
            and p.get("type") == "InAnyZone"
            and frozenset(str(z) for z in items(p.get("zones"))) == ELSEWHERE
            for p in properties
        )
    )


def everything_you_have(values: list[object], build: Build) -> str | None:
    """ "[Creatures] you control ... The same is true for [creature] spells you control and
    [creature] cards you own that aren't on the battlefield.", which Phase writes as three
    members."""
    if len(values) != 3 or not not_on_battlefield(values[2]):
        return None
    cards = values[2]
    assert isinstance(cards, dict)
    filters: list[list[str]] = []
    for value, zone in zip(values, ("Battlefield", "Stack"), strict=False):
        member = Member(value, build)
        if member.zone != zone or member.other or member.attached:
            return None
        filters.append(member.filters)
    owned = Member(
        {**cards, "controller": "You", "properties": []},
        build,
    )
    battlefield = [f for f in filters[0] if not f.startswith("Filter::InZone(")]
    if not battlefield == filters[1] == owned.filters:
        raise reject("different groups on and off the battlefield", "Or.zones")
    return f"Objects::Everywhere({every(battlefield)})"


def groups(value: object, build: Build) -> tuple[str, str | None]:
    """The `Objects` of an `Or`, and the condition its host must meet."""
    node = Node(value, "static_affected")
    node.take("type")
    values = items(node.take("filters"))
    node.finish()
    if (whole := everything_you_have(values, build)) is not None:
        return whole, None
    itself = SELF in values
    members = [Member(v, build) for v in values if v != SELF]
    if not members:
        raise reject("an Or of no group", "Or")
    if any(m.attached for m in members):
        if itself or not all(
            m.attached and not m.other and not m.zone for m in members
        ):
            raise reject("a host or another group", "Or.attached")
        if not b13_attached.SINGULAR.search(build.description):
            raise reject("not one host", "Or.attached")
        promised = b13_attached.promised(build)
        implied = f"Filter::Types(Types::{promised.upper()})" if promised else ""
        host = every(either([[f for f in m.filters if f != implied] for m in members]))
        return "Objects::AttachedTo", f"Condition::Is(Objects::AttachedTo, {host})"
    if len({m.other for m in members}) > 1:
        raise reject("only one group leaves this one out", "Or.Another")
    other = members[0].other
    if any(m.zone not in ("", "Battlefield") for m in members):
        if itself or other:
            raise reject("this object beside cards in a zone", "Or.zones")
        parts = [
            [f for f in m.filters if not f.startswith("Filter::InZone(")]
            + [f"Filter::InZone(Zone::{m.zone or 'Battlefield'})"]
            for m in members
        ]
        return f"Objects::Everywhere({every(either(parts))})", None
    parts = [
        [f for f in m.filters if f != "Filter::InZone(Zone::Battlefield)"]
        for m in members
    ]
    if itself:
        each = ", ".join(every(part) for part in parts)
        return (
            f"permanents(Filter::AnyOf(&[Filter::OneOf(&Objects::This), {each}]))",
            None,
        )
    objects = f"permanents({every(either(parts))})"
    return (f"Objects::Other(&{objects})" if other else objects), None


def layer(node: Node, build: Build, objects: str, condition: str | None) -> Ability:
    """The `LayerSpec` of the node's modifications on `objects`."""
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    parts = modifications(items(node.take("modifications")), build, build.description)
    if not parts:
        raise Unsupported("static.modifications: expected one")
    if node.fields.get("condition") == {"type": "DuringYourTurn"}:
        node.take("condition")
        own = "Some(Condition::TurnOf(Players::You))"
    else:
        own = layer_condition(node, build)
    if condition is not None:
        if own != "None":
            raise reject("a host condition beside another condition", "Or.condition")
        own = f"Some({condition})"
    return Ability(
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: {own}, "
        f"modifications: &[{', '.join(parts)}] }})"
    )


def two_groups(previous: AbilityReader) -> AbilityReader:
    def read(node: Node, build: Build) -> Ability:
        value = node.fields.get("affected")
        kind = tag(value)
        if kind == "Or":
            node.take("affected")
            objects, condition = groups(value, build)
            return layer(node, build, objects, condition)
        if kind == "SourceOrPaired":
            node.expect("affected", {"type": "SourceOrPaired"}, required=True)
            node.expect("condition", {"type": "SourceIsPaired"}, required=True)
            if not PAIRED_WORDS.search(build.description):
                raise reject(
                    f"unsupported wording {build.description!r}", "SourceOrPaired"
                )
            return layer(
                node, build, "Objects::Pair", "Condition::Paired(Objects::This)"
            )
        return previous(node, build)

    return read


def retrace(previous: Reader) -> Reader:
    """Retrace is a modification of its own, not a `Keywords` flag."""

    def read(node: Node, build: Build) -> str:
        if node.fields.get("keyword") == "Retrace":
            node.take("keyword")
            return "Modification::GrantRetrace"
        return previous(node, build)

    return read


MODIFICATIONS.readers["AddKeyword"] = retrace(MODIFICATIONS.readers["AddKeyword"])
STATIC_MODES.readers["Continuous"] = two_groups(STATIC_MODES.readers["Continuous"])
