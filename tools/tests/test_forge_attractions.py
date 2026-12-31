"""The Attraction decks of a scenario, as each oracle's exporter reads them."""

import pytest

from vellum_tools import xmage_start
from vellum_tools.forge_attractions import attraction_setup, opened_setup, sheet_setup
from vellum_tools.oracle_errors import Unsupported

Json = dict[str, object]


def bringing(player: Json) -> Json:
    return {"players": [{}, player]}


def test_a_deck_names_the_exact_printings_top_first() -> None:
    setup = bringing({"supplement": {"attractions": [50, 49], "sheets": []}})
    booth = {"name": "Information Booth", "set": "UNF"}
    assert attraction_setup(setup) == [
        [],
        [booth | {"number": "218b"}, booth | {"number": "218a"}],
    ]
    assert attraction_setup(bringing({})) is None


def test_sheets_are_named_in_the_order_given_never_chosen() -> None:
    setup = bringing({"supplement": {"attractions": [], "sheets": [2, 1, 2]}})
    pirate, guacamole = "Trendy Circus Pirate", "Eldrazi Guacamole Tightrope"
    assert sheet_setup(setup) == [[], [pirate, guacamole, pirate]]
    assert sheet_setup(bringing({})) is None


def test_an_attraction_in_play_is_dealt_by_the_harness() -> None:
    booth: Json = {"card": "Information Booth", "token": False}
    setup = bringing({"battlefield": [{"card": "Island", "token": False}, booth]})
    printing = {"name": "Information Booth", "set": "UNF", "number": "218a"}
    assert opened_setup(setup) == [[], [printing]]
    assert opened_setup(bringing({})) is None


def test_what_an_oracle_cannot_set_up_is_unsupported() -> None:
    with pytest.raises(Unsupported, match="no roll"):
        attraction_setup(bringing({"visits": 6}))
    with pytest.raises(Unsupported, match="printing numbered 9999"):
        attraction_setup(bringing({"supplement": {"attractions": [9999]}}))
    with pytest.raises(Unsupported, match="sheet numbered 99"):
        sheet_setup(bringing({"supplement": {"sheets": [99]}}))
    with pytest.raises(Unsupported, match="XMage"):
        xmage_start.refuse_supplements(bringing({"supplement": {"attractions": [1]}}))
    xmage_start.refuse_supplements(bringing({}))
