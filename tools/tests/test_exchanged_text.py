"""Whose ability an oracle is told that a creature uses after it exchanged its text box."""

import pytest

from vellum_tools.card_facts import Cards, Json, Unsupported

PING: Json = {"index": "Own 0", "kind": "Activated", "instructions": []}


def test_an_ability_of_exchanged_text_is_the_one_another_card_prints() -> None:
    bear = {"faces": [{"name": "Bear"}]}
    pinger = {"faces": [{"name": "Pinger", "abilities": [PING]}]}
    cards = Cards({"Bear": bear, "Pinger": pinger})
    assert cards.ability_card("Bear", {"Merged": [0, 0]}) == ("Pinger", "Own", 0)
    with pytest.raises(Unsupported, match="no card 0 under"):
        cards.ability_card("Bear", {"Merged": [0, 1]})
