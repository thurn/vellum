"""Conditions about the zone a spell was cast from, repeats, damage, commanders, permanents
and attack taxes, read from real Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-conds.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def drafted(entry: Json) -> str:
    found = candidates(entry)
    abilities = [
        " ".join((a.ability.builder, *a.ability.effects)) for a in found.abilities
    ]
    return "\n".join([*found.build.statics, *abilities])


def invented(card: str, tag: str) -> Json:
    """The card with every `type` of `tag` replaced by a kind no reader will ever read."""
    text = json.dumps(CARDS[card])
    old = json.dumps({"type": tag})[1:-1]
    assert old in text
    return json.loads(text.replace(old, json.dumps({"type": "NoSuchKind"})[1:-1]))


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        ("abattoir ghoul", "Filter::DealtDamageByThisThisTurn"),
        (
            "angelic field marshal",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::All(&[Filter::Commander, Filter::Owned(&Players::You), Filter::Whose(&Players::You)]) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "biowaste blob",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::All(&[Filter::Commander, Filter::Whose(&Players::You)]) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "beasts of bogardan",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::All(&[Filter::Not(&Filter::Token), Filter::Whose(&Players::EachOpponent), Filter::Colors(Colors::WHITE)]) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "knight of malice",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::Colors(Colors::WHITE) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "moonlit scavengers",
            "Condition::Compare(Amount::Count(&Objects::All { zone: Zone::Battlefield, filter: Filter::All(&[Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::ENCHANTMENT)]), Filter::Whose(&Players::You)]) }), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "belladonna took",
            "Condition::Compare(Amount::TimesResolvedThisTurn, Comparison::Equal, Amount::Fixed(1))",
        ),
        ("coal stoker", "Condition::CastFrom(Objects::This, Zone::Hand)"),
        (
            "plunder the trollshaws",
            "Condition::CastFrom(Objects::This, Zone::Graveyard)",
        ),
        ("ghostly prison", "Governed::AttackCost(ManaCost::generic(2))"),
    ),
)
def test_a_draft(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "tag"),
    (
        ("coal stoker", "WasCast"),
        ("belladonna took", "AbilityUseCountThisTurn"),
        ("biowaste blob", "ControlsCommander"),
        ("abattoir ghoul", "DealtDamageBySourceThisTurn"),
        ("ghostly prison", "PerAffectedCreature"),
        ("knight of malice", "IsPresent"),
    ),
)
def test_a_neighbouring_shape_is_refused(card: str, tag: str) -> None:
    assert refusals(invented(card, tag)) != []
