"""Choices made as an ability resolves, and computed repetitions (`bridge/b14_choices.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-choices.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(entry: Json, list_name: str, has_x: bool = False) -> str:
    """The ability drafted from one of the card's ability lists, after the drafter's
    normalization."""
    entry = copy.deepcopy(entry)
    name = str(entry["name"])
    context = render_diff.Context((name,))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry[list_name])[0]
    build = Build(oracle_lines=lines.splitlines(), card_name=name)
    build.card_type = entry.get("card_type")
    build.has_x = build.is_spell = has_x
    if list_name == "triggers":
        return "\n".join(drafted.expression() for drafted in abilities(raw, build))
    return ability(raw, build).expression()


def test_untapping_up_to_a_number_of_lands() -> None:
    assert ("untap_up_to(you(), 2, permanents(Filter::Types(Types::LAND)))") in read(
        CARDS["cloud of faeries"], "triggers"
    )


def test_tapping_any_number_counts_what_was_tapped() -> None:
    assert (
        "Effect::Tap(those())]), "
        "Effect::Draw { player: you(), count: Amount::ThatMany }"
    ) in read(CARDS["guild summit"], "triggers")


def test_exiling_any_number_until_this_leaves() -> None:
    drafted = read(CARDS["glorious protector"], "triggers")
    assert "choose_any_number(you(), " in drafted
    assert "exile_until_this_leaves(those())" in drafted


def test_a_card_in_exile_is_put_into_its_owners_graveyard() -> None:
    assert (
        "sequence(&[may_choose(you(), cards_in(Zone::Exile, &each_opponent(), "
        "Filter::Any), Prompt::new(Purpose::Choose).most(1)"
        ".places(Place::Graveyard, Place::None)), put_into_graveyard(those())])"
    ) in read(CARDS["mind raker"], "triggers")


def test_proliferating_x_times() -> None:
    assert "do_times(&Amount::X, &Effect::Proliferate)" in read(
        CARDS["expansion algorithm"], "abilities", has_x=True
    )


def test_copying_twice() -> None:
    assert "copy_spell_times(target(), Amount::Fixed(2))" in read(
        CARDS["mister fantastic"], "abilities"
    )


def test_a_move_from_exile_to_an_unknown_zone_is_refused() -> None:
    entry = copy.deepcopy(CARDS["mind raker"])
    triggers = cast(list[Json], entry["triggers"])
    cast(Json, cast(Json, triggers[0]["execute"])["effect"])[
        "destination"
    ] = "NoSuchKind"
    with pytest.raises(Unsupported):
        read(entry, "triggers")


def test_repeating_an_unknown_number_of_times_is_refused() -> None:
    entry = copy.deepcopy(CARDS["expansion algorithm"])
    cast(list[Json], entry["abilities"])[0]["repeat_for"] = {
        "type": "Ref",
        "qty": {"type": "NoSuchKind"},
    }
    with pytest.raises(Unsupported):
        read(entry, "abilities", has_x=True)


def test_a_granted_ability_keeps_the_outer_target_count() -> None:
    assert "TargetSpec::up_to(u8::MAX, " in read(CARDS["rabid attack"], "abilities")
