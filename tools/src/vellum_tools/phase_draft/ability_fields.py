"""The fields of an ability node that only `ABILITY_FIELDS` readers know.

`compose.ability` reads the fields every ability has. A field that changes one instruction,
such as an "unless" payment, has a reader of its own in `registry.ABILITY_FIELDS`.
"""

from __future__ import annotations

from dataclasses import dataclass

from .build import Build, Link
from .node import Node, Unsupported, items
from .registry import ABILITY_FIELD_ORDER, ABILITY_FIELDS, OnAbility, Wrapper

# Fields that Phase writes on every ability, with the value that changes nothing.
UNSET: dict[str, object] = {"target_prompt": None, "forward_result": False}


@dataclass(frozen=True)
class Wrappers:
    """What an ability's fields add around its instruction, innermost first, each with the
    field it comes from."""

    parts: tuple[tuple[str, Wrapper], ...] = ()
    # What fields add to the activated ability itself (`OnAbility`).
    on_ability: tuple[OnAbility, ...] = ()

    def activated(self, payment: str) -> str:
        """The expression that starts an activated ability with the cost `payment`."""
        builders = [each.builder for each in self.on_ability if each.builder]
        if len(builders) > 1:
            raise Unsupported("ability: two builders", "ability.ability_tag@builder")
        start = builders[0](payment) if builders else f"Ability::activated({payment})"
        return start + self.suffix()

    def suffix(self) -> str:
        return "".join(each.suffix for each in self.on_ability)

    def uncovered(self, restricted: object) -> object:
        """The activation restrictions that no builder says, which must include every one
        a builder does."""
        covered = [entry for each in self.on_ability for entry in each.covers]
        if not covered:
            return restricted
        left = list(items(restricted if restricted is not None else []))
        for entry in covered:
            if entry not in left:
                raise Unsupported(
                    "ability.activation_restrictions: the keyword's own is missing",
                    "ability.activation_restrictions@keyword",
                )
            left.remove(entry)
        return left or None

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
    on_ability: list[OnAbility] = []
    for key in ABILITY_FIELD_ORDER:
        if key not in ABILITY_FIELDS or key not in node.fields:
            continue
        value = node.take(key)
        if value is None:
            continue
        wrapper = ABILITY_FIELDS.reader(key)(value, build, link)
        if isinstance(wrapper, OnAbility):
            on_ability.append(wrapper)
        elif wrapper is not None:
            parts.append((key, wrapper))
    return Wrappers(tuple(parts), tuple(on_ability))
