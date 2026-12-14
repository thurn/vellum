"""The reader of expend triggers (`bridge/b4_act_triggers_expend.py`), fed Phase's own JSON
for Bark-Knuckle Boxer and Junkblade Bruiser."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_act_triggers_expend.json"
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


def test_junkblade_bruiser_reads_as_expends_4() -> None:
    node, build = trigger("junkblade bruiser")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == "Ability::triggered(&Trigger::expends(Players::You, 4))"
    assert drafted.effects == (
        "modify(this(), &[Modification::ModifyPt(2, 1)], Duration::EndOfTurn)",
    )


def test_bark_knuckle_boxer_trigger_head_reads_past_mana_expend() -> None:
    node, build = trigger("bark-knuckle boxer")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    # The ManaExpend trigger itself is accepted; only Phase's GenericEffect body is unsupported.
    assert "GenericEffect" in str(raised.value)


def test_zero_threshold_is_rejected() -> None:
    node, build = trigger("junkblade bruiser")
    node["expend_threshold"] = 0
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:ManaExpend.expend_threshold"


def test_opponent_valid_target_is_rejected() -> None:
    node, build = trigger("junkblade bruiser")
    node["valid_target"] = {
        "type": "Typed",
        "type_filters": [],
        "controller": "Opponent",
        "properties": [],
    }
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:ManaExpend.valid_target"


def test_mismatched_wording_is_rejected() -> None:
    node, build = trigger("junkblade bruiser")
    node["description"] = (
        "Whenever an opponent expends 4, this creature gets +2/+1 until end of turn."
    )
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:ManaExpend.wording"
