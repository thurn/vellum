"""Rendered sentences that `render_diff` reads as their Oracle text."""

from __future__ import annotations

import pytest

from vellum_tools import render_diff


def assert_same(name: str, oracle: str, rendered: str) -> None:
    context = render_diff.context_of(name, [name], legendary=True)
    assert render_diff.normalize(oracle, context, compared=True) == (
        render_diff.normalize(rendered, context, compared=True)
    )


def test_all_creatures_have_total_power() -> None:
    assert_same(
        "Tactical Officer",
        "Whenever you attack while creatures you control have total power 8 or greater,"
        " untap this creature.",
        "Whenever you attack while all creatures you control have total power 8 or greater,"
        " untap this creature.",
    )


def test_a_card_named_for_two_people() -> None:
    assert_same(
        "David and Carol Marcus, Creators",
        "When David and Carol Marcus enter, draw a card.",
        "When David and Carol Marcus, Creators enters, draw a card.",
    )


def test_a_title_and_surname() -> None:
    assert_same(
        "Captain Michael Burnham",
        "Put a +1/+1 counter on Captain Burnham.",
        "Put a +1/+1 counter on Captain Michael Burnham.",
    )
    assert_same(
        "Commander Raffi Musiker",
        "When Commander Musiker enters, investigate.",
        "When this creature enters, investigate.",
    )


def test_returned_to_a_hand() -> None:
    assert_same(
        "Miles O'Brien, Transporter Ops",
        "If a permanent was returned to your hand from the battlefield this turn, draw a card.",
        "If a permanent was put into your hand from the battlefield this turn, draw a card.",
    )


def test_life_that_player_lost() -> None:
    assert_same(
        "Wound Reflection",
        "Each opponent loses life equal to the life they lost this turn.",
        "Each opponent loses life equal to the life that player lost this turn.",
    )


def test_second_kind_of_card_and_nontoken() -> None:
    assert_same(
        "Genesis Device",
        "Search your library for a basic land card or Planet card.",
        "Search your library for a basic land card or a Planet card.",
    )
    assert_same(
        "The Measure of a Man",
        "Exile up to one target nontoken artifact or creature.",
        "Exile up to one target nontoken artifact or nontoken creature.",
    )


def test_activation_limit_before_a_cost_reduction() -> None:
    assert_same(
        "Astute Terraformer",
        "{6}: This creature gets +2/+2 until end of turn. This ability costs {1} less to"
        " activate for each land you control. Activate only once each turn.",
        "{6}: This creature gets +2/+2 until end of turn. Activate only once each turn. This"
        " ability costs {1} less to activate for each land you control.",
    )


def test_the_exiled_card() -> None:
    assert_same(
        "The Measure of a Man",
        "Return the exiled card to the battlefield under its owner's control.",
        "Return the cards exiled with this Saga to the battlefield under their owners' control.",
    )


def test_sacrifice_then_search_in_two_sentences() -> None:
    assert_same(
        "Genesis Device",
        "Sacrifice any number of lands you control, then search your library.",
        "Sacrifice any number of lands you control. Search your library.",
    )


@pytest.mark.parametrize(
    ("name", "oracle", "rendered"),
    [
        (
            "Gandalf, Shadow's Foe",
            "Return them to the battlefield tapped under their owner's control.",
            "Return them to the battlefield tapped under their owners' control.",
        ),
        (
            "Minas Morgul, Dark Fortress",
            "For as long as it has a shadow counter on it, it's a Wraith.",
            "For as long as it has a shadow counter on it, it is a Wraith.",
        ),
        (
            "Mirkwood Meditator",
            "You may have this creature's base power and toughness become 4/2 until end of turn.",
            "You may have this creature have base power and toughness 4/2 until end of turn.",
        ),
        (
            "Price of Progress",
            "Price of Progress deals damage to each player equal to twice the number of nonbasic lands that player controls.",
            "Price of Progress deals damage to each player equal to twice the number of nonbasic lands they control.",
        ),
        (
            "Snowslope Hunter",
            "Exile the top card of your library. You may play it until the end of your next turn. Activate only during your turn and only once each turn.",
            "Exile the top card of your library. Until the end of your next turn, you may play it. Activate only during your turn. Activate only once each turn.",
        ),
        (
            "Uneasy Partings",
            "This spell costs {1} less to cast if it targets an attacking nontoken creature. Target creature's owner puts it on the bottom of their library.",
            "This spell costs {1} less to cast if it targets a nontoken attacking creature. The owner of target creature puts it on the bottom of their library.",
        ),
        (
            "Vow to Erebor",
            "If it's a Dwarf, you may attach an Equipment you control to it.",
            "If that creature is a Dwarf, you may choose an Equipment you control. Attach it to it.",
        ),
        (
            "Enchanted River's Grasp",
            "Enchanted creature loses all abilities and doesn't untap during its controller's untap step.",
            "Enchanted creature loses all abilities. Enchanted creature doesn't untap during its controller's untap step.",
        ),
        (
            "The Sackville-Bagginses",
            "When The Sackville-Bagginses enter, draw a card.",
            "When The Sackville-Bagginses enters, draw a card.",
        ),
    ],
)
def test_one_phrase_said_two_ways(name: str, oracle: str, rendered: str) -> None:
    assert_same(name, oracle, rendered)
