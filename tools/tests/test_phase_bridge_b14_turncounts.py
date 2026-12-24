"""Counts of what happened this turn or last turn, read from real Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-turncounts.json"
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
        (
            "arclight phoenix",
            "Condition::Compare(Amount::Tally(Players::You, Tally::SpellsCastMatching(&Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)])), Span::ThisTurn), Comparison::AtLeast, Amount::Fixed(3))",
        ),
        (
            "ertai's scorn",
            "Condition::Compare(Amount::Most(Players::EachOpponent, &Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn)), Comparison::AtLeast, Amount::Fixed(2))",
        ),
        (
            "eyekite",
            "Condition::Compare(Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn), Comparison::AtLeast, Amount::Fixed(2))",
        ),
        (
            "gau, feral youth",
            "Condition::Compare(Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "khabál ghoul",
            "Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn)",
        ),
        (
            "paladin of atonement",
            "Condition::Compare(Amount::Tally(Players::You, Tally::LifeLost, Span::LastTurn), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "shortcut to mushrooms",
            "Condition::Compare(Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "skarrgan firebird",
            "Condition::Compare(Amount::Tally(Players::EachOpponent, Tally::DealtDamage, Span::ThisTurn), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        (
            "sygg, river cutthroat",
            "Condition::Compare(Amount::Most(Players::EachOpponent, &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn)), Comparison::AtLeast, Amount::Fixed(3))",
        ),
        (
            "tainted sigil",
            "Amount::Tally(Players::EachPlayer, Tally::LifeLost, Span::ThisTurn)",
        ),
    ),
)
def test_a_draft(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "tag"),
    (
        ("arclight phoenix", "SpellsCast"),
        ("eyekite", "CardsDrawnThisTurn"),
        ("paladin of atonement", "LifeLost"),
        ("skarrgan firebird", "DamageDealtThisTurn"),
        ("gau, feral youth", "ZoneChangeCountThisTurn"),
    ),
)
def test_a_neighbouring_shape_is_refused(card: str, tag: str) -> None:
    assert refusals(invented(card, tag)) != []
