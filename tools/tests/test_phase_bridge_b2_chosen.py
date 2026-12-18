"""The reader of Phase's `Choose` effect: an as-enters choice and a resolution choice."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft import effects, statics, targets

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b2_chosen.json"


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def replacement_of(card: card_store.Json, index: int = 0) -> card_store.Json:
    return cast(list[card_store.Json], card["replacements"])[index]


def resolution_effect(card: card_store.Json) -> card_store.Json:
    ability = cast(list[card_store.Json], card["abilities"])[0]
    return cast(card_store.Json, ability["effect"])


def read_effect(raw: card_store.Json) -> str:
    return effects.effect(
        phase_draft.Node(copy.deepcopy(raw), "effect"), phase_draft.Build(), None
    )


@pytest.mark.parametrize(
    ("card", "kind"),
    [
        ("stuffy_doll", "Player"),
        ("nyxathid", "Opponent"),
        ("convincing_mirage", "BasicLandType"),
    ],
)
def test_an_as_enters_choice_is_a_choose_as_enters_replacement(
    phase: dict[str, card_store.Json], card: str, kind: str
) -> None:
    assert phase_draft.replacement(replacement_of(phase[card])).expression() == (
        f"Ability::replacing(&Replacement::choose_as_enters(ChosenKind::{kind}))"
    )


def test_a_color_choice_leaves_the_enters_tapped_replacement_alone(
    phase: dict[str, card_store.Json],
) -> None:
    heart = phase["coldsteel_heart"]
    expressions = {
        phase_draft.replacement(raw).expression()
        for raw in cast(list[card_store.Json], heart["replacements"])
    }
    assert expressions == {
        "Ability::replacing(&Replacement::ENTERS_TAPPED)",
        "Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color))",
    }


@pytest.mark.parametrize(
    ("card", "kind"), [("fertile_imagination", "CardType"), ("addle", "Color")]
)
def test_a_choice_during_resolution_is_a_choose_value_effect(
    phase: dict[str, card_store.Json], card: str, kind: str
) -> None:
    assert read_effect(resolution_effect(phase[card])) == (
        f"choose_value(you(), ChosenKind::{kind})"
    )


def test_a_land_type_choice_is_rejected(phase: dict[str, card_store.Json]) -> None:
    # "Choose a land type" is not a basic land type.
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.replacement(replacement_of(phase["shimmer"]))
    assert raised.value.node_kind == "effect:Choose.choice_type"
    resolution = copy.deepcopy(resolution_effect(phase["addle"]))
    resolution["choice_type"] = "LandType"
    with pytest.raises(phase_draft.Unsupported) as raised:
        read_effect(resolution)
    assert raised.value.node_kind == "effect:Choose.choice_type"


def test_a_choice_in_the_wrong_place_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    persistent = copy.deepcopy(resolution_effect(phase["addle"]))
    persistent["persist"] = True
    with pytest.raises(phase_draft.Unsupported, match="persist"):
        read_effect(persistent)
    not_persisted = copy.deepcopy(replacement_of(phase["nyxathid"]))
    cast(card_store.Json, cast(card_store.Json, not_persisted["execute"])["effect"])[
        "persist"
    ] = False
    with pytest.raises(phase_draft.Unsupported, match="persist"):
        phase_draft.replacement(not_persisted)


def test_a_conditional_as_enters_choice_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    conditional = copy.deepcopy(replacement_of(phase["stuffy_doll"]))
    conditional["valid_card"] = {"type": "Any"}
    with pytest.raises(phase_draft.Unsupported, match="valid_card"):
        phase_draft.replacement(conditional)


def test_the_chosen_player_clause_stays_unsupported(
    phase: dict[str, card_store.Json],
) -> None:
    # Phase writes the "chosen player" damage target as a `ParentTarget`, which names no
    # player, so no reader can tell it from a parent's target.
    trigger = cast(list[card_store.Json], phase["stuffy_doll"]["triggers"])[0]
    with pytest.raises(phase_draft.Unsupported):
        phase_draft.triggered(trigger)


def affected(card: card_store.Json, index: int = 0) -> card_store.Json:
    statics = cast(list[card_store.Json], card["static_abilities"])
    return cast(card_store.Json, statics[index]["affected"])


def read_filter(raw: card_store.Json) -> str:
    return targets.filter_of(
        phase_draft.Node(copy.deepcopy(raw), "target"), phase_draft.Build()
    )


@pytest.mark.parametrize(
    ("card", "index", "expression"),
    [
        (
            "heraldic_banner",
            0,
            "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
            "Filter::Chosen(ChosenKind::Color)])",
        ),
        ("archon_of_valors_reach", 0, "Filter::Chosen(ChosenKind::CardType)"),
    ],
)
def test_a_chosen_value_property_is_a_chosen_filter(
    phase: dict[str, card_store.Json], card: str, index: int, expression: str
) -> None:
    assert read_filter(affected(phase[card], index)) == expression


def test_a_chosen_creature_type_property_is_a_chosen_filter(
    phase: dict[str, card_store.Json],
) -> None:
    # Adaptive Automaton's "Other creatures you control of the chosen type": the property
    # list is read in order, and "Another" is the next property's reader.
    raw = copy.deepcopy(affected(phase["adaptive_automaton"], 1))
    properties = cast(list[card_store.Json], raw["properties"])
    raw["properties"] = properties[:1]
    assert read_filter(raw) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Chosen(ChosenKind::CreatureType)])"
    )


def test_a_chosen_value_property_with_more_fields_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    raw = copy.deepcopy(affected(phase["heraldic_banner"]))
    properties = cast(list[card_store.Json], raw["properties"])
    properties[0] = {"type": "IsChosenColor", "color": "Red"}
    with pytest.raises(phase_draft.Unsupported):
        read_filter(raw)


@pytest.mark.parametrize("card", ["coldsteel_heart", "heraldic_banner"])
def test_chosen_color_mana_produces_kinds_chosen(
    phase: dict[str, card_store.Json], card: str
) -> None:
    ability = cast(list[card_store.Json], phase[card]["abilities"])[0]
    assert phase_draft.ability(ability).expression() == (
        "Ability::mana_of(Cost::TAP, &[Term::chosen_color()])"
    )


def test_chosen_color_mana_with_count_other_than_one_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    ability = copy.deepcopy(
        cast(list[card_store.Json], phase["heraldic_banner"]["abilities"])[0]
    )
    effect = cast(card_store.Json, ability["effect"])
    produced = cast(card_store.Json, effect["produced"])
    produced["count"] = {"type": "Fixed", "value": 2}
    with pytest.raises(phase_draft.Unsupported) as raised:
        phase_draft.ability(ability)
    assert raised.value.node_kind == "mana_produced:ChosenColor"


@pytest.mark.parametrize(
    ("card", "expected"),
    [
        (
            "adaptive_automaton",
            "Modification::Chosen { kind: ChosenKind::CreatureType, set: false }",
        ),
        (
            "metallic_mimic",
            "Modification::Chosen { kind: ChosenKind::CreatureType, set: false }",
        ),
        (
            "convincing_mirage",
            "Modification::Chosen { kind: ChosenKind::BasicLandType, set: true }",
        ),
    ],
)
def test_add_chosen_subtype_reads_kind_from_as_enters_choose(
    phase: dict[str, card_store.Json], card: str, expected: str
) -> None:
    build = phase_draft.Build()
    phase_draft.replacement(replacement_of(phase[card]), build)
    static_raw = cast(list[card_store.Json], phase[card]["static_abilities"])[0]
    assert statics.static(static_raw, build).expression() == (
        f"Ability::static_ability(&LayerSpec {{ affected: Objects::This, condition: None, "
        f"modifications: &[{expected}] }})"
    )


def test_add_chosen_subtype_without_as_enters_choose_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    static_raw = cast(
        list[card_store.Json], phase["adaptive_automaton"]["static_abilities"]
    )[0]
    with pytest.raises(phase_draft.Unsupported) as raised:
        statics.static(static_raw, phase_draft.Build())
    assert raised.value.node_kind == "modification:AddChosenSubtype"


def test_dream_thrush_resolution_choice_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    ability = cast(list[card_store.Json], phase["dream_thrush"]["abilities"])[0]
    sub = cast(card_store.Json, ability["sub_ability"])
    generic = cast(card_store.Json, sub["effect"])
    static_raw = cast(list[card_store.Json], generic["static_abilities"])[0]
    mod = cast(list[card_store.Json], static_raw["modifications"])[0]
    build = phase_draft.Build()
    phase_draft.replacement(replacement_of(phase["convincing_mirage"]), build)
    build.description = cast(str, static_raw["description"])
    with pytest.raises(phase_draft.Unsupported) as raised:
        statics.modification(mod, build)
    assert raised.value.node_kind == "modification:AddChosenSubtype"


def test_add_chosen_color_modification_and_rejection(
    phase: dict[str, card_store.Json],
) -> None:
    ability = cast(list[card_store.Json], phase["distorting_lens"]["abilities"])[0]
    sub = cast(card_store.Json, ability["sub_ability"])
    generic = cast(card_store.Json, sub["effect"])
    static_raw = cast(list[card_store.Json], generic["static_abilities"])[0]
    mod = cast(list[card_store.Json], static_raw["modifications"])[0]

    # Distorting Lens's "the color of your choice" is a resolution choice and is rejected.
    build = phase_draft.Build()
    build.description = cast(str, static_raw["description"])
    with pytest.raises(phase_draft.Unsupported) as raised:
        statics.modification(mod, build)
    assert raised.value.node_kind == "modification:AddChosenColor"

    # Static "in addition to its other colors" and "is the chosen color" are accepted.
    build.description = (
        "All permanents are the chosen color in addition to their other colors."
    )
    assert (
        statics.modification(mod, build)
        == "Modification::Chosen { kind: ChosenKind::Color, set: false }"
    )
    build.description = "Enchanted permanent is the chosen color."
    assert (
        statics.modification(mod, build)
        == "Modification::Chosen { kind: ChosenKind::Color, set: true }"
    )


def test_nyxathid_dropped_for_each_static_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    static_raw = cast(list[card_store.Json], phase["nyxathid"]["static_abilities"])[0]
    with pytest.raises(phase_draft.Unsupported) as raised:
        statics.static(static_raw, phase_draft.Build())
    assert raised.value.node_kind == "modifications:for-each-dropped"


def test_caged_sun_as_enters_choice_and_chosen_color_filter(
    phase: dict[str, card_store.Json],
) -> None:
    assert phase_draft.replacement(replacement_of(phase["caged_sun"])).expression() == (
        "Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color))"
    )
    assert read_filter(affected(phase["caged_sun"], 0)) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Chosen(ChosenKind::Color)])"
    )
