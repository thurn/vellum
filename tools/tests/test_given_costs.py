"""The costs that a rule gives spells and no keyword names, as the oracle exporters read them."""

from __future__ import annotations

import pytest

from vellum_tools import forge, forge_casting, xmage_cast_choices, xmage_java
from vellum_tools.additional_costs import add_cost_picks, replicate_taps
from vellum_tools.card_facts import Cards, Unsupported
from vellum_tools.casting_facts import (
    ESCAPE,
    GIVEN_COST,
    GIVEN_COST_FROM,
    GRANTED_RETRACE,
    KEYED,
)
from vellum_tools.given_costs import escape_threshold, given_keyed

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
    assert xmage_cast_choices.cast_choices(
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


def test_a_given_evoke_is_named_by_its_keyword() -> None:
    cost = {"keyword": "Evoke", "mana": "{4}"}
    faces: dict[str, object] = {
        "Giver": {"faces": [{"name": "Giver", "gives_keyed": [cost]}]},
        "Spell": {"faces": [{"name": "Spell"}]},
    }
    evoke = Cards(faces, {})
    assert given_keyed(evoke, "Spell", GIVEN_COST_FROM) == ("Evoke", "{4}")
    assert forge_casting.cast_cost(evoke, "Spell", GIVEN_COST_FROM, "Evoke") == {
        "cost": "Evoke",
        "given_mana": "{4}",
    }
    chosen = xmage_java.spell_cast(evoke, "Spell", 0, GIVEN_COST_FROM)
    assert chosen.command == "Spell"
    assert xmage_cast_choices.cast_choices(
        evoke, "playerA", "Spell", chosen.costs, 0, at="", asks_replicate=False
    ) == ['setCastCost(playerA, "Cast with Evoke");']


def test_a_given_blitz_is_a_spell_ability_of_its_own_in_xmage() -> None:
    cost = {"keyword": "Blitz", "mana": ""}
    faces: dict[str, object] = {
        "Giver": {"faces": [{"name": "Giver", "gives_keyed": [cost]}]},
        "Spell": {"faces": [{"name": "Spell"}]},
    }
    blitz = Cards(faces, {})
    blitz.mana_costs = {"Spell": "{4}{R}"}
    assert given_keyed(blitz, "Spell", KEYED) == ("Blitz", "")
    assert forge.casting_option(blitz, "Spell", KEYED) == "Blitz"
    # Forge tells it from a blitz the card prints by its mana, the spell's mana cost.
    given = forge_casting.cast_cost(blitz, "Spell", KEYED, "Blitz")
    assert given == {"cost": "Blitz", "given_mana": "{4}{R}"}
    chosen = xmage_java.spell_cast(blitz, "Spell", 0, KEYED)
    assert (chosen.command, chosen.costs) == ("Spell with Blitz", 0)


def test_xmage_offers_a_given_prowl_in_its_menu_of_costs() -> None:
    cost = {"keyword": "Prowl", "mana": "{2}{R}"}
    faces: dict[str, object] = {
        "Giver": {"faces": [{"name": "Giver", "gives_keyed": [cost]}]},
        "Spell": {"faces": [{"name": "Spell"}]},
    }
    prowl = Cards(faces, {})
    assert forge.casting_option(prowl, "Spell", KEYED) == "Prowl"
    chosen = xmage_java.spell_cast(prowl, "Spell", 0, KEYED)
    assert chosen.command == "Spell"
    assert xmage_cast_choices.cast_choices(
        prowl, "playerA", "Spell", chosen.costs, 0, at="", asks_replicate=False
    ) == ['setCastCost(playerA, "Cast with Prowl");']


def test_forge_is_told_the_mana_of_a_given_beam_me_up() -> None:
    printed = {
        "bit": 0,
        "keyword": "BeamMeUp",
        "alternative": True,
        "cost": {"mana": "{2}{U}"},
    }
    faces: dict[str, object] = {
        "Engineer": {
            "faces": [
                {
                    "name": "Engineer",
                    "gives_keyed": [{"keyword": "BeamMeUp", "mana": ""}],
                }
            ]
        },
        "Signal": {"faces": [{"name": "Signal", "casting": [printed]}]},
    }
    both = Cards(faces, {})
    both.mana_costs = {"Signal": "{1}{U}"}
    assert forge.casting_option(both, "Signal", GIVEN_COST_FROM) == "BeamMeUp"
    given = forge_casting.cast_cost(both, "Signal", GIVEN_COST_FROM, "BeamMeUp")
    assert given == {"cost": "BeamMeUp", "given_mana": "{1}{U}"}
    # The card's own beam me up has another cost.
    own = forge_casting.cast_cost(both, "Signal", 1, "BeamMeUp")
    assert own == {"cost": "BeamMeUp", "given_mana": "{2}{U}"}
    # XMage has no card that gives beam me up.
    with pytest.raises(Unsupported):
        _ = xmage_java.spell_cast(both, "Signal", 0, GIVEN_COST_FROM)


def test_forge_is_told_the_cost_of_a_given_miracle() -> None:
    faces: dict[str, object] = {
        "Giver": {
            "faces": [
                {
                    "name": "Giver",
                    "gives_keyed": [{"keyword": "Miracle", "mana": "{0}"}],
                }
            ]
        },
        "Giant": {"faces": [{"name": "Giant", "casting": []}]},
    }
    cards = Cards(faces, {})
    assert forge.casting_option(cards, "Giant", GIVEN_COST_FROM) == "Miracle"
    given = forge_casting.cast_cost(cards, "Giant", GIVEN_COST_FROM, "Miracle")
    assert given == {"cost": "Miracle", "given_mana": "{0}"}


def test_a_given_casualty_is_paid_past_the_options_the_card_lists() -> None:
    """Conspire and casualty 1 take the places past a card's list in turn."""

    def added(keyword: str, rank: int) -> dict[str, object]:
        option = {"bit": 0, "keyword": keyword, "alternative": False}
        return {"rank": rank, "permanent": False, "option": option}

    printed = {"bit": 0, "keyword": "Casualty", "alternative": False}
    casualty = {"faces": [{"name": "Giver", "gives_added": [added("Casualty", 3)]}]}
    conspire = {"faces": [{"name": "Other", "gives_added": [added("Conspire", 1)]}]}
    spell = {"faces": [{"name": "Spell"}]}
    lists = {"faces": [{"name": "Lists", "casting": [printed]}]}
    one = Cards({"Giver": casualty, "Spell": spell, "Lists": lists}, {})
    assert forge.casting_option(one, "Spell", 0b1) == "Casualty"
    assert xmage_cast_choices.cast_choices(
        one, "playerA", "Spell", 0b1, 0, at="", asks_replicate=False
    ) == ['setChoice(playerA, "Yes");']
    assert forge.casting_option(one, "Lists", 0b10) == "Casualty"
    with pytest.raises(Unsupported):
        _ = forge.casting_option(one, "Lists", 0b11)

    both = Cards({"Giver": casualty, "Other": conspire, "Spell": spell}, {})
    assert forge.casting_option(both, "Spell", 0b01) == "Conspire"
    assert forge.casting_option(both, "Spell", 0b10) == "Casualty"


def test_a_replicate_cost_that_taps_permanents_lists_its_picks() -> None:
    def spell(part: dict[str, object]) -> dict[str, object]:
        option = {"bit": 0, "keyword": "Replicate", "cost": {"parts": [part]}}
        return {"faces": [{"name": "Spell", "casting": [option]}]}

    tap: dict[str, object] = {
        "action": "Tap",
        "of": "Chosen",
        "zone": "Battlefield",
        "count": 1,
    }
    tapping = Cards({"Spell": spell(tap)}, {})
    assert replicate_taps(tapping, "Spell") == 1
    step: dict[str, object] = {}
    add_cost_picks(step, tapping, "Spell", 0, 0)
    assert step == {"tap-cost": []}
    energy = Cards({"Spell": spell({"action": "PayCounters", "count": 3})}, {})
    assert replicate_taps(energy, "Spell") == 0


def test_a_given_flashback_is_named_with_its_mana() -> None:
    cost = {"keyword": "Flashback", "mana": "{2}{R}{G}"}
    faces: dict[str, object] = {
        "Giver": {"faces": [{"name": "Giver", "gives_keyed": [cost]}]},
        "Spell": {"faces": [{"name": "Spell"}]},
    }
    given = Cards(faces, {})
    assert given_keyed(given, "Spell", GIVEN_COST_FROM) == ("Flashback", "{2}{R}{G}")
    assert xmage_java.spell_cast(given, "Spell", 0, GIVEN_COST_FROM).command == "Spell"
    # The code of a keyword cost names no flashback.
    with pytest.raises(Unsupported):
        _ = given_keyed(given, "Spell", KEYED)


def test_an_escape_given_for_its_own_mana_says_that_mana_and_its_exiles() -> None:
    cost = {"keyword": "Escape", "mana": "{3}{B}", "exiles": 4}
    faces: dict[str, object] = {
        "Giver": {"faces": [{"name": "Giver", "gives_keyed": [cost]}]},
        "Spell": {"faces": [{"name": "Spell"}]},
    }
    escape = Cards(faces, {})
    step = forge_casting.cast_cost(escape, "Spell", GIVEN_COST_FROM, "Escape")
    assert step == {"cost": "Escape", "given_mana": "{3}{B}"}
    # The card cast is in the graveyard too.
    assert escape_threshold(escape, GIVEN_COST_FROM) == 5
    # Any other escape that an effect gives exiles three.
    assert escape_threshold(escape, ESCAPE) == 4
