"""XMage's commands for a cost whose X counts or adds up the chosen objects."""

from types import SimpleNamespace
from typing import cast

from vellum_tools.card_facts import Json
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_chosen_x import answered, exile
from vellum_tools.xmage_trace import Position

END = "setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, TestPlayer.CHOICE_SKIP);"


def test_artifacts_of_a_total_mana_value_end_once_after_the_last() -> None:
    lines: list[str] = []
    exporter = cast(
        Exporter,
        SimpleNamespace(
            lines=lines, emit=lines.append, at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN"
        ),
    )
    position = cast(Position, SimpleNamespace(object_name=lambda card: card))
    for card in ("Leonin Scimitar", "Portable Hole", None):
        exile(exporter, "playerA", position, card)
    assert lines == [
        'setChoice(playerA, "Leonin Scimitar");',
        'setChoice(playerA, "Portable Hole");',
        END,
    ]


def test_one_or_more_cards_of_a_graveyard_are_named_and_then_ended() -> None:
    lines: list[str] = []
    part: Json = {"action": "Exile", "of": "Chosen", "zone": "Graveyard", "at_least": 1}
    exporter = cast(
        Exporter,
        SimpleNamespace(
            lines=lines,
            emit=lines.append,
            at=lambda _: "1, PhaseStep.PRECOMBAT_MAIN",
            cards=SimpleNamespace(abilities=lambda _: [{"cost": {"parts": [part]}}]),
        ),
    )
    position = cast(Position, SimpleNamespace(object_name=lambda card: card))
    for pick in ({"card": "Runeclaw Bear"}, {"card": "Hill Giant"}, {}):
        action: Json = {"kind": "ChooseObject", "pick": pick}
        assert answered(exporter, "playerA", action, position, "Weft", "exile-cost")
    assert lines == [
        'setChoice(playerA, "Runeclaw Bear");',
        'setChoice(playerA, "Hill Giant");',
        END,
    ]
    # Craft's materials have commands of their own.
    part["of"] = "Materials"
    craft: Json = {"kind": "ChooseObject", "pick": {"card": "Runeclaw Bear"}}
    assert not answered(exporter, "playerA", craft, position, "Weft", "exile-cost")
