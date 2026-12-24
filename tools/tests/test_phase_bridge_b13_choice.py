"""Objects Phase marks as chosen on resolution, read as a choice rather than a target."""

import json
from pathlib import Path

from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-choice.json"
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


def test_a_return_to_hand() -> None:
    assert (
        draft("Silver Drake", "triggers")
        == "when_enters(&sequence(&[choose(you(), cards_in(Zone::Battlefield, &you(), Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::WHITE)]), Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)])])), Prompt::new(Purpose::Choose).most(1).places(Place::Hand, Place::None)), return_to_hand(those())]))"
    )


def test_an_optional_counter() -> None:
    assert (
        draft("Liliana's Scrounger", "triggers")
        == "Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).only_if(&Condition::Compare(Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn), Comparison::AtLeast, Amount::Fixed(1))).effect(&sequence(&[may_choose(you(), cards_in(Zone::Battlefield, &you(), Filter::All(&[Filter::Types(Types::PLANESWALKER), Filter::Subtype(Subtype::Liliana)])), Prompt::new(Purpose::Choose).most(1)), add_counters(those(), CounterKind::Loyalty, 1)]))"
    )


def test_a_random_return() -> None:
    assert (
        draft("Ghoulraiser", "triggers")
        == "when_enters(&sequence(&[choose_at_random(cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Zombie))), return_to_hand(those())]))"
    )


def test_a_permanent_card_after_a_mill() -> None:
    assert (
        draft("Acolyte of Affliction", "triggers")
        == "when_enters(&sequence(&[mill(you(), 2), sequence(&[may_choose(you(), cards_in(Zone::Graveyard, &you(), Filter::Types(Types::PERMANENT)), Prompt::new(Purpose::Choose).most(1).places(Place::Hand, Place::None)), return_to_hand(those())])]))"
    )


def test_another_creature() -> None:
    assert (
        draft("Ambush Krotiq", "triggers")
        == "when_enters(&sequence(&[choose(you(), Objects::Other(&cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE))), Prompt::new(Purpose::Choose).most(1).places(Place::Hand, Place::None)), return_to_hand(those())]))"
    )


def test_a_free_cast() -> None:
    assert (
        draft("Kari Zev's Expertise", "abilities")
        == "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Subtype(Subtype::Vehicle)]))).effect(&sequence(&[modify(target(), &[Modification::Control], Duration::EndOfTurn), Effect::Untap(target()), modify(target(), &[Modification::AddKeywords(Keywords::HASTE)], Duration::EndOfTurn), may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(2)))]))"
    )


def test_a_card_in_exile_is_rejected() -> None:
    assert rejected("Memory Theft", "abilities") == "choice@origin"
