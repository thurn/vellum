"""`vellum_tools.sprint.spellings`: the clauses that cards define in more than one way."""

from __future__ import annotations

from vellum_tools import card_store
from vellum_tools.sprint import spellings


def record(name: str, text: str, type_line: str = "Creature") -> card_store.Json:
    face = {"name": name, "type_line": type_line, "oracle_text": text}
    return {"name": name, "layout": "normal", "faces": [face]}


def source(abilities: str, more: str = "") -> str:
    return f"""//! A header (with a bracket.
{more}
pub static CARD: CardDef = Printed::Card
    .keywords(Keywords::FLYING)
    .abilities(&[{abilities}])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {{}}
"""


def test_one_clause_written_two_ways_is_listed() -> None:
    text = "Flying\nWhen {} enters, draw {} cards."
    cards = [
        ("Ann", record("Ann", text.format("Ann", "two")), source("enters(draw(2)),")),
        (
            "Bob",
            record("Bob", text.format("Bob", "three")),
            # The same spelling as Ann's, over several lines and with another number.
            source("enters(\n    draw(3), // a [comment\n),"),
        ),
        (
            "Cat",
            record("Cat", text.format("Cat", "two")),
            source("DRAW", "const DRAW: Ability = triggered(&[ENTERS], draw(2));"),
        ),
    ]
    clauses, paired, unpaired = spellings.report(cards)
    assert (paired, unpaired) == (3, 0)
    [(clause, ways)] = clauses
    assert clause == "when ~ enters, draw # cards."
    assert [way.cards for way in ways] == [["Ann", "Bob"], ["Cat"]]


def test_numbers_that_differ_leave_a_card_unpaired() -> None:
    card = record("Ann", "Draw a card.\nYou gain 1 life.")
    assert spellings.pair(card, source("draw(1)")) is None


def test_a_spell_writes_its_paragraphs_as_one_ability() -> None:
    card = record("Ann", "Draw a card.\nYou gain 1 life.", "Sorcery")
    assert spellings.pair(card, source("spell(&[draw(1), gain(1)])")) == [
        ("draw a card. you gain # life.", "spell(&[draw(1), gain(1)])")
    ]


def test_mana_costs_do_not_make_spellings_differ() -> None:
    one = spellings.spelling('equip(mana("{2}"))', [])
    assert one == spellings.spelling("equip(ManaCost::generic(3))", [])
