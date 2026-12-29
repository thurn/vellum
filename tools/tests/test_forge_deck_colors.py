"""The colors a scenario marks on a card of a deck, as each oracle's exporter reads them."""

import pytest

from vellum_tools import xmage_start
from vellum_tools.card_facts import Unsupported
from vellum_tools.forge_deck_colors import deck_colors_setup

Json = dict[str, object]


def marked(zone: str) -> Json:
    entry: Json = {
        "zone": zone,
        "card": "Cryptic Spires",
        "place": 1,
        "colors": ["white", "blue"],
    }
    return {"players": [{}, {"deck_colors": [entry]}]}


def test_forge_finds_each_marked_card_by_its_owner_zone_and_place() -> None:
    assert deck_colors_setup(marked("hand"), str.upper) == [
        {
            "zone": "hand",
            "card": "CRYPTIC SPIRES",
            "place": 1,
            "colors": ["white", "blue"],
            "player": 1,
        }
    ]
    assert deck_colors_setup({"players": [{}, {}]}, str.upper) == []


def test_marks_an_oracle_cannot_place_are_unsupported() -> None:
    with pytest.raises(Unsupported, match="marked colors"):
        deck_colors_setup(marked("ante"), str.upper)
    with pytest.raises(Unsupported, match="marked colors"):
        xmage_start.refuse_marked_colors(marked("hand"))
    xmage_start.refuse_marked_colors({"players": [{}, {}]})
