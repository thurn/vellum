"""Pinned Phase fixtures for battlefield properties and activated mana products."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import Build, Node, Unsupported, ability, triggered
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.registry import PRODUCED, PROPERTIES
from vellum_tools.phase_draft.statics import static
from vellum_tools.phase_draft.targets import filter_of, target

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b7-filters-mana.json"


@pytest.fixture
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def at(value: object, *path: str | int) -> object:
    for step in path:
        if isinstance(step, int):
            assert isinstance(value, list)
            value = cast(list[object], value)[step]
        else:
            assert isinstance(value, dict)
            value = cast(Json, value)[step]
    return value


def read_product(value: object, payment: str) -> str:
    node = Node(at(value, "effect", "produced"), "mana produced")
    result = PRODUCED.reader(node.take("type"))(node, Build(), payment)
    node.finish()
    return result


def test_property_and_mana_keys_are_registered() -> None:
    assert {
        "FaceDown",
        "EnteredThisTurn",
        "AttackedThisTurn",
        "Colorless",
        "AnyOf",
    } <= set(PROPERTIES)
    assert {
        "AnyCombination",
        "ChoiceAmongCombinations",
        "Mixed",
        "AnyInCommandersColorIdentity",
    } <= set(PRODUCED)


def test_nosy_goblin_targets_a_face_down_creature(phase: dict[str, Json]) -> None:
    assert ability(at(phase["nosy goblin"], "abilities", 0)).expression() == (
        "Ability::activated(tap_and_sacrifice()).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::FaceDown]))).effect(&destroy(target()))"
    )


def test_goro_goro_and_satoru_reads_creatures_that_entered(
    phase: dict[str, Json],
) -> None:
    raw = at(phase["goro-goro and satoru"], "triggers", 0, "valid_source")
    assert filter_of(Node(raw, "valid_source"), Build()) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::EnteredThisTurn])"
    )


def test_the_mary_janes_reads_creatures_that_attacked(phase: dict[str, Json]) -> None:
    raw = at(
        phase["the mary janes"],
        "static_abilities",
        0,
        "mode",
        "ReduceCost",
        "dynamic_count",
        "filter",
    )
    assert filter_of(Node(raw, "dynamic_count.filter"), Build()) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::AttackedThisTurn])"
    )


def test_tide_drifter_reads_colorless(phase: dict[str, Json]) -> None:
    raw = at(phase["tide drifter"], "static_abilities", 0, "affected")
    with pytest.raises(Unsupported) as raised:
        filter_of(Node(raw, "affected"), Build())
    assert raised.value.node_kind == "target_property:Another"
    prop = Node(at(raw, "properties", 1), "target property")
    assert PROPERTIES.reader(prop.take("type"))(prop, Build()) == "Filter::Colorless"
    prop.finish()


def test_stern_scolding_uses_equal_upper_bounds_in_either_order(
    phase: dict[str, Json],
) -> None:
    raw = cast(Json, at(phase["stern scolding"], "abilities", 0, "effect", "target"))
    expected = (
        "TargetSpec::one(TargetKind::Spell, "
        "Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::AnyOf(&[power_at_most(2), toughness_at_most(2)])]))"
    )
    assert target(raw, Build()).spec == expected
    props = cast(list[Json], at(raw, "properties", 0, "props"))
    props.reverse()
    assert target(raw, Build()).spec == expected
    props[0]["value"] = {"type": "Fixed", "value": 3}
    with pytest.raises(Unsupported) as raised:
        target(raw, Build())
    assert raised.value.node_kind == "properties:AnyOf.props"


@pytest.mark.parametrize(
    ("name", "path"),
    [
        ("repel calamity", ("abilities", 0, "effect", "target")),
        ("rootless yew", ("triggers", 0, "execute", "effect", "filter")),
    ],
)
def test_any_of_rejects_lower_bounds(
    phase: dict[str, Json],
    name: str,
    path: tuple[str | int, ...],
) -> None:
    with pytest.raises(Unsupported) as raised:
        filter_of(Node(at(phase[name], *path), "filter"), Build())
    assert raised.value.node_kind == "properties:AnyOf.props"


def test_face_down_cost_reductions_stop_before_the_property_reader(
    phase: dict[str, Json],
) -> None:
    with pytest.raises(Unsupported) as raised:
        static(at(phase["dream chisel"], "static_abilities", 0), Build())
    assert raised.value.node_kind == "properties:FaceDown.spell_filter"
    with pytest.raises(Unsupported) as raised:
        ability(at(phase["panoptic projektor"], "abilities", 0))
    assert raised.value.node_kind == "effect:ReduceNextSpellCost"


@pytest.mark.parametrize("name", ["yarus, roar of the old gods", "cryptic pursuit"])
def test_leaves_triggers_stop_before_the_face_down_property_reader(
    phase: dict[str, Json],
    name: str,
) -> None:
    with pytest.raises(Unsupported) as raised:
        triggered(at(phase[name], "triggers", 1))
    assert raised.value.node_kind == "properties:FaceDown.leaves"


@pytest.mark.parametrize(
    ("name", "index", "expected"),
    [
        (
            "relic of sauron",
            0,
            "Ability::mana_of(Cost::TAP, "
            "&[Term::each_of((1 << ManaColor::Blue.index()) | (1 << ManaColor::Black.index()) "
            "| (1 << ManaColor::Red.index()), 2)])",
        ),
        (
            "cascading cataracts",
            1,
            'Ability::mana_of(Cost::of(mana("{5}"), &[CostPart::TAP]), '
            "&[Term::each_of((1 << ManaColor::White.index()) | (1 << ManaColor::Blue.index()) | "
            "(1 << ManaColor::Black.index()) | (1 << ManaColor::Red.index()) | "
            "(1 << ManaColor::Green.index()), 5)])",
        ),
        (
            "coral atoll",
            0,
            "Ability::mana_of(Cost::TAP, "
            "&[Term::of(ManaColor::Colorless, 1), Term::one(ManaColor::Blue)])",
        ),
        (
            "commander's sphere",
            0,
            "Ability::mana_of(Cost::TAP, &[Term::commander_identity(1)])",
        ),
        (
            "arcane signet",
            0,
            "Ability::mana_of(Cost::TAP, &[Term::commander_identity(1)])",
        ),
    ],
)
def test_mana_abilities(
    phase: dict[str, Json], name: str, index: int, expected: str
) -> None:
    assert ability(at(phase[name], "abilities", index)).expression() == expected


def test_cadaverous_bloom_drafts_uniform_choices(phase: dict[str, Json]) -> None:
    raw = at(phase["cadaverous bloom"], "abilities", 0)
    assert (
        ability(raw)
        .expression()
        .startswith(
            "Ability::mana(Cost::of_parts(&[CostPart::exile(1, Zone::Hand, Filter::Any)]), "
        )
    )
    assert read_product(raw, "Cost::TAP") == (
        "Ability::mana(Cost::TAP, ManaSet { colors: (1 << ManaColor::Black.index()) | "
        "(1 << ManaColor::Green.index()), amount: 2 })"
    )


@pytest.mark.parametrize(
    ("name", "pip", "first", "second"),
    [
        ("cascade bluffs", "{U/R}", "Blue", "Red"),
        ("mystic gate", "{W/U}", "White", "Blue"),
    ],
)
def test_filter_land_mana_drafts_all_three_combinations(
    phase: dict[str, Json],
    name: str,
    pip: str,
    first: str,
    second: str,
) -> None:
    raw = at(phase[name], "abilities", 1)
    with pytest.raises(Unsupported, match="mana cost.shards: unsupported shard"):
        ability(raw)
    payment = f'Cost::of(mana("{pip}"), &[CostPart::TAP])'
    assert read_product(raw, payment) == (
        f"Ability::mana_of({payment}, &[Term::each_of("
        f"(1 << ManaColor::{first}.index()) | (1 << ManaColor::{second}.index()), 2)])"
    )


def test_mana_only_for_abilities_casts_no_spell(phase: dict[str, Json]) -> None:
    drafted = ability(at(phase["omen hawker"], "abilities", 0))
    assert "cast: Filter::AnyOf(&[])" in drafted.expression()


@pytest.mark.parametrize(
    ("name", "index", "kind"),
    [
        ("axebane guardian", 0, "produced:AnyCombination.count"),
        ("manamorphose", 0, "effect:Mana.produced:AnyCombination"),
        (
            "altar of the lost",
            0,
            "effect.restrictions:SpellWithKeywordKindFromZone",
        ),
        ("exotic orchard", 0, "mana_produced:OpponentLandColors"),
        ("fellwar stone", 0, "mana_produced:OpponentLandColors"),
        ("pit of offerings", 1, "mana_produced:ChoiceAmongExiledColors"),
    ],
)
def test_nearby_mana_abilities_are_rejected(
    phase: dict[str, Json],
    name: str,
    index: int,
    kind: str,
) -> None:
    with pytest.raises(Unsupported) as raised:
        ability(at(phase[name], "abilities", index))
    assert raised.value.node_kind == kind


def test_incomplete_combinations_and_too_many_terms_are_rejected(
    phase: dict[str, Json],
) -> None:
    raw = at(phase["cascade bluffs"], "abilities", 1)
    options = cast(list[object], at(raw, "effect", "produced", "options"))
    options.pop()
    with pytest.raises(Unsupported) as raised:
        read_product(raw, "Cost::TAP")
    assert raised.value.node_kind == "produced:ChoiceAmongCombinations.options"

    raw = at(phase["coral atoll"], "abilities", 0)
    colors = cast(list[object], at(raw, "effect", "produced", "colors"))
    colors.extend(["Green", "White"])
    with pytest.raises(Unsupported) as raised:
        ability(raw)
    assert raised.value.node_kind == "produced:Mixed.terms"
