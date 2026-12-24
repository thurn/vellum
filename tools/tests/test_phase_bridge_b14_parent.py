"""The referents of "it" and "its controller" (`bridge/b14_parent.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.bridge import b5_arrival
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import TARGETS
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-parent.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
SPELL = "Instant"


def read(
    card: str,
    field: str = "abilities",
    edit: tuple[str, str] = ("", ""),
    index: int = 0,
) -> str:
    """The ability at `index` of `field` of the card, after the statics it was hoisted into,
    with `edit`'s first piece of the Phase JSON replaced by its second."""
    text = json.dumps(CARDS[card])
    assert edit[0] in text
    if edit[0]:
        text = text.replace(edit[0], edit[1])
    entry = cast(Json, json.loads(text))
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(copy.deepcopy(entry), lines.splitlines(), context)
    build = Build(
        oracle_lines=lines.splitlines(),
        card_name=str(entry["name"]),
        card_type=entry.get("card_type"),
        is_spell=SPELL in json.dumps(entry.get("card_type")),
        additional_cost=entry.get("additional_cost"),
    )
    raw = cast(list[Json], entry[field])[index]
    if field == "triggers":
        drafted = abilities(raw, build)[0].expression()
    else:
        drafted = ability(raw, build).expression()
    return "".join([*build.statics, drafted])


def rejection(card: str, edit: tuple[str, str], field: str = "abilities") -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, field, edit)
    return raised.value.node_kind


def test_its_controller_of_an_up_to_one_target() -> None:
    assert (
        read("acolyte hybrid", "triggers")
        == "Ability::triggered(&Trigger::ATTACKS).target(&TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))).effect(&sequence(&[destroy(target()), if_then(Condition::Is(those(), Filter::Types(Types::ARTIFACT)), &draw(controller_of(target()), 1))]))"
    )


def test_a_controller_sacrifices_of_the_triggers_creature() -> None:
    assert (
        read("burning sands", "triggers")
        == "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Dies, vellum_card::Subject::A(Filter::Types(Types::CREATURE))) }).effect(&sacrifice_chosen(controller_of(that_card()), Filter::Types(Types::LAND), 1))"
    )


def test_otherwise_names_the_revealed_card() -> None:
    assert (
        read("coiling oracle", "triggers")
        == "when_enters(&sequence(&[reveal(top_of_library(&you(), 1)), if_else(Condition::Is(those(), Filter::Types(Types::LAND)), &put_onto_battlefield(&onto_battlefield(those())), &return_to_hand(those()))]))"
    )


def test_creatures_that_stay_tapped_are_the_targets() -> None:
    assert (
        read("glacial grasp", "abilities")
        == "Ability::spell().target(&TargetSpec::creature()).effect(&sequence(&[Effect::Tap(target()), mill(controller_of(target()), 2), skip_next_untap(target()), draw(you(), 1)]))"
    )


def test_that_player_of_a_sacrifice_is_the_targeted_one() -> None:
    assert (
        read("self-inflicted wound", "abilities")
        == "Ability::spell().target(&TargetSpec::opponent()).effect(&sequence(&[sacrifice_chosen(target_player(), Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::GREEN)]), Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::WHITE)])]), 1), if_then(Condition::Did, &lose_life(target_player(), 2))]))"
    )


def test_the_equipped_creature_is_tested() -> None:
    assert (
        read("ring of thune", "triggers")
        == "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::WHITE)), &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)))"
    )


def test_either_of_two_kinds_of_target() -> None:
    assert (
        read("rush the room", "abilities")
        == "Ability::spell().target(&TargetSpec::creature()).effect(&sequence(&[modify(target(), &[Modification::ModifyPt(1, 0), Modification::AddKeywords(Keywords::FIRST_STRIKE)], Duration::EndOfTurn), if_then(Condition::Is(Objects::Target(SpecIx::new(0)), Filter::AnyOf(&[Filter::Subtype(Subtype::Goblin), Filter::Subtype(Subtype::Orc)])), &modify(target(), &[Modification::AddKeywords(Keywords::HASTE)], Duration::EndOfTurn))]))"
    )


def test_a_sacrifice_no_controller_makes_is_refused() -> None:
    edit = ("controller sacrifices", "controller loses")
    assert (
        rejection("burning sands", edit, "triggers")
        == "effect:Sacrifice.controller:ParentTargetController"
    )


def test_a_controller_creates_the_token_of_a_triggers_creature() -> None:
    entry = CARDS["genesis chamber"]
    text = str(cast(list[Json], entry["triggers"])[0]["description"])
    build = Build(description=text, trigger_mode="ChangesZone")
    owner = {"type": "ParentTargetController"}
    assert b5_arrival.owner(owner, build) == "controller_of(that_card())"


def test_a_counter_on_the_target_after_evidence() -> None:
    entry = CARDS["crimestopper sprite"]
    text = str(cast(list[Json], entry["triggers"])[0]["description"])
    build = Build(description=text, consumer="PutCounter")
    build.targets = ["TargetSpec::creature()"]
    node = Node({"type": "ParentTarget"}, "target")
    assert TARGETS.reader("ParentTarget")(node, build, None).objects == "target()"


def test_an_instant_given_power_is_refused() -> None:
    with pytest.raises(Unsupported) as raised:
        read("regent's authority")
    assert raised.value.node_kind == "target:SelfRef@PumpedSpell"
