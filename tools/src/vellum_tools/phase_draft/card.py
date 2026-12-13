"""A card's own fields: modes, additional costs and casting options or restrictions.

Each function reads its field through `CARD_FIELDS` (a casting option reader is given
one option) and returns the abilities the field
adds, each with the Oracle text it covers. A reader may instead add to the face through
`Build` (`casting`, for one) and return no ability.
"""

from __future__ import annotations

from .build import Ability, Build
from .node import Node, items
from .registry import CARD_FIELDS

__all__ = [
    "CARD_FIELDS",
    "FIELDS",
    "additional_cost",
    "casting_options",
    "casting_restrictions",
    "keys",
    "modal",
    "read",
]

# The card-level fields `draft.phase_candidates` reads, in order.
FIELDS = (
    "non_ability_text",
    "parse_warnings",
    "additional_cost",
    "modal",
    "casting_restrictions",
    "casting_options",
    "strive_cost",
    "solve_condition",
)


def keys(field: str, value: object) -> list[str]:
    """The `CARD_FIELDS` keys a field's value needs: `casting_options:<type>` for each
    casting option, otherwise the field's name."""
    if field != "casting_options" or not isinstance(value, list):
        return [field]
    return [
        f"casting_options:{Node(option, 'casting_options').fields.get('type')}"
        for option in items(value)
    ]


def read(field: str, value: object, build: Build) -> list[tuple[str, Ability]]:
    """The abilities a card-level field adds, with the Oracle text of each."""
    if field == "casting_options":
        return casting_options(value, build)
    return CARD_FIELDS.reader(field)(value, build)


def modal(value: object, build: Build) -> list[tuple[str, Ability]]:
    return read("modal", value, build)


def additional_cost(value: object, build: Build) -> list[tuple[str, Ability]]:
    return read("additional_cost", value, build)


def casting_restrictions(value: object, build: Build) -> list[tuple[str, Ability]]:
    return read("casting_restrictions", value, build)


def casting_options(value: object, build: Build) -> list[tuple[str, Ability]]:
    result: list[tuple[str, Ability]] = []
    for option, key in zip(items(value), keys("casting_options", value), strict=True):
        result.extend(CARD_FIELDS.reader(key)(option, build))
    return result
