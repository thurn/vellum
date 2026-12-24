"""Lost abilities, subtype lists and keyword choices (`bridge/b13_abilities.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, statics
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-abilities.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, list_name: str, index: int = 0) -> str:
    """The ability drafted from one of the card's ability lists, after the drafter's
    normalization."""
    entry = copy.deepcopy(CARDS[card])
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry[list_name])[index]
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    build.card_type = entry.get("card_type")
    if list_name == "static_abilities":
        return statics.static(raw, build).expression()
    if list_name == "triggers":
        [drafted] = abilities(raw, build)
        return drafted.expression()
    return ability(raw, build).expression()


def rejection(card: str, list_name: str, index: int = 0) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, list_name, index)
    return raised.value.node_kind


def test_a_creature_loses_its_abilities_and_becomes_a_frog() -> None:
    assert read("frogify", "static_abilities") == (
        "Ability::static_ability(&LayerSpec { affected: Objects::AttachedTo, "
        "condition: None, modifications: &[Modification::LoseAllAbilities, "
        "Modification::SetTypes(Types::CREATURE), "
        "Modification::SetColors(Colors::BLUE), "
        "Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)), "
        "Modification::SetSubtype(Subtype::Frog)] })"
    )


def test_abilities_are_lost_for_a_turn() -> None:
    assert (
        "modify(target(), &[Modification::LoseAllAbilities], Duration::EndOfTurn)"
        in read("merfolk trickster", "triggers")
    )


def test_a_choice_of_keywords_shares_its_target() -> None:
    assert (
        "modify_by_choice(target(), &[Modification::AddKeywords(Keywords::DEATHTOUCH), "
        "Modification::AddKeywords(Keywords::LIFELINK)], Duration::EndOfTurn)"
    ) in read("alchemist's gift", "abilities")


def test_the_choice_is_of_what_the_whole_sentence_names() -> None:
    assert "modify_by_choice(this(), " in read("assassin initiate", "abilities")


def test_a_choice_between_other_instructions_is_refused() -> None:
    kind = rejection("highway robbery", "abilities")
    assert kind == "effect:ChooseOneOf.branch:Discard"


def test_a_list_of_subtypes_is_any_of_them() -> None:
    assert (
        "Filter::AnyOf(&[Filter::Subtype(Subtype::Assassin), "
        "Filter::Subtype(Subtype::Mercenary), Filter::Subtype(Subtype::Pirate), "
        "Filter::Subtype(Subtype::Rogue), Filter::Subtype(Subtype::Warlock)])"
    ) in read("hellspur posse boss", "static_abilities")
