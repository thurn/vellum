"""What XMage asks before tokens are made copies of a chosen creature."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import card_facts, xmage, xmage_token_copies

HOW = {"Esix, Fractal Bloom": "Chosen", "Parallel Lives": "Other"}


def queued(purpose: str, *battlefield: str) -> list[str]:
    lines: list[str] = []
    cards = SimpleNamespace(
        abilities=lambda name, _face: (
            [{"replaces_tokens": HOW[name]}] if name in HOW else [{}]
        )
    )
    exporter = SimpleNamespace(
        setup={"players": [{"battlefield": [{"card": name} for name in battlefield]}]},
        cards=cards,
        player=lambda _seat: "playerA",
        emit=lines.append,
    )
    xmage_token_copies.order_first(
        cast(xmage.Exporter, exporter), {"player": 0}, purpose
    )
    return lines


def test_the_card_that_offers_copies_is_named_before_another_replacement() -> None:
    esix, lives = HOW
    first = ['setChoice(playerA, "Esix, Fractal Bloom");']
    assert queued("enter-as-copy", lives, esix, "Plains") == first
    assert queued("enter-as-copy", esix, "Plains") == []
    assert queued("enter-as-copy", lives) == []
    assert queued("choose", lives, esix) == []


def test_an_order_of_three_effects_is_unsupported() -> None:
    esix, lives = HOW
    with pytest.raises(card_facts.Unsupported):
        queued("enter-as-copy", esix, lives, lives)
