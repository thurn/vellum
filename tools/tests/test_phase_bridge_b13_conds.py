"""The readers of turn, attack and joined conditions (`bridge/b13_conds.py`), fed Phase's
own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.bridge import b13_conds

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-conds.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> dict[str, object]:
    return copy.deepcopy(CARDS[card])


def build_of(entry: dict[str, object]) -> Build:
    return Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )


def statics(entry: dict[str, object]) -> list[dict[str, object]]:
    value = entry["static_abilities"]
    assert isinstance(value, list)
    return value


def static(card: str) -> str:
    entry = entry_of(card)
    return phase_draft.statics.static(statics(entry)[0], build_of(entry)).expression()


def layer(condition: str, parts: str) -> str:
    return (
        "Ability::static_ability(&LayerSpec { affected: Objects::This, "
        f"condition: Some({condition}), modifications: &[{parts}] }})"
    )


def count(filter_expression: str) -> str:
    return (
        "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, "
        f"filter: {filter_expression} }}), Comparison::AtLeast, Amount::Fixed(1))"
    )


def defender(card: str) -> list[str] | None:
    entry = entry_of(card)
    nodes = [phase_draft.Node(node, "static") for node in statics(entry)]
    found = b13_conds.unless_defender_controls(nodes, build_of(entry))
    return None if found is None else [a.expression() for a in found[1]]


def test_during_your_turn() -> None:
    assert static("Fresh-Faced Recruit") == layer(
        "Condition::TurnOf(Players::You)",
        "Modification::AddKeywords(Keywords::FIRST_STRIKE)",
    )


def test_attacking_and_no_more() -> None:
    assert static("Blood Petal Celebrant") == layer(
        "Condition::Is(this(), Filter::Attacking)",
        "Modification::AddKeywords(Keywords::FIRST_STRIKE)",
    )
    entry = entry_of("Scourge of the Throne")
    build = build_of(entry)
    triggers = entry["triggers"]
    assert isinstance(triggers, list)
    build.description = str(triggers[0]["description"])
    with pytest.raises(Unsupported) as refused:
        b13_conds.source_is_attacking(phase_draft.Node({}, "condition"), build)
    assert refused.value.node_kind == "condition:SourceIsAttacking@text"


def test_the_defending_player_is_asked_as_each_one_is_attacked() -> None:
    assert defender("Armored Galleon") == [
        "Ability::rule_change(&RuleChange { players: Players::You, what: "
        "Governed::Attack(Objects::This), when: When::Never }).only_if("
        "&Condition::Not(&Condition::Compare(Amount::Count(&permanents_controlled_by("
        "&Players::DefendingPlayer, Filter::Subtype(Subtype::Island))), "
        "Comparison::AtLeast, Amount::Fixed(1))))"
    ]
    # "Can't attack if defending player controls" is `b15_defending`'s.
    assert defender("Branded Brawlers") is None


def test_either_of_two_permanents() -> None:
    either = (
        "Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLACK)])"
    )
    assert static("Abzan Kin-Guard") == layer(
        count(f"Filter::All(&[{either}, Filter::Whose(&Players::You)])"),
        "Modification::AddKeywords(Keywords::LIFELINK)",
    )
    with pytest.raises(Unsupported) as refused:
        static("Kumena's Speaker")
    assert refused.value.node_kind == "condition:IsPresent.filter:Or.Another"


def test_several_conditions_at_once() -> None:
    army = (
        "Filter::All(&[Filter::Subtype(Subtype::Army), Filter::Whose(&Players::You), "
        "Filter::InZone(Zone::Battlefield)])"
    )
    assert static("Grond, the Gatebreaker") == layer(
        f"Condition::All(&[Condition::TurnOf(Players::You), {count(army)}])",
        "Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE))",
    )
    entry = entry_of("Cait Sith, Fortune Teller")
    build = build_of(entry)
    joined = {"conditions": [{"type": "WhenYouDo"}, {"type": "DuringYourTurn"}]}
    with pytest.raises(Unsupported) as refused:
        b13_conds.joined(phase_draft.Node(joined, "condition"), build)
    assert refused.value.node_kind == "condition:And.conditions:WhenYouDo"
