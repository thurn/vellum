"""The combat rule readers (`bridge/b16_combat.py`), fed Phase's own JSON for each card."""

import copy
import json
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.bridge import b14_conds, b16_combat

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b16-combat.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

ListReader = Callable[
    [list[phase_draft.Node], Build], tuple[set[int], list[phase_draft.Ability]] | None
]


def build_of(entry: dict[str, object]) -> Build:
    return Build(
        card_name=str(entry["name"]),
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )


def statics(entry: dict[str, object]) -> list[dict[str, object]]:
    value = entry["static_abilities"]
    assert isinstance(value, list)
    return value


def read(card: str, reader: ListReader) -> list[str]:
    entry = copy.deepcopy(CARDS[card])
    nodes = [phase_draft.Node(node, "static") for node in statics(entry)]
    found = reader(nodes, build_of(entry))
    assert found is not None
    return [ability.expression() for ability in found[1]]


def rule(what: str, when: str = "AsUsual") -> str:
    return (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        f"what: {what}, when: When::{when} }})"
    )


def creatures(*filters: str) -> str:
    return (
        "Objects::All { zone: Zone::Battlefield, "
        f"filter: Filter::All(&[{', '.join(filters)}]) }}"
    )


CREATURE = "Filter::Types(Types::CREATURE)"


def test_attacking_and_blocking_alone_is_one_rule() -> None:
    assert read("bonded horncrest", b16_combat.alone) == [
        rule(
            "Governed::Alone { attack: true, block: true, creatures: Objects::This }"
        )
    ]


def test_an_unknown_companion_requirement_is_refused() -> None:
    entry = copy.deepcopy(CARDS["bonded horncrest"])
    mode = statics(entry)[0]["mode"]
    assert isinstance(mode, dict)
    mode["CombatAlone"]["requirement"] = "NoSuchKind"
    nodes = [phase_draft.Node(node, "static") for node in statics(entry)]
    with pytest.raises(Unsupported):
        b16_combat.alone(nodes, build_of(entry))


def test_damage_by_toughness_joins_the_pump() -> None:
    assert read("treefolk umbra", b16_combat.damage_static) == [
        "Ability::static_ability(&LayerSpec { affected: Objects::AttachedTo, "
        "condition: None, modifications: &[Modification::ModifyPt(0, 2)] })",
        "Ability::rule_change(&assigns_combat_damage(Objects::AttachedTo, "
        "Assigns::Toughness)).in_paragraph_before()",
    ]


def test_a_quality_of_the_host_is_the_rules_condition() -> None:
    assert read("solid footing", b16_combat.damage_static) == [
        "Ability::rule_change(&assigns_combat_damage(Objects::AttachedTo, "
        "Assigns::Toughness)).only_if(&Condition::Is(Objects::AttachedTo, "
        "Filter::Keywords(Keywords::VIGILANCE)))"
    ]


def test_a_defender_waiver_in_the_same_sentence_shares_the_paragraph() -> None:
    about = creatures(
        CREATURE,
        "Filter::Whose(&Players::You)",
        "Filter::Keywords(Keywords::DEFENDER)",
    )
    assert read("arcades, the strategist", b16_combat.damage_static) == [
        f"Ability::rule_change(&assigns_combat_damage({about}, Assigns::Toughness))",
        f"Ability::rule_change(&attack_despite_defender({about}))"
        ".in_paragraph_before()",
    ]


def test_another_damage_basis_is_refused() -> None:
    entry = copy.deepcopy(CARDS["solid footing"])
    modifications = statics(entry)[1]["modifications"]
    assert isinstance(modifications, list)
    modifications[0]["basis"] = "NoSuchKind"
    nodes = [phase_draft.Node(node, "static") for node in statics(entry)]
    with pytest.raises(Unsupported):
        b16_combat.damage_static(nodes, build_of(entry))


def test_a_tax_that_covers_planeswalkers() -> None:
    assert read("baird, steward of argive", b14_conds.attack_tax) == [
        rule("Governed::AttackCostWithPlaneswalkers(ManaCost::generic(1))")
    ]


def test_a_ban_on_attacking_you_and_your_planeswalkers() -> None:
    about = creatures(CREATURE, "Filter::Keywords(Keywords::FLYING)")
    assert read("sandwurm convergence", b16_combat.attack_ban) == [
        rule(f"Governed::AttackYouOrYourPlaneswalkers({about})", "Never")
    ]


def effect(card: str) -> str:
    entry = copy.deepcopy(CARDS[card])
    abilities = entry["abilities"]
    assert isinstance(abilities, list)
    return phase_draft.ability(abilities[0], build_of(entry)).expression()


def test_a_granted_toughness_assignment() -> None:
    assert (
        "change_rule(&assigns_combat_damage(target(), Assigns::Toughness), "
        "Duration::EndOfTurn)" in effect("plagon, lord of the beach")
    )


def test_keywords_and_evasion_granted_together() -> None:
    entry = copy.deepcopy(CARDS["pym particles"])
    abilities = entry["abilities"]
    assert isinstance(abilities, list)
    first = {**abilities[0], "sub_ability": None}
    drafted = phase_draft.ability(first, build_of(entry)).expression()
    assert (
        "sequence(&[modify(target(), &[Modification::AddKeywords(Keywords::VIGILANCE)], "
        "Duration::EndOfTurn), change_rule(&RuleChange { players: Players::You, "
        "what: Governed::BeBlocked(target()), when: When::AsUsual }, "
        "Duration::EndOfTurn)])" in drafted
    )
