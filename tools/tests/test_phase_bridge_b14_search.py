"""Library searches, read from the real Phase JSON of cards that search."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import compose, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-search.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
BASIC = (
    "Filter::All(&[Filter::Types(Types::LAND), "
    "Filter::Supertypes(Supertypes::BASIC)])"
)


def normalize(value: dict[str, object]) -> None:
    """What `shapes.card` does to each link before any reader sees it."""
    shapes.ability(value)
    for key in ("sub_ability", "else_ability"):
        child = value.get(key)
        if isinstance(child, dict):
            normalize(child)  # type: ignore[arg-type]


def effects(card: str, value: dict[str, object] | None = None) -> tuple[str, ...]:
    value = copy.deepcopy(value or CARDS[card])
    normalize(value)
    text = str(value["description"])
    casting = ["CastingOption::Evidence(8)"] if "evidence" in text else []
    build = phase_draft.Build(oracle_lines=[text], casting=casting)
    build.description = text
    return compose.ability(value, build).effects


def rejected(card: str, *path: str) -> str:
    """The node kind of the refusal once the node at `path` has a kind nobody reads."""
    value = copy.deepcopy(CARDS[card])
    node = value
    for key in path:
        node = node[key]  # type: ignore[assignment]
    node["type"] = "NoSuchKind"
    with pytest.raises(phase_draft.Unsupported) as raised:
        effects(card, value)
    return raised.value.node_kind


def test_two_whole_searches_by_evidence() -> None:
    either = (
        "Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)])"
    )
    assert effects("Analyze the Pollen") == (
        "if_else(Condition::Paid(CastingKind::Evidence), "
        f"&search(you(), {either}, Found::RevealToHand), "
        f"&search(you(), {BASIC}, Found::RevealToHand))",
    )


def test_a_graveyard_hand_and_library() -> None:
    assert effects("Shaun & Rebecca, Agents") == (
        "Effect::SearchZones { searcher: Players::You, owner: &Players::You, zones: "
        "&[Zone::Graveyard, Zone::Hand, Zone::Library], filter: "
        'Filter::Named("The Animus"), count: Amount::Fixed(1), '
        "found: Found::OntoBattlefield, either: false }",
    )
    assert rejected("Shaun & Rebecca, Agents", "sub_ability", "effect")


def test_another_players_library() -> None:
    assert effects("Bribery") == (
        "Effect::SearchZones { searcher: Players::You, owner: &target_player(), zones: "
        "&[Zone::Library], filter: Filter::Types(Types::CREATURE), count: "
        "Amount::Fixed(1), found: Found::ThatCardOntoBattlefield, either: false }",
    )
    assert rejected("Bribery", "sub_ability", "effect")


def test_one_card_of_each_colour() -> None:
    colors = ", ".join(
        f"Filter::Colors(Colors::{name})"
        for name in ("WHITE", "BLUE", "BLACK", "RED", "GREEN")
    )
    assert effects("Conflux") == (
        f"Effect::Search {{ player: Players::You, filter: Filter::AnyOf(&[{colors}]), "
        "count: Amount::Fixed(5), found: Found::OneOfEach(PutTo::Hand { reveal: true }) "
        "}",
    )


def test_two_lands_split_between_battlefield_and_hand() -> None:
    assert effects("Kodama's Reach") == (
        f"Effect::Search {{ player: Players::You, filter: {BASIC}, count: "
        "Amount::Fixed(2), found: Found::Split { first: PutTo::Battlefield { tapped: "
        "true }, rest: PutTo::Hand { reveal: false } } }",
    )


def test_up_to_a_counted_number() -> None:
    (effect,) = effects("Boundless Realms")
    assert "count: Amount::Count(&permanents(" in effect
    assert effect.endswith("found: Found::OntoBattlefieldTapped }")


def test_a_target_player_searches_and_puts_the_card_on_top() -> None:
    assert effects("Varragoth, Bloodsky Sire") == (
        "search(target_player(), Filter::Any, Found::OnTopAfterShuffle)",
    )
