"""Heroic's "Whenever you cast a spell that targets this creature" and its neighbours: the
`Targets` and `TargetsOnly` properties and the `SpellCast` trigger that holds them."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.targets import filter_of

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b2_targets_filter.json"
)


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def drafted(card: card_store.Json) -> str:
    """The ability the card's one trigger becomes, read with its face's Oracle lines."""
    build = Build(
        oracle_lines=cast(str, card["oracle_text"]).split("\n"),
        made_tokens=lambda: cast(list[card_store.Json], card.get("tokens", [])),
    )
    return phase_draft.triggered(copy.deepcopy(card["trigger"]), build).expression()


def test_gnarlback_rhino_draws_for_a_spell_that_targets_it(
    phase: dict[str, card_store.Json],
) -> None:
    assert drafted(phase["gnarlback_rhino"]) == (
        "Ability::triggered(&Trigger::casts(Players::You, targets_this()))"
        ".effect(&draw(you(), 1))"
    )


def test_akroan_skyguard_is_heroic(phase: dict[str, card_store.Json]) -> None:
    assert drafted(phase["akroan_skyguard"]) == (
        "Ability::triggered(&Trigger::casts(Players::You, targets_this())).heroic()"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


def leyline_instants(phase: dict[str, card_store.Json]) -> dict[str, object]:
    """A spell filter with the properties of Leyline of Resonance's instant half of its
    `Or` spell filter, `TargetsOnly` and `HasSingleTarget`, of any spell ("Card"): Phase's
    instant type is no permanent type the targets family reads."""
    trigger = cast(dict[str, card_store.Json], phase["leyline_of_resonance"]["trigger"])
    valid_card = cast(dict[str, list[dict[str, object]]], trigger["valid_card"])
    instants = copy.deepcopy(valid_card["filters"][0])
    instants["type_filters"] = ["Card"]
    return instants


def test_targets_only_a_single_creature_you_control(
    phase: dict[str, card_store.Json],
) -> None:
    description = cast(
        str,
        cast(dict[str, card_store.Json], phase["leyline_of_resonance"]["trigger"])[
            "description"
        ],
    )
    build = Build(description=description)
    spell = leyline_instants(phase)
    spell["properties"] = [
        *cast(list[object], spell["properties"]),
        {"type": "InZone", "zone": "Stack"},
    ]
    assert filter_of(Node(spell, "spell"), build) == (
        "Filter::Targets { what: "
        "&Recipients::Permanents(Objects::All { zone: Zone::Battlefield, filter: "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]) }), "
        "only: true }"
    )


def test_targets_only_needs_its_words(phase: dict[str, card_store.Json]) -> None:
    spell = leyline_instants(phase)
    spell["properties"] = [
        *cast(list[object], spell["properties"]),
        {"type": "InZone", "zone": "Stack"},
    ]
    build = Build(
        description="Whenever you cast an instant spell that targets a creature"
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        filter_of(Node(spell, "spell"), build)
    assert raised.value.node_kind == "properties:TargetsOnly"


def test_the_whole_leyline_trigger_stays_unsupported(
    phase: dict[str, card_store.Json],
) -> None:
    """Its spell filter is an `Or` of two typed filters with properties, which has no plain reading."""
    card = phase["leyline_of_resonance"]
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast@spell that targets"


def test_a_spell_that_targets_any_target_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    card = copy.deepcopy(phase["gnarlback_rhino"])
    trigger = cast(dict[str, dict[str, list[dict[str, object]]]], card["trigger"])
    trigger["valid_card"]["properties"][0]["filter"] = {"type": "Any"}
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "properties:Targets"


@pytest.mark.parametrize(
    ("name", "trigger"),
    [
        (
            "satyr_enchanter",
            "Trigger::casts(Players::You, Filter::Types(Types::ENCHANTMENT))",
        ),
        ("kiln_fiend", "Trigger::casts(Players::You, instant_or_sorcery())"),
        ("ishai", "Trigger::casts(Players::EachOpponent, Filter::Any)"),
        (
            "balefire_liege",
            "Trigger::casts(Players::You, Filter::Colors(Colors::WHITE))",
        ),
        ("sky_scourer", "Trigger::casts(Players::You, Filter::Colorless)"),
        ("glademuse", "Trigger::casts(each_player(), Filter::Any)"),
        ("animar", "Trigger::casts(Players::You, Filter::Types(Types::CREATURE))"),
    ],
)
def test_a_plain_cast_trigger_reads_its_words(
    phase: dict[str, card_store.Json], name: str, trigger: str
) -> None:
    assert drafted(phase[name]).startswith(f"Ability::triggered(&{trigger})")


def test_a_cast_phrasing_without_a_filter_names_its_gap(
    phase: dict[str, card_store.Json],
) -> None:
    card = phase["etherium_spinner"]
    trigger = cast(card_store.Json, card["trigger"])
    trigger["description"] = "Whenever you cast a historic spell, draw a card."
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast@historic"


def test_a_cast_trigger_whose_node_disagrees_with_its_words_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    """Satyr Enchanter's words say "enchantment" but the spell filter says creature."""
    card = copy.deepcopy(phase["satyr_enchanter"])
    trigger = cast(dict[str, dict[str, list[str]]], card["trigger"])
    trigger["valid_card"]["type_filters"] = ["Creature"]
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast"


