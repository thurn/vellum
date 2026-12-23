"""Changes to a sub-ability chain that a fold needs before it can read it."""

from __future__ import annotations

from typing import cast

from .node import Json


def without_if_you_do(child: object) -> object:
    """A chain without the "if you do" that Phase repeats on a later link of it: the
    condition on the chain's first link already covers the whole chain."""
    if not isinstance(child, dict):
        return child
    link = dict(cast(Json, child))
    condition = link.get("condition")
    if isinstance(condition, dict) and cast(Json, condition).get("type") == "IfYouDo":
        link["condition"] = None
    link["sub_ability"] = without_if_you_do(link.get("sub_ability"))
    return link
