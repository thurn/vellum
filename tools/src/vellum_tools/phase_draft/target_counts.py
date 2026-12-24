"""How many targets an ability has, from the three fields Phase writes it in."""

from __future__ import annotations

from dataclasses import dataclass

from .node import Node, Unsupported


@dataclass(frozen=True)
class TargetCounts:
    """The least and most targets of an ability that does not have exactly one. `most` is
    None when Phase gives no upper limit."""

    least: int
    most: int | None
    # Whether Phase wrote the range in `multi_target`, and not only the "up to one" flag or
    # a division without a range.
    stated: bool = True
    # What is divided among the targets: the raw `distribute` field, or None.
    distribute: object = None


def read_range(value: object) -> tuple[int | None, int | None]:
    """The `min` and `max` of a `multi_target` field, each None when Phase left it out."""
    node = Node(value, "ability.multi_target")
    least = node.take("min")
    most = node.take("max")
    node.finish()
    if least is not None and (type(least) is not int or least < 0):
        raise Unsupported(
            "ability.multi_target.min: expected a nonnegative integer",
            "ability.multi_target@range",
        )
    if most is not None and (type(most) is not int or most < 1):
        raise Unsupported(
            "ability.multi_target.max: expected a positive integer",
            "ability.multi_target@range",
        )
    return least, most


def target_counts(
    multi_target: object,
    optional_targeting: object,
    distribute: object,
    *,
    kind: object,
    trigger: str,
    parent: bool,
) -> TargetCounts | None:
    """The counts an ability's `multi_target`, `optional_targeting` and `distribute` say, or
    None when it says none of them. The ability's `kind`, its trigger text and whether it is
    a later link of a chain decide which counts are read."""
    if type(optional_targeting) is not bool:
        raise Unsupported(
            "ability.optional_targeting: expected a boolean",
            "ability.optional_targeting",
        )
    if distribute is not None:
        if optional_targeting:
            raise Unsupported(
                "ability.optional_targeting beside distribute",
                "ability.optional_targeting@distribute",
            )
        if multi_target is None:
            return TargetCounts(1, None, stated=False, distribute=distribute)
        least, most = read_range(multi_target)
        return TargetCounts(least or 0, most, distribute=distribute)
    if multi_target is None:
        # "Up to one target": the effect reader reads its target with a limit of one.
        return TargetCounts(0, 1, stated=False) if optional_targeting else None
    if kind != "Spell" or trigger or parent:
        place = "later" if parent else "trigger" if trigger else str(kind)
        raise Unsupported(
            "ability.multi_target: expected a top-level spell",
            f"ability.multi_target@{place}",
        )
    least, most = read_range(multi_target)
    if least != 0 or most not in (1, 2):
        raise Unsupported(
            "ability.multi_target: expected a range of zero to two",
            "ability.multi_target@range",
        )
    # Phase writes "up to one target" as both flags, a range of zero to one.
    if optional_targeting and most != 1:
        raise Unsupported(
            "ability.optional_targeting beside a wider range",
            "ability.optional_targeting@range",
        )
    return TargetCounts(0, most)
