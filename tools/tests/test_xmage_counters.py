"""XMage's commands for counters a cost takes from among permanents."""

import pytest

from vellum_tools.xmage_counters import commands
from vellum_tools.card_facts import Unsupported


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
