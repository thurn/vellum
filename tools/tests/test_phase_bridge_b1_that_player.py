"""Phase's `TriggeringPlayer` target, read from the trigger's Oracle text."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import targets

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1-that-player.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
TRIGGERING_PLAYER = {"type": "TriggeringPlayer"}


def trigger(card: str, mode: str) -> dict[str, object]:
    """The card's trigger of `mode` whose effect names the triggering player."""
    found = [
        t
        for t in CARDS[card]["triggers"]  # type: ignore[union-attr]
        if t["mode"] == mode and "TriggeringPlayer" in json.dumps(t["execute"])
    ]
    assert len(found) == 1, (card, mode)
    return found[0]


def read(card: str, mode: str) -> phase_draft.Target:
    """What the trigger's `TriggeringPlayer` target drafts to."""
    node = trigger(card, mode)
    build = phase_draft.Build(description=str(node["description"]))
    return targets.target(TRIGGERING_PLAYER, build)


def rejected(card: str, mode: str) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        read(card, mode)
    return raised.value.node_kind


def test_an_upkeep_trigger_names_the_active_player() -> None:
    assert read("Copper Tablet", "Phase") == phase_draft.Target(players="that_player()")


def test_a_draw_trigger_names_the_player_who_drew() -> None:
    assert read("Underworld Dreams", "Drawn") == phase_draft.Target(
        players="that_player()"
    )


def test_a_player_attacking_names_the_attacking_player() -> None:
    assert read("Emberwilde Captain", "Attacks") == phase_draft.Target(
        players="that_player()"
    )


def test_an_opponents_creature_dying_names_its_controller() -> None:
    assert read("Massacre Wurm", "ChangesZone") == phase_draft.Target(
        players="Players::ControllerOf(that_card())"
    )


def test_a_creature_attacking_is_rejected() -> None:
    assert rejected("Calculating Lich", "Attacks") == "target:TriggeringPlayer@Attacks"


def test_that_player_after_a_target_player_is_rejected() -> None:
    # "target opponent reveals their hand ... That player discards that card": Phase
    # writes the target as the triggering player.
    assert rejected("Grief", "ChangesZone") == "target:TriggeringPlayer"
    # "At the beginning of your upkeep, ... target player loses 1 life ... that player".
    assert rejected("Necra Sanctuary", "Phase") == "target:TriggeringPlayer"
