"""Attack triggers that count the creatures declared, read from Phase's trigger conditions."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import triggers

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b2-attackers-count.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def node(card: str) -> dict[str, object]:
    """The card's one trigger that counts attackers."""
    found = [
        t
        for t in CARDS[card]["triggers"]  # type: ignore[union-attr]
        if t["condition"] is not None
    ]
    assert len(found) == 1, card
    return copy.deepcopy(found[0])


def build(card: str) -> phase_draft.Build:
    oracle = str(CARDS[card]["oracle_text"])
    return phase_draft.Build(oracle_lines=oracle.splitlines())


def read(card: str, value: dict[str, object] | None = None) -> str:
    """The expression the card's trigger drafts to."""
    return triggers.triggered(value or node(card), build(card)).expression()


def rejected(card: str, value: dict[str, object] | None = None) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        read(card, value)
    return raised.value.node_kind


def test_battalion_is_this_creature_and_two_others_with_its_word() -> None:
    assert read("Boros Elite").startswith(
        "Ability::triggered(&Trigger::BATTALION).battalion().effect("
    )


def with_draw(card: str) -> dict[str, object]:
    """The card's trigger with Glimmer Lens's "draw a card" for its effect, whose own reader
    is not this module's."""
    value = node(card)
    value["execute"] = node("Glimmer Lens")["execute"]
    # The text says the new effect, so that no clause of the old one, such as a delayed
    # "at end of combat", is left for the draw to drop.
    opening = str(value["description"]).partition(", ")[0]
    value["description"] = f"{opening}, draw a card."
    return value


def test_a_named_creature_and_one_other_has_no_ability_word() -> None:
    assert read(
        "Arthur, Marigold Knight", with_draw("Arthur, Marigold Knight")
    ).startswith(
        "Ability::triggered(&Trigger::attacks_with(Subject::This,"
        " Declared::at_least(2), Players::You)).effect("
    )


def test_equipped_creature_and_one_other() -> None:
    assert read("Glimmer Lens") == (
        "Ability::triggered(&Trigger::attacks_with(Subject::AttachedTo,"
        " Declared::at_least(2), Players::You)).effect(&draw(you(), 1))"
    )


def test_you_attack_with_three_or_more_creatures() -> None:
    assert read("Armasaur Guide").startswith(
        "Ability::triggered(&Trigger::attack_with(Players::You, creature(),"
        " Declared::at_least(3))).target("
    )


def test_two_or_more_creatures_attack_is_any_players() -> None:
    assert read("Argent Dais", with_draw("Argent Dais")).startswith(
        "Ability::triggered(&Trigger::attack_with(Players::EachPlayer, creature(),"
        " Declared::at_least(2))).effect("
    )


def test_a_creature_named_by_filter_is_rejected() -> None:
    value = node("Boros Elite")
    value["valid_card"] = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": "You",
        "properties": [],
    }
    assert rejected("Boros Elite", value) == "valid_card:Typed@MinCoAttackers"


def test_another_scope_of_attackers_declared_is_rejected() -> None:
    value = node("Armasaur Guide")
    value["condition"] = {
        "type": "AttackersDeclaredMin",
        "scope": "Opponent",
        "minimum": 3,
    }
    assert rejected("Armasaur Guide", value) == "condition.scope"


def test_creatures_you_control_attacking_a_player_is_rejected() -> None:
    assert rejected("Horn of the Mark") == "trigger.valid_card"
