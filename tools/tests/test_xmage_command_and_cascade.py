"""The answers XMage takes for a commander put onto the battlefield from the command zone, and for a
land put there as a player cascades."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools.card_facts import Cards, Json
from vellum_tools.xmage_optional import cascade_land_pick, optional_pick


def test_a_commander_to_put_onto_the_battlefield_is_a_yes_or_no_then_a_choice() -> None:
    instructions = [
        {"kind": "Choose", "objects": "All Command", "optional": True},
        {"kind": "PutOntoBattlefield", "objects": "Those"},
    ]
    ability = {"index": "Own 0", "kind": "Triggered", "instructions": instructions}
    faces: Json = {"Dragon": {"faces": [{"name": "Dragon", "abilities": [ability]}]}}
    exporter: Any = SimpleNamespace(cards=Cards(faces))
    assert optional_pick(exporter, "Dragon") == (True, "setChoice")


@pytest.mark.parametrize(
    ("allows", "source", "card", "lines"),
    [
        (True, "Agent", "Plains", ['setChoice(playerA, "Plains");']),
        (True, "Agent", None, ["setChoice(playerA, TestPlayer.CHOICE_SKIP);"]),
        # A look by a card without cascade, and a game without a card that allows the land.
        (True, "Other", "Plains", []),
        (False, "Agent", "Plains", []),
    ],
)
def test_a_land_put_onto_the_battlefield_during_cascade_is_a_choice(
    allows: bool, source: str, card: str | None, lines: list[str]
) -> None:
    oracle = {"Agent": "Cascade", "Other": "Look at the top card of your library."}
    if allows:
        oracle["Shaman"] = (
            "As you cascade, you may put a land card onto the battlefield."
        )
    emitted: list[str] = []
    exporter: Any = SimpleNamespace(
        faces=SimpleNamespace(oracle=oracle), emit=emitted.append
    )
    position = cast(Any, SimpleNamespace(purpose="look", object_name=lambda name: name))
    handled = cascade_land_pick(
        exporter, "playerA", position, source, "ChooseUpTo", card
    )
    assert (handled, emitted) == (bool(lines), lines)
