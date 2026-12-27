"""An oracle plays a pile chosen at random only where the choice changes nothing."""

from __future__ import annotations

from typing import cast

import pytest

from vellum_tools.card_facts import Cards, Json, Unsupported
from vellum_tools.random_choices import refuse_random_piles

WHIMS = "Whims of the Fates"


class Whims:
    """The facts of one card, which separates permanents into piles chosen at random."""

    def instruction(self, name: str, kind: str) -> Json | None:
        if (name, kind) != (WHIMS, "SeparatePermanentsRandom"):
            return None
        return {"kind": kind}


def separated(battlefield: list[str], picks: list[str | None]) -> Json:
    """A scenario whose one player picks `picks` for their piles, None for each Done."""
    position: Json = {
        "purpose": "separate-revealed",
        "decider": 0,
        "stack": [{"name": WHIMS}],
    }
    actions = [
        {
            "action": "Answer",
            "pick": {"pick": "Done"} if card is None else {"card": card},
        }
        for card in picks
    ]
    return {
        "setup": {"players": [{"battlefield": battlefield}]},
        "actions": actions,
        "trace": [position for _ in picks],
    }


def test_piles_that_are_alike_are_played() -> None:
    entry = separated(["Bear"] * 3, ["Bear", None, "Bear", None])
    refuse_random_piles(cast(Cards, Whims()), entry)


@pytest.mark.parametrize(
    ("battlefield", "picks"),
    [
        (["Bear", "Bear", "Ox"], ["Bear", None, "Bear", None]),
        (["Bear"] * 3, [None, None]),
        # Everything in the first pile leaves nothing to ask about.
        (["Bear"] * 3, ["Bear"] * 3),
    ],
)
def test_piles_that_differ_are_refused(
    battlefield: list[str], picks: list[str | None]
) -> None:
    with pytest.raises(Unsupported):
        refuse_random_piles(cast(Cards, Whims()), separated(battlefield, picks))
