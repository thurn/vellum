"""The queues XMage uses for card picks during spell and ability resolution."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import xmage_classes, xmage_take
from vellum_tools.card_facts import Cards, Json, Unsupported
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_optional import answer_optional_pick
from vellum_tools.xmage_trace import Position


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


@pytest.mark.parametrize(
    ("card", "expected"),
    [("Forest", '"Forest"'), (None, "TestPlayer.TARGET_SKIP")],
)
def test_chain_of_vapor_sacrifice_uses_the_target_queue(
    monkeypatch: pytest.MonkeyPatch, card: str | None, expected: str
) -> None:
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda source, call: source == "Chain of Vapor" and "chooseTarget" in call,
    )
    lines: list[str] = []
    exporter = cast(Exporter, SimpleNamespace(emit=lines.append))
    p = cast(Position, SimpleNamespace(object_name=lambda name: name))
    assert xmage_take.queue_sacrifice_target(
        exporter, "playerB", p, card, "Chain of Vapor"
    )
    assert lines == [f"addTarget(playerB, {expected});"]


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


@pytest.mark.parametrize(
    ("asked", "lines"),
    [("Priority", ["addTarget(playerA, TestPlayer.TARGET_SKIP);"])],
)
def test_a_look_with_no_card_to_take_is_still_declined(
    monkeypatch: pytest.MonkeyPatch, asked: str, lines: list[str]
) -> None:
    take: Json = {"count": 1, "up_to": True}
    look: Json = {"kind": "Dig", "count": 6, "take": take}
    ability = {"index": "Own 0", "kind": "Spell", "instructions": [look]}
    cards = Cards({"Look": {"faces": [{"name": "Look", "abilities": [ability]}]}})
    monkeypatch.setattr(xmage_take.xmage_classes, "uses", lambda card, text: True)
    queue: list[str] = []
    exporter: Any = SimpleNamespace(
        cards=cards,
        trace=[SimpleNamespace(kind="Priority"), SimpleNamespace(kind=asked)],
        emit=queue.append,
        player=lambda seat: "playerA",
        index=0,
    )
    spell: Any = SimpleNamespace(stack=[{"name": "Look", "controller": 0}])
    xmage_take.skip_absent_pick(exporter, spell)
    assert queue == lines


def test_an_opponent_picks_from_the_library_and_the_controller_from_exile(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    reveal: Json = {
        "kind": "Choose",
        "player": "EachOpponent",
        "objects": "RevealedBy",
    }
    exile: Json = {"kind": "Choose", "player": "You", "exile_counter": "Silver"}
    abilities = [{"instructions": [pick]} for pick in (reveal, exile)]
    cards = Cards({"Source": {"faces": [{"name": "Source", "abilities": abilities}]}})
    monkeypatch.setattr(
        xmage_take.xmage_classes,
        "uses",
        lambda card, text: text == "opponent.chooseTarget(",
    )
    exporter: Any = SimpleNamespace(cards=cards)
    p: Any = SimpleNamespace(purpose="choose", stack=[{"controller": 0}])
    assert xmage_take.zone_pick(exporter, "Source", p, 2) == "addTarget"
    assert xmage_take.zone_pick(exporter, "Source", p, 0) == "setChoice"


def test_a_revealed_card_to_name_is_a_target_also_for_a_permanent_that_returns() -> (
    None
):
    cards = Cards({"Arbiter": {"faces": [{"name": "Arbiter"}]}, "Blink": {"faces": []}})
    cards.oracle["Arbiter"] = (
        "As Arbiter enters, each opponent reveals their hand. "
        "You choose the name of a nonland card revealed this way."
    )
    exporter: Any = SimpleNamespace(
        cards=cards, actions=[{"action": "Cast", "card": "Arbiter"}]
    )
    position: Any = SimpleNamespace(purpose="choose", stack=[])
    for source in ("Arbiter", "Blink"):
        assert xmage_take.zone_pick(exporter, source, position, 0) == "addTarget"


def test_a_hand_card_put_on_the_bottom_has_a_separate_yes(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    name = "Fire Prophecy"
    calls = {"chooseUse(", "player.choose(outcome, player.getHand(),"}
    monkeypatch.setattr(
        xmage_classes, "uses", lambda card, call: card == name and call in calls
    )
    ability = {
        "instructions": [
            {"kind": "Choose", "objects": "InZoneOf Hand", "optional": True},
            {"kind": "PutIntoLibrary", "objects": "Those"},
        ]
    }
    facts = Cards({name: {"faces": [{"name": name, "abilities": [ability]}]}})
    position = cast(Position, SimpleNamespace(purpose="put-on-bottom"))
    lines: list[str] = []
    exporter = cast(Exporter, SimpleNamespace(cards=facts, emit=lines.append))
    assert answer_optional_pick(
        exporter, "playerA", position, name, "Yes", position.purpose
    )
    assert lines == ["setChoice(playerA, true);"]
    assert exporter.may_choose == "setChoice"
