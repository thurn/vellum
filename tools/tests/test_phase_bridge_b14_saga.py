"""Saga chapters (`bridge/b14_saga.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-saga.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def drafted(entry: Json) -> list[str]:
    return [found.ability.expression(0) for found in candidates(entry).abilities]


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind for clause in candidates(entry).rejected]


CREATURE = "Filter::Types(Types::CREATURE)"


def test_each_paragraph_is_one_chapter_ability() -> None:
    assert drafted(CARDS["the princess takes flight"]) == [
        "Ability::chapter(1).target(&TargetSpec::up_to_one(TargetKind::Permanent, "
        f"{CREATURE})).effect(&exile(target()))",
        "Ability::chapter(2).target(&TargetSpec::one(TargetKind::Permanent, "
        f"Filter::All(&[{CREATURE}, Filter::Whose(&Players::You)])))"
        ".effect(&modify(target(), &[Modification::ModifyPt(2, 2), "
        "Modification::AddKeywords(Keywords::FLYING)], Duration::EndOfTurn))",
        "Ability::chapter(3).effect(&return_to_battlefield(exiled_with_this()))",
    ]
    assert refusals(CARDS["the princess takes flight"]) == []


def test_chapters_that_share_a_paragraph_are_one_ability() -> None:
    assert drafted(CARDS["rediscover the way"])[0] == (
        "Ability::chapters::<1, 2>().effect(&dig(you(), 3, taken_into_hand(1), "
        "LibraryOrder::Any))"
    )


def test_the_opponents_graveyards_are_exiled() -> None:
    assert drafted(CARDS["phyrexian scriptures"])[2] == (
        "Ability::chapter(3).effect(&exile(Objects::All { zone: Zone::Graveyard, "
        "filter: Filter::Whose(&Players::EachOpponent) }))"
    )


def test_a_reflexive_ability_follows_its_chapter() -> None:
    [first, *_] = candidates(CARDS["kardur's vicious return"]).abilities
    assert first.ability.builder == "Ability::chapter(1)"
    [reflexive] = first.following
    assert reflexive.builder.startswith("Ability::triggered(&Trigger::REFLEXIVE).")


@pytest.mark.parametrize("card", ("the huntsman's redemption", "phyrexian scriptures"))
def test_the_entry_counter_is_the_rules_own(card: str) -> None:
    assert "replacement:saga-entry" not in refusals(CARDS[card])


def test_an_unread_chapter_is_refused_alone_with_its_kind() -> None:
    entry = copy.deepcopy(CARDS["the princess takes flight"])
    triggers = cast(list[Json], entry["triggers"])
    cast(Json, triggers[1]["execute"])["effect"] = {"type": "NoSuchKind"}
    assert refusals(entry) == ["effect:NoSuchKind"]
    assert [said.split(".")[0] for said in drafted(entry)] == [
        "Ability::chapter(1)",
        "Ability::chapter(3)",
    ]
