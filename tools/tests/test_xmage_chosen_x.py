"""XMage's commands for a cost whose X counts or adds up the chosen objects."""

from types import SimpleNamespace
from typing import cast

from vellum_tools.xmage import Exporter
from vellum_tools.xmage_chosen_x import exile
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
