"""Rendered sentences that `render_diff` reads as their Oracle text."""

from __future__ import annotations

import pytest

from vellum_tools import card_words, render_diff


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


@pytest.mark.parametrize(
    ("name", "oracle", "rendered"),
    [
        (
            "Luxury Suite",
            "This land enters tapped unless you have two or more opponents.",
            "If the number of opponents you have is less than 2, this land enters tapped.",
        ),
        (
            "Elektra, Femme Fatale",
            "When Elektra enters, you may have her deal 2 damage to you.",
            "When Elektra enters, you may have it deal 2 damage to you.",
        ),
        (
            "Falcon and Redwing",
            "Whenever Falcon and Redwing deal combat damage to a player, draw a card.",
            "Whenever Falcon and Redwing deals combat damage to a player, draw a card.",
        ),
        (
            "Hulkling, Young Avenger",
            "It becomes a copy of target creature, except his name is Hulkling, Young Avenger,"
            " he's 4/4, and he has flying and this ability.",
            "It becomes a copy of target creature, except its name is Hulkling and it's 4/4 and"
            " it has flying and it has this ability.",
        ),
        (
            "Prismari Pianist",
            "Create a 1/1 blue and red Elemental creature token. If that spell's mana value is 5"
            " or greater, create three of those tokens instead.",
            "Create a 1/1 blue and red Elemental creature token. If that spell's mana value is at"
            " least 5, create three 1/1 blue and red Elemental creature tokens instead.",
        ),
    ],
)
def test_wordings_of_a_set_of_cards(name: str, oracle: str, rendered: str) -> None:
    assert_same(name, oracle, rendered)


@pytest.mark.parametrize(
    ("name", "oracle", "rendered"),
    [
        (
            "Luxury Suite",
            "This land enters tapped unless you have two or more opponents.",
            "If the number of opponents you have is less than 3, this land enters tapped.",
        ),
        (
            "Luxury Suite",
            "This land enters tapped unless you have two or more opponents.",
            "This land enters tapped.",
        ),
        (
            "Prismari Pianist",
            "If that spell's mana value is 5 or greater, draw a card.",
            "If that spell's mana value is at least 4, draw a card.",
        ),
        (
            "Harmless Offering",
            "Have its controller draw a card.",
            "Have it controller draw a card.",
        ),
    ],
)
def test_a_different_clause_still_differs(
    name: str, oracle: str, rendered: str
) -> None:
    context = render_diff.context_of(name, [name], legendary=True)
    assert render_diff.normalize(oracle, context, compared=True) != (
        render_diff.normalize(rendered, context, compared=True)
    )


def words(oracle: str, rendered: str) -> card_words.Difference:
    diff = render_diff.compare(
        "A Card",
        [render_diff.Face("A Card", oracle)],
        [render_diff.Face("A Card", rendered)],
    )
    return card_words.difference(diff)


def test_team_wordings_are_not_read_as_wordings_without_teams() -> None:
    # A teammate is neither you nor an opponent, so a card must name the players Oracle names.
    assert not words(
        "Warriors your team controls have haste.",
        "Warriors you control have haste.",
    ).same
    assert not words(
        "If your team gained life this turn, draw a card.",
        "If you gained life this turn, draw a card.",
    ).same
    assert not words(
        "Whenever a creature deals combat damage to one of your opponents, draw a card.",
        "Whenever a creature deals combat damage to an opponent, draw a card.",
    ).same


def test_mana_counted_in_words() -> None:
    assert words("Add six {R}.", "Add {R}{R}{R}{R}{R}{R}.").same
    assert not words("Add six {R}.", "Add {R}{R}{R}{R}{R}.").same
    assert not words("Add six {R}.", "Add {G}{G}{G}{G}{G}{G}.").same


def test_the_player_chosen_at_random_is_that_player() -> None:
    assert words(
        "Choose a player at random. That player draws a card.",
        "Choose a player at random. The chosen player draws a card.",
    ).same
    # A player chosen some other way is not named by this.
    assert not words(
        "Choose a player. You draw a card.",
        "Choose a player. The chosen player draws a card.",
    ).same


STICKER = "Put a sticker on a nonland permanent you own."


@pytest.mark.parametrize(
    "rendered",
    [
        "Open an Attraction, then open an Attraction.",
        "Open an Attraction. Open an Attraction.",
        "Open an Attraction and open an Attraction.",
    ],
)
def test_two_opens_in_a_row_open_two_attractions(rendered: str) -> None:
    assert words("Open two Attractions.", rendered).same
    assert words(
        "When ~ enters, open two Attractions.",
        "When ~ enters, open an Attraction, then open an Attraction.",
    ).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        # Number.
        ("Open two Attractions.", "Open an Attraction."),
        ("Open an Attraction.", "Open an Attraction, then open an Attraction."),
        (
            "Open two Attractions.",
            "Open an Attraction. Open an Attraction. Open an Attraction.",
        ),
        ("You get {TK}{TK}{TK}.", "You get {TK}{TK}."),
        ("Sticker kicker {1}", "Sticker kicker {2}"),
        # A count or condition that covers only one of the two opens.
        (
            "Open two Attractions for each opponent you have.",
            "Open an Attraction. Open an Attraction for each opponent you have.",
        ),
        (
            "Open two Attractions if you control a Forest.",
            "Open an Attraction, then open an Attraction if you control a Forest.",
        ),
        (
            "If ~ was kicked, open two Attractions.",
            "If ~ was kicked, open an Attraction. Open an Attraction.",
        ),
        # A second "may" or "own" in the paragraph hides neither.
        (
            f"You may draw a card. You may {STICKER.lower()}",
            f"You may draw a card. {STICKER}",
        ),
        (
            f"{STICKER} Exile a card you own.",
            "Put a sticker on a nonland permanent you control. Exile a card you own.",
        ),
        ("Visit — Draw a card.", "Prize — Draw a card."),
        # Order.
        (
            f"Open an Attraction. {STICKER}",
            f"{STICKER} Open an Attraction.",
        ),
        # Ownership and type restriction.
        (STICKER, "Put a sticker on a nonland permanent you control."),
        (STICKER, "Put a sticker on a permanent you own."),
        # Condition.
        ("If ~ was kicked, open an Attraction.", "Open an Attraction."),
        # Choice.
        (f"You may {STICKER.lower()}", STICKER),
        (
            "Open two Attractions.",
            "You may open an Attraction. Open an Attraction.",
        ),
    ],
)
def test_attraction_and_sticker_changes_stay_apart(oracle: str, rendered: str) -> None:
    assert not words(oracle, rendered).same


def test_blight_one_as_a_counter_on_your_creature() -> None:
    assert card_words.spoken("{B}, Blight 1: draw a card.") == card_words.spoken(
        "{B}, Put a -1/-1 counter on a creature you control: draw a card."
    )


def test_the_targeted_opponent_who_chooses_is_they() -> None:
    assert words(
        "Target opponent chooses a creature they control.",
        "Target opponent chooses a creature that player controls.",
    ).same
