"""The normalizations of `render_order` and `render_amounts`: each reads two wordings of one
thing as the same, and leaves a neighbouring wording of another thing apart."""

from __future__ import annotations

import pytest

from vellum_tools import render_diff

PERMANENT: render_diff.Context = render_diff.context_of("Some Card", ["Some Card"])


def normal(text: str) -> str:
    return render_diff.normalize(text, PERMANENT, compared=True)


@pytest.mark.parametrize(
    ("printed", "rendered"),
    [
        (
            "Metalcraft — Some Card gets +2/+2 as long as you control three artifacts.",
            "Metalcraft — As long as you control three artifacts, this creature gets +2/+2.",
        ),
        (
            "Whenever it blocks, destroy it at end of combat.",
            "Whenever it blocks, at end of combat, destroy it.",
        ),
        (
            "{2}: Draw a card if you have no cards in hand.",
            "{2}: If you have no cards in hand, draw a card.",
        ),
        (
            "This creature gets +1/+1 until end of turn. If five or more mana was spent to "
            "cast that spell, this creature gets +2/+2 until end of turn instead.",
            "If at least five mana was spent to cast it, this creature gets +2/+2 until end "
            "of turn. Otherwise, this creature gets +1/+1 until end of turn.",
        ),
        (
            "Activate only during your upkeep and only if you control a Swamp.",
            "Activate only if you control a Swamp and it's during your upkeep.",
        ),
        (
            "This spell costs {3} less to cast if a creature died this turn.\nFlying",
            "Flying\nThis spell costs {3} less to cast if a creature died this turn.",
        ),
        (
            "When this creature enters, add {R} for each creature in your party.",
            "Whenever this creature enters, add an amount of {R} equal to the number of "
            "creatures in your party.",
        ),
        (
            "This spell costs {1} less to cast for each creature in your party.",
            "This spell costs {X} less to cast, where X is the number of creatures in your "
            "party.",
        ),
        (
            "Target creature gets -X/-0 until end of turn, where X is the number of cards "
            "in your hand.",
            "Target creature gets -X/+0 until end of turn, where X is the number of cards "
            "in your hand.",
        ),
        (
            "For each token you control, create a 1/1 white Rabbit creature token.",
            "Create a 1/1 white Rabbit creature token for each token you control.",
        ),
    ],
)
def test_two_wordings_of_one_thing_are_the_same(printed: str, rendered: str) -> None:
    assert normal(printed) == normal(rendered)


@pytest.mark.parametrize(
    ("printed", "rendered"),
    [
        # An intervening "if" is not the "if" of a resolving effect (CR 603.4).
        (
            "At the beginning of your upkeep, draw a card if you have no cards in hand.",
            "At the beginning of your upkeep, if you have no cards in hand, draw a card.",
        ),
        # A delayed trigger that happens once is not one that happens each time.
        (
            "Whenever a creature dies this turn, draw a card.",
            "When a creature dies this turn, draw a card.",
        ),
        (
            "Add {R} for each creature you control.",
            "Add {R} for each artifact you control.",
        ),
        (
            "If it was kicked, draw three cards instead.",
            "If it was kicked, draw three cards.",
        ),
    ],
)
def test_wordings_of_different_things_stay_apart(printed: str, rendered: str) -> None:
    assert normal(printed) != normal(rendered)
