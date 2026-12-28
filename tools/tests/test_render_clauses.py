"""The normalizations of `render_clauses`: each reads two wordings of one clause as the same,
and leaves a neighbouring wording of another clause apart."""

from __future__ import annotations

import pytest

from vellum_tools import render_diff

PERMANENT: render_diff.Context = render_diff.context_of("Some Card", ["Some Card"])

LEAVES = "When this creature leaves the battlefield, return "


def normal(text: str) -> str:
    return render_diff.normalize(text, PERMANENT, compared=True)


@pytest.mark.parametrize(
    ("printed", "rendered"),
    [
        (
            "Discard any number of cards.",
            "You may discard any number of cards.",
        ),
        (
            LEAVES + "the exiled card to the battlefield under its owner's control.",
            LEAVES + "the cards exiled with this creature to the battlefield under "
            "their owners' control.",
        ),
        (
            LEAVES + "the exiled cards to the battlefield under their owners' control.",
            LEAVES + "all cards exiled with this creature to the battlefield under "
            "their owners' control.",
        ),
        (
            "Destroy that land if it's not that player's turn.",
            "Destroy that land if it isn't that player's turn.",
        ),
        (
            "This creature gets +4/+4 as long as there are no cards in your graveyard.",
            "This creature gets +4/+4 as long as your graveyard has no cards in it.",
        ),
        (
            "You gain life equal to the number of creature cards in all graveyards.",
            "You gain 1 life for each creature card in each player's graveyard.",
        ),
        (
            "{T}: Each player loses 1 life for each Swamp they control.",
            "{T}: Each player loses life equal to the number of Swamps each player "
            "controls.",
        ),
        (
            "Target player discards X cards, where X is one plus the number of cards "
            "in your graveyard.",
            "Target player discards X cards, where X is 1 plus the number of cards "
            "in your graveyard.",
        ),
        (
            "Discard any number of cards. Counter target spell unless its controller "
            "pays {3} for each card discarded this way.",
            "You may discard any number of cards. Counter target spell unless its "
            "controller pays {X}, where X is 3 times that many.",
        ),
        (
            "Discard any number of cards. Creatures you control get +0/+1 until end of "
            "turn for each card discarded this way.",
            "You may discard any number of cards. Creatures you control get +0/+X until "
            "end of turn, where X is that many.",
        ),
    ],
)
def test_two_wordings_of_one_clause_are_the_same(printed: str, rendered: str) -> None:
    assert normal(printed) == normal(rendered)


@pytest.mark.parametrize(
    ("printed", "rendered"),
    [
        ("Discard a card.", "You may discard a card."),
        (
            LEAVES + "the exiled card to its owner's hand.",
            LEAVES + "the exiled card to the battlefield under its owner's control.",
        ),
        (
            "You gain life equal to the number of creature cards in all graveyards.",
            "You gain 1 life for each creature card in your graveyard.",
        ),
        (
            "Each player loses 1 life for each Swamp they control.",
            "Each player loses life equal to the number of Swamps you control.",
        ),
        (
            "Discard any number of cards. Creatures you control get +1/+0 until end of "
            "turn for each card discarded this way.",
            "Discard any number of cards. Creatures you control get +0/+X until end of "
            "turn, where X is that many.",
        ),
    ],
)
def test_neighbouring_clauses_stay_apart(printed: str, rendered: str) -> None:
    assert normal(printed) != normal(rendered)
