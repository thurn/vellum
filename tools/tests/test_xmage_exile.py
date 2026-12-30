"""Which casts XMage names as those of a plotted card (`xmage_exile.using_plot`)."""

from __future__ import annotations

from collections import Counter
from types import SimpleNamespace
from typing import Any, cast

from vellum_tools import xmage_exile, xmage_forced
from vellum_tools.card_facts import Cards, Json
from vellum_tools.xmage_trace import Position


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


def test_a_graveyard_with_every_card_targeted_has_none_left_to_ask_about() -> None:
    text = "Exile up to four target cards from a single graveyard."
    ex: Any = SimpleNamespace(
        faces=SimpleNamespace(oracle={"Conservator": text, "Other": "Exile a card."}),
        setup={"players": [{"graveyard": ["Oust"]}, {"graveyard": ["Shock", "Bolt"]}]},
        targets_announced=1,
    )
    here: Position = cast(
        Position,
        SimpleNamespace(graveyard_cards=[1, 2], object_name=lambda name: name),
    )

    def used_up(card: str, source: str) -> bool:
        action: Json = {"pick": {"pick": "Card", "card": card}}
        return xmage_exile.graveyard_used_up(ex, action, here, source)

    assert used_up("Oust", "Conservator")
    assert not used_up("Shock", "Conservator")
    assert not used_up("Oust", "Other")


def test_a_harmonize_cast_asks_for_the_only_creature_it_can_tap() -> None:
    harmonize = 'activateAbility(1, PhaseStep.X, playerA, "Harmonize {5}{G}");'
    cast_other = 'castSpell(1, PhaseStep.X, playerA, "Shock");'
    ex: Any = SimpleNamespace(lines=[cast_other, harmonize, "setChoice(playerA, x);"])
    assert xmage_forced.harmonizing(ex)
    ex.lines.append(cast_other)
    assert not xmage_forced.harmonizing(ex)


def test_a_sentence_after_the_flashback_cost_is_not_part_of_its_name() -> None:
    """XMage names the ability by its cost alone, so the full stop that Visions of Glory's text has
    after the cost matched no ability."""
    text = (
        "Flashback {8}{W}{W}. This spell costs {X} less to cast this way. (Reminder.)"
    )
    assert xmage_exile._flashback_prefix(text) == "Flashback {8}{W}{W}"
