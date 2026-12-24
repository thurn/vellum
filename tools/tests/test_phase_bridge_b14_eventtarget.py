"""The object and player that set a trigger off (`bridge/b14_eventtarget.py`),
fed Phase's own JSON for each card."""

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

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-eventtarget.json"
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


def test_that_creature_of_a_targeting_is_the_creature() -> None:
    assert (
        read("cowardice", "triggers")
        == "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::BecomesTarget, vellum_card::Subject::A(Filter::Types(Types::CREATURE))) }).effect(&return_to_hand(that_card()))"
    )


def test_a_hoisted_trigger_records_the_creature_too() -> None:
    assert (
        read("daru spiritualist", "triggers")
        == "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::BecomesTarget, vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Subtype(Subtype::Cleric), Filter::Whose(&Players::You)])));Ability::triggered(&TRIGGER_0).effect(&modify(that_card(), &[Modification::ModifyPt(0, 2)], Duration::EndOfTurn))"
    )


def test_it_of_a_dealt_damage_trigger_is_the_recipient() -> None:
    assert (
        read("mortal wound", "triggers")
        == "Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::AttachedTo, false)).effect(&destroy(that_card()))"
    )


def test_the_damaged_creatures_controller() -> None:
    assert (
        read("flayed nim", "triggers")
        == "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&Effect::LoseLife { player: controller_of(that_card()), amount: Amount::Carried })"
    )


def test_that_spell_or_ability_is_countered() -> None:
    assert (
        read("jetting glasskite", "triggers")
        == "Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).first_time_each_turn().effect(&counter(that_card()))"
    )


def test_that_player_is_the_one_who_targeted() -> None:
    assert (
        read("scalelord reckoner", "triggers")
        == "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility, vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), Filter::Whose(&Players::You)]))).whose(Players::EachOpponent);Ability::triggered(&TRIGGER_0).target(&TargetSpec::one(TargetKind::Permanent, Filter::Not(&Filter::Types(Types::LAND))).that_player_controls()).effect(&destroy(target()))"
    )


def test_it_of_a_targeting_cast_is_the_creature() -> None:
    assert (
        read("lagonna-band trailblazer", "triggers")
        == "Ability::triggered(&Trigger::casts(Players::You, targets_this())).effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


def test_an_opponent_gaining_life() -> None:
    assert (
        read("kavu predator", "triggers")
        == "Ability::triggered(&Trigger::gains_life(Players::EachOpponent)).effect(&Effect::AddCounters { objects: this(), kind: CounterKind::PlusOne, count: Amount::Carried })"
    )


def test_attacking_one_of_your_opponents() -> None:
    assert (
        read("skyboon evangelist", "triggers", index=1)
        == "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::Attacks, vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()])));Ability::triggered(&TRIGGER_0.attacking(Players::EachOpponent)).effect(&modify(that_card(), &[Modification::AddKeywords(Keywords::FLYING)], Duration::EndOfTurn))"
    )


def test_a_targeting_whose_source_differs_from_its_words_is_refused() -> None:
    edit = ("of a spell or ability", "of a spell")
    assert (
        rejection("cowardice", edit, "triggers") == "trigger:BecomesTarget.valid_source"
    )


def test_damage_grouped_otherwise_is_refused() -> None:
    edit = ('"PerRecipient"', '"NoSuchKind"')
    assert rejection("mortal wound", edit, "triggers") == (
        "trigger.damage_received_grouping"
    )
