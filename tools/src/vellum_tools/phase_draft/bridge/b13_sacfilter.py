"""What a cost or an instruction may take: "sacrifice another creature", "sacrifice an
artifact or creature" and "Discard a land card".

A `Sacrifice` instruction's filter is one `Typed` node, or an `Or` of them, read as
`Filter::AnyOf`. Its alternatives must agree on who sacrifices and on "another", which is
`sacrifice_another` and is said of one permanent that you sacrifice. A discard cost's filter
names card types and subtypes, and the Oracle cost must say exactly those words.

"Discard a card at random" stays rejected: the engine takes `CostPart::DiscardAtRandom` only
in a ward cost.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build
from ..cost_words import SUBTYPE, confirm, confirm_either
from ..node import TYPES, Json, Node, Unsupported, items, node_kind, tag
from ..registry import PROPERTIES, SACRIFICERS
from ..targets import filter_of

Member = tuple[set[str], set[str], set[str]]


def refused(why: str, field: str = "properties") -> Unsupported:
    return Unsupported(
        f"target.{field}: {why} on Sacrifice", f"effect:Sacrifice.{field}"
    )


def alternative(value: object, build: Build) -> tuple[str, bool, object]:
    """One `Typed` alternative: its filter, whether it says "another", and its controller."""
    node = Node(value, "target")
    node.expect("type", "Typed", required=True)
    properties = items(node.fields.get("properties", []))
    others = [entry for entry in properties if tag(entry) == "Another"]
    for entry in properties:
        if tag(entry) == "InZone":
            raise refused("unsupported InZone")
        if isinstance(entry, dict) and entry.get("value") == "StackSpell":
            raise refused("unsupported stack property")
    node.fields["properties"] = [
        entry for entry in properties if tag(entry) != "Another"
    ]
    controller = node.take("controller")
    code = filter_of(node, build)
    node.finish()
    return code, bool(others), controller


def sacrifice_another_or_either(value: object, count: int, build: Build) -> str | None:
    """A `Sacrifice` instruction that says "another" or "A or B", or None for any other,
    which `effects_zones.sacrifice` reads."""
    fields = cast(Json, value) if isinstance(value, dict) else {}
    kind = fields.get("type")
    if kind == "Or":
        node = Node(fields, "target")
        node.take("type")
        branches = items(node.take("filters"))
        node.finish()
        if len(branches) < 2:
            raise refused("an Or of fewer than two", "filters")
    elif kind == "Typed" and any(
        tag(entry) == "Another" for entry in items(fields.get("properties", []))
    ):
        branches = [fields]
    else:
        return None
    read = [alternative(dict(cast(Json, branch)), build) for branch in branches]
    codes = [code for code, _, _ in read]
    other = {another for _, another, _ in read}
    controllers = {str(controller) for _, _, controller in read}
    if len(other) != 1:
        raise refused("another on some alternatives")
    if len(controllers) != 1:
        raise refused("alternatives of different controllers", "controller")
    controller = read[0][2]
    filter_code = (
        codes[0] if len(codes) == 1 else f"Filter::AnyOf(&[{', '.join(codes)}])"
    )
    everyone = build.scope.all_players
    if everyone and (other == {True} or controller is not None):
        raise refused("unsupported player_scope", "controller")
    if other == {True}:
        if count != 1:
            raise refused("another of several")
        if controller not in (None, "You"):
            raise refused("another of another player", "controller")
        instruction = (
            r"(?:(?:^|[.:—] |, (?:then )?)(?:you (?:may )?)?|\byou may )"
            r"sacrifice another\b"
        )
        if not re.search(instruction, build.description, re.IGNORECASE):
            raise refused("where the text does not say you sacrifice another")
        return f"sacrifice_another(you(), {filter_code})"
    if controller is None:
        players = everyone or "you()"
    else:
        players = SACRIFICERS.reader(controller)(build, count)
    return f"sacrifice_chosen({players}, {filter_code}, {count})"


def card_filter(value: object, build: Build) -> tuple[str, Member]:
    """One `Typed` alternative of a discard cost: its filter and the words it needs."""
    node = Node(value, "cost filter")
    node.expect("type", "Typed", required=True)
    nouns: set[str] = {"Card"}
    subtypes: set[str] = set()
    filters: list[str] = []
    for entry in items(node.take("type_filters")):
        if isinstance(entry, str) and entry in TYPES:
            nouns.add(entry)
            filters.append(f"Filter::Types({TYPES[entry]})")
        elif isinstance(entry, dict) and set(cast(Json, entry)) == {"Subtype"}:
            subtype = cast(Json, entry)["Subtype"]
            if not isinstance(subtype, str) or not SUBTYPE.match(subtype):
                raise Unsupported(
                    f"cost filter.type_filters: unsupported {entry!r}",
                    "cost_filter.type_filters",
                )
            subtypes.add(subtype)
            filters.append(f"Filter::Subtype(Subtype::{subtype})")
        elif entry != "Card":
            raise Unsupported(
                f"cost filter.type_filters: unsupported {entry!r}",
                "cost_filter.type_filters",
            )
    for entry in items(node.take("properties", [])):
        kind = tag(entry)
        if entry == {"type": "Historic"}:
            nouns.add("Historic")
            filters.append(PROPERTIES.reader(kind)(Node({}, "cost filter"), build))
            continue
        raise Unsupported(
            f"cost filter.properties: unsupported {kind}",
            node_kind("cost_filter", kind),
        )
    node.expect("controller", None)
    node.finish()
    if not filters:
        raise Unsupported("cost filter: any card", "cost_filter.type_filters")
    code = filters[0] if len(filters) == 1 else f"Filter::All(&[{', '.join(filters)}])"
    return code, (nouns, set(), subtypes)


def discard_filtered(value: object, build: Build) -> str:
    """The `CostPart` of "Discard a land card" or "Discard a Spirit or Arcane card"."""
    if tag(value) == "Or":
        node = Node(value, "cost filter")
        node.take("type")
        read = [card_filter(branch, build) for branch in items(node.take("filters"))]
        node.finish()
        if len(read) < 2:
            raise Unsupported("cost: an Or of fewer than two", "cost_filter.filters")
        members = [member for _, member in read]
        confirm_either(build, "Discard", 1, members, False, "cost filter")
        code = f"Filter::AnyOf(&[{', '.join(code for code, _ in read)}])"
    else:
        code, (nouns, extra, subtypes) = card_filter(value, build)
        confirm(build, "Discard", 1, nouns, extra, subtypes, False, "cost filter")
    return f"CostPart::discard({code})"
