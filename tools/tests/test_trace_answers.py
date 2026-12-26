"""An answer one player makes for another, as the oracle exporters script it."""

from __future__ import annotations

import pytest

from vellum_tools.trace_answers import as_their_own


def test_a_controlled_players_choice_is_scripted_as_their_own() -> None:
    action: dict[str, object] = {"player": 1, "kind": "Target"}
    assert as_their_own(action, 0) == {"player": 0, "kind": "Target"}
    assert as_their_own(action, None) == action


@pytest.mark.parametrize("kind", ["Blocker", "BlockTarget"])
def test_a_block_another_player_chooses_stays_the_choosers(kind: str) -> None:
    # Both oracles ask the player who chooses, not the controller of the creatures.
    action: dict[str, object] = {"player": 0, "kind": kind}
    assert as_their_own(action, 1) == {"player": 0, "kind": kind, "chosen_for": 1}
