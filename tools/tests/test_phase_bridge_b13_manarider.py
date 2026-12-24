"""A mana ability's rider and spending limit (`bridge/b13_manarider.py`)."""

import copy
import json
from pathlib import Path
from typing import Any

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-manarider.json"
CARDS: dict[str, Any] = json.loads(FIXTURE.read_text())


def proposal(name: str, phase: Any = None, oracle: str | None = None) -> draft.Draft:
    record = copy.deepcopy(CARDS[name]["record"])
    entry = copy.deepcopy(phase if phase is not None else CARDS[name]["phase"])
    if oracle is not None:
        record["faces"][0]["oracle_text"] = oracle
    return draft.compose(record, entry, tuple)


def expression(name: str) -> str:
    drafted = proposal(name)
    assert drafted.complete, drafted.unresolved
    return drafted.expression


def test_a_pain_land_deals_damage_after_its_mana() -> None:
    assert (
        "Ability::mana_then(Cost::TAP, &sequence(&[add_mana(you(), "
        "ManaSet { colors: 0b00_0011, amount: 1 }), deal_damage_to(you(), 1)])),"
        in expression("Adarkar Wastes")
    )


def test_a_slow_land_stays_tapped_after_its_mana() -> None:
    assert (
        "ManaSet { colors: 0b00_1100, amount: 1 }), skip_next_untap(this())])),"
        in expression("Cinder Marsh")
    )


def test_a_limit_to_a_type_of_spell() -> None:
    assert (
        "Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction "
        "{ cast: Filter::Types(Types::CREATURE), from: ZoneSet::ALL, "
        "also: AlsoPays::Nothing, rider: None })," in expression("Ancient Ziggurat")
    )
    assert "cast: Filter::Supertypes(Supertypes::LEGENDARY)" in expression(
        "Great Hall of the Citadel"
    )


def test_a_limit_that_also_pays_for_abilities() -> None:
    assert (
        "cast: Filter::Subtype(Subtype::Elemental), from: ZoneSet::ALL, "
        "also: AlsoPays::AbilitiesOf(&Filter::Subtype(Subtype::Elemental))"
        in expression("Smokebraider")
    )


def test_a_sentence_that_says_more_than_the_limit_is_refused() -> None:
    oracle = CARDS["Ancient Ziggurat"]["record"]["faces"][0]["oracle_text"]
    more = oracle.replace("creature spell", "creature spell from your graveyard")
    drafted = proposal("Ancient Ziggurat", oracle=more)
    assert not drafted.complete


def test_damage_to_another_player_is_refused() -> None:
    entry = copy.deepcopy(CARDS["Adarkar Wastes"]["phase"])
    entry["abilities"][1]["sub_ability"]["effect"]["target"] = {"type": "Player"}
    assert not proposal("Adarkar Wastes", phase=entry).complete
