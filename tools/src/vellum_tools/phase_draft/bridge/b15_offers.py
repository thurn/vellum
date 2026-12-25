"""Offers and "unless" payments that the readers before this one refused.

- A trigger's `unless_pay` moves onto its `execute` for every trigger mode, where
  `b13_unless` reads it.
- "You may draw a card unless that player pays {4}": the payment is offered first, and
  the "may" is inside what it prevents (CR 118.12a).
"""

from __future__ import annotations

import copy
import dataclasses
import re
from typing import cast

from ..build import Ability, Build, Link
from ..node import Json, Node
from ..registry import ABILITY_FIELDS, TRIGGER_LISTS, AbilityFieldReader, Wrapper
from ..triggers import abilities
from . import b13_unless, b14_unless

MAY_UNLESS: re.Pattern[str] = re.compile(r"\byou may [^.]+? unless ", re.IGNORECASE)


def moved_payments(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    """The first trigger with its own `unless_pay`, read with it on its `execute`."""
    for index, node in enumerate(nodes):
        payment = node.fields.get("unless_pay")
        execute = node.fields.get("execute")
        if payment is None or not isinstance(execute, dict):
            continue
        inner = cast(Json, execute)
        described = str(node.fields.get("description"))
        if (
            inner.get("unless_pay") is not None
            or inner.get("sub_ability") is not None
            # `b13_unless.on_execute` marks what "it" is here.
            or b13_unless.IT_IS_THIS.match(described)
        ):
            continue
        raw = copy.deepcopy(node.fields)
        del raw["unless_pay"]
        raw["execute"] = {**copy.deepcopy(inner), "unless_pay": payment}
        return {index}, abilities(raw, build)
    return None


unless_before: AbilityFieldReader = ABILITY_FIELDS.reader("unless_pay")


def unless_pay(value: object, build: Build, link: Link) -> Wrapper:
    raw = cast(Json, link.raw)
    offered = (
        raw.get("optional") is True
        and link.next is None
        and MAY_UNLESS.search(build.description) is not None
    )
    if not offered:
        return cast(Wrapper, unless_before(value, build, link))
    required = dataclasses.replace(link, raw={**raw, "optional": False})
    paid: Wrapper = cast(Wrapper, unless_before(value, build, required))

    def wrap(expression: str) -> str:
        build.chose_itself = True
        return paid(f"may(you(), &{expression})")

    return wrap


ABILITY_FIELDS.readers["unless_pay"] = unless_pay
TRIGGER_LISTS.add(moved_payments)
# `b14_unless` reads the payments that `Effect::Unless` cannot charge first.
assert b14_unless
