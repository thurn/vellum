"""Picks of spells and abilities on the stack to choose new targets for, as XMage takes them."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools.card_facts import Json
from vellum_tools.xmage_retarget import picks_entry

BENDER = "Bender"


def queued(
    picks: list[Json], instruction: str = "RetargetAnyOthers"
) -> list[str] | None:
    """What the picks of Bender's ability queue, or None where one is no such pick."""
    lines: list[str] = []
    cards = SimpleNamespace(
        instruction=lambda _, kind: {"kind": kind} if kind == instruction else None
    )
    exporter = SimpleNamespace(cards=cards, lines=lines, emit=lines.append)
    position = SimpleNamespace(purpose="choose")
    for pick in picks:
        action: Json = {"kind": "ChooseUpTo", "pick": pick}
        if not picks_entry(
            cast(Any, exporter), action, cast(Any, position), BENDER, "playerA"
        ):
            return None
    return lines


SHOCK: Json = {"pick": "Card", "card": "Shock"}
DONE: Json = {"pick": "Done"}


@pytest.mark.parametrize(
    ("picks", "names"),
    [([SHOCK, DONE], ["Shock"]), ([SHOCK, SHOCK], ["Shock"] * 2), ([DONE], [""])],
)
def test_each_pick_is_queued_and_an_end_only_where_nothing_was_picked(
    picks: list[Json], names: list[str]
) -> None:
    assert queued(picks) == [
        f'setChoice(playerA, "vellum:stack-entry:{name}");' for name in names
    ]


def test_a_pick_for_another_effect_is_left_alone() -> None:
    assert queued([SHOCK], instruction="Choose") is None
