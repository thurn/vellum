"""XMage's commands for counters a cost takes from among permanents."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import xmage_classes
from vellum_tools.card_facts import Json, Unsupported
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_counters import (
    FOR_REDUCTION,
    PURPOSE,
    announced_x,
    commands,
    number_answer,
    queue_number,
)
from vellum_tools.xmage_trace import Position


def test_one_permanent_that_gives_both_counters_is_chosen_once() -> None:
    assert commands("playerA", "1, PhaseStep.X", 2, ["Ornithopter"] * 2) == [
        'setChoice(playerA, "Ornithopter");',
        "setOptionalChoice(playerA, 1, PhaseStep.X, TestPlayer.CHOICE_SKIP);",
        "setChoiceAmount(playerA, 2);",
    ]


def test_two_permanents_give_one_counter_each() -> None:
    assert commands("playerA", "1, PhaseStep.X", 2, ["Iron Spider", "Ornithopter"]) == [
        'setChoice(playerA, "Iron Spider");',
        'setChoice(playerA, "Ornithopter");',
        'setOptionalChoice(playerA, 1, PhaseStep.X, "X=1");',
    ]


def test_counters_left_unasked_are_refused() -> None:
    with pytest.raises(Unsupported):
        commands("playerA", "1, PhaseStep.X", 2, ["Ornithopter"])


def exporter(
    *following: tuple[str, str | None, int | None], lines: list[str] | None = None
) -> Exporter:
    """An export at an activation, with the answers after it: the kind, the purpose and the
    number of each."""
    trace = [SimpleNamespace(purpose=None)]
    actions: list[Json] = [{"action": "Activate"}]
    for kind, purpose, n in following:
        trace.append(SimpleNamespace(purpose=purpose))
        actions.append({"action": "Answer", "kind": kind, "pick": {"n": n}})
    output = lines if lines is not None else []
    return cast(
        Exporter,
        SimpleNamespace(index=0, trace=trace, actions=actions, emit=output.append),
    )


def test_the_announced_x_is_how_many_counters_leave() -> None:
    pick = ("ChooseObject", PURPOSE, None)
    paying = exporter(("X", "x", 2), ("Target", "target", None), pick, pick)
    assert announced_x(paying) == 2


def test_no_counters_leave_for_an_x_of_0() -> None:
    assert announced_x(exporter(("X", "x", 0), ("Target", "target", None))) == 0
    assert announced_x(exporter(("Target", "target", None))) == 0


def test_an_x_paid_without_a_choice_is_refused() -> None:
    with pytest.raises(Unsupported):
        announced_x(exporter(("X", "x", 2), ("Target", "target", None)))


AT = "1, PhaseStep.X"


def test_each_life_bid_after_the_opening_is_a_raise_or_a_pass() -> None:
    bids = [1, 4, 0, 5, 5]
    lines: list[str] = []
    auction = exporter(*[("Mode", "bid-life", bid) for bid in bids], lines=lines)
    position = cast(Position, None)
    for index, bid in enumerate(bids, start=1):
        auction.index = index
        assert queue_number(auction, "playerA", "bid-life", {"n": bid}, position, None)
    assert lines == [
        'setChoice(playerA, "X=1");',
        "setChoice(playerA, true);",
        'setChoice(playerA, "X=4");',
        "setChoice(playerA, false);",
        "setChoice(playerA, true);",
        'setChoice(playerA, "X=5");',
        "setChoice(playerA, false);",
    ]


@pytest.mark.parametrize(
    ("one_or_more", "n", "expected"),
    [
        (True, 2, ["setChoice(playerA, true);", 'setChoice(playerA, "X=2");']),
        (
            True,
            1,
            [
                "setChoice(playerA, true);",
                'setOptionalChoice(playerA, 1, PhaseStep.X, "X=1");',
            ],
        ),
        (True, 0, ["setChoice(playerA, false);"]),
        (False, 0, ['setChoice(playerA, "X=0");']),
    ],
)
def test_a_payment_of_one_or_more_is_offered_before_its_number(
    monkeypatch: pytest.MonkeyPatch, one_or_more: bool, n: int, expected: list[str]
) -> None:
    monkeypatch.setattr(xmage_classes, "pays_one_or_more", lambda _card: one_or_more)
    assert number_answer("playerA", "Localized Destruction", n, AT) == expected
    assert number_answer("playerA", None, n, AT) == [f'setChoice(playerA, "X={n}");']


def test_a_secret_number_names_the_one_opponent_who_guesses(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """XMage asks which opponent guesses even where only one can, and Vellum does not."""
    monkeypatch.setattr(xmage_classes, "uses", lambda name, _: name == "Trap")
    lines: list[str] = []
    exporter = cast(
        Exporter,
        SimpleNamespace(
            emit=lines.append, player=lambda seat: "playerAplayerB"[seat * 7 :][:7]
        ),
    )
    position = cast(
        Position,
        SimpleNamespace(stack=[{"name": "Trap", "controller": 0}], creatures=[0, 0]),
    )
    for who, n in [("playerA", 4), ("playerB", 2)]:
        assert queue_number(exporter, who, "choose-number", {"n": n}, position, None)
    assert lines == [
        'setChoice(playerA, "4");',
        'setChoice(playerA, "PlayerB");',
        'setChoice(playerB, "2");',
    ]


def test_the_counters_that_lower_a_cost_are_an_x_and_then_permanents() -> None:
    lines: list[str] = []
    export = exporter(("ChooseObject", PURPOSE, None), lines=lines)
    position = cast(Position, SimpleNamespace(stack=[]))
    assert queue_number(export, "playerA", FOR_REDUCTION, {"n": 3}, position, None)
    assert lines == ['setChoice(playerA, "X=3");']
    assert export.counters_among == (3, [])


def test_no_counters_removed_for_a_lower_cost_are_only_an_x() -> None:
    lines: list[str] = []
    export = exporter(lines=lines)
    position = cast(Position, SimpleNamespace(stack=[]))
    assert queue_number(export, "playerA", FOR_REDUCTION, {"n": 0}, position, None)
    assert lines == ['setChoice(playerA, "X=0");']


def test_counters_that_lower_a_cost_need_their_picks() -> None:
    position = cast(Position, SimpleNamespace(stack=[]))
    with pytest.raises(Unsupported):
        queue_number(exporter(), "playerA", FOR_REDUCTION, {"n": 1}, position, None)
