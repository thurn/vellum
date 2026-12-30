"""An answer one player makes for another, as the oracle exporters script it."""

from __future__ import annotations

import pytest

from vellum_tools.trace_answers import (
    as_their_own,
    xmage_as_their_own,
    xmage_decider,
)


def test_a_controlled_players_choice_is_scripted_as_their_own() -> None:
    action: dict[str, object] = {"player": 1, "kind": "Target"}
    assert as_their_own(action, 0) == {"player": 0, "kind": "Target"}
    assert as_their_own(action, None) == action


@pytest.mark.parametrize("kind", ["Blocker", "BlockTarget"])
def test_a_block_another_player_chooses_stays_the_choosers(kind: str) -> None:
    # Both oracles ask the player who chooses, not the controller of the creatures.
    action: dict[str, object] = {"player": 0, "kind": kind}
    assert as_their_own(action, 1) == {"player": 0, "kind": kind, "chosen_for": 1}


def test_xmage_asks_a_commanded_player_what_their_spell_searches_for() -> None:
    # Opposition Agent's controller is asked in place of the player who searches. The player whom
    # Word of Command had cast the spell that searches is asked themselves.
    action: dict[str, object] = {"player": 0, "kind": "ChooseObject"}
    search: dict[str, object] = {"purpose": "search", "decider": 0, "decides_for": 1}
    assert xmage_as_their_own(action, search) == action
    assert xmage_decider(search) == 0
    commanded = {**search, "commanded": True}
    assert xmage_as_their_own(action, commanded) == {**action, "player": 1}
    assert xmage_decider(commanded) == 1
