"""Checks how the oracles are answered when a permanent exiles two cards from graveyards and enters
as a copy of one of them, as The Mimeoplasm does."""

from __future__ import annotations

from vellum_tools import forge, xmage_devour
from vellum_tools.card_facts import Json
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_java import Export, Faces
from vellum_tools.xmage_trace import Position


def pick(card: str) -> Json:
    return {"action": "Answer", "player": 0, "pick": {"pick": "Card", "card": card}}


def asks(purpose: str) -> Json:
    return {"purpose": purpose}


PURPOSES = ["exile-cost", "exile-cost", "enter-as-copy", "priority"]


def test_xmage_is_told_the_copied_card_and_then_the_other() -> None:
    actions = [pick(card) for card in ("Bears", "Dreadmaw", "Dreadmaw", "Other")]
    entry: Json = {
        "setup": {"turn": 1, "active": 0, "step": "PrecombatMain"},
        "actions": actions,
        "cards": {},
    }
    exporter = Exporter(
        entry, Faces({}, {}, {}, {}, {}), Export("The Mimeoplasm", "pair", "pair")
    )
    exporter.trace = [
        Position.of(
            {
                "turn": 1,
                "step": "PrecombatMain",
                "decider": 0,
                "kind": "ChooseObject",
                "purpose": purpose,
                "stack": [{"name": "The Mimeoplasm", "controller": 0}],
                "flips": [],
                "taps": [],
                "forced": [],
            }
        )
        for purpose in PURPOSES
    ]
    position = exporter.trace[0]

    before = len(exporter.lines)
    assert xmage_devour.answered(exporter, "playerA", exporter.actions[0], position)
    assert exporter.lines[before:] == [
        'setChoice(playerA, "Dreadmaw");',
        'setChoice(playerA, "Bears");',
    ]
    assert {id(a) for a in exporter.actions[:3]} <= exporter.taken
    assert id(exporter.actions[3]) not in exporter.taken


def test_forge_takes_both_picks_as_no_cost() -> None:
    actions = [pick("Bears") for _ in PURPOSES]
    trace = [asks(purpose) for purpose in PURPOSES]
    assert forge.picks_a_pair(actions, trace, 0)
    assert forge.picks_a_pair(actions, trace, 1)
    plain = [asks("exile-cost") for _ in PURPOSES]
    assert not forge.picks_a_pair(actions, plain, 0)
