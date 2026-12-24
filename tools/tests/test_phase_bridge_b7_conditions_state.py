"""Read Phase's presence, count, game-state and ability-gate conditions."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.amounts import condition
from vellum_tools.phase_draft.bridge.b7_conditions_counters import station_symbols
from vellum_tools.phase_draft.compose import gated
from vellum_tools.phase_draft.node import Json, Node
from vellum_tools.phase_draft.registry import CONDITIONS, GATES, STATIC_LISTS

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


def counters_condition(
    entry: Json, description: str, **changes: object
) -> tuple[object, Build]:
    """The `HasCounters` condition at the entry's first static ability or trigger, with
    `changes` to its fields, and a `Build` for an ability worded `description`."""
    group = "static_abilities" if entry["static_abilities"] else "triggers"
    raw = cast(Json, at(entry, f"{group}.0.condition"))
    build = Build(description=description, card_name=str(entry["name"]))
    return {**raw, **changes}, build


@pytest.mark.parametrize(
    ("name", "description", "expected"),
    (
        (
            "ainok artillerist",
            "This creature has reach as long as it has a +1/+1 counter on it.",
            "Condition::Is(Objects::This, with_counter(CounterKind::PlusOne))",
        ),
        (
            "comforting counsel",
            "As long as there are five or more growth counters on this enchantment, creatures you control get +3/+3.",
            "Condition::Compare(Amount::Counters(Objects::This, CounterKind::Growth), Comparison::AtLeast, Amount::Fixed(5))",
        ),
        (
            "ingenious prodigy",
            "At the beginning of your upkeep, if this creature has one or more +1/+1 counters on it, you may remove a +1/+1 counter from it.",
            "Condition::Compare(Amount::Counters(Objects::This, CounterKind::PlusOne), Comparison::AtLeast, Amount::Fixed(1))",
        ),
    ),
)
def test_counters_on_the_source(
    cards: dict[str, Json], name: str, description: str, expected: str
) -> None:
    assert condition(*counters_condition(cards[name], description)) == expected


@pytest.mark.parametrize(
    ("changes", "description", "kind"),
    (
        (
            {"maximum": 1},
            "This creature has reach as long as it has a +1/+1 counter on it.",
            "condition:HasCounters.maximum",
        ),
        (
            {"minimum": 4},
            "This creature has reach as long as it has exactly four +1/+1 counters on it.",
            "condition:HasCounters.wording",
        ),
        (
            {"counters": {"type": "OfType", "data": "no such kind"}},
            "This creature has reach as long as it has a no such kind counter on it.",
            "condition:HasCounters.counters",
        ),
        (
            {},
            "8+ | Flying",
            "condition:HasCounters.station",
        ),
        (
            {},
            "Enchanted creature has reach as long as it has a +1/+1 counter on it.",
            "condition:HasCounters.subject",
        ),
    ),
)
def test_counters_rejected(
    cards: dict[str, Json], changes: Json, description: str, kind: str
) -> None:
    value, build = counters_condition(
        cards["ainok artillerist"], description, **changes
    )
    with pytest.raises(Unsupported) as raised:
        condition(value, build)
    assert raised.value.node_kind == kind


def station(entry: Json) -> tuple[set[int], list[str]] | None:
    build = Build(card_type=entry["card_type"], card_name=str(entry["name"]))
    nodes = [Node(raw, "static") for raw in cast(list[Json], entry["static_abilities"])]
    assert station_symbols in list(STATIC_LISTS)
    found = station_symbols(nodes, build)
    return None if found is None else (found[0], [a.builder for a in found[1]])


def test_station_symbol_is_one_stationed_layer(cards: dict[str, Json]) -> None:
    assert station(cards["warmaker gunship"]) == (
        {0, 1},
        [
            "Ability::static_ability(&LayerSpec::stationed::<6>(&[Modification::AddTypes(Types::CREATURE), Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)), Modification::AddKeywords(Keywords::FLYING)]))"
        ],
    )


def test_station_symbol_without_its_creature_is_rejected(
    cards: dict[str, Json],
) -> None:
    entry = cards["warmaker gunship"]
    keywords_only = cast(list[Json], entry["static_abilities"])[:1]
    with pytest.raises(Unsupported) as raised:
        station({**entry, "static_abilities": keywords_only})
    assert raised.value.node_kind == "condition:HasCounters.station.creature"
