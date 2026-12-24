"""More `TargetOnly` heads (`bridge/b13_targetonly.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-targetonly.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities") -> Ability:
    """The card's first ability or trigger of `field`, as the drafter hands it over."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    nodes = entry[field]
    assert isinstance(nodes, list)
    node = nodes[0]
    assert isinstance(node, dict)
    build = Build(oracle_lines=lines, is_spell=field == "abilities")
    if field == "abilities":
        return ability(node, build)
    (drafted,) = triggers.abilities(node, build)
    return drafted


def rejection(card: str, field: str = "abilities") -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field)
    return raised.value.node_kind


CHOOSE = "Prompt::new(Purpose::Choose).most(1).places(Place::Exile, Place::None)"


def test_a_target_player_chooses_a_card_of_their_hand_to_exile() -> None:
    drafted = draft("Mindmelter")
    assert drafted.targets == ("TargetSpec::opponent()",)
    assert drafted.effects == (
        "choose(target_player(), cards_in(Zone::Hand, &target_player(), Filter::Any), "
        f"{CHOOSE})",
        "exile(those())",
    )


def test_a_target_opponent_puts_a_card_back_on_their_library() -> None:
    assert draft("Chittering Rats", "triggers").effects == (
        "put_back(target_player(), 1)",
    )


def test_a_target_player_exiles_every_land_card_of_their_graveyard() -> None:
    assert draft("Mudhole").effects == (
        "exile(cards_in(Zone::Graveyard, &target_player(), "
        "Filter::Types(Types::LAND)))",
    )


def test_a_target_player_shuffles_their_graveyard_away() -> None:
    assert draft("Reminisce").effects == (
        "shuffle_into(target_player(), graveyard_of(&target_player()))",
    )


def test_target_cards_of_the_targeted_players_graveyard() -> None:
    drafted = draft("Krosan Reclamation")
    assert drafted.targets == (
        "TargetSpec::player()",
        "TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any)"
        ".owned_by_target(0)",
    )
    assert drafted.effects == ("shuffle_into(target_player(), nth_target(1))",)


def test_a_creature_and_its_equipment_are_destroyed_together() -> None:
    assert draft("Eaten by Spiders").effects == (
        "destroy(Objects::And(&target(), &permanents(Filter::All(&["
        "Filter::Subtype(Subtype::Equipment), Filter::AttachedTo(&target())]))))",
    )


def test_the_auras_of_a_land_are_destroyed_without_it() -> None:
    assert draft("Street Sweeper", "triggers").effects == (
        "destroy(permanents(Filter::All(&[Filter::Subtype(Subtype::Aura), "
        "Filter::AttachedTo(&target())])))",
    )


def test_the_owner_shuffles_the_target_away() -> None:
    assert draft("Deglamer").effects == ("shuffle_into(owner_of(target()), target())",)
    assert draft("Oblation").effects == (
        "shuffle_into(owner_of(target()), target())",
        "draw(owner_of(target()), 2)",
    )


def test_a_draw_counts_what_the_target_opponent_controls() -> None:
    assert draft("Borrowing 100,000 Arrows").effects == (
        "Effect::Draw { player: you(), count: Amount::Count("
        "&permanents_controlled_by(&target_player(), Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Tapped]))) }",
    )


def test_a_target_creature_explores() -> None:
    assert draft("Miner's Guidewing", "triggers").effects == ("explore(target())",)


def test_two_cards_of_a_hand_are_more_than_a_choice_picks() -> None:
    assert rejection("Vessel of Malignity") == "effect:TargetOnly@multi_target"


def test_a_choice_among_the_greatest_is_not_a_card_of_the_hand() -> None:
    assert rejection("Blot Out") == "effect:TargetOnly@origin"
