"""Read Phase's presence, count, game-state and ability-gate conditions."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.amounts import condition
from vellum_tools.phase_draft.compose import gated
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.registry import CONDITIONS, GATES

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b7-conditions-state.json"
)
ACTIVATION = "activation_restrictions.0.data.condition"


@pytest.fixture(scope="module")
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def at(entry: Json, path: str) -> object:
    value: object = entry
    for key in path.split("."):
        value = (
            cast(list[object], value)[int(key)]
            if key.isdecimal()
            else cast(Json, value)[key]
        )
    return value


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        (
            "barbarian outcast",
            "triggers.0.condition",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Swamp), yours()]))), Comparison::Equal, Amount::Fixed(0))",
        ),
        (
            "dandân",
            "triggers.0.condition",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Island), yours()]))), Comparison::Equal, Amount::Fixed(0))",
        ),
        (
            "emperor crocodile",
            "triggers.0.condition",
            "Condition::Compare(Amount::Count(&Objects::Other(&permanents(Filter::All(&[Filter::Types(Types::CREATURE), yours()])))), Comparison::Equal, Amount::Fixed(0))",
        ),
        (
            "feast of blood",
            "casting_restrictions.0.data.condition",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Vampire), yours()]))), Comparison::AtLeast, Amount::Fixed(2))",
        ),
        (
            "ambitious farmhand",
            f"abilities.0.{ACTIVATION}",
            "Condition::Compare(Amount::DifferentPowers(&permanents(Filter::All(&[creature(), yours()]))), Comparison::AtLeast, Amount::Fixed(3))",
        ),
        (
            "argent sphinx",
            f"abilities.0.{ACTIVATION}",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]))), Comparison::AtLeast, Amount::Fixed(3))",
        ),
        (
            "leechridden swamp",
            f"abilities.0.{ACTIVATION}",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Colors(Colors::BLACK), yours()]))), Comparison::AtLeast, Amount::Fixed(2))",
        ),
        (
            "heidar, rimewind master",
            f"abilities.0.{ACTIVATION}",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Supertypes(Supertypes::SNOW), yours()]))), Comparison::AtLeast, Amount::Fixed(4))",
        ),
        (
            "barbarian ring",
            f"abilities.1.{ACTIVATION}",
            "Condition::Compare(Amount::Count(&graveyard_of(&you())), Comparison::AtLeast, Amount::Fixed(7))",
        ),
        (
            "crop sigil",
            f"abilities.0.{ACTIVATION}",
            "Condition::Compare(Amount::CardTypesAmong(&graveyard_of(&you())), Comparison::AtLeast, Amount::Fixed(4))",
        ),
        (
            "library of alexandria",
            f"abilities.1.{ACTIVATION}",
            "Condition::Compare(Amount::Count(&hand_of(&you())), Comparison::Equal, Amount::Fixed(7))",
        ),
        (
            "fated conflagration",
            "abilities.0.sub_ability.condition",
            "Condition::TurnOf(Players::You)",
        ),
        (
            "dusk charger",
            "static_abilities.0.condition",
            "Condition::Holds(Players::You, PlayerDesignation::CitysBlessing)",
        ),
        (
            "dawnglade regent",
            "static_abilities.0.condition",
            "Condition::Holds(Players::You, PlayerDesignation::Monarch)",
        ),
        (
            "heliod, god of the sun",
            "static_abilities.0.condition.condition",
            "Condition::Compare(Amount::Devotion { players: Players::You, colors: Colors::WHITE }, Comparison::AtLeast, Amount::Fixed(5))",
        ),
        (
            "athreos, god of passage",
            "static_abilities.0.condition.condition",
            "Condition::Compare(Amount::Devotion { players: Players::You, colors: Colors::WHITE.union(Colors::BLACK) }, Comparison::AtLeast, Amount::Fixed(7))",
        ),
        (
            "nael, avizoa aeronaut",
            "triggers.0.execute.sub_ability.sub_ability.condition",
            "Condition::Compare(Amount::Distinct(Quality::BasicLandType, &permanents(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]))), Comparison::Equal, Amount::Fixed(5))",
        ),
    ),
)
def test_reads_condition(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    card = cards[name]
    description = (
        str(at(card, "triggers.0.description")) if path.startswith("triggers.") else ""
    )
    assert condition(at(card, path), Build(description=description)) == expected


def test_comparison_delegates_its_amounts(cards: dict[str, Json]) -> None:
    value = at(cards["galvanic blast"], "abilities.0.sub_ability.condition.inner")
    assert condition(value, Build()) == (
        "Condition::Compare(Amount::Count(&permanents(Filter::All(&["
        "Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]))), "
        "Comparison::AtLeast, Amount::Fixed(3))"
    )


def test_reads_either_condition(cards: dict[str, Json]) -> None:
    # Every pinned Or has an unsupported child or is increment. Compose two
    # real condition nodes to exercise the supported dispatch path.
    value = {
        "type": "Or",
        "conditions": [
            at(cards["dusk charger"], "static_abilities.0.condition"),
            at(cards["dawnglade regent"], "static_abilities.0.condition"),
        ],
    }
    assert condition(value, Build()) == (
        "Condition::Any(&[Condition::Holds(Players::You, PlayerDesignation::CitysBlessing), "
        "Condition::Holds(Players::You, PlayerDesignation::Monarch)])"
    )


@pytest.mark.parametrize(
    ("name", "path", "kind"),
    (
        (
            "bountiful promenade",
            "replacements.0.condition",
            "condition:UnlessMultipleOpponents",
        ),
        (
            "abandoned campground",
            "replacements.0.condition",
            "condition:UnlessPlayerLifeAtMost",
        ),
        (
            "deadly rollick",
            "casting_options.0.condition",
            "condition:YouControlSubtypeCountAtLeast.subtype",
        ),
        (
            "endless atlas",
            f"abilities.0.{ACTIVATION}",
            "condition:YouControlSubtypeCountAtLeast.subtype",
        ),
        ("force of despair", "abilities.0.condition", "condition:IsYourTurn.negated"),
        ("ambitious augmenter", "triggers.0.condition", "condition:Or"),
        ("horned loch-whale", "replacements.0.condition", "condition:UnlessYourTurn"),
    ),
)
def test_rejects_condition(
    cards: dict[str, Json], name: str, path: str, kind: str
) -> None:
    with pytest.raises(Unsupported) as error:
        condition(at(cards[name], path), Build())
    assert error.value.node_kind == kind


@pytest.mark.parametrize(
    ("name", "expected"),
    (
        (
            "beastbond outcaster",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), power_at_least(4)]) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "acclaimed contender",
            "Condition::Compare(Amount::Count(&Objects::Other(&Objects::All { zone: Zone::Battlefield, filter: Filter::All(&[Filter::Subtype(Subtype::Knight), Filter::Whose(&Players::You)]) })), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "ana sanctuary",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::AnyOf(&[Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::BLUE)]), Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::BLACK)])]) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
    ),
)
def test_reads_controls_type(cards: dict[str, Json], name: str, expected: str) -> None:
    trigger = cast(Json, cast(list[object], cards[name]["triggers"])[0])
    build = Build(description=str(trigger["description"]))
    assert condition(trigger["condition"], build) == expected


def test_rejects_controls_type_neighbours(cards: dict[str, Json]) -> None:
    trigger = cast(Json, cast(list[object], cards["ana sanctuary"]["triggers"])[0])
    # An Or says nothing of its controller, so the Oracle text has to.
    with pytest.raises(Unsupported) as error:
        condition(trigger["condition"], Build(description="if an opponent controls it"))
    assert error.value.node_kind == "condition:ControlsType.filter:Or"
    other = cast(Json, cast(list[object], cards["acclaimed contender"]["triggers"])[0])
    changed = json.loads(json.dumps(other["condition"]))
    changed["filter"]["controller"] = "Opponent"
    with pytest.raises(Unsupported) as error:
        condition(changed, Build())
    assert error.value.node_kind == "condition:ControlsType.filter.controller"


@pytest.mark.parametrize(
    ("name", "path", "builder", "expected"),
    (
        (
            "floodfarm verge",
            f"abilities.1.{ACTIVATION}",
            "Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))",
            "Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).if_you_control(&Filter::AnyOf(&[Filter::Subtype(Subtype::Plains), Filter::Subtype(Subtype::Island)]))",
        ),
        (
            "walking sarcophagus",
            "static_abilities.0.condition",
            "Ability::static_ability(&LAYER)",
            "Ability::max_speed(Ability::static_ability(&LAYER))",
        ),
        (
            "aether syphon",
            "triggers.0.condition",
            "Ability::triggered(&TRIGGER)",
            "Ability::max_speed(Ability::triggered(&TRIGGER))",
        ),
        (
            "wizard class",
            "triggers.1.condition",
            "Ability::triggered(&TRIGGER)",
            "Ability::triggered(&TRIGGER).at_class_level(3)",
        ),
        (
            "master of death",
            "triggers.1.condition",
            "Ability::triggered(&TRIGGER)",
            "Ability::triggered(&TRIGGER).in_graveyard()",
        ),
    ),
)
def test_reads_gate(
    cards: dict[str, Json], name: str, path: str, builder: str, expected: str
) -> None:
    card = cards[name]
    description = (
        str(at(card, f"{path.rsplit('.', 1)[0]}.description"))
        if not path.endswith(ACTIVATION)
        else ""
    )
    lines = render_diff.strip_reminder_text(
        str(card["oracle_text"]), render_diff.Context(())
    )
    assert (
        gated(
            at(card, path),
            Build(description=description, oracle_lines=lines.splitlines()),
            builder,
        )
        == expected
    )


@pytest.mark.parametrize(
    ("name", "path", "kind"),
    (
        (
            "hazoret, godseeker",
            "static_abilities.0.condition",
            "gate:HasMaxSpeed",
        ),
        (
            "greater gargadon",
            f"abilities.0.{ACTIVATION}",
            "gate:SourceInZone.zone",
        ),
    ),
)
def test_rejects_gate(cards: dict[str, Json], name: str, path: str, kind: str) -> None:
    build = Build(oracle_lines=str(cards[name]["oracle_text"]).splitlines())
    with pytest.raises(Unsupported) as error:
        gated(at(cards[name], path), build, "Ability::activated(Cost::TAP)")
    assert error.value.node_kind == kind


def test_registers_all_condition_and_gate_keys() -> None:
    assert {
        "ControlsNone",
        "YouControlSubtypeCountAtLeast",
        "YouControlCoreTypeCountAtLeast",
        "YouControlColorPermanentCountAtLeast",
        "YouControlSnowPermanentCountAtLeast",
        "GraveyardCardCountAtLeast",
        "GraveyardCardTypeCountAtLeast",
        "HandSizeExact",
        "IsYourTurn",
        "HasCityBlessing",
        "IsMonarch",
        "DevotionGE",
        "QuantityCheck",
        "Or",
    } <= set(CONDITIONS)
    assert {
        "YouControlLandSubtypeAny",
        "HasMaxSpeed",
        "ClassLevelGE",
        "SourceInZone",
    } <= set(GATES)
