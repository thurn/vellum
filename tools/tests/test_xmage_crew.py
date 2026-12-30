"""Crew, teamwork and encore costs that XMage asks differently from Vellum."""

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools import keyword_costs, xmage_costs
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_java import Export, Faces
from vellum_tools.xmage_trace import Position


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


def test_encore_for_the_cards_own_mana_cost_uses_the_keyword() -> None:
    parts: list[keyword_costs.Json] = [
        {"action": "ItsManaCost"},
        {"action": "Exile", "of": "This"},
    ]
    kinds = ["CreateCopies", "Modify", "ChangeRule", "Delay"]
    ability: keyword_costs.Json = {"instructions": [{"kind": k} for k in kinds]}
    assert keyword_costs.keyword_cost(ability, {}, parts) == "Encore "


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


def test_paid_teamwork_stops_after_the_creature_pick_that_follows_a_target() -> None:
    card = "Cruel Alliance"
    spell: keyword_costs.Json = {
        "action": "Cast",
        "player": 0,
        "card": card,
        "face": 0,
        "costs": 1,
    }
    target: keyword_costs.Json = {
        "action": "Answer",
        "player": 0,
        "kind": "Target",
        "pick": {"pick": "Card", "card": "Air Elemental"},
    }
    payment: keyword_costs.Json = {
        "action": "Answer",
        "player": 0,
        "kind": "ChooseObject",
        "pick": {"pick": "Card", "card": "Grizzly Bears"},
    }
    start: keyword_costs.Json = {"turn": 1, "active": 0, "step": "PrecombatMain"}
    setup = {
        **start,
        "players": [
            {
                "battlefield": [
                    {"card": "Grizzly Bears"},
                    {"card": "Swooping Protector"},
                ]
            },
            {"battlefield": [{"card": "Air Elemental"}]},
        ],
    }
    face = {
        "name": card,
        # Cruel Alliance has two target specifications. Paying teamwork selects the second.
        "abilities": [
            {
                "kind": "Spell",
                "targets": [
                    {"kind": "Permanent", "count": 1},
                    {"kind": "Permanent", "count": 1},
                ],
            }
        ],
        "casting": [{"bit": 0, "keyword": "Teamwork", "alternative": False}],
    }
    entry: keyword_costs.Json = {
        "setup": setup,
        "actions": [spell, target, payment],
        "cards": {card: {"shape": "Single", "faces": [face]}},
    }
    exporter = Exporter(
        entry, Faces({}, {}, {}, {}, {}), Export(card, "teamwork", "teamwork")
    )
    stack = [{"name": card, "controller": 0, "spell": True}]
    position = {
        **start,
        "decider": 0,
        "stack": [],
        "flips": [],
        "taps": [],
        "forced": [],
    }
    casting = Position.of({**position, "kind": "Priority"})
    aiming = Position.of(
        {**position, "kind": "Target", "purpose": "target", "stack": stack}
    )
    paying = Position.of(
        {**position, "kind": "ChooseObject", "purpose": "crew", "stack": stack}
    )
    exporter.trace = [casting, aiming, paying]

    exporter.cast(spell, casting)
    exporter.index = 1
    exporter.answer(target, aiming)
    exporter.index = 2
    exporter.answer(payment, paying)

    assert [
        line
        for line in exporter.lines
        if line.startswith(("setChoice", "setOptionalChoice", "addTarget"))
    ] == [
        'setChoice(playerA, "Yes");',
        'setChoice(playerA, "Grizzly Bears");',
        "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);",
        'addTarget(playerA, "Air Elemental");',
    ]
