"""`xmage_start.life_setup`: when a setup's life is given back to XMage's players."""

from collections.abc import Callable
from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import xmage_classes, xmage_java, xmage_start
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
    found = lines("PrecombatMain")
    assert all("PhaseStep.PRECOMBAT_MAIN" in line for line in found)
    assert all(".initLife(20)" in line for line in found)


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


def test_only_a_soldier_reveal_is_skipped() -> None:
    """XMage asks which Soldier card to reveal even with none to reveal, and a strict test
    fails on the unanswered question."""
    soldier = (
        "As this land enters, you may reveal a Soldier card from your hand. This land "
        "enters tapped unless you revealed a Soldier card this way."
    )
    assert xmage_start.reveal_skip(soldier, "playerB") == [
        "addTarget(playerB, TestPlayer.TARGET_SKIP);"
    ]
    other = "As this land enters, you may reveal a Forest card from your hand."
    assert xmage_start.reveal_skip(other, "playerB") == []


def test_a_land_that_taps_for_the_chosen_color_is_given_one() -> None:
    """With no color chosen, XMage finds no payable mana at all."""
    land = "As it enters, choose a color.\n{T}: Add one mana of the chosen color."
    wall = "As this creature enters, choose a color."
    assert xmage_start.setup_choice(land, "[choice_skip]") == "White"
    assert xmage_start.setup_choice(wall, "[choice_skip]") == "[choice_skip]"


def test_transformed_setup_places_the_full_card_and_keeps_its_alias() -> None:
    front, back = "Startled Awake", "Persistent Nightmare"
    faces = xmage_java.Faces({front: back}, {}, {}, {}, {})
    cards = Cards(
        {front: {"shape": "Transforming", "faces": [{"name": front}, {"name": back}]}}
    )
    permanent: Json = {"card": front, "face": 1, "tapped": True, "counters": None}
    assert xmage_java.battlefield_card(
        faces, cards, "playerB", permanent, "PrecombatMain", 0
    ) == ['addTransformedCard(playerB, "Startled Awake", null, true);']
    assert xmage_java.battlefield_card(
        faces, cards, "playerA", permanent, "PrecombatMain", 0
    ) == [
        'addTransformedCard(playerA, "Startled Awake", "vellum_tap_playerA_0", false);',
        'tapAtStart(playerA, PhaseStep.PRECOMBAT_MAIN, "vellum_tap_playerA_0");',
    ]


def test_modal_setup_still_places_the_chosen_face() -> None:
    front, back = "Bala Ged Recovery", "Bala Ged Sanctuary"
    faces = xmage_java.Faces({front: back}, {}, {}, {}, {})
    cards = Cards(
        {front: {"shape": "Modal", "faces": [{"name": front}, {"name": back}]}}
    )
    permanent: Json = {"card": front, "face": 1, "tapped": True, "counters": None}
    assert xmage_java.battlefield_card(
        faces, cards, "playerB", permanent, "PrecombatMain", 0
    ) == ['addCard(Zone.BATTLEFIELD, playerB, "Bala Ged Sanctuary", 1, true);']


def test_linked_exile_uses_the_source_alias_and_separate_card_aliases() -> None:
    permanent: Json = {
        "card": "Artifact",
        "face": 0,
        "counters": None,
        "tapped": False,
        "exiled_with": ["Forest", "Forest"],
    }
    commands = xmage_java.battlefield_card(
        xmage_java.Faces({}, {}, {}, {}, {}),
        Cards({}, {}),
        "playerB",
        permanent,
        "PrecombatMain",
        2,
    )
    assert (
        'addCard(Zone.BATTLEFIELD, playerB, "Artifact@vellum_link_playerB_2", 1, false);'
        in commands
    )
    assert (
        'linkExileAtStart(playerB, "vellum_link_playerB_2", '
        '"vellum_link_playerB_2_exiled_0", "vellum_link_playerB_2_exiled_1");'
        in commands
    )
    assert [line for line in commands if line.startswith("addCard(Zone.EXILED")] == [
        'addCard(Zone.EXILED, playerB, "Forest@vellum_link_playerB_2_exiled_0");',
        'addCard(Zone.EXILED, playerB, "Forest@vellum_link_playerB_2_exiled_1");',
    ]


@pytest.mark.parametrize(
    ("counted", "offset"),
    [
        # Dinosaur Headdress, whose materials XMage exiles under the number of the card before it.
        (
            "getZoneChangeCounter(equipment.getMainCard().getId()) - 1",
            "-1, true, false",
        ),
        # Cosmium Catalyst.
        ("getZoneChangeCounter(source.getSourceId()) - 2", "-2, false, false"),
    ],
)
def test_cards_that_crafted_a_permanent_are_exiled_where_its_class_looks(
    monkeypatch: pytest.MonkeyPatch, counted: str, offset: str
) -> None:
    monkeypatch.setattr(xmage_classes, "uses", lambda _card, text: text == counted)
    commands = xmage_start.linked_exile(
        "playerA", "source", ["Forest"], Cards({}, {}), "Crafted"
    )
    assert commands[-1] == (
        f'linkExileAtStartWith(playerA, "source", {offset}, "source_exiled_0");'
    )


def test_vanishing_without_its_reminder_text_gives_time_counters() -> None:
    text = "Vanishing 3\nWhen Idris enters, exile another artifact you control."
    cards = cast(Cards, SimpleNamespace(oracle={"Idris": text}))

    counters = xmage_start.starting_counters(cards, "Idris", None)

    assert counters == (xmage_java.COUNTERS["Time"], 0)


def test_starting_counters_are_worked_out_once_for_each_text(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Every permanent of every exported scenario asks, so a repeat must cost nothing."""
    asked: list[str] = []
    real: Callable[[str, str], int] = xmage_java.entering_counters

    def counted(oracle: str, kind: str) -> int:
        asked.append(kind)
        return real(oracle, kind)

    monkeypatch.setattr(xmage_start, "entering_counters", counted)
    xmage_start._own_entering_counter.cache_clear()
    text = "This land enters with ten ice counters on it."
    cards = cast(Cards, SimpleNamespace(oracle={"Dark Depths": text, "Forest": ""}))

    first = xmage_start.starting_counters(cards, "Dark Depths", None)
    once = len(asked)

    assert first == (xmage_java.COUNTERS["Ice"], 0)
    assert xmage_start.starting_counters(cards, "Dark Depths", None) == first
    assert len(asked) == once
    assert xmage_start.starting_counters(cards, "Forest", None) is None
