"""Library searches, read from the real Phase JSON of cards that search."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import compose, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-search.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
BASIC_LAND = (
    "Filter::All(&[Filter::Types(Types::LAND), Filter::Supertypes(Supertypes::BASIC)])"
)


def normalize(value: dict[str, object]) -> None:
    """What `shapes.card` does to each link before any reader sees it."""
    shapes.ability(value)
    child = value.get("sub_ability")
    if isinstance(child, dict):
        normalize(child)  # type: ignore[arg-type]


def effects(card: str) -> tuple[str, ...]:
    value = copy.deepcopy(CARDS[card])
    normalize(value)
    build = phase_draft.Build(oracle_lines=[str(value["description"])])
    build.description = str(value["description"])
    return compose.ability(value, build).effects


def rejected(card: str) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        effects(card)
    return raised.value.node_kind


def test_an_older_wording_for_a_tapped_land() -> None:
    # "A Mountain card" is any card with the subtype, so the land type Phase adds goes.
    mountain = "Filter::Subtype(Subtype::Mountain)"
    assert effects("Alpine Guide") == (
        f"may(you(), &search(you(), {mountain}, Found::OntoBattlefieldTapped))",
    )


def test_up_to_three_cards_into_the_graveyard() -> None:
    assert effects("Buried Alive") == (
        "Effect::Search { player: Players::You, filter: Filter::Types(Types::CREATURE), "
        "count: Amount::Fixed(3), found: Found::IntoGraveyard }",
    )


def test_exactly_three_cards_and_the_next_sentence() -> None:
    assert effects("Manipulate Fate") == (
        "Effect::Search { player: Players::You, filter: Filter::Any, "
        "count: Amount::Fixed(3), found: Found::Exile }",
        "draw(you(), 1)",
    )


def test_a_sentence_after_the_shuffle() -> None:
    assert effects("Environmental Sciences") == (
        f"search(you(), {BASIC_LAND}, Found::RevealToHand)",
        "gain_life(you(), 2)",
    )


def test_two_cards_split_between_hand_and_graveyard() -> None:
    assert effects("Fork in the Road") == (
        f"Effect::Search {{ player: Players::You, filter: {BASIC_LAND}, "
        "count: Amount::Fixed(2), found: Found::Split { first: "
        "PutTo::Hand { reveal: true }, rest: PutTo::Graveyard } }",
    )


def test_words_the_found_cannot_say_are_rejected() -> None:
    # "... onto the battlefield tapped under target player's control"
    assert rejected("Yavimaya Dryad") == "SearchLibrary.wording"


def test_a_later_link_may_not_name_the_card_twice() -> None:
    assert rejected("Nahiri, the Harbinger") == "SearchLibrary.sub_ability:ParentTarget"
