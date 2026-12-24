"""Reveals, digs, exiled cards and revealed hands, read from the real Phase JSON of cards
that say them."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import compose, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-looked.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def normalize(value: dict[str, object]) -> None:
    """What `shapes.card` does to each link before any reader sees it."""
    shapes.ability(value)
    child = value.get("sub_ability")
    if isinstance(child, dict):
        normalize(child)  # type: ignore[arg-type]


def effects(card: str, value: dict[str, object] | None = None) -> tuple[str, ...]:
    value = copy.deepcopy(value or CARDS[card])
    normalize(value)
    text = str(value["description"])
    build = phase_draft.Build(
        oracle_lines=[text], has_x="top X" in text, is_spell="top X" in text
    )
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


def revealed(look: str, card: str, rest: str) -> str:
    return (
        f"Effect::Dig {{ player: you(), library: None, look: {look}, take: "
        f"Taken::ChooseRevealed(&Choose {{ count: u8::MAX, up_to: false, filter: {card}, "
        "to: PutTo::Hand { reveal: false }, different: None }), "
        "top: 0, top_optional: false, "
        f"rest: {rest} }}"
    )


BOTTOM = "LibraryRest::Bottom(LibraryOrder::Any)"


def test_all_of_a_subtype_revealed_this_way() -> None:
    assert effects("Merfolk Wayfinder") == (
        revealed("Amount::Fixed(3)", "Filter::Subtype(Subtype::Island)", BOTTOM),
    )
    assert rejected("Merfolk Wayfinder", "sub_ability", "effect")


def test_all_nonland_permanents_revealed_this_way() -> None:
    card = (
        "Filter::All(&[Filter::Types(Types::PERMANENT), "
        "Filter::Not(&Filter::Types(Types::LAND))])"
    )
    assert effects("Ajani Unyielding") == (revealed("Amount::Fixed(3)", card, BOTTOM),)


def test_a_counted_reveal() -> None:
    assert effects("Enshrined Memories") == (
        revealed("Amount::X", "Filter::Types(Types::CREATURE)", BOTTOM),
    )


def test_the_other_card_on_the_bottom_needs_no_order() -> None:
    assert effects("Sight Beyond Sight") == (
        "Effect::Dig { player: you(), library: None, look: Amount::Fixed(2), "
        "take: taken_into_hand(1), top: 0, top_optional: false, "
        f"rest: {BOTTOM} }}",
    )


def test_a_card_from_among_the_revealed_and_the_rest_in_the_graveyard() -> None:
    assert effects("Satyr Wayfinder") == (
        "Effect::Dig { player: you(), library: None, look: Amount::Fixed(4), take: "
        "Taken::ChooseRevealed(&Choose { count: 1, up_to: true, "
        "filter: Filter::Types(Types::LAND), to: PutTo::Hand { reveal: false }, "
        "different: None }), "
        "top: 0, top_optional: false, rest: LibraryRest::Graveyard }",
    )


def test_a_reveal_until_that_puts_the_card_onto_the_battlefield() -> None:
    assert effects("Atla Palani, Nest Tender") == (
        "reveal_until_then(you(), Filter::Types(Types::CREATURE), &Revealed { found: "
        "PutTo::Battlefield { tapped: false }, rest: "
        "LibraryRest::Bottom(LibraryOrder::Random), matches: 1 })",
    )


def test_the_defending_players_library_is_exiled() -> None:
    assert effects("Ulamog, the Ceaseless Hunger") == (
        "exile(top_of_library(&defending_player(), 20))",
    )
    assert rejected("Ulamog, the Ceaseless Hunger", "effect", "player")


def test_exile_until_a_nonland_card_and_cast_it() -> None:
    assert effects("Nico Minoru, Runaway") == (
        "Effect::ExileUntil { player: you(), matching: ExileMatch::Card { filter: "
        "Filter::Not(&Filter::Types(Types::LAND)), below: None }, "
        "when_found: &may_cast_free(you(), those()) }",
    )
    assert rejected("Nico Minoru, Runaway", "sub_ability", "effect")


def test_a_chosen_card_of_either_type_is_discarded() -> None:
    assert effects("Despise") == (
        "sequence(&[reveal(hand_of(&target_player())), choose(you(), "
        "cards_in(Zone::Hand, &target_player(), Filter::AnyOf(&["
        "Filter::Types(Types::CREATURE), Filter::Types(Types::PLANESWALKER)])), "
        "Prompt::new(Purpose::Choose).most(1)), discard_cards(those())])",
    )
    assert rejected("Despise", "sub_ability", "effect")


def test_a_draw_in_its_own_paragraph_follows_the_discard() -> None:
    (effect,) = effects("Brainbite")
    assert effect.endswith("discard_cards(those()), draw(you(), 1)])")
