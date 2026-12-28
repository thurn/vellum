"""Clauses that the card says once and Phase splits or words another way, from the pinned
Phase entries."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, clause_text, draft, render_diff
from vellum_tools.draft_wording import clauses
from vellum_tools.phase_draft.bridge import b15_match

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-match.json"


@pytest.fixture(scope="module")
def phase() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    spell = bool({"Instant", "Sorcery"}.intersection(types))
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), spell)
    return draft.phase_candidates(entry, oracle, context, set(), card_name=name)


def expressions(entry: Json) -> str:
    drafted = candidates(entry)
    assert not drafted.rejected
    found = [
        one.expression()
        for candidate in drafted.abilities
        for one in (candidate.ability, *candidate.following)
    ]
    return "\n".join([*found, *drafted.build.statics])


def triggers(entry: Json) -> list[Json]:
    return cast(list[Json], entry["triggers"])


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        (
            "kaya's ghostform",
            "Ability::triggered(&const { Trigger::of("
            "vellum_card::TriggerEvent::DiesOrExiled, "
            "vellum_card::Subject::AttachedTo) })"
            ".effect(&put_onto_battlefield(&onto_battlefield_under(that_card(), you())))",
        ),
        (
            "ilharg, the raze-boar",
            "Ability::triggered(&Trigger::of(TriggerEvent::DiesOrExiled, "
            "vellum_card::Subject::This))",
        ),
        (
            "flubs, the fool",
            "Ability::triggered(&const { "
            "Trigger::plays_from(Players::You, ZoneSet::ALL) })",
        ),
        (
            "shanid, sleepers' scourge",
            "Ability::triggered(&const { Trigger::of(TriggerEvent::PlaysFrom "
            "{ from: ZoneSet::ALL, kind: vellum_card::PlayKind::LandOrSpell }, "
            "vellum_card::Subject::A("
            "Filter::Supertypes(Supertypes::LEGENDARY))).whose(Players::You) })"
            ".effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))",
        ),
        ("protector of the wastes", ".different(Quality::Controller)"),
        ("protector of the wastes", "Trigger::BECOMES_MONSTROUS"),
        (
            "sludge strider",
            'may_pay(you(), mana("{1}")), if_then(if_you_do(), ',
        ),
        ("diamond lion", ".as_an_instant()"),
    ),
)
def test_read(phase: dict[str, Json], card: str, expression: str) -> None:
    assert expression in expressions(phase[card])


@pytest.mark.parametrize(
    ("card", "index", "field", "value", "absent"),
    (
        ("kaya's ghostform", 1, "constraint", {"type": "NoSuchKind"}, "DiesOrExiled"),
        ("flubs, the fool", 0, "valid_card", {"type": "NoSuchKind"}, "plays_from"),
        ("protector of the wastes", 1, "mode", "NoSuchKind", "BECOMES_MONSTROUS"),
    ),
)
def test_neighbour_is_refused(
    phase: dict[str, Json],
    card: str,
    index: int,
    field: str,
    value: object,
    absent: str,
) -> None:
    entry = copy.deepcopy(phase[card])
    triggers(entry)[index][field] = value
    drafted = candidates(entry)
    assert drafted.rejected
    assert not any(absent in one.ability.expression() for one in drafted.abilities)


def test_another_relation_of_controllers_is_refused(phase: dict[str, Json]) -> None:
    entry = copy.deepcopy(phase["protector of the wastes"])
    for trigger in triggers(entry):
        link = cast(Json, trigger["execute"])
        constraint = cast(list[Json], link["target_constraints"])[0]
        constraint["relation"] = "NoSuchKind"
    assert candidates(entry).rejected


def test_a_spell_ability_from_the_library(phase: dict[str, Json]) -> None:
    drafted = candidates(phase["creeping chill"])
    beside = [b15_match.beside_spell(one.ability.builder) for one in drafted.abilities]
    assert beside == [False, True]
    assert not b15_match.beside_spell("Ability::triggered(&Trigger::DIES)")


def test_a_quoted_ability_ends_a_sentence() -> None:
    context = render_diff.context_of("Nobody", ["Nobody"], True)
    line = 'you create a token with "{t}: add {c}." draw a card.'
    said = ['You create a token with "{T}: Add {C}."', "Draw a card."]
    assert b15_match.split_quoted((line,), said, context, clauses) == (
        'you create a token with "{t}: add {c}."',
        "draw a card.",
    )
    assert b15_match.split_quoted((line,), said[:1], context, clauses) == (line,)


def test_an_emblem_names_itself() -> None:
    said = 'you get an emblem with "~ deals 1 damage to any target."'
    printed = 'you get an emblem with "this emblem deals 1 damage to any target."'
    assert clause_text.same(printed, said, "Card", False)
    assert not clause_text.same(
        printed.replace("emblem deals", "spell deals"), said, "Card", False
    )
