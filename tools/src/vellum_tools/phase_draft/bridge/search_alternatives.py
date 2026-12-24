"""A library search for any one of several kinds of card: "an Island or Swamp card".

Phase states it as a `SearchLibrary` filter `Or` of `Typed` members. It is one
`Filter::AnyOf`, with what every member says ("basic") stated once around it. A search
for one card of each kind has a `selection_constraint` as well, which `search_chain`
rejects.

Phase lowercases the card names of "a card named Festering Newt or Bubbling Cauldron",
so each is read back in the ability's own words.
"""

from __future__ import annotations

import re
from typing import cast

from ... import catalogs
from .. import registry
from ..build import Build
from ..node import Json, Node, Unsupported, items, node_kind
from ..targets import card_names, typed_filters


def joined(constructor: str, filters: list[str]) -> str:
    return (
        f"Filter::{constructor}(&[{', '.join(filters)}])"
        if len(filters) > 1
        else filters[0]
    )


def printed_names(properties: object, build: Build) -> object:
    """A member's `properties`, with each `Named` name as the ability prints it. A name
    that is not there as a whole card name is left for the property reader to reject."""
    if not isinstance(properties, list):
        return properties
    result: list[object] = []
    for value in cast(list[object], properties):
        prop = cast(Json, value) if isinstance(value, dict) else {}
        name = prop.get("name")
        if prop.get("type") == "Named" and isinstance(name, str):
            # "A card named X and/or a card named Y" is one of each, not either.
            if "and/or" in build.description:
                raise Unsupported(
                    "SearchLibrary.filter: one card of each name",
                    "SearchLibrary.filter.and_or",
                )
            found = re.search(
                rf"(?:named | or )((?i:{re.escape(name)}))(?=[,.]| or |$)",
                build.description,
            )
            if found and found[1] in card_names():
                value = {**prop, "name": found[1]}
        result.append(value)
    return result


# The card types whose subtypes no other card type has (CR 205.3).
IMPLIED: tuple[tuple[str, str], ...] = (
    ("artifact-types", "Artifact"),
    ("enchantment-types", "Enchantment"),
    ("land-types", "Land"),
)


def without_implied(type_filters: object) -> object:
    """A member's `type_filters` without the card type its subtype already says: Phase
    writes "an Island card" as a land and an Island."""
    if not isinstance(type_filters, list):
        return type_filters
    entries = cast(list[object], type_filters)
    subtypes = [
        cast(Json, entry).get("Subtype") for entry in entries if isinstance(entry, dict)
    ]
    catalog = Node(catalogs.load()["catalogs"], "catalogs")
    implied = [
        card_type
        for category, card_type in IMPLIED
        if any(name in items(catalog.fields[category]) for name in subtypes)
    ]
    return [entry for entry in entries if entry not in implied]


def alternatives(node: Node, build: Build) -> str:
    values = items(node.take("filters"))
    if len(values) < 2:
        raise Unsupported(
            "SearchLibrary.filter: an Or of fewer than two",
            "SearchLibrary.filter.filters",
        )
    members: list[list[str]] = []
    for value in values:
        member = Node(value, "SearchLibrary.filter.filters")
        if "properties" in member.fields:
            member.fields["properties"] = printed_names(
                member.fields["properties"], build
            )
        tag = member.take("type")
        if tag != "Typed":
            raise Unsupported(
                f"SearchLibrary.filter: an Or member {tag!r}",
                node_kind("SearchLibrary.filter.filters", tag),
            )
        member.expect("controller", None)
        if "type_filters" in member.fields:
            member.fields["type_filters"] = without_implied(
                member.fields["type_filters"]
            )
        _, filters = typed_filters(member, build, cards=True)
        member.finish()
        members.append(filters)
    shared = [f for f in members[0] if all(f in other for other in members[1:])]
    rests = [[f for f in filters if f not in shared] for filters in members]
    # A member with nothing of its own would take in every other one.
    if not all(rests):
        raise Unsupported(
            "SearchLibrary.filter: an Or member that says no more than all do",
            "SearchLibrary.filter.filters",
        )
    either = f"Filter::AnyOf(&[{', '.join(joined('All', rest) for rest in rests)}])"
    return joined("All", [*shared, either])


registry.SEARCH_FILTERS.register("Or", alternatives)
