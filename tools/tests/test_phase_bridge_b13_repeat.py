"""Repeated instructions, and optional ones that another player takes."""

import json
from pathlib import Path

from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-repeat.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, index: int = 0) -> str:
    """The expression of the card's `index`th trigger or ability."""
    raw = CARDS[card]
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(card, [card], False)
    entry = shapes.card(json.loads(json.dumps(raw)), lines, context)
    node = cast(list[object], entry[field])[index]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


def rejected(card: str, field: str) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field)
    return raised.value.node_kind


def test_the_controller_searches_to_hand() -> None:
    assert (
        draft("70,000 Light-Years from Home", "abilities")
        == "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Subtype(Subtype::Spacecraft)]))).effect(&sequence(&[exile(target()), may(controller_of(target()), &search(controller_of(target()), Filter::All(&[Filter::Types(Types::LAND), Filter::Supertypes(Supertypes::BASIC)]), Found::RevealToHand))]))"
    )


def test_the_controller_searches_to_the_battlefield() -> None:
    assert (
        draft("Assassin's Trophy", "abilities")
        == "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::EachOpponent))).effect(&sequence(&[destroy(target()), may(controller_of(target()), &search(controller_of(target()), Filter::All(&[Filter::Types(Types::LAND), Filter::Supertypes(Supertypes::BASIC)]), Found::OntoBattlefield))]))"
    )


def test_a_sentence_after_the_search() -> None:
    assert (
        draft("Cleansing Wildfire", "abilities")
        == "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND))).effect(&sequence(&[destroy(target()), may(controller_of(target()), &search(controller_of(target()), Filter::All(&[Filter::Types(Types::LAND), Filter::Supertypes(Supertypes::BASIC)]), Found::OntoBattlefieldTapped)), draw(you(), 1)]))"
    )


def test_incubating_twice() -> None:
    assert (
        draft("Glistening Dawn", "abilities")
        == "Ability::spell().effect(&sequence(&[Effect::Keyword(&crate::tokens::incubate(Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]))))), Effect::Keyword(&crate::tokens::incubate(Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)])))))]))"
    )


def test_investigating_four_times() -> None:
    assert (
        draft("Carnage Interpreter", "triggers")
        == "when_enters(&sequence(&[Effect::Discard { player: you(), count: Amount::Count(&hand_of(&Players::You)) }, sequence(&[investigate(), investigate(), investigate(), investigate()])]))"
    )


def test_a_copy_that_does_not_name_the_player_is_rejected() -> None:
    assert rejected("Chain of Acid", "abilities") == "effect:CopySpell@target"
