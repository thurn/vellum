"""`xmage_start.life_setup`: when a setup's life is given back to XMage's players."""

from typing import cast

from vellum_tools import xmage_start
from vellum_tools.card_facts import Cards
from vellum_tools.xmage_java import Json


class StepTriggers:
    """A card store whose every card has a main-phase trigger."""

    def abilities(self, card: str, face: int = 0) -> list[Json]:
        return [{"kind": "Triggered", "trigger": "MainPhase"}]


def lines(step: str) -> list[str]:
    setup: Json = {
        "turn": 3,
        "step": step,
        "players": [
            {"life": 20, "battlefield": [{"card": "Saga"}]},
            {"life": 20, "battlefield": []},
        ],
    }
    player = ["playerA", "playerB"].__getitem__
    return xmage_start.life_setup(setup, 3, player, cast(Cards, StepTriggers()))


def test_a_draw_step_setup_gets_its_life_back_in_a_step_xmage_plays() -> None:
    """XMage skips its first turn's draw step, so a command queued there never runs and
    XMage fails the scenario with "must have 0 actions"."""
    found = lines("Draw")
    assert len(found) == 2
    assert all("PhaseStep.PRECOMBAT_MAIN" in line for line in found)


def test_a_main_phase_setup_gets_its_life_back_at_its_own_step() -> None:
    assert all("PhaseStep.PRECOMBAT_MAIN" in line for line in lines("PrecombatMain"))
