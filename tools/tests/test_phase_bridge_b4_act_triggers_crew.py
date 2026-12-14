"""The readers of crew, saddle and day/night act triggers
(`bridge/b4_act_triggers_crew.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_act_triggers_crew.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger(card: str, index: int = 0) -> tuple[dict[str, object], Build]:
    """A copy of the card's trigger node and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    return copy.deepcopy(nodes[index]), build


def test_this_creature_crewing_reads_and_that_vehicle_is_the_one_crewed() -> None:
    node, build = trigger("speedway fanatic")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == "Ability::triggered(&Trigger::crews(Subject::This))"
    assert drafted.effects == (
        "modify(that_card(), &[Modification::AddKeywords(Keywords::HASTE)], "
        "Duration::EndOfTurn)",
    )


def test_day_becoming_night_reads() -> None:
    node, build = trigger("firmament sage")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == "Ability::triggered(&Trigger::DAY_NIGHT_CHANGES)"
    assert drafted.effects == ("draw(you(), 1)",)


def test_crewing_by_another_creature_is_rejected() -> None:
    node, build = trigger("tiana, angelic mechanic")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:Crews.valid_card"


def test_a_saddle_or_crew_trigger_with_a_condition_phase_drops_is_rejected() -> None:
    node, build = trigger("canyon vaulter")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:SaddlesOrCrews.wording"


def test_becoming_crewed_for_the_first_time_each_turn_is_rejected() -> None:
    node, build = trigger("mighty servant of leuk-o")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:BecomesCrewed.wording"


def test_a_day_trigger_with_a_subject_is_rejected() -> None:
    node, build = trigger("firmament sage")
    node["valid_card"] = {"type": "SelfRef"}
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:DayTimeChanges.valid_card"
