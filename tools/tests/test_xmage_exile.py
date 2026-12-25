"""Which casts XMage names as those of a plotted card (`xmage_exile.using_plot`)."""

from __future__ import annotations

from collections import Counter
from types import SimpleNamespace
from typing import Any, cast

from vellum_tools import xmage_exile
from vellum_tools.card_facts import Cards, Json


def exporter(plots_spells: bool, hand: list[str]) -> Any:
    ability = {"index": "Own 0", "kind": "Triggered", "plots_spells": plots_spells}
    cards = Cards({"Lilah": {"faces": [{"name": "Lilah", "abilities": [ability]}]}})
    setup = {"players": [{"hand": hand}, {}]}
    return SimpleNamespace(cards=cards, setup=setup, plotted=set(), casts=Counter())


def casts(ex: Any, times: int) -> list[str]:
    action: Json = {"card": "Lightning Helix", "player": 0, "costs": 0}
    return [xmage_exile.using_plot(cast(Any, ex), dict(action)) for _ in range(times)]


def test_a_card_is_cast_plotted_after_every_copy_from_the_hand() -> None:
    assert casts(exporter(True, ["Lightning Helix"]), 2) == ["", " using Plot"]
    two = exporter(True, ["Lightning Helix", "Lightning Helix"])
    assert casts(two, 3) == ["", "", " using Plot"]


def test_nothing_is_plotted_without_a_card_that_plots_spells() -> None:
    assert casts(exporter(False, ["Lightning Helix"]), 2) == ["", ""]


def test_a_card_whose_special_action_was_taken_is_cast_plotted() -> None:
    ex = exporter(False, [])
    ex.plotted.add("Lightning Helix")
    assert casts(ex, 1) == [" using Plot"]
