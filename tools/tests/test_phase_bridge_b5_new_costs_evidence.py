"""Collect evidence and strive (`bridge/b5_new_costs_evidence.py`), fed Phase's own JSON
for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Node, Unsupported
from vellum_tools.phase_draft.bridge import b5_new_costs_evidence
from vellum_tools.phase_draft.costs import cost_parts
from vellum_tools.phase_draft.registry import CONDITIONS

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b5-new-costs-evidence.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def build(card: str) -> Build:
    return Build(oracle_lines=str(CARDS[card]["oracle_text"]).splitlines())


def field(card: str, name: str) -> object:
    return copy.deepcopy(CARDS[card][name])


def first(card: str, name: str) -> dict[str, object]:
    value = field(card, name)
    assert isinstance(value, list)
    return value[0]


def triggers(card: str) -> list[Node]:
    value = field(card, "triggers")
    assert isinstance(value, list)
    return [Node(raw, "trigger") for raw in value]


def test_forensic_researchers_cost_collects_evidence() -> None:
    abilities = field("Forensic Researcher", "abilities")
    assert isinstance(abilities, list)
    assert cost_parts(abilities[1]["cost"], Build()) == (
        "ManaCost::NONE",
        ["CostPart::TAP", "CostPart::collect_evidence(3)"],
    )


def test_sample_collectors_trigger_may_collect_evidence_when_you_do() -> None:
    drafting = build("Sample Collector")
    found = b5_new_costs_evidence.evidence_triggers(
        triggers("Sample Collector"), drafting
    )
    assert found is not None
    indexes, drafted = found
    assert indexes == {0}
    assert [a.expression() for a in drafted] == [
        "whenever_attacks(&sequence(&[may_pay_cost(you(), Cost::collect_evidence(3)), "
        "reflexive(Condition::Did, 1)]))"
    ]
    assert drafting.following == [
        "Ability::triggered(&Trigger::REFLEXIVE).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))).effect(&add_counters(target(), "
        "CounterKind::PlusOne, 1))"
    ]


def test_collecting_evidence_needs_the_oracle_words() -> None:
    raw = field("Sample Collector", "triggers")
    assert isinstance(raw, list)
    raw[0]["description"] = "Whenever this creature attacks, put a +1/+1 counter."
    with pytest.raises(Unsupported) as raised:
        b5_new_costs_evidence.evidence_triggers(
            [Node(r, "trigger") for r in raw], Build()
        )
    assert raised.value.node_kind == "PayCost.wording"


@pytest.mark.parametrize(
    ("card", "increase"),
    [("Aerial Formation", "{2}{U}"), ("Consign to Dust", "{2}{G}")],
)
def test_strive_reads_as_an_increase_per_extra_target(card: str, increase: str) -> None:
    [(text, drafted)] = phase_draft.card.read(
        "strive_cost", field(card, "strive_cost"), build(card)
    )
    assert text.startswith(f"Strive — This spell costs {increase} more to cast")
    assert drafted.expression() == (
        "Ability::rule_change(&RuleChange::spell_costs(Players::You, Filter::Any, "
        f'SpellCost::PerExtraTarget(&mana("{increase}")))).on_the_stack().strive()'
    )


def test_strive_needs_its_oracle_line() -> None:
    with pytest.raises(Unsupported) as raised:
        phase_draft.card.read(
            "strive_cost", field("Aerial Formation", "strive_cost"), Build()
        )
    assert raised.value.node_kind == "strive_cost.line"
