"""An escape cost that exiles a permanent beside the cards from the graveyard, as Forge is told to
pay it: each part takes its own picks."""

from __future__ import annotations

from vellum_tools.additional_costs import add_cost_picks
from vellum_tools.card_facts import Cards
from vellum_tools.forge_payment import record_payment_pick

Json = dict[str, object]


def test_an_escape_cost_that_also_exiles_a_land() -> None:
    name = "Lunar Hatchling"
    exile = {"action": "Exile", "of": "Chosen"}
    parts = [
        {**exile, "zone": "Battlefield", "count": 1},
        {**exile, "zone": "Graveyard", "count": 5, "other": True},
    ]
    escape = {"bit": 0, "keyword": "Escape", "cost": {"mana": "{4}{G}{U}"}}
    for listed, own in ((parts, True), (parts[1:], False)):
        option = {**escape, "cost": {"parts": listed}}
        face = {"name": name, "abilities": [], "casting": [option]}
        facts = Cards({name: {"shape": "Single", "faces": [face]}}, {name: ""})
        step: Json = {"op": "cast", "player": 0, "cost": "Escape"}
        add_cost_picks(step, facts, name, 0, 1)
        land: Json = {"pick": "Card", "card": "Island"}
        card: Json = {"pick": "Card", "card": "Plains"}
        for pick, purpose in ((land, "exile-cost"), (card, "exile-other-cost")):
            answer: Json = {"action": "Answer", "player": 0, "pick": pick}
            assert record_payment_pick(step, answer, purpose)
        assert step.get("escape-permanent") == ([land] if own else None)
        assert step["exile-cost"] == ([card] if own else [land, card])
