"""Crew payments that XMage asks in a different order from Vellum."""

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import keyword_costs, xmage_costs


def test_crew_with_an_alternate_cost_still_uses_the_keyword() -> None:
    parts: list[keyword_costs.Json] = [
        {
            "action": "OneOf",
            "one_of": [
                {"parts": [{"action": "Tap", "total_power": 3}]},
                {"parts": [{"action": "RemoveCounter"}]},
            ],
        }
    ]
    assert keyword_costs.keyword_cost({}, {}, parts) == "Crew 3"


@pytest.mark.parametrize("choice", [None, 0, 1])
@pytest.mark.parametrize("forced", [False, True])
def test_alternate_crew_payments(choice: int | None, forced: bool) -> None:
    lines: list[str] = []
    actions: list[keyword_costs.Json] = [{"action": "Activate"}]
    positions: list[Any] = [None]
    expected = []
    if choice is not None:
        positions.append(SimpleNamespace(purpose="cost-choice", forced=[]))
        actions.append({"action": "Answer", "kind": "Mode", "pick": {"n": choice}})
    creature = choice == 0
    card = "Pilot" if creature else "Walker"
    purpose = "crew" if creature else "remove-counters-among"
    answer: keyword_costs.Json = {
        "action": "Answer",
        "kind": "ChooseObject",
        "purpose": purpose,
        "pick": {"card": card},
    }
    if forced:
        actions.append({"action": "Resolve"})
    else:
        actions.append(answer)
    positions.append(
        SimpleNamespace(
            purpose=None if forced else purpose,
            forced=[answer] if forced else [],
            object_name=str,
        )
    )
    taken: set[int] = set()
    exporter = SimpleNamespace(
        index=0,
        actions=actions,
        trace=positions,
        emit=lines.append,
        taken=taken,
        at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
    )
    xmage_costs.crew_picks(
        cast(Any, exporter), "playerA", cast(Any, None), alternate=True
    )
    expected.append(
        "setChoice(playerA, false);" if creature else "setChoice(playerA, true);"
    )
    expected.append(f'setChoice(playerA, "{card}");')
    if creature:
        expected.append(
            "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);"
        )
    assert lines == expected
    assert id(answer) in taken
    if choice is not None:
        assert id(actions[1]) in taken
