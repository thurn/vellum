"""The costs that a rule gives spells and no keyword names, as the oracle exporters read them."""

from __future__ import annotations

import pytest

from vellum_tools import forge, xmage_java, xmage_payment
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.casting_facts import (
    GIVEN_COST,
    GIVEN_COST_FROM,
    GRANTED_RETRACE,
    KEYED,
)
from vellum_tools.given_costs import given_keyed

FIVE = "{W}{U}{B}{R}{G}"


def cards() -> Cards:
    """A card that gives {W}{U}{B}{R}{G}, one that gives {0} from exile, one that gives
    web-slinging, and a spell with a kicker."""
    given = {"Any": ("Cost", FIVE), "Exile": ("CostFrom", "{0}")}
    given["Web"] = ("WebSlinging", "{G}")
    faces: dict[str, object] = {}
    for name, (keyword, mana) in given.items():
        cost = {"keyword": keyword, "mana": mana}
        faces[name] = {"faces": [{"name": name, "gives_keyed": [cost]}]}
    faces["Spell"] = {"faces": [{"name": "Spell"}]}
    return Cards(faces, {})


def test_each_given_cost_is_read_by_its_bits() -> None:
    assert given_keyed(cards(), "Spell", GIVEN_COST) == ("Cost", FIVE)
    assert given_keyed(cards(), "Spell", GIVEN_COST_FROM) == ("CostFrom", "{0}")
    # A kicker may be paid beside a cost that no keyword names.
    assert given_keyed(cards(), "Spell", GIVEN_COST | 1) == ("Cost", FIVE)
    with pytest.raises(Unsupported):
        _ = given_keyed(cards(), "Spell", GIVEN_COST | GRANTED_RETRACE)


def test_xmage_casts_the_spell_and_chooses_the_alternative_cost() -> None:
    chosen = xmage_java.spell_cast(cards(), "Spell", 0, GIVEN_COST)
    assert chosen.command == "Spell"
    assert xmage_payment.cast_choices(
        cards(), "playerA", "Spell", chosen.costs, 0, at="", asks_replicate=False
    ) == ['setCastCost(playerA, "Cast with alternative cost");']


def test_forge_names_it_as_an_alternative_cost() -> None:
    assert forge.casting_option(cards(), "Spell", GIVEN_COST) == "Alternative"
    with pytest.raises(Unsupported):
        _ = forge.casting_option(cards(), "Spell", GIVEN_COST | 1)


def test_a_given_madness_is_told_from_the_other_given_costs() -> None:
    faces: dict[str, object] = {"Spell": {"faces": [{"name": "Spell"}]}}
    for name, keyword in (("Gorger", "Madness"), ("Web", "WebSlinging")):
        cost = {"keyword": keyword, "mana": ""}
        faces[name] = {"faces": [{"name": name, "gives_keyed": [cost]}]}
    both = Cards(faces, {})
    assert given_keyed(both, "Spell", GIVEN_COST_FROM) == ("Madness", "")
    # The code of web-slinging does not name madness too.
    assert given_keyed(both, "Spell", KEYED) == ("WebSlinging", "")
