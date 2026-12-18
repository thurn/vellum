"""The readers of "for the first time each turn" and valiant (`bridge/b4_trigger_limits.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.bridge import b4_trigger_limits

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_trigger_limits.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger(card: str, index: int = 0) -> tuple[object, Build]:
    """A copy of the card's trigger node and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    return copy.deepcopy(nodes[index]), build


def test_valiant_reads_as_a_first_time_target_trigger_with_its_ability_word() -> None:
    node, build = trigger("heartfire hero")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY"
        ".whose(Players::You)).valiant().first_time_each_turn()"
    )
    assert drafted.effects == ("add_counters(this(), CounterKind::PlusOne, 1)",)


def test_the_first_life_gain_each_turn_reads_as_a_first_time_trigger() -> None:
    node, build = trigger("cleric of life's bond", 1)
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::YOU_GAIN_LIFE).first_time_each_turn()"
    )


def test_attended_healers_trigger_and_limit_read_and_only_its_token_is_missing() -> (
    None
):
    node, build = trigger("attended healer")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    # Its 2/2 Cleric token has no record: the test gives the build no store tokens.
    assert raised.value.node_kind == "effect:Token.record"


def test_a_target_trigger_without_you_control_is_rejected() -> None:
    node, build = trigger("angelic cub")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:BecomesTarget.wording"


def test_a_first_time_cast_trigger_is_rejected() -> None:
    node, build = trigger("enigma sphinx avatar")
    assert isinstance(node, dict)
    description = str(node["description"])
    with pytest.raises(Unsupported):
        triggers.abilities(node, build)
    # The limit itself refuses a trigger whose first time the engine keeps no record of.
    build.description = description
    with pytest.raises(Unsupported) as raised:
        b4_trigger_limits.first_time(
            triggers.Node({"type": "OncePerTurn"}, "constraint"),
            build,
            "Ability::triggered(&Trigger::casts(Players::You, Filter::Any))",
        )
    assert raised.value.node_kind == "constraint:OncePerTurn:first-time.casts"
