"""The queues XMage uses for card picks during spell and ability resolution."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import (
    xmage_classes,
    xmage_division,
    xmage_forced,
    xmage_piles,
    xmage_take,
)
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


def test_an_activated_ability_can_use_the_target_queue_for_a_graveyard_pick(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda _card, call: call == "targetPlayer.chooseTarget(Outcome.Exile, target,",
    )
    exporter = cast(Exporter, SimpleNamespace(cards=Cards({})))
    assert (
        xmage_take.choice_command(
            exporter, "Scrabbling Claws", "ChooseObject", "choose"
        )
        == "addTarget"
    )


def test_a_singleton_pile_has_a_separate_choice_for_the_card_to_keep(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    name = "Truth or Tale"
    dig = {"kind": "Dig", "take": "OneFromRevealedPileRestBottom"}
    cards = Cards(
        {name: {"faces": [{"name": name, "abilities": [{"instructions": [dig]}]}]}}
    )
    monkeypatch.setattr(
        xmage_classes,
        "uses",
        lambda _card, call: call == "cards to put in the first pile",
    )
    choose_card: Json = {"action": "Answer", "player": 0, "pick": {"card": "Island"}}
    stop: Json = {"action": "Answer", "player": 0, "pick": {"pick": "Done"}}
    pile: Json = {"action": "Answer", "player": 1, "pick": {"pick": "Number", "n": 0}}
    separate = SimpleNamespace(
        purpose="separate-revealed", object_name=lambda card: card
    )
    reveal = cast(
        Position,
        SimpleNamespace(purpose="choose-revealed-pile", stack=[{"name": name}]),
    )
    lines: list[str] = []
    exporter = cast(
        Exporter,
        SimpleNamespace(
            cards=cards,
            look_take=None,
            last_answer=(name, "ChooseUpTo"),
            emit=lines.append,
            player=lambda seat: f"player{'AB'[seat]}",
            actions=[choose_card, stop, pile],
            trace=[separate, separate, reveal],
            index=2,
        ),
    )
    xmage_take.look_take(exporter, "playerA", cast(Position, separate), "Island", name)
    xmage_take.look_take(exporter, "playerA", cast(Position, separate), None, name)
    assert xmage_piles.answered(exporter, "playerB", pile, reveal, reveal.purpose)
    assert lines == [
        'setChoice(playerA, "Island");',
        "setChoice(playerA, TestPlayer.CHOICE_SKIP);",
        'setChoice(playerA, "Island");',
    ]


def test_a_revealed_pick_the_opponent_made_silently_stays_with_the_reveal(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    name = "Karn, Scion of Urza"
    choose = {"kind": "Choose", "player": "EachOpponent", "objects": "RevealedBy"}
    cards = Cards(
        {name: {"faces": [{"name": name, "abilities": [{"instructions": [choose]}]}]}}
    )
    monkeypatch.setattr(
        xmage_classes, "uses", lambda _card, call: call == "opponent.chooseTarget("
    )
    answer: Json = {
        "kind": "ChooseObject",
        "purpose": "choose",
        "player": 1,
        "pick": {"pick": "Card", "card": "Island"},
    }
    spell = cast(Position, SimpleNamespace(stack=[{"name": name, "controller": 0}]))
    after = cast(Position, SimpleNamespace(stack=[], forced=[answer]))
    lines: list[str] = []
    exporter = cast(
        Exporter,
        SimpleNamespace(
            cards=cards,
            may_choose=None,
            scry=None,
            taken=set(),
            cost_choices=set(),
            last_answer=(None, ""),
            actions=[{"action": "Resolve"}, {"action": "AdvanceTo"}],
            trace=[spell, after],
            index=1,
            player=lambda seat: f"player{'AB'[seat]}",
            at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
            emit=lines.append,
        ),
    )
    xmage_forced.forced(exporter, answer, after)
    assert lines == [
        'setOptionalChoice(playerB, 1, PhaseStep.PRECOMBAT_MAIN, "vellum:revealed:Karn, Scion of Urza\\tIsland");'
    ]


def test_divided_counter_targets_can_precede_the_permanent_the_trigger_destroys(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    name = "Rhino, Terrible Trampler"
    ability = {
        "kind": "Triggered",
        "instructions": [
            {"kind": "Destroy", "objects": "Target 0"},
            {"kind": "DistributeCounters", "objects": "Target 1"},
        ],
    }
    cards = Cards({name: {"faces": [{"name": name, "abilities": [ability]}]}})
    monkeypatch.setattr(xmage_classes, "uses", lambda *_: True)
    destroy: Json = {
        "action": "Answer",
        "kind": "Target",
        "player": 0,
        "pick": {"pick": "Card", "card": "Boros Garrison"},
    }
    count: Json = {
        "action": "Answer",
        "kind": "TargetCount",
        "player": 0,
        "pick": {"n": 1},
    }
    grow: Json = {
        "action": "Answer",
        "kind": "Target",
        "player": 0,
        "pick": {"card": "Grizzly Bears"},
    }
    position = cast(
        Position,
        SimpleNamespace(
            stack=[{"name": name, "spell": False}],
            purpose="target",
            forced=[],
            object_name=lambda card: card,
        ),
    )
    lines: list[str] = []
    exporter = cast(
        Exporter,
        SimpleNamespace(
            cards=cards,
            actions=[destroy, count, grow, {"action": "Resolve"}],
            trace=[position] * 4,
            entry={
                "trace": [
                    {},
                    {},
                    {},
                    {},
                    {
                        "kind": "Priority",
                        "counters": [{"card": "Grizzly Bears", "count": 3}],
                    },
                ]
            },
            taken=set(),
            index=0,
            emit=lines.append,
            player=lambda _: "playerA",
        ),
    )
    assert xmage_division.announce_trigger_counters(exporter, destroy, position, name)
    assert lines == [
        'addTargetAmount(playerA, "Grizzly Bears", 3);',
        'addTarget(playerA, "Boros Garrison");',
    ]
    assert exporter.taken == {id(destroy), id(count), id(grow)}
