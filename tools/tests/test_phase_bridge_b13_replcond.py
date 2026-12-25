"""The readers of "enters tapped unless ...", "If ... was kicked, it enters with ..." and
rules about how other permanents enter (`bridge/b13_replcond.py`), fed Phase's own JSON.
"""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import replacement

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-replcond.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def node(card: str) -> tuple[dict[str, object], Build]:
    """The card's first replacement as the drafter hands it over, and the face."""
    context = render_diff.context_of(card, [card])
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    replacements = entry["replacements"]
    assert isinstance(replacements, list)
    found = replacements[0]
    assert isinstance(found, dict)
    return found, Build(oracle_lines=lines)


def read(card: str, *casting: str) -> str:
    found, build = node(card)
    build.casting.extend(casting)
    return replacement(found, build).expression()


def rejection(found: dict[str, object], build: Build) -> str:
    with pytest.raises(Unsupported) as raised:
        replacement(found, build)
    return raised.value.node_kind


def test_two_or_more_other_lands() -> None:
    assert read("Dreamroot Cascade") == (
        "Ability::replacing(&Replacement::enters_tapped_unless_you_control("
        "2, &Filter::Types(Types::LAND)))"
    )


def test_few_other_lands() -> None:
    assert read("Blooming Marsh") == (
        "Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2))"
    )


def test_one_of_two_land_types() -> None:
    assert read("Glacial Fortress") == (
        "Ability::replacing(&Replacement::enters_tapped_unless_you_control(1, "
        "&Filter::AnyOf(&[Filter::Subtype(Subtype::Plains), "
        "Filter::Subtype(Subtype::Island)])))"
    )


def test_unless_a_player_has_little_life() -> None:
    assert read("Abandoned Campground") == (
        "Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Not("
        "&Condition::Compare(Amount::Fewest(Players::EachPlayer, "
        "&Amount::Life(Players::You)), Comparison::AtMost, Amount::Fixed(13))))"
    )


def test_a_kicked_creature_enters_with_counters() -> None:
    assert read("Academy Drake", 'CastingOption::Kicker { cost: mana("{4}") }') == (
        "Ability::replacing(&Replacement::enters_with_counters(CounterKind::PlusOne, "
        "&Amount::Fixed(2))).only_if(&Condition::Paid(CastingKind::Kicker))"
    )


def test_a_kicker_counter_without_a_kicker_is_rejected() -> None:
    assert rejection(*node("Academy Drake")) == "replacement.condition"


def test_a_creature_that_escapes_with_a_counter() -> None:
    assert read("Loathsome Chimera") == (
        "Ability::replacing(&Replacement::enters_with_counters(CounterKind::PlusOne, "
        "&Amount::Fixed(1))).only_if(&Condition::Paid(CastingKind::Escape))"
    )


def test_opponents_permanents_of_three_types_enter_tapped() -> None:
    assert read("Loxodon Gatekeeper") == (
        "Ability::replacing(&Replacement::enter_tapped(&Filter::All(&["
        "Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)), "
        "Filter::Whose(&Players::EachOpponent)])))"
    )


def test_an_unknown_condition_is_refused() -> None:
    found, build = node("Spectator Seating")
    found["condition"] = {"type": "NoSuchKind"}
    assert rejection(found, build) == "replacement.condition:NoSuchKind"
