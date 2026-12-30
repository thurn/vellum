"""Effects on a group and shuffles into the owner's library, read from real Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-groups.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(name: str, field: str = "abilities") -> phase_draft.Ability:
    """The card's first ability or trigger, as the drafter reads it."""
    lines = str(CARDS[name]["oracle_text"]).splitlines()
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(CARDS[name], lines, context)
    build = phase_draft.Build(oracle_lines=lines, has_x=True, card_name=name)
    raw = cast(list[object], entry[field])[0]
    if field == "triggers":
        return phase_draft.triggers.abilities(raw, build)[0]
    return phase_draft.ability(raw, build)


def rejected(name: str, field: str = "abilities") -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        draft(name, field)
    return raised.value.node_kind


CREATURES = "permanents(Filter::Types(Types::CREATURE))"
NONLAND = "Filter::Not(&Filter::Types(Types::LAND))"
YOURS = "Filter::Whose(&Players::You)"


def one(name: str, field: str = "abilities") -> str:
    """The one effect of a card's ability that has no target."""
    drafted = draft(name, field)
    assert drafted.targets == ()
    (effect,) = drafted.effects
    return effect


def test_tap_all() -> None:
    assert one("Metal Fatigue") == (
        "Effect::Tap(permanents(Filter::Types(Types::ARTIFACT)))"
    )


def test_tap_all_others() -> None:
    assert one("Shrieking Mogg", "triggers") == (
        f"Effect::Tap(Objects::Other(&{CREATURES}))"
    )


def test_a_sentence_with_more_than_tap_all_is_refused() -> None:
    assert rejected("Angel's Trumpet", "triggers") == "effect:TapAll.scope"


def test_yours_for_another_players_lands_is_refused() -> None:
    assert rejected("Mana Web", "triggers") == "effect:TapAll.target.controller"


def test_a_group_the_next_sentence_names_is_refused() -> None:
    assert rejected("Sleep") == "effect:TapAll.target"


def test_a_pump_that_drops_a_keyword_is_refused() -> None:
    assert rejected("Tromp the Domains") == "effect:PumpAll.keyword"


def test_return_all() -> None:
    assert one("Displacement Wave") == (
        f"return_to_hand(permanents(Filter::All(&[{NONLAND}, "
        "mana_value_at_most_x()])))"
    )


def test_return_all_of_either_type() -> None:
    assert one("Reduce to Dreams") == (
        "return_to_hand(permanents(Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
        "Filter::Types(Types::ENCHANTMENT)])))"
    )


def test_return_all_a_target_player_controls() -> None:
    drafted = draft("River's Rebuke")
    assert drafted.effects == (
        f"return_to_hand(permanents_controlled_by(&target_player(), {NONLAND}))",
    )
    assert drafted.targets == ("TargetSpec::player()",)


def test_a_target_and_its_namesakes_return_as_one_effect() -> None:
    (effect,) = draft("Echoing Truth").effects
    assert effect == (
        "return_to_hand(Objects::And(&target(), &Objects::Other(&permanents("
        "Filter::SameNameAs(&target())))))"
    )


def test_shrink_all_by_a_count() -> None:
    swamps = (
        "Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Swamp), "
        f"{YOURS}])))"
    )
    assert one("Mutilate") == (
        f"modify({CREATURES}, &[Modification::minus_pt_by(&{swamps}, &{swamps})], "
        "Duration::EndOfTurn)"
    )


def test_x_raises_one_side_and_lowers_the_other() -> None:
    assert one("Flowstone Slide") == (
        f"modify({CREATURES}, &[Modification::pt_by(&Amount::X, &Amount::X, "
        "PtSigns::PlusMinus)], Duration::EndOfTurn)"
    )


def test_shrink_all_by_the_colors_spent() -> None:
    drafted = draft("Roilmage's Trick")
    assert drafted.effects[0] == (
        "modify(permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::EachOpponent)])), "
        "&[Modification::minus_pt_by(&Amount::Paid(PaidAmount::ColorsSpent), &Amount::Fixed(0))], "
        "Duration::EndOfTurn)"
    )


def test_destroy_all_of_three_types() -> None:
    assert one("Akroma's Vengeance") == (
        "destroy(permanents(Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
        "Filter::Types(Types::CREATURE), Filter::Types(Types::ENCHANTMENT)])))"
    )


def test_a_term_read_as_the_game_runs_is_said_once_for_all_types() -> None:
    assert one("Pernicious Deed") == (
        "destroy(permanents(Filter::All(&[Filter::AnyOf(&[Filter::Types("
        "Types::ARTIFACT), Filter::Types(Types::CREATURE), "
        "Filter::Types(Types::ENCHANTMENT)]), mana_value_at_most_x()])))"
    )


def test_regenerate_each() -> None:
    assert one("Wrap in Vigor") == (
        "regenerate(permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        f"{YOURS}])))"
    )


def test_two_targets_are_still_refused() -> None:
    assert rejected("Cuombajj Witches") == "ability.target@count"


def test_shuffle_itself_into_its_owners_library() -> None:
    assert one("Alabaster Dragon", "triggers") == (
        "shuffle_into(Players::OwnerOf(that_card_from_your_graveyard()), "
        "that_card_from_your_graveyard())"
    )


def test_shuffle_a_target_into_its_owners_library() -> None:
    drafted = draft("Rishadan Pawnshop")
    assert drafted.effects == ("shuffle_into(Players::OwnerOf(target()), target())",)
    assert len(drafted.targets) == 1


def test_another_shape_of_owners_shuffle_is_refused() -> None:
    assert rejected("Gandalf, Wandering Wizard") == "target:Owner"
