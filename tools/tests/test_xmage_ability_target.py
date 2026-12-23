"""An ability that targets an ability on the stack, as XMage's test player names its target."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools.card_facts import Unsupported
from vellum_tools.xmage_retarget import ability_target

CAMERA = "Copier"
SORCERER = "Pinger"


def named(target_kind: str, stack: list[dict[str, Any]], card: str) -> str:
    """How `card` is named as the target of the Copier's ability, on top of `stack`."""
    ability = {"kind": "Activated", "targets": [{"kind": target_kind}]}
    exporter = SimpleNamespace(cards=SimpleNamespace(abilities=lambda _: [ability]))
    position = SimpleNamespace(
        stack=[*stack, {"name": CAMERA, "spell": False}], object_name=lambda name: name
    )
    return ability_target(cast(Any, exporter), cast(Any, position), CAMERA, card)


def test_a_targeted_ability_is_named_by_its_source_and_prefix() -> None:
    stack = [{"name": SORCERER, "spell": False}]
    assert named("Ability", stack, SORCERER) == f"{SORCERER}\tstack ability ("
    assert named("Permanent", stack, SORCERER) == SORCERER


def test_two_abilities_of_one_source_cannot_be_told_apart() -> None:
    stack = [{"name": SORCERER, "spell": False}] * 2
    with pytest.raises(Unsupported):
        named("Ability", stack, SORCERER)
