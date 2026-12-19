"""The readers of batched discard triggers and "until your next end step"
(`bridge/b4_trigger_limits_discards.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.registry import DURATIONS

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_trigger_limits_discards.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger(card: str, index: int = 0) -> tuple[dict[str, object], Build]:
    """A copy of the card's trigger node and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    node = copy.deepcopy(nodes[index])
    assert isinstance(node, dict)
    return node, build


def test_marauding_mako_reads_batched_discard_and_carried_amount() -> None:
    node, build = trigger("marauding mako")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::discards(Players::You).batched())"
    )
    assert drafted.effects == (
        "Effect::AddCounters { objects: this(), kind: CounterKind::PlusOne, count: Amount::Carried }",
    )


def test_inti_second_ability_reads_batched_discard_and_exile_top() -> None:
    node, build = trigger("inti, seneschal of the sun", 1)
    # Full trigger reads the trigger head and ExileTop before stopping at the
    # GrantCastingPermission sub-ability: the text says "until your next end step", and
    # Phase writes `UntilEndOfTurn` for it too, so the reader checks the words.
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(copy.deepcopy(node), build)
    assert raised.value.node_kind == "GrantCastingPermission.wording"
    # Stripping the unimplemented sub-ability confirms the trigger and ExileTop expression.
    execute = node["execute"]
    assert isinstance(execute, dict)
    execute["sub_ability"] = None
    (drafted,) = triggers.abilities(node, Build())
    assert drafted.builder == (
        "Ability::triggered(&Trigger::discards(Players::You).batched())"
    )
    assert drafted.effects == ("exile(top_of_library(&you(), 1))",)


def test_until_your_next_end_step_duration_reads() -> None:
    assert (
        DURATIONS.reader("UntilYourNextEndStep")("UntilYourNextEndStep", Build())
        == "Duration::UntilYourNextEndStep"
    )


def test_unbatched_discarded_all_is_rejected() -> None:
    node, build = trigger("marauding mako")
    node["batched"] = False
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:DiscardedAll.unbatched"


def test_discarded_all_referring_to_those_cards_is_rejected() -> None:
    node, build = trigger("toluz, clever conductor", 1)
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "target:ParentTarget@NoTarget"

    # TriggeredCards is likewise rejected.
    node2, build2 = trigger("toluz, clever conductor", 1)
    execute = node2["execute"]
    assert isinstance(execute, dict)
    effect = execute["effect"]
    assert isinstance(effect, dict)
    effect["target"] = {"type": "TriggeredCards"}
    with pytest.raises(Unsupported) as raised2:
        triggers.abilities(node2, build2)
    assert raised2.value.node_kind == "target:TriggeredCards"


def test_filtered_card_discarded_all_is_rejected() -> None:
    node, build = trigger("mishra, excavation prodigy")
    node["constraint"] = None
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:DiscardedAll.wording"
