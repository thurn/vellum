"""The reader of "Do this only once each turn" (`bridge/b4_trigger_limits_do_once.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.bridge import b4_trigger_limits_do_once

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_trigger_limits_do_once.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

ENTERS = (
    "Ability::triggered(&Trigger::of(TriggerEvent::Enters, "
    "Subject::Another(creature_you_control())))"
)


def constraint(card: str) -> tuple[triggers.Node, Build]:
    """The card's first trigger's constraint node, and a build with its description."""
    entry = CARDS[card]
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    node = nodes[0]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    build.description = str(node["description"])
    return triggers.Node(copy.deepcopy(node["constraint"]), "constraint"), build


def test_an_optional_action_done_once_each_turn_reads_as_the_limit() -> None:
    node, build = constraint("irreverent gremlin")
    assert b4_trigger_limits_do_once.do_once(node, build, ENTERS) == (
        f"{ENTERS}.do_only_once_each_turn()"
    )


def test_the_constraint_and_the_optional_discard_are_read() -> None:
    entry = CARDS["irreverent gremlin"]
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    (drafted,) = triggers.abilities(copy.deepcopy(nodes[0]), Build())
    assert drafted.expression().endswith(
        ".do_only_once_each_turn().effect(&sequence(&[may(you(), &discard(you(), 1)), "
        "if_then(Condition::Did, &draw(you(), 1))]))"
    )


def test_the_colors_of_that_spell_phase_drops_are_rejected() -> None:
    node, build = constraint("ancient cornucopia")
    with pytest.raises(Unsupported) as raised:
        b4_trigger_limits_do_once.do_once(
            node,
            build,
            "Ability::triggered(&Trigger::casts(Players::You, Filter::Colored))",
        )
    assert raised.value.node_kind == "constraint:OncePerTurn:do-once.colors"


def test_the_limit_without_an_optional_action_is_rejected() -> None:
    node, build = constraint("irreverent gremlin")
    build.description = (
        "Whenever another creature you control with power 2 or less enters, "
        "draw a card. Do this only once each turn."
    )
    with pytest.raises(Unsupported) as raised:
        b4_trigger_limits_do_once.do_once(node, build, ENTERS)
    assert raised.value.node_kind == "constraint:OncePerTurn:do-once"
