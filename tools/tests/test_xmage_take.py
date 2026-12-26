"""The last card of a look that puts each card somewhere else, which XMage asks for and Vellum
does not (`xmage_take.pick_down_to_the_last`)."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import xmage_take
from vellum_tools.card_facts import Cards, Json, Unsupported


def queued(library: list[str], picks: list[str], before: list[Json]) -> list[str]:
    then: Json = {"count": 1, "to": "LibraryBottom", "up_to": False}
    look: Json = {"kind": "Dig", "count": 3, "take": {"first": 1, "then": then}}
    ability = {"index": "Own 0", "kind": "Spell", "instructions": [look]}
    cards = Cards({"Look": {"faces": [{"name": "Look", "abilities": [ability]}]}})
    answers = [cast(Json, {"player": 0, "pick": {"card": card}}) for card in picks]
    purposes = ["priority" for _ in before] + ["arrange" for _ in picks] + ["priority"]
    lines: list[str] = []
    exporter: Any = SimpleNamespace(
        cards=cards,
        setup={"players": [{"library": library}]},
        actions=[*before, *answers],
        trace=[SimpleNamespace(purpose=purpose) for purpose in purposes],
        emit=lines.append,
        index=0,
    )
    assert xmage_take.bottoms_second_pick(cards, "Look")
    for i, card in enumerate(picks):
        exporter.index = len(before) + i
        xmage_take.pick_down_to_the_last(exporter, "playerA", "Look", card)
    return lines


CAST: list[Json] = [{"action": "Cast"}, {"action": "Resolve"}]


def test_the_card_left_after_the_last_pick_is_answered_too() -> None:
    three = queued(["Oust", "Island", "Shock", "Bolt"], ["Shock", "Oust"], CAST)
    assert three == [
        'setChoice(playerA, "Shock");',
        'setChoice(playerA, "Oust");',
        'setChoice(playerA, "Island");',
    ]
    two = queued(["Oust", "Island"], ["Island"], CAST)
    assert two == ['setChoice(playerA, "Island");', 'setChoice(playerA, "Oust");']


def test_a_library_that_may_have_changed_is_refused() -> None:
    advance: Json = {"action": "AdvanceTo"}
    with pytest.raises(Unsupported):
        queued(["Oust", "Island"], ["Island"], [advance, *CAST])
