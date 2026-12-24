"""Looks at the top of a library, read from the real Phase JSON of cards that look."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import compose, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-dig.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
TOP = "top_of_library(&you(), 1)"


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


def test_cards_put_back_in_any_order() -> None:
    assert effects("Sage Aven") == ("reorder_top(you(), 4)",)


def test_a_may_shuffle_after_the_cards_are_put_back() -> None:
    assert effects("Omen") == (
        "sequence(&[reorder_top(you(), 3), may(you(), &shuffle(you()))])",
        "draw(you(), 1)",
    )


def test_a_card_of_one_of_several_kinds() -> None:
    kinds = ", ".join(
        f"Filter::Subtype(Subtype::{name})"
        for name in ("Elemental", "Island", "Mountain")
    )
    assert effects("Eclipsed Flamekin") == (
        "dig(you(), 4, Taken::Choose(&may_reveal_into_hand("
        f"Filter::AnyOf(&[{kinds}]))), LibraryOrder::Random)",
    )


def test_a_land_onto_the_battlefield_or_into_hand() -> None:
    assert effects("Risen Reef") == (
        "dig_choose(you(), 1, &Choose { count: 1, up_to: false, filter: Filter::Any, "
        "to: PutTo::BattlefieldOrHand { tapped: true, only: Types::LAND, "
        "your_turn: false }, different: None }, LibraryRest::Top)",
    )


def test_a_land_card_revealed_into_hand() -> None:
    assert effects("Dryad Greenseeker") == (
        "dig_choose(you(), 1, &Choose { count: 1, up_to: true, "
        "filter: Filter::Types(Types::LAND), to: PutTo::Hand { reveal: true }, "
        "different: None }, "
        "LibraryRest::Top)",
    )


def test_a_look_at_a_target_players_card() -> None:
    top = "top_of_library(&target_player(), 1)"
    assert effects("Draugr Thought-Thief") == (
        f"sequence(&[look_at(you(), {top}), may(you(), &put_into_graveyard({top}))])",
    )


def test_a_permanent_card_from_among_the_milled() -> None:
    assert effects("Midnight Tilling") == (
        "sequence(&[mill(you(), 4), may_choose(you(), Objects::Matching(&those(), "
        "Filter::Types(Types::PERMANENT)), Prompt::new(Purpose::Look).most(1)"
        ".places(Place::Hand, Place::None)), return_to_hand(those())])",
    )


def test_a_kinship_reveal() -> None:
    assert effects("Wandering Graybeard") == (
        f"may(you(), &sequence(&[look_at(you(), {TOP}), "
        f"if_then(Condition::Is({TOP}, Filter::SharesCreatureTypeWithThis), "
        f"&may(you(), &sequence(&[reveal({TOP}), gain_life(you(), 4)])))]))",
    )


def test_another_players_cards_are_not_put_back() -> None:
    assert rejected("Elemental Augury") == "Dig.player"


def test_revealing_every_card_is_not_a_choice_to_reveal() -> None:
    value = copy.deepcopy(CARDS["Muxus, Goblin Grandee"])
    # The mana value limit is read by a step that this test does not run.
    value["effect"]["filter"]["properties"] = []  # type: ignore[index]
    normalize(value)
    text = str(value["description"])
    build = phase_draft.Build(oracle_lines=[text])
    build.description = text
    (effect,) = compose.ability(value, build).effects
    assert (
        "take: Taken::ChooseRevealed(&Choose { count: u8::MAX, up_to: false" in effect
    )
