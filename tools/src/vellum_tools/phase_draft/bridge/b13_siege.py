"""Siege battles and split cards with fuse, which need more than each face's abilities.

A Siege's front face lists `Ability::siege()`, its intrinsic ability, which Phase's entry
says nothing to draft: the printed line is reminder text. The defense counters come from
the store's printed defense and the choice of protector from the Siege subtype.

A card with fuse has a third face, `Face::fused(..)`, whose one spell ability has the left
half's targets first and both halves' instructions in resolution order. The halves list no
`CastingOption::Fuse` of their own: the fused face does.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import cast

from ..build import Ability, Build
from ..node import Json, Unsupported
from ..registry import FACE_FINISHERS
from ..target_numbers import shift_targets

SIEGE = "Ability::siege()"
FUSE = "CastingOption::Fuse"
SPELL = "Ability::spell()"


def finish(face: Json, abilities: list[Ability], build: Build) -> list[Ability]:
    """The face's abilities with its intrinsic one first, and without a half's fuse."""
    if FUSE in build.casting:
        build.casting.remove(FUSE)
    subtypes = str(face.get("type_line", "")).partition(" — ")[2]
    if "Siege" in subtypes.split():
        return [Ability(SIEGE), *abilities]
    return abilities


FACE_FINISHERS.add(finish)


@dataclass(frozen=True)
class Half:
    """One drafted half of a card with fuse."""

    name: str
    # Its `Printed::<Face>` expression.
    expression: str
    abilities: tuple[Ability, ...]
    build: Build


def refuse(half: Half, what: str) -> Unsupported:
    return Unsupported(f"fuse: {half.name} has {what}", f"layout:fuse.{what}")


def spell(half: Half) -> Ability:
    """The half's one spell ability, which is all the fused spell can join."""
    build = half.build
    for what, present in (
        ("casting", build.casting),
        ("additional_cost", build.additional),
        ("cast_condition", build.cast_condition),
        ("keywords", build.flags),
        ("delayed", build.delayed),
    ):
        if present:
            raise refuse(half, what)
    if len(half.abilities) != 1 or half.abilities[0].builder != SPELL:
        raise refuse(half, "not_one_spell_ability")
    return half.abilities[0]


def fused(card: str, left: Half, right: Half) -> list[str]:
    """The faces of the card: both halves and the fused one. `card` is the card's
    `Card::<Name>` constant.

    Each half is written out twice rather than named by a `const`: a `const` cannot borrow
    the card-local `static` of a token that a half creates.
    """
    first, second = spell(left), spell(right)
    effects = list(first.effects)
    for effect in second.effects:
        moved = shift_targets(effect, len(first.targets), right.build, absolute=True)
        if first.targets and moved is None:
            raise refuse(right, "target_numbering")
        effects.append(effect if moved is None else moved)
    # A shifted effect may need a `use`, which the right half's build now holds.
    joined = Ability(SPELL, tuple(effects), tuple([*first.targets, *second.targets]))
    face = (
        f"Face::fused({card}, &{left.expression}, &{right.expression}, &[\n"
        f"    {joined.expression()},\n])"
    )
    return [left.expression, right.expression, face]
