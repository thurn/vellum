"""The reader of Phase's `Not` condition (`bridge/b9_negated.py`), fed Phase's own JSON for
each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b9-negated.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> dict[str, object]:
    return copy.deepcopy(CARDS[card])


def build_of(entry: dict[str, object]) -> Build:
    return Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )


def first(entry: dict[str, object], field: str, index: int = 0) -> dict[str, object]:
    nodes = entry[field]
    assert isinstance(nodes, list)
    node = nodes[index]
    assert isinstance(node, dict)
    return node


def trigger(card: str, index: int = 0, **changes: object) -> str:
    entry = entry_of(card)
    node = {**first(entry, "triggers", index), **changes}
    drafted = phase_draft.triggers.read(node, build_of(entry))
    assert len(drafted) == 1
    return drafted[0].expression()


def static(card: str, **changes: object) -> str:
    entry = entry_of(card)
    node = {**first(entry, "static_abilities"), **changes}
    return phase_draft.statics.static(node, build_of(entry)).expression()


def test_attacks_alone_is_the_trigger_and_not_a_condition() -> None:
    entry = entry_of("agent 13, sharon carter")
    build = build_of(entry)
    drafted = phase_draft.triggers.read(first(entry, "triggers"), build)
    assert [ability.expression() for ability in drafted] == [
        "Ability::triggered(&TRIGGER_0).effect(&investigate())"
    ]
    assert build.statics == [
        "const TRIGGER_0: Trigger = Trigger::attacks_alone(vellum_card::Subject::A("
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])), "
        "Players::You);"
    ]


def test_attacks_alone_of_either_of_two_subtypes() -> None:
    # Asari Captain's own effect needs a target reader, so borrow a simpler one.
    entry = entry_of("asari captain")
    investigate = first(entry_of("agent 13, sharon carter"), "triggers")["execute"]
    build = build_of(entry)
    node = {**first(entry, "triggers"), "execute": investigate}
    phase_draft.triggers.read(node, build)
    assert build.statics == [
        "const TRIGGER_0: Trigger = Trigger::attacks_alone(vellum_card::Subject::A("
        "Filter::AnyOf(&[Filter::All(&[Filter::Subtype(Subtype::Samurai), "
        "Filter::Whose(&Players::You)]), Filter::All(&[Filter::Subtype("
        "Subtype::Warrior), Filter::Whose(&Players::You)])])), Players::You);"
    ]


def test_attacks_alone_needs_the_wording() -> None:
    with pytest.raises(Unsupported) as raised:
        trigger(
            "agent 13, sharon carter",
            description="Whenever a creature you control attacks, investigate.",
        )
    assert raised.value.node_kind == "description@MinCoAttackers"


def test_two_attackers_is_not_attacks_alone() -> None:
    condition = {
        "type": "Not",
        "condition": {"type": "MinCoAttackers", "minimum": 2},
    }
    with pytest.raises(Unsupported) as raised:
        trigger("agent 13, sharon carter", condition=condition)
    assert raised.value.node_kind == "condition:MinCoAttackers"


def test_an_untapped_source() -> None:
    assert trigger("nim abomination") == (
        "Ability::triggered(&Trigger::step(TurnStep::End, Players::You))"
        ".only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))"
        ".effect(&lose_life(you(), 3))"
    )


def test_an_opponents_graveyard_lifts_a_ban() -> None:
    assert static("relic golem") == (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        "what: Governed::AttackOrBlock(Objects::This), when: When::Never })"
        ".only_if(&Condition::Not(&Condition::Compare(Amount::Most(Players::EachOpponent, "
        "&Amount::Count(&graveyard_of(&you()))), Comparison::AtLeast, Amount::Fixed(8))))"
    )


def test_your_graveyard_wording_is_not_an_opponents() -> None:
    with pytest.raises(Unsupported) as raised:
        static(
            "relic golem",
            description="~ can't attack or block unless you have eight cards.",
        )
    assert raised.value.node_kind.startswith(("condition:Not.", "CantAttackOrBlock."))


def test_a_negated_condition_lifting_a_ban_is_negated_once() -> None:
    drafted = static("blind-spot giant")
    assert drafted.count("Condition::Not(") == 1


def test_less_than_inverts_the_comparison() -> None:
    drafted = static("erebos, god of the dead")
    assert (
        "Condition::Compare(Amount::Devotion { players: Players::You, colors: "
        "Colors::BLACK }, Comparison::LessThan, Amount::Fixed(5))"
    ) in drafted
    assert "Condition::Not" not in drafted


def test_you_control_no_lands_counts_zero() -> None:
    drafted = static("scoria cat")
    assert "Comparison::Equal, Amount::Fixed(0)" in drafted
    assert "Condition::Not(" not in drafted


def test_a_color_not_spent() -> None:
    assert trigger("court hussar", 1) == (
        "Ability::triggered(&Trigger::ENTERS)"
        '.only_if(&Condition::Not(&Condition::SpentMana(mana("{W}"))))'
        ".effect(&sacrifice(this()))"
    )


def test_the_inner_condition_names_its_own_node_kind() -> None:
    with pytest.raises(Unsupported) as raised:
        trigger("mindwrack demon", 1)
    assert raised.value.node_kind == "qty:DistinctCardTypes"
    with pytest.raises(Unsupported) as raised:
        trigger(
            "nim abomination",
            condition={"type": "Not", "condition": {"type": "NoSuchThing"}},
        )
    assert raised.value.node_kind == "condition:NoSuchThing"


def test_if_you_did_not_negates_the_instruction_before() -> None:
    entry = entry_of("adventure awaits")
    link = first(entry, "abilities")
    while isinstance(link["sub_ability"], dict) and link["condition"] is None:
        link = link["sub_ability"]
    drafted = phase_draft.amounts.condition(link["condition"], build_of(entry))
    assert drafted == "Condition::Not(&Condition::Did)"


def test_an_outcome_cannot_gate_a_whole_ability() -> None:
    condition = {
        "type": "Not",
        "condition": {"type": "EffectOutcome", "signal": "OptionalEffectPerformed"},
    }
    with pytest.raises(Unsupported) as raised:
        trigger("nim abomination", condition=condition)
    assert raised.value.node_kind.endswith("EffectOutcome@gate")
