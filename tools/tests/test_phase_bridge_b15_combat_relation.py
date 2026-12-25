"""The creatures blocking or blocked by a creature (`bridge/b15_combat_relation.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b15-combat-relation.json"
)
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))

CREATURE = "Filter::Types(Types::CREATURE)"


def in_combat_with(side: str, objects: str) -> str:
    return (
        f"Filter::All(&[{CREATURE}, "
        f"Filter::InCombatWith(CombatSide::{side}, &{objects})])"
    )


BLOCKERS = f"Amount::Count(&permanents({in_combat_with('Blocking', 'this()')}))"
ITS_BLOCKERS = (
    f"Amount::Count(&permanents({in_combat_with('Blocking', 'that_card()')}))"
)
BEYOND = f"Amount::Difference(&{BLOCKERS}, &Amount::Fixed(1))"


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


@pytest.mark.parametrize(
    ("card", "expected"),
    (
        (
            "battle-scarred goblin",
            "Effect::DealDamage { to: Recipients::Permanents(permanents("
            f"{in_combat_with('Blocking', 'this()')})), amount: Amount::Fixed(1) }}",
        ),
        (
            "abu ja'far",
            f"destroy_without_regeneration(permanents({in_combat_with('Either', 'this()')}))",
        ),
        (
            "berserk murlodont",
            f"modify(that_card(), &[Modification::plus_pt_by(&{ITS_BLOCKERS}, "
            f"&{ITS_BLOCKERS})], Duration::EndOfTurn)",
        ),
        (
            "johtull wurm",
            f"modify(this(), &[Modification::minus_pt_by(&Amount::Times(2, &{BEYOND}), "
            f"&{BEYOND})], Duration::EndOfTurn)",
        ),
    ),
)
def test_an_effect_names_the_creatures_in_the_block(card: str, expected: str) -> None:
    found = candidates(CARDS[card])
    assert refusals(CARDS[card]) == []
    assert [each.ability.effects for each in found.abilities] == [(expected,)]


def test_a_spell_targets_the_creature_whose_block_it_names() -> None:
    (spell,) = candidates(CARDS["trial"]).abilities
    assert spell.ability.targets == ("TargetSpec::creature()",)
    assert spell.ability.effects == (
        f"return_to_hand(permanents({in_combat_with('Either', 'target()')}))",
    )


def test_a_target_may_be_a_creature_this_blocks() -> None:
    targets = [
        spec
        for each in candidates(CARDS["whip vine"]).abilities
        for spec in each.ability.targets
    ]
    assert targets == [
        f"TargetSpec::one(TargetKind::Permanent, Filter::All(&[{CREATURE}, "
        "Filter::Keywords(Keywords::FLYING), "
        "Filter::InCombatWith(CombatSide::BlockedBy, &this())]))"
    ]


@pytest.mark.parametrize(
    ("card", "words"),
    (
        ("wall of vapor", f"source: {in_combat_with('BlockedBy', 'this()')}"),
        (
            "rampaging cyclops",
            f"Condition::Compare({BLOCKERS}, Comparison::AtLeast, Amount::Fixed(2))",
        ),
    ),
)
def test_a_static_ability_reads_its_own_block(card: str, words: str) -> None:
    assert refusals(CARDS[card]) == []
    assert any(
        words in each.ability.builder for each in candidates(CARDS[card]).abilities
    )


def test_a_block_that_may_have_ended_is_refused() -> None:
    assert refusals(CARDS["cathedral membrane"]) == [
        "target_property:CombatRelation.scope:ThisCombat"
    ]


def test_an_unknown_direction_is_refused() -> None:
    entry = json.loads(
        json.dumps(CARDS["abu ja'far"]).replace('"Either"', '"NoSuchKind"')
    )
    assert refusals(entry) == ["target_property:CombatRelation.direction:NoSuchKind"]