@pytest.mark.parametrize(
    ("name", "trigger"),
    [
        (
            "battlewand_oak",
            "Trigger::casts(Players::You, Filter::Subtype(Subtype::Treefolk))",
        ),
        (
            "blademane_baku",
            "Trigger::casts(Players::You, Filter::AnyOf(&[Filter::Subtype(Subtype::Spirit), "
            "Filter::Subtype(Subtype::Arcane)]))",
        ),
    ],
)
def test_a_cast_trigger_reads_subtypes_and_lists(
    phase: dict[str, card_store.Json], name: str, trigger: str
) -> None:
    assert drafted(phase[name]).startswith(f"Ability::triggered(&{trigger})")


def test_alela_creates_a_token_for_an_artifact_or_enchantment_spell(
    phase: dict[str, card_store.Json],
) -> None:
    assert drafted(phase["alela_artful_provocateur"]) == (
        "Ability::triggered(&Trigger::casts(Players::You, "
        "Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::ENCHANTMENT)])))"
        ".effect(&create_tokens(you(), &FAERIE, 1))"
    )


def test_steelburr_champion_gets_a_counter_for_an_opponents_noncreature_spell(
    phase: dict[str, card_store.Json],
) -> None:
    assert drafted(phase["steelburr_champion"]) == (
        "Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature()))"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


@pytest.mark.parametrize(
    ("name", "field", "value"),
    [
        ("alela_artful_provocateur", "filters", []),
        ("alela_artful_provocateur", "controller", "You"),
        ("steelburr_champion", "type_filters", ["Card"]),
        ("steelburr_champion", "properties", [{"type": "HasColor", "color": "Blue"}]),
    ],
)
def test_a_cast_trigger_rejects_a_missing_or_extra_spell_qualification(
    phase: dict[str, card_store.Json], name: str, field: str, value: object
) -> None:
    card = copy.deepcopy(phase[name])
    trigger = cast(dict[str, card_store.Json], card["trigger"])
    trigger["valid_card"][field] = value
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast"


def test_a_cast_trigger_rejects_the_wrong_caster(
    phase: dict[str, card_store.Json],
) -> None:
    card = copy.deepcopy(phase["alela_artful_provocateur"])
    trigger = cast(card_store.Json, card["trigger"])
    trigger["valid_target"] = None
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast"


def test_a_cast_trigger_with_a_subtype_the_filter_lacks_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    """Armory Paladin's words say "Aura or Equipment" but the second member says Aura too."""
    card = copy.deepcopy(phase["armory_paladin"])
    trigger = cast(dict[str, dict[str, list[dict[str, list[object]]]]], card["trigger"])
    trigger["valid_card"]["filters"][1]["type_filters"] = [{"Subtype": "Aura"}]
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast"
