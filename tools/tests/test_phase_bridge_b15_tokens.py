"""Tokens that the card store has no record for, and lists of different tokens."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import compose, triggers
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Json, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-tokens.json"


def entry_of(name: str) -> Json:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text()))[name]


def drafted(name: str, entry: Json | None = None) -> tuple[str, Build]:
    """The expression of the card's first ability or trigger that creates a token."""
    entry = entry or entry_of(name)
    build = Build(made_tokens=lambda: [])
    for node in cast(list[Json], entry.get("triggers", [])):
        return triggers.triggered(node, build).expression(), build
    for node in cast(list[Json], entry.get("abilities", [])):
        return compose.ability(node, build).expression(), build
    raise AssertionError(f"{name} has no token")


def test_a_token_no_record_is_linked_for() -> None:
    _, build = drafted("Spike Breeder")
    assert build.statics == [
        'static SPIKE: CardDef = unprinted_token("Spike Token", Supertypes::NONE, '
        "Types::CREATURE, Subtypes::of(&[Subtype::Spike]), Colors::GREEN, "
        "Some((1, 1))).card();"
    ]


def test_the_keywords_are_added_to_the_face() -> None:
    _, build = drafted("Rukh Egg")
    [static] = build.statics
    assert static == (
        'static BIRD: CardDef = unprinted_token("Bird Token", Supertypes::NONE, '
        "Types::CREATURE, Subtypes::of(&[Subtype::Bird]), Colors::RED, "
        "Some((4, 4))).keywords(Keywords::FLYING).card();"
    )


def test_a_quoted_ability_of_an_unprinted_token() -> None:
    _, build = drafted("Tribble Cluster")
    [static] = build.statics
    assert static.startswith(
        'static TRIBBLE: CardDef = unprinted_token("Tribble Token", Supertypes::NONE, '
        "Types::CREATURE, Subtypes::of(&[Subtype::Tribble]), Colors::WHITE, "
        "Some((1, 1))).abilities(&["
    )


def test_a_token_for_each_opponent() -> None:
    result, _ = drafted("Big Apple, 3 a.m.")
    assert result.endswith(
        ".effect(&create_tokens_arriving(you(), &RAT, "
        "Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])), "
        "Arrival::NONE))"
    )


def test_different_tokens_are_a_sequence_of_creations() -> None:
    result, build = drafted("Forbidden Friendship")
    assert result.endswith(
        ".effect(&sequence(&[create_tokens(you(), &DINOSAUR, 1), "
        "create_tokens(you(), &HUMAN_SOLDIER, 1)]))"
    )
    assert [s.split(":")[0] for s in build.statics] == [
        "static DINOSAUR",
        "static HUMAN_SOLDIER",
    ]


def test_tokens_read_together_are_refused() -> None:
    with pytest.raises(Unsupported) as error:
        drafted("Liberated Livestock")
    assert error.value.node_kind == "effect.additional_members@read"


def test_a_sized_token_with_keywords() -> None:
    result, build = drafted("Formless Genesis")
    assert "Effect::CreateSizedTokens(&SIZED_SHAPESHIFTER)" in result
    assert ".abilities(&[Ability::sized_by_x()]).card();" in build.statics[0]
    assert "Keywords::CHANGELING" in build.statics[0]


def test_a_token_the_sentence_does_not_describe_is_refused() -> None:
    with pytest.raises(Unsupported) as error:
        drafted("Mutable Explorer")
    assert error.value.node_kind == "effect:Token.name"
