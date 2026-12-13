"""The readers of act triggers on a player's library (`bridge/b4_act_triggers.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b4_act_triggers.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger(card: str, index: int = 0) -> tuple[dict[str, object], Build]:
    """A copy of the card's trigger node and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    return copy.deepcopy(nodes[index]), build


def test_whenever_you_surveil_reads_as_a_surveil_act() -> None:
    node, build = trigger("dimir spybug")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == "Ability::triggered(&Trigger::surveils(Players::You))"
    assert drafted.effects == ("add_counters(this(), CounterKind::PlusOne, 1)",)


def test_an_opponent_searching_their_library_reads_and_its_scope_is_dropped() -> None:
    node, build = trigger("archivist of oghma")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::searches_library(Players::EachOpponent))"
    )
    assert drafted.effects == ("gain_life(you(), 1)", "draw(you(), 1)")


def test_wan_shi_tongs_search_trigger_reads() -> None:
    node, build = trigger("wan shi tong, librarian", 1)
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::searches_library(Players::EachOpponent))"
    )
    assert drafted.effects == (
        "add_counters(this(), CounterKind::PlusOne, 1)",
        "draw(you(), 1)",
    )


def test_whenever_you_scry_or_surveil_reads_as_both_acts() -> None:
    node, build = trigger("matoya, archon elder")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::scries_or_surveils(Players::You))"
    )


def test_another_set_of_actions_is_rejected() -> None:
    node, build = trigger("river song")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:PlayerPerformedAction.actions"


def test_a_player_the_wording_does_not_name_is_rejected() -> None:
    node, build = trigger("dimir spybug")
    node["valid_target"] = None
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:Surveil.valid_target"


def test_a_scope_over_another_player_is_rejected() -> None:
    node, build = trigger("archivist of oghma")
    node["description"] = (
        "Whenever an opponent searches their library, that player loses 1 life."
    )
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "ability.player_scope"
