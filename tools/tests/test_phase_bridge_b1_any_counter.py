"""Counters of any kind: Phase's `RemoveCounter` effect and cost, and its `CountersGE`
property of one counter, read as Vellum's counter-kind-free vocabulary."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import costs, targets
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import EFFECTS

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1-any-counter.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

ACT: dict[str, object] = CARDS["Heartless Act"]
MODES: list[str] = ACT["modal"]["mode_descriptions"]  # type: ignore[index]


def ability(card: str, index: int) -> dict[str, object]:
    return CARDS[card]["abilities"][index]  # type: ignore[index,return-value]


def effect(card: str, index: int, description: str) -> tuple[str, phase_draft.Build]:
    """The effect of the card's ability at `index`, read with `description` as its text."""
    build = phase_draft.Build(description=description)
    node = Node(dict(ability(card, index)["effect"]), "effect")  # type: ignore[arg-type]
    expression = EFFECTS.reader(node.take("type"))(node, build)
    node.finish()
    return expression, build


def cost(card: str, index: int) -> tuple[str, list[str]]:
    found = ability(card, index)
    build = phase_draft.Build(description=str(found["description"]))
    return costs.cost_parts(found["cost"], build)


def test_heartless_act_removes_up_to_three_counters_of_any_kind() -> None:
    expression, build = effect("Heartless Act", 1, MODES[1])
    assert expression == "remove_up_to_counters(target(), None, 3)"
    assert build.targets == ["TargetSpec::creature()"]


def test_without_up_to_the_same_node_removes_three() -> None:
    expression, _ = effect(
        "Heartless Act", 1, "Remove three counters from target creature."
    )
    assert expression == "remove_any_counters(target(), 3)"


def test_other_wording_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        effect("Heartless Act", 1, "Remove all counters from target creature.")
    assert raised.value.node_kind == "RemoveCounter@wording"


def test_a_creature_with_no_counters_on_it() -> None:
    build = phase_draft.Build(description=MODES[0])
    target = ability("Heartless Act", 0)["effect"]["target"]  # type: ignore[index]
    assert targets.target(target, build).spec == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Not(&with_any_counter())]))"
    )


def test_no_counters_needs_its_oracle_wording() -> None:
    build = phase_draft.Build(description="Destroy target creature.")
    target = ability("Heartless Act", 0)["effect"]["target"]  # type: ignore[index]
    with pytest.raises(phase_draft.Unsupported) as raised:
        targets.target(target, build)
    assert raised.value.node_kind == "properties:CountersGE@no"


def test_loch_mare_removes_a_counter_and_two_counters() -> None:
    assert cost("Loch Mare", 0) == ('mana("{1}{U}")', ["CostPart::remove_any()"])
    assert cost("Loch Mare", 1) == ('mana("{2}{U}")', ["CostPart::remove_any_n(2)"])


def test_any_number_of_storage_counters_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        cost("Bottomless Vault", 0)
    assert raised.value.node_kind == "RemoveCounter.number"


def test_academy_elite_removes_a_counter_from_this_creature() -> None:
    assert cost("Academy Elite", 0) == (
        'mana("{2}{U}")',
        ["CostPart::remove(CounterKind::PlusOne)"],
    )


def test_a_counter_from_a_creature_you_control_is_rejected() -> None:
    # Phase's null `target` hides whose counter goes, so only "from this <type>" is read.
    with pytest.raises(phase_draft.Unsupported) as raised:
        cost("Bolrac-Clan Crusher", 0)
    assert raised.value.node_kind == "RemoveCounter.target"


def falconer_filter(description: str, count: int = 1) -> str:
    affected = dict(CARDS["Abzan Falconer"]["static_abilities"][0]["affected"])  # type: ignore[index]
    affected["properties"] = [
        {**affected["properties"][0], "count": {"type": "Fixed", "value": count}}
    ]
    build = phase_draft.Build(description=description)
    return f"permanents({targets.filter_of(Node(affected, 'target'), build)})"


def test_a_creature_with_a_plus_one_counter_on_it() -> None:
    text = "Each creature you control with a +1/+1 counter on it has flying."
    assert falconer_filter(text) == (
        "permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You), with_counter(CounterKind::PlusOne)]))"
    )


def test_a_plus_one_counter_needs_its_oracle_wording() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        falconer_filter("Each creature you control has flying.")
    assert raised.value.node_kind == "properties:CountersGE@P1P1"


def test_two_plus_one_counters_are_rejected() -> None:
    text = "Each creature you control with a +1/+1 counter on it has flying."
    with pytest.raises(phase_draft.Unsupported) as raised:
        falconer_filter(text, 2)
    assert raised.value.node_kind == "properties:CountersGE@count"
