"""Several targets (`bridge/b15_multi.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-multi.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

CREATURE = "TargetKind::Permanent, Filter::Types(Types::CREATURE)"


def draft(card: str, field: str = "abilities", index: int = 0) -> Ability:
    """One ability or trigger of the card, as the drafter hands it over."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    node = cast(list[dict[str, object]], entry[field])[index]
    build = Build(oracle_lines=lines, is_spell=field == "abilities")
    if field == "abilities":
        return ability(node, build)
    (drafted,) = triggers.abilities(node, build)
    return drafted


def test_those_creatures_are_every_target_before_them() -> None:
    drafted = draft("Molten Primordial", "triggers")
    assert drafted.targets == (f"TargetSpec::one({CREATURE}).for_each_opponent()",)
    assert drafted.effects == (
        "sequence(&[modify(target(), &[Modification::Control], Duration::EndOfTurn), "
        "Effect::Untap(target()), modify(target(), "
        "&[Modification::AddKeywords(Keywords::HASTE)], Duration::EndOfTurn)])",
    )
    (spec,) = draft("Colossal Heroics").targets
    assert spec == f"TargetSpec::up_to(u8::MAX, {CREATURE})"


def test_a_later_clause_has_its_own_up_to_one() -> None:
    drafted = draft("Rally Maneuver")
    assert drafted.targets == (
        "TargetSpec::creature()",
        f"TargetSpec::up_to_one({CREATURE}).distinct()",
    )
    assert "modify(nth_target(1), " in drafted.effects[0]


def test_support_says_its_targets_in_its_reminder_text() -> None:
    (spec,) = draft("Joraga Auxiliary").targets
    assert spec == f"TargetSpec::up_to(2, {CREATURE}).other()"


def test_a_granted_ability_keeps_its_own_targets() -> None:
    assert draft("Retraction Helix").targets == ("TargetSpec::creature()",)


def test_up_to_two_cards_are_chosen_and_not_targeted() -> None:
    drafted = draft("Ashcoat of the Shadow Swarm", "triggers", 1)
    assert drafted.targets == ()
    assert drafted.effects == (
        "sequence(&[may(you(), &mill(you(), 4)), if_then(Condition::Did, "
        "&sequence(&[Effect::ChooseCards { player: you(), among: "
        "cards_in(Zone::Graveyard, &you(), Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Subtype(Subtype::Rat)])), "
        "count: Amount::Fixed(2), limit: PickLimit::UpTo, prompt: "
        "Prompt::new(Purpose::Choose).places(Place::Hand, Place::None) }, "
        "return_to_hand(those())]))])",
    )


def test_lands_returned_this_way_are_counted() -> None:
    (effect,) = draft("Sink into Takenuma").effects
    assert "count: Amount::Fixed(u8::MAX), limit: PickLimit::UpTo" in effect
    assert "count: Amount::ThatMany }" in effect


def test_choose_up_to_one_mode() -> None:
    (effects,) = [draft("Dreamshackle Geist", "triggers")]
    assert effects.effects == ()
    assert ".choosing(&Modal::choose(ModeCount::up_to(&Amount::Fixed(1), 2), " in (
        effects.builder
    )


def test_each_of_several_creatures_switches_power_and_toughness() -> None:
    drafted = draft("Inversion Behemoth", "triggers")
    assert drafted.targets == (f"TargetSpec::up_to(u8::MAX, {CREATURE})",)


def test_exactly_one_target_for_each_opponent_has_no_constructor() -> None:
    with pytest.raises(Unsupported) as raised:
        draft("Blatant Thievery")
    assert raised.value.node_kind == "ability.multi_target@exactly-per-player"
