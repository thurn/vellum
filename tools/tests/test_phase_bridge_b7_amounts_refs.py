"""Read Phase's arithmetic and game-state amounts and exchanges of control."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.amounts import amount
from vellum_tools.phase_draft.effects import effect
from vellum_tools.phase_draft.node import Json, Node
from vellum_tools.phase_draft.registry import EFFECTS, QUANTITIES

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b7-amounts-refs.json"
DOMAIN = (
    "Amount::Distinct(Quality::BasicLandType, "
    "&permanents(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)])))"
)


@pytest.fixture(scope="module")
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def at(entry: Json, path: str) -> tuple[object, Build]:
    value: object = entry
    build = Build()
    for key in path.split("."):
        if key.isdecimal():
            value = cast(list[object], value)[int(key)]
        else:
            node = cast(Json, value)
            description = node.get("description")
            if isinstance(description, str) and description:
                build.description = description
            value = node[key]
    return value, build


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        (
            "nylea's disciple",
            "triggers.0.execute.effect.amount",
            "Amount::Devotion { players: Players::You, colors: Colors::GREEN }",
        ),
        (
            "daybreak chimera",
            "static_abilities.0.mode.ReduceCost.dynamic_count",
            "Amount::Devotion { players: Players::You, colors: Colors::WHITE }",
        ),
        (
            "march of the canonized",
            "triggers.1.execute.condition.lhs",
            "Amount::Devotion { players: Players::You, colors: Colors::WHITE.union(Colors::BLACK) }",
        ),
        ("artillery blast", "abilities.0.effect.amount", f"Amount::Plus(1, &{DOMAIN})"),
        (
            "territorial maro",
            "static_abilities.0.modifications.0.value",
            f"Amount::Times(2, &{DOMAIN})",
        ),
        (
            "riders of the mark",
            "triggers.0.execute.sub_ability.effect.count",
            "Amount::Toughness(Objects::This)",
        ),
        (
            "bedlam reveler",
            "static_abilities.0.mode.ReduceCost.dynamic_count",
            "Amount::Count(&cards_in(Zone::Graveyard, &Players::You, "
            "Filter::Types(Types::INSTANT.union(Types::SORCERY))))",
        ),
        (
            "elvish eulogist",
            "abilities.0.effect.amount",
            "Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Subtype(Subtype::Elf)))",
        ),
        (
            "animar, soul of elements",
            "static_abilities.0.mode.ReduceCost.dynamic_count",
            "Amount::Counters(Objects::This, CounterKind::PlusOne)",
        ),
        (
            "chainsaw",
            "static_abilities.0.modifications.0.value",
            "Amount::Counters(Objects::This, CounterKind::Rev)",
        ),
        (
            "fungal behemoth",
            "static_abilities.0.modifications.0.value",
            "Amount::Counters(permanents_controlled_by(&Players::You, Filter::Types(Types::CREATURE)), "
            "CounterKind::PlusOne)",
        ),
        (
            "the speed demon",
            "triggers.0.execute.effect.count",
            "Amount::Speed(Players::You)",
        ),
        (
            "aboshan's desire",
            "static_abilities.1.condition.lhs",
            "Amount::Count(&graveyard_of(&Players::You))",
        ),
        (
            "fear of death",
            "static_abilities.0.modifications.0.value.inner",
            "Amount::Count(&graveyard_of(&Players::You))",
        ),
    ),
)
def test_reads_amount(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    value, build = at(cards[name], path)
    assert amount(value, build) == expected


@pytest.mark.parametrize(
    ("name", "path", "quantity", "expected"),
    (
        (
            "cruel bargain",
            "abilities.0.sub_ability.effect.amount",
            {"type": "Ref", "qty": {"type": "LifeTotal"}},
            "Amount::Half { of: &Amount::Life(Players::You), round_up: true }",
        ),
        (
            "hydroid krasis",
            "triggers.0.execute.sub_ability.effect.count",
            {"type": "Fixed", "value": 7},
            "Amount::Half { of: &Amount::Fixed(7), round_up: false }",
        ),
    ),
)
def test_reads_half_with_supported_inner_amount(
    cards: dict[str, Json], name: str, path: str, quantity: Json, expected: str
) -> None:
    value, build = at(cards[name], path)
    # The current LifeTotal reader requires "your life total" and Variable has no reader.
    build.description = build.description.replace(
        "half your life,", "half your life total,"
    )
    assert amount({**cast(Json, value), "inner": quantity}, build) == expected


def test_counts_objects_under_an_offset(cards: dict[str, Json]) -> None:
    value, build = at(cards["welding sparks"], "abilities.0.effect.amount")
    assert amount(value, build) == (
        "Amount::Plus(3, &Amount::Count(&permanents(Filter::All(&["
        "Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]))))"
    )


def test_uses_most_recent_target_for_counters(cards: dict[str, Json]) -> None:
    value, build = at(cards["sporogenesis"], "triggers.1.execute.effect.count")
    with pytest.raises(Unsupported) as raised:
        amount(value, build)
    assert raised.value.node_kind == "target:ParentTarget"

    build.add_target("TargetSpec::player()")
    build.add_target("TargetSpec::creature()")
    assert (
        amount(value, build) == "Amount::Counters(nth_target(1), CounterKind::Fungus)"
    )


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        ("drown in dreams", "abilities.1.effect.count", "qty:Variable"),
        (
            "cruel bargain",
            "abilities.0.sub_ability.effect.amount",
            "statics:LifeTotal@other-player",
        ),
        (
            "hydroid krasis",
            "triggers.0.execute.sub_ability.effect.count",
            "qty:Variable",
        ),
        (
            "death's shadow",
            "static_abilities.0.modifications.0.value",
            "amount:Multiply.factor",
        ),
        ("rush of dread", "abilities.0.effect.count", "amount:HalfRounded.rounding"),
        ("banshee", "abilities.0.effect.amount", "amount:HalfRounded.rounding"),
        (
            "the endstone",
            "triggers.1.execute.effect.amount",
            "amount:HalfRounded.rounding",
        ),
        ("traumatize", "abilities.0.effect.count", "qty:TargetZoneCardCount"),
        ("blood tribute", "abilities.0.effect.amount", "qty:TargetLifeTotal"),
        ("kiku's shadow", "abilities.0.effect.amount", "qty:TargetPower"),
        (
            "goblin razerunners",
            "triggers.0.execute.effect.amount",
            "qty:CountersOnSelf.counter_type",
        ),
        (
            "armorcraft judge",
            "triggers.0.execute.effect.count",
            "qty:CountersOnSelf.counter_type",
        ),
        (
            "lux artillery",
            "triggers.1.condition.lhs",
            "qty:CountersOnObjects.counter_type",
        ),
    ),
)
def test_rejects_amount(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    value, build = at(cards[name], path)
    with pytest.raises(Unsupported) as raised:
        amount(value, build)
    assert raised.value.node_kind == expected


@pytest.mark.parametrize("offset", (0, -1))
def test_rejects_nonpositive_offset(cards: dict[str, Json], offset: int) -> None:
    value, build = at(cards["welding sparks"], "abilities.0.effect.amount")
    with pytest.raises(Unsupported) as raised:
        amount({**cast(Json, value), "offset": offset}, build)
    assert raised.value.node_kind == "amount:Offset.offset"


@pytest.mark.parametrize(
    ("name", "path", "expected", "specs"),
    (
        (
            "political trickery",
            "abilities.0.effect",
            "exchange_control(nth_target(0), nth_target(1))",
            (
                "TargetSpec::permanent(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]))",
                "TargetSpec::permanent(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::EachOpponent)]))",
            ),
        ),
        (
            "avarice totem",
            "abilities.0.effect",
            "exchange_control(this(), nth_target(0))",
            ("TargetSpec::permanent(Filter::Not(&Filter::Types(Types::LAND)))",),
        ),
        (
            "oko, thief of crowns",
            "abilities.2.effect",
            "exchange_control(nth_target(0), nth_target(1))",
            (
                "TargetSpec::permanent(Filter::All(&[Filter::Types(Types::ARTIFACT.union(Types::CREATURE)), Filter::Whose(&Players::You)]))",
                "TargetSpec::permanent(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::EachOpponent), power_at_most(3)]))",
            ),
        ),
    ),
)
def test_reads_exchange(
    cards: dict[str, Json], name: str, path: str, expected: str, specs: tuple[str, ...]
) -> None:
    value, build = at(cards[name], path)
    assert effect(Node(value, "effect"), build, None) == expected
    assert tuple(build.targets) == specs


def test_ability_lists_both_exchange_targets(cards: dict[str, Json]) -> None:
    value, build = at(cards["political trickery"], "abilities.0")
    assert phase_draft.ability(value, build).expression() == (
        "Ability::spell().targeting(&["
        "TargetSpec::permanent(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)])), "
        "TargetSpec::permanent(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::EachOpponent)]))"
        "]).effect(&exchange_control(nth_target(0), nth_target(1)))"
    )


@pytest.mark.parametrize(
    ("name", "path", "expected"),
    (
        ("switcheroo", "abilities.0.effect", "target_b:Typed.same_as_target_a"),
        (
            "visions of duplicity",
            "abilities.0.effect",
            "target_b:Typed.same_as_target_a",
        ),
        ("shifting loyalties", "abilities.0.effect", "properties:SharesQuality"),
        ("arteeoh, dread scavenger", "triggers.0.execute.effect", "properties:Another"),
        ("perplexing chimera", "triggers.0.execute.effect", "target_b:ParentTarget"),
        ("sudden substitution", "abilities.0.effect", "target_a.type_filters"),
    ),
)
def test_rejects_exchange(
    cards: dict[str, Json], name: str, path: str, expected: str
) -> None:
    value, build = at(cards[name], path)
    with pytest.raises(Unsupported) as raised:
        effect(Node(value, "effect"), build, None)
    assert raised.value.node_kind == expected
    assert not build.targets


def test_registers_bridge_readers() -> None:
    assert {
        "Devotion",
        "Offset",
        "Multiply",
        "HalfRounded",
        "SelfToughness",
        "ZoneCardCount",
        "CountersOnSelf",
        "CountersOnObjects",
        "CountersOnTarget",
        "Speed",
    } <= set(QUANTITIES)
    assert "ExchangeControl" in EFFECTS


def test_graveyard_size_names_only_your_graveyard(cards: dict[str, Json]) -> None:
    """`qty:GraveyardSize` has no player field, so a description that does not say "your
    graveyard" is rejected: the draft could not tell whose graveyard Phase counted."""
    value, build = at(
        cards["fear of death"], "static_abilities.0.modifications.0.value.inner"
    )
    build.description = (
        "Enchanted creature gets -X/-0, where X is the number of cards in a graveyard."
    )
    with pytest.raises(Unsupported) as raised:
        amount(value, build)
    assert raised.value.node_kind == "qty:GraveyardSize"
