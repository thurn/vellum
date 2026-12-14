"""Damage-changing replacements: Phase's `DamageDone` with a `damage_modification` as
`Replaced::Damage` of a `DamageMatch`."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import compose
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Unsupported

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b3_damage_replacement.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def replacement_of(name: str) -> dict[str, object]:
    replacements = CARDS[name]["replacements"]
    assert isinstance(replacements, list)
    return copy.deepcopy(replacements[0])


def drafted(name: str) -> str:
    return compose.replacement(replacement_of(name), Build()).expression()


def refused(value: dict[str, object]) -> str:
    with pytest.raises(Unsupported) as error:
        compose.replacement(value, Build())
    return error.value.node_kind


def test_torbran_adds_two_to_a_red_sources_damage_to_opponents() -> None:
    assert drafted("Torbran, Thane of Red Fell") == (
        "Ability::replacing(&damage_plus(&DamageMatch { source: Filter::All(&["
        "Filter::Whose(&Players::You), Filter::Colors(Colors::RED)]), to: "
        "Some(Recipients::Both(Players::EachOpponent, Objects::All { zone: Zone::Battlefield, "
        "filter: Filter::Whose(&Players::EachOpponent) })), combat: None }, 2))"
    )


def test_fiery_emancipation_triples_a_source_you_control() -> None:
    assert drafted("Fiery Emancipation") == (
        "Ability::replacing(&damage_times(&DamageMatch { source: "
        "Filter::Whose(&Players::You), to: None, combat: None }, 3))"
    )


def test_furnace_of_rath_doubles_any_damage() -> None:
    assert drafted("Furnace of Rath") == (
        "Ability::replacing(&Replacement::multiplies_damage(2))"
    )


def test_torture_pit_adds_to_noncombat_damage_to_an_opponent() -> None:
    assert drafted("Torture Pit") == (
        "Ability::replacing(&damage_plus(&DamageMatch { source: "
        "Filter::Whose(&Players::You), to: Some(Recipients::Players(Players::EachOpponent)), "
        "combat: Some(false) }, 2))"
    )


def test_minus_is_refused() -> None:
    assert refused(replacement_of("Benevolent Unicorn")) == "damage_modification:Minus"


def test_a_folded_source_is_refused_by_its_description() -> None:
    # Fire Servant's "a red instant or sorcery spell you control" reaches Phase as "you
    # control" alone.
    assert refused(replacement_of("Fire Servant")) == "DamageDone:description"


def test_a_text_without_to_that_permanent_or_player_is_refused() -> None:
    # City on Fire's "it deals triple that damage instead" is not Fiery Emancipation's
    # wording, which Vellum renders.
    assert refused(replacement_of("City on Fire")) == "DamageDone:description"


def test_a_prevention_shape_is_left_to_the_prevention_reader() -> None:
    value = replacement_of("Furnace of Rath")
    del value["damage_modification"]
    assert refused(value) == "DamageDone:no-modification"
