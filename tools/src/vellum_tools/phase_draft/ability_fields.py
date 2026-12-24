"""The fields of an ability node that only `ABILITY_FIELDS` readers know.

`compose.ability` reads the fields every ability has. A field that changes one instruction,
such as an "unless" payment, has a reader of its own in `registry.ABILITY_FIELDS`.
"""

from __future__ import annotations

from dataclasses import dataclass

from .build import Build, Link
from .node import Node, Unsupported
from .registry import ABILITY_FIELD_ORDER, ABILITY_FIELDS, Wrapper

# Fields that Phase writes on every ability, with the value that changes nothing.
UNSET: dict[str, object] = {"target_prompt": None, "forward_result": False}


@dataclass(frozen=True)
class Wrappers:
    """What an ability's fields add around its instruction, innermost first, each with the
    field it comes from."""

    parts: tuple[tuple[str, Wrapper], ...] = ()

    def around(self, expression: str) -> str:
        for _, wrapper in self.parts:
            expression = wrapper(expression)
        return expression

    def refuse(self, place: str) -> None:
        """Rejects an ability with a wrapper where no single instruction can take it, so
        that none is lost."""
        for field, _ in self.parts:
            raise Unsupported(
                f"ability.{field}: unsupported on this ability ({place})",
                f"ability.{field}@{place}",
            )


def read_fields(node: Node, build: Build, link: Link) -> Wrappers:
    """Reads each remaining field of an ability that has a reader. A field without one stays
    in `node`, whose `finish` rejects it."""
    for key, unset in UNSET.items():
        if key not in ABILITY_FIELDS or node.fields.get(key, unset) == unset:
            node.expect(key, unset)
    parts: list[tuple[str, Wrapper]] = []
    for key in ABILITY_FIELD_ORDER:
        if key not in ABILITY_FIELDS or key not in node.fields:
            continue
        value = node.take(key)
        if value is None:
            continue
        wrapper = ABILITY_FIELDS.reader(key)(value, build, link)
        if wrapper is not None:
            parts.append((key, wrapper))
    return Wrappers(tuple(parts))
