"""Phase's JSON nodes, and the error a reader raises for what it cannot express.

Each reader consumes the fields it understands. Unsupported or extra fields
leave that ability for the card writer, including nested fields and sub-abilities.
"""

from __future__ import annotations

from typing import cast

from .. import card_store

Json = card_store.Json


class Unsupported(ValueError):
    """The Phase node contains something this translator cannot express.

    `node_kind` groups the rejection in the coverage report: `<field>:<Tag>` for a Phase
    tag no reader handles, `<path>.<field>` for a field a reader does not accept, and
    blank only where neither applies.
    """

    def __init__(self, message: str, node_kind: str = "") -> None:
        super().__init__(message)
        self.node_kind = node_kind


def node_kind(category: str, tag: object) -> str:
    """A Phase enum tag, ignoring fields carried by a variant."""
    if isinstance(tag, dict) and len(tag) == 1:
        tag = next(iter(cast(Json, tag)))
    return (
        f"{category}:{tag}"
        if isinstance(tag, str)
        and tag not in {"Unknown", "GenericEffect", "Unimplemented"}
        else ""
    )


def is_tag_kind(kind: str) -> bool:
    """Whether a node kind names a Phase tag (`<field>:<Tag>`) rather than a field a
    reader does not accept (`<path>.<field>`)."""
    return ":" in kind


class Node:
    """One Phase object whose fields a reader takes one at a time."""

    def __init__(self, value: object, path: str) -> None:
        if not isinstance(value, dict):
            raise Unsupported(f"{path}: expected a Phase object")
        self.fields: dict[str, object] = dict(cast(Json, value))
        self.path = path

    def take(self, key: str, default: object = None) -> object:
        return self.fields.pop(key, default)

    def field_kind(self, key: str) -> str:
        """The node kind of a field this node's reader does not accept."""
        return f"{self.path.replace(' ', '_')}.{key}"

    def expect(self, key: str, expected: object, *, required: bool = False) -> None:
        actual = self.take(key, None if required else expected)
        if actual != expected:
            group = (
                node_kind(self.path.replace(" ", "_"), actual)
                if key == "type"
                else self.field_kind(key)
            )
            raise Unsupported(f"{self.path}.{key}: unsupported value {actual!r}", group)

    def finish(self) -> None:
        if self.fields:
            key = next(iter(self.fields))
            raise Unsupported(
                f"{self.path}.{key}: unsupported field", self.field_kind(key)
            )


def number(value: object, least: int = 0, most: int = 255) -> int:
    if type(value) is not int or not least <= value <= most:
        raise Unsupported(f"unsupported number {value!r}")
    return value


def fixed(value: object, least: int = 0, most: int = 255) -> int:
    node = Node(value, "amount")
    node.expect("type", "Fixed")
    count = number(node.take("value"), least, most)
    node.finish()
    return count


def items(value: object) -> list[object]:
    if not isinstance(value, list):
        raise Unsupported(f"expected a list, got {value!r}")
    return cast(list[object], value)


def tag(value: object) -> str | None:
    """The `type` of a Phase object, or None for anything else."""
    if isinstance(value, dict):
        kind = cast(Json, value).get("type")
        if isinstance(kind, str):
            return kind
    return None


def color_list(value: object) -> list[object]:
    """A list of colors, which Phase gives plainly or as `{"type": "Fixed", "value": [..]}`."""
    if tag(value) == "Fixed":
        node = Node(value, "colors")
        node.expect("type", "Fixed")
        value = node.take("value")
        node.finish()
    return items(value)


COLORS: dict[str, str] = dict(
    zip(("White", "Blue", "Black", "Red", "Green", "Colorless"), "WUBRGC")
)
BASIC_LAND_COLORS = {
    "Plains": "White",
    "Island": "Blue",
    "Swamp": "Black",
    "Mountain": "Red",
    "Forest": "Green",
}
TYPES: dict[str, str] = {
    name: f"Types::{name.upper()}"
    for name in (
        "Artifact",
        "Battle",
        "Creature",
        "Enchantment",
        "Land",
        "Planeswalker",
    )
}
