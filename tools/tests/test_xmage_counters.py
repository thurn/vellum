"""XMage's commands for counters a cost takes from among permanents."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools.card_facts import Json, Unsupported
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_counters import PURPOSE, announced_x, commands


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


def exporter(*following: tuple[str, str | None, int | None]) -> Exporter:
    """An export at an activation, with the answers after it: the kind, the purpose and the
    number of each."""
    trace = [SimpleNamespace(purpose=None)]
    actions: list[Json] = [{"action": "Activate"}]
    for kind, purpose, n in following:
        trace.append(SimpleNamespace(purpose=purpose))
        actions.append({"action": "Answer", "kind": kind, "pick": {"n": n}})
    return cast(Exporter, SimpleNamespace(index=0, trace=trace, actions=actions))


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
