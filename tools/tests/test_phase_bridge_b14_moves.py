"""Triggers on cards moving between zones (`bridge/b14_moves.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-moves.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int = 0, **changes: object) -> str:
    """The trigger's constant, if it needs one, and the builder drafted from one of the
    card's triggers without its effect, with `changes` to the trigger's fields after the
    drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["triggers"])[index]
    build = Build(oracle_lines=lines.splitlines())
    drafted = abilities({**raw, **changes}, build)
    builder = drafted[0].expression().split(".effect(")[0].split(".target(")[0]
    return " ".join([*build.statics, builder])


def drawing(card: str, index: int = 0) -> str:
    """`read` with Compost's "draw a card", without its "you may", in place of the trigger's own,
    which needs more of the card than one trigger (a token, a payment)."""
    execute = dict(
        cast(Json, cast(list[Json], CARDS["compost"]["triggers"])[0]["execute"])
    )
    execute.pop("printed_clause", None)
    execute["optional"] = False
    return read(card, index, execute=execute, optional=False)


def rejection(card: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, index, **changes)
    return raised.value.node_kind


def test_put_into_an_opponents_graveyard() -> None:
    assert read("compost") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard { from: None }, vellum_card::Subject::A(Filter::Colors(Colors::BLACK))).whose(Players::EachOpponent) })"
    )


def test_put_into_your_graveyard_from_your_library() -> None:
    assert drawing("pedantic learning") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard { from: Some(Zone::Library) }, vellum_card::Subject::A(Filter::Types(Types::LAND))).whose(Players::You) })"
    )


def test_enters_from_a_graveyard() -> None:
    assert read("canoptek tomb sentinel") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard), vellum_card::Subject::This) })"
    )


def test_your_permanents_of_either_type_die() -> None:
    assert read("scrapheap") == (
        "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard { from: Some(Zone::Battlefield) }, vellum_card::Subject::A(Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::ENCHANTMENT)]))).whose(Players::You); Ability::triggered(&TRIGGER_0)"
    )


def test_a_card_leaves_your_graveyard() -> None:
    assert drawing("vash, freelance archaeologist", 1) == (
        "Ability::triggered(&const { Trigger::leaves_graveyard(Players::You, Filter::Any) }).triggers_once_each_turn()"
    )


def test_artifact_cards_leave_your_graveyard() -> None:
    assert drawing("imotekh the stormlord") == (
        "Ability::triggered(&const { Trigger::leaves_graveyard(Players::You, Filter::Types(Types::ARTIFACT)).batched() })"
    )


def test_dies_or_is_milled() -> None:
    assert drawing("dreadhound", 1) == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Dies, vellum_card::Subject::A(Filter::Types(Types::CREATURE))).also(&const { Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard { from: Some(Zone::Library) }, vellum_card::Subject::A(Filter::Types(Types::CREATURE))) }) })"
    )


def test_an_enchanted_artifact_is_put_into_a_graveyard() -> None:
    assert read("tezzeret's touch") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Dies, vellum_card::Subject::AttachedTo) })"
    )


def test_enters_from_your_hand() -> None:
    assert read("thousand-faced shadow") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::EntersFrom(Zone::Hand), vellum_card::Subject::This) }).only_if(&Condition::Is(this(), Filter::Attacking))"
    )


def test_it_is_the_card_in_the_graveyard() -> None:
    assert read("planar void") == (
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard { from: None }, vellum_card::Subject::Another(Filter::Any)).whose(Players::EachPlayer) })"
    )


def test_a_neighbouring_shape_is_refused() -> None:
    assert rejection("compost", valid_target={"type": "NoSuchKind"})
    assert rejection("flayer of the hatebound")
