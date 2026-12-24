"""A choice Phase marks with `persist`, and the later links that read it."""

import json
from pathlib import Path

from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-persist.json"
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


def test_protection_of_the_chosen_color() -> None:
    assert (
        draft("Alseid of Life's Bounty", "abilities")
        == 'Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).target(&TargetSpec::one(TargetKind::Permanent, Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]), Filter::All(&[Filter::Types(Types::ENCHANTMENT), Filter::Whose(&Players::You)])]))).effect(&modify(target(), &[Modification::AddProtection(Protection::ChosenColor)], Duration::EndOfTurn))'
    )


def test_a_count_of_the_chosen_type() -> None:
    assert (
        draft("Distant Melody", "abilities")
        == "Ability::spell().effect(&sequence(&[choose_value(you(), ChosenKind::CreatureType), Effect::Draw { player: you(), count: Amount::Count(&permanents(Filter::All(&[Filter::Whose(&Players::You), Filter::Chosen(ChosenKind::CreatureType)]))) }]))"
    )


def test_destroying_all_but_the_chosen_type() -> None:
    assert (
        draft("Kindred Judgment", "abilities")
        == "Ability::spell().effect(&sequence(&[choose_value(you(), ChosenKind::CreatureType), destroy(permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Chosen(ChosenKind::CreatureType))])))]))"
    )


def test_revealing_until_the_chosen_name() -> None:
    assert (
        draft("Demonic Consultation", "abilities")
        == "Ability::spell().effect(&sequence(&[choose_value(you(), ChosenKind::CardName), exile(top_of_library(&you(), 6)), reveal_until_then(you(), Filter::Chosen(ChosenKind::CardName), &Revealed { found: PutTo::Hand { reveal: false }, rest: LibraryRest::Exile, matches: 1 })]))"
    )


def test_odd_or_even() -> None:
    assert (
        draft("Extinction Event", "abilities")
        == "Ability::spell().effect(&sequence(&[choose_value(you(), ChosenKind::Parity), exile(permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Chosen(ChosenKind::Parity)])))]))"
    )


def test_land_or_nonland_is_rejected() -> None:
    assert rejected("Abundant Harvest", "abilities") == "effect:Choose.choice_type"
