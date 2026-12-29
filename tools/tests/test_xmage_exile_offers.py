"""What the XMage exporter leaves out where XMage exiles a spell without asking, and how it names a
mana ability that exiles cards from a graveyard."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import xmage_optional
from vellum_tools.mana_symbols import priced_ability_text
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_java import Json


@pytest.mark.parametrize(("pick", "left_out"), [("Yes", True), ("No", False)])
def test_xmage_is_told_no_yes_to_an_exile_it_makes_without_asking(
    pick: str, left_out: bool
) -> None:
    action: Json = {
        "action": "Answer",
        "player": 0,
        "kind": "YesNo",
        "pick": {"pick": pick},
    }
    player: Json = {"hand": [], "graveyard": [], "exile": [], "library": []}
    player["battlefield"] = [{"card": "Forger's Foundry"}]
    taken: set[int] = set()
    exporter = SimpleNamespace(
        setup={"players": [player]},
        entry={"trace": [{"purpose": "move"}]},
        actions=[action],
        taken=taken,
    )
    xmage_optional.leave_out_exile_offers(cast(Exporter, exporter))
    assert (id(action) in taken) is left_out


def test_a_mana_ability_that_exiles_cards_from_a_graveyard_is_named_by_its_cost() -> (
    None
):
    line = "{1}{U}, {T}, Exile seven cards from your graveyard: Add {U}"
    ability: Json = {
        "kind": "Mana",
        "cost": {
            "mana": "{1}{U}",
            "parts": [
                {"action": "Tap", "of": "This"},
                {
                    "action": "Exile",
                    "of": "Chosen",
                    "zone": "Graveyard",
                    "count": 7,
                },
            ],
        },
        "produces": {"colors": ["Blue"], "amount": 1},
    }
    paragraphs = ["{T}: Add {U}.", f"{line}. When you spend this mana, copy it."]
    assert priced_ability_text(ability, paragraphs) == line
