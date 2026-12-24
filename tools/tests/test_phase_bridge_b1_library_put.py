"""Where looked-at, revealed and found cards go: Collected Company's dig onto the
battlefield, Hermit Druid's reveal-until with the rest into the graveyard, Cultivate's split
search, and Stock Up's plain dig into the hand."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node, fixed
from vellum_tools.phase_draft.registry import PROPERTIES

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1_library_put.json"

BASIC_LAND = (
    "Filter::All(&[Filter::Types(Types::LAND), Filter::Supertypes(Supertypes::BASIC)])"
)


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


@pytest.fixture
def mana_value(monkeypatch: pytest.MonkeyPatch) -> None:
    """A stand-in reader for "mana value N or less", whose own reader another module owns,
    so that these tests read only this module's rules."""

    def at_most(node: Node, build: Build) -> str:
        return f"mana_value_at_most({fixed(node.take('value'))})"

    monkeypatch.setitem(PROPERTIES.readers, "CmcLE", at_most)


def draft(ability: card_store.Json) -> str:
    return phase_draft.ability(copy.deepcopy(ability)).expression()


@pytest.mark.usefixtures("mana_value")
def test_collected_company_puts_up_to_two_creatures_onto_the_battlefield(
    phase: dict[str, card_store.Json],
) -> None:
    assert draft(phase["collected_company"]) == (
        "Ability::spell().effect(&dig_choose(you(), 6, &Choose { count: 2, up_to: true, "
        "filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]), "
        "to: PutTo::Battlefield { tapped: false }, different: None }, "
        "LibraryRest::Bottom(LibraryOrder::Any)))"
    )


@pytest.mark.usefixtures("mana_value")
def test_a_dig_whose_text_names_no_bottom_order_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    ability = copy.deepcopy(phase["collected_company"])
    ability["description"] = cast(str, ability["description"]).replace(
        " in any order", ""
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        draft(ability)
    assert raised.value.node_kind == "Dig.rest_destination:order"


def test_stock_up_takes_two_into_hand_as_the_older_cards_do(
    phase: dict[str, card_store.Json],
) -> None:
    assert draft(phase["stock_up"]) == (
        "Ability::spell().effect(&dig(you(), 5, taken_into_hand(2), LibraryOrder::Any))"
    )


def test_hermit_druid_puts_the_rest_into_the_graveyard_from_its_text(
    phase: dict[str, card_store.Json],
) -> None:
    assert draft(phase["hermit_druid"]) == (
        'Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))'
        f".effect(&reveal_until_then(you(), {BASIC_LAND}, &Revealed {{ "
        "found: PutTo::Hand { reveal: false }, rest: LibraryRest::Graveyard, matches: 1 }))"
    )


def test_a_reveal_until_whose_rest_is_not_a_known_phrase_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    ability = copy.deepcopy(phase["hermit_druid"])
    ability["description"] = cast(str, ability["description"]).replace(
        "and all other cards revealed this way into your graveyard",
        "and the other cards revealed on top of your library",
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        draft(ability)
    assert raised.value.node_kind == "RevealUntil.rest_destination"


def test_cultivate_splits_the_two_lands_between_the_battlefield_and_the_hand(
    phase: dict[str, card_store.Json],
) -> None:
    assert draft(phase["cultivate"]) == (
        "Ability::spell().effect(&Effect::Search { player: Players::You, "
        f"filter: {BASIC_LAND}, count: Amount::Fixed(2), found: Found::Split {{ "
        "first: PutTo::Battlefield { tapped: true }, "
        "rest: PutTo::Hand { reveal: false } } })"
    )


def test_a_split_search_in_other_words_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    ability = copy.deepcopy(phase["cultivate"])
    ability["description"] = cast(str, ability["description"]).replace(
        "put one onto the battlefield tapped and the other into your hand",
        "put one into your hand and the other onto the battlefield tapped",
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        draft(ability)
    assert raised.value.node_kind == "SearchLibrary:split"
