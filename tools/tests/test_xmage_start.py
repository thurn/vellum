"""`xmage_start.life_setup`: when a setup's life is given back to XMage's players."""

from typing import cast

import pytest

from vellum_tools import xmage_start
from vellum_tools.card_facts import Cards, Unsupported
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


def test_a_setup_neither_day_nor_night_with_a_sage_on_the_battlefield_is_unsupported() -> (
    None
):
    """XMage enters the Sage as it places it, so it is day when the scenario starts."""
    setup: Json = {
        "players": [
            {"battlefield": [{"card": "Firmament Sage"}]},
            {"battlefield": []},
        ]
    }
    oracle = {
        "Firmament Sage": "If it's neither day nor night, it becomes day as this creature enters."
    }
    with pytest.raises(Unsupported, match="Firmament Sage"):
        xmage_start.refuse_day_made_by_setup(setup, oracle)
    xmage_start.refuse_day_made_by_setup({**setup, "day_night": "night"}, oracle)


class FourthTurnCards:
    """A card store whose every card waits for its player's fourth turn."""

    faces: dict[str, list[Json]] = {"Spider": []}

    def cast_condition(self, card: str, face: int) -> str | None:
        return "during your first, second, or third turns of the game"


def test_each_player_has_begun_the_turns_before_the_setup() -> None:
    """XMage counts from the setup's turn, so on turn 5 a card that waits for its player's
    fourth turn would wait two turns too long."""
    setup: Json = {
        "turn": 5,
        "active": 0,
        "step": "PrecombatMain",
        "players": [{"hand": ["Spider"]}, {"hand": []}],
    }
    player = ["playerA", "playerB"].__getitem__
    cards = cast(Cards, FourthTurnCards())
    first, second = xmage_start.turns_setup(setup, 5, player, cards)
    assert "playerA.getId()), 3)" in first
    assert "playerB.getId()), 2)" in second


class OptionalMain:
    """A card store whose every card may do something at its first main phase."""

    def abilities(self, card: str, face: int = 0) -> list[Json]:
        return [
            {
                "kind": "Triggered",
                "trigger": "Step",
                "trigger_step": "PrecombatMain",
                "instructions": [{"kind": "Discard", "may": card == "Optional"}],
            }
        ]


def test_an_optional_trigger_of_the_start_step_is_declined() -> None:
    """XMage asks for it as its first turn reaches the start step, where Vellum's setup has
    the trigger behind it. One that isn't optional asks nothing."""

    def declined(card: str, step: str) -> list[str]:
        setup: Json = {
            "turn": 3,
            "step": step,
            "players": [{"battlefield": [{"card": card}]}, {"battlefield": []}],
        }
        player = ["playerA", "playerB"].__getitem__
        cards = cast(Cards, OptionalMain())
        return xmage_start.decline_start_triggers(setup, 3, player, cards)

    assert declined("Optional", "PrecombatMain") == [
        'setOptionalChoice(playerA, 1, PhaseStep.PRECOMBAT_MAIN, "No");'
    ]
    assert declined("Optional", "Upkeep") == []
    assert declined("Required", "PrecombatMain") == []


class Transformer:
    """A card store whose card asks at each upkeep whether to transform its back face."""

    faces = {"Aang": [{"name": "Aang"}, {"name": "Master"}]}
    oracle = {
        "Aang": "Flying",
        "Master": "Flying\nAt the beginning of each upkeep, you may transform Master.",
    }

    def abilities(self, card: str, face: int = 0) -> list[Json]:
        asks: Json = {"kind": "Transform", "objects": "This", "may": True}
        upkeep: Json = {"trigger_step": "Upkeep", "instructions": [asks]}
        return [upkeep] if face == 1 else []


@pytest.mark.parametrize(
    ("step", "face", "declined"),
    [("PrecombatMain", 1, 1), ("PrecombatMain", 0, 0), ("Upkeep", 1, 0)],
)
def test_an_upkeep_before_the_start_declines_to_transform(
    step: str, face: int, declined: int
) -> None:
    """XMage plays the start turn's upkeep, which the setup of a later step has passed."""
    setup: Json = {
        "step": step,
        "players": [
            {"battlefield": []},
            {"battlefield": [{"card": "Aang", "face": face}]},
        ],
    }
    player = ["playerA", "playerB"].__getitem__
    found = xmage_start.declined_transforms(setup, player, cast(Cards, Transformer()))
    assert found == ["setChoice(playerB, false);"] * declined
