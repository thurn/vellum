"""The reader of Phase's "exile it instead" links (`bridge/b8_exile_instead.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b8-exile-instead.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def spell(card: str) -> dict[str, object]:
    """A copy of the card's one spell ability."""
    abilities = CARDS[card]["abilities"]
    assert isinstance(abilities, list)
    node = copy.deepcopy(abilities[0])
    assert isinstance(node, dict)
    return node


def read(node: dict[str, object], card: str) -> Ability:
    build = Build()
    build.oracle_lines = str(CARDS[card]["oracle_text"]).split("\n")
    return ability(node, build)


def rejection(node: dict[str, object], card: str) -> str:
    with pytest.raises(Unsupported) as raised:
        read(node, card)
    return raised.value.node_kind


def test_lava_coil_exiles_the_creature_if_it_would_die_this_turn() -> None:
    drafted = read(spell("lava coil"), "lava coil")
    assert drafted.effects == (
        "sequence(&[Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Fixed(4) }, exile_instead_if_dies_this_turn(target())])",
    )
    assert drafted.targets == ("TargetSpec::creature()",)


def test_assert_authority_counters_into_exile() -> None:
    drafted = read(spell("assert authority"), "assert authority")
    assert drafted.effects == ("counter_and_exile(target())",)


def test_a_die_instead_link_from_another_zone_is_rejected() -> None:
    node = spell("lava coil")
    link = node["sub_ability"]
    assert isinstance(link, dict)
    effect = link["effect"]
    assert isinstance(effect, dict)
    effect["origin"] = "Battlefield"
    assert rejection(node, "lava coil") == "effect.origin"


def test_lightning_dart_s_damage_instead_stays_rejected() -> None:
    assert rejection(spell("lightning dart"), "lightning dart") == (
        "target:ParentTarget@Replacement"
    )


def test_a_target_of_two_kinds_is_named_again_whole() -> None:
    drafted = read(spell("scorching dragonfire"), "scorching dragonfire")
    assert drafted.effects == (
        "sequence(&[Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Fixed(3) }, exile_instead_if_dies_this_turn(target())])",
    )


def test_a_counter_of_a_kind_of_spell_counters_into_exile() -> None:
    drafted = read(spell("deny existence"), "deny existence")
    assert drafted.effects == ("counter_and_exile(target())",)
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::Spell, Filter::Types(Types::CREATURE))",
    )
