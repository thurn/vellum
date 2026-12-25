"""The order of the links of a sub-ability chain, and the folds that read a whole one."""

from __future__ import annotations

from typing import cast

from .build import Build
from .node import Json, Node
from .registry import FOLDS, PREFIX_FOLDS, Fold


def without_if_you_do(child: object, kind: str = "IfYouDo") -> object:
    """A chain without the "if you do", or the "when you do" of `kind`, that Phase repeats
    on a later link of it: the condition on the chain's first link already covers the whole
    chain."""
    if not isinstance(child, dict):
        return child
    link = dict(cast(Json, child))
    condition = link.get("condition")
    if isinstance(condition, dict) and cast(Json, condition).get("type") == kind:
        link["condition"] = None
    link["sub_ability"] = without_if_you_do(link.get("sub_ability"), kind)
    return link


def without_repeats(child: object) -> object:
    """A chain under "if you do" without the "if you do" that Phase repeats on the links
    that follow. It stops at a link that offers a choice or a payment of its own, since a
    later "if you do" asks about that one."""
    if not isinstance(child, dict):
        return child
    link = dict(cast(Json, child))
    if link.get("optional") or link.get("unless_pay"):
        return link
    effect = link.get("effect")
    if isinstance(effect, dict) and cast(Json, effect).get("type") == "PayCost":
        return link
    condition = link.get("condition")
    if isinstance(condition, dict) and cast(Json, condition).get("type") == "IfYouDo":
        link["condition"] = None
    link["sub_ability"] = without_repeats(link.get("sub_ability"))
    return link


def split(child: object, span: int, condition: object) -> tuple[object, object]:
    """`child` cut after `span` links: the covered links, without their copies of
    `condition`, and the links after them."""
    if span == 0 or not isinstance(child, dict):
        return None, child
    link = dict(cast(Json, child))
    if condition is not None and link.get("condition") == condition:
        link["condition"] = None
    covered, rest = split(link.get("sub_ability"), span - 1, condition)
    link["sub_ability"] = covered
    return link, rest


def fold(
    body: Node, duration: object, child: object, build: Build
) -> tuple[Fold, str] | None:
    """The first fold in `FOLDS` that accepts a whole sub-ability chain, and the one effect
    it reads the chain as, or None. The chain's first node holds the top ability's `effect` and
    `duration`, whose other fields are already read; each later node is a whole
    sub-ability, `sub_ability` included."""
    if child is None or not FOLDS:
        return None
    chain: list[object] = [{"effect": dict(body.fields), "duration": duration}]
    while isinstance(child, dict):
        chain.append(child)
        child = child.get("sub_ability")
    for reader in FOLDS:
        targets = list(build.targets)
        result = reader([Node(link, "ability") for link in chain], build)
        if result is not None:
            return reader, result
        build.targets = targets
    return None


def prefix_fold(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    """The effect that a reader of `PREFIX_FOLDS` makes of a chain's first links, and the
    chain after them, or None."""
    for reader in PREFIX_FOLDS:
        result = reader(body, duration, child, build, parent)
        if result is not None:
            return result
    return None
