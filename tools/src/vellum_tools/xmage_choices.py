"""XMage's commands for choices made as an effect resolves."""

from __future__ import annotations

from typing import TYPE_CHECKING

from .keyword_bits import CHOSEN_KEYWORDS
from .xmage_java import COLORS, java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def choose_keyword(exporter: Exporter, who: str, bit: int) -> None:
    """XMage's `GainsChoiceOfAbilitiesEffect` offers each ability by its rules text."""
    exporter.emit(f"setChoice({who}, {java_string(CHOSEN_KEYWORDS[bit])});")


def choose_player(exporter: Exporter, who: str, player: object) -> None:
    """XMage's `ChoosePlayerEffect` and `ChooseOpponentEffect` choose a player that is no
    target, which its test player takes from the choice queue by name ("PlayerB")."""
    variable = exporter.player(player)
    name = variable[0].upper() + variable[1:]
    exporter.emit(f"setChoice({who}, {java_string(name)});")


def combination(
    exporter: Exporter, who: str, p: Position, offered: list[int], color: int
) -> None:
    """XMage asks a combination of some colors for the amount of each of those alone, so the
    picks are counted and answered at the last."""
    exporter.mana_distribution.append(color)
    if p.mana_choices_remaining == 1:
        amounts = ", ".join(str(exporter.mana_distribution.count(n)) for n in offered)
        exporter.emit(f"setChoiceAmount({who}, {amounts});")
        exporter.mana_distribution.clear()


def color_choice(
    exporter: Exporter, who: str, p: Position, resolving: str, color: int
) -> None:
    """Answers one pick of a color or of the color of one mana."""
    offered = exporter.cards.combination_colors(resolving)
    if p.mana_choices_remaining is None:
        if p.purpose == "mana-color":
            exporter.emit(f"setManaColorChoice({who}, {color});")
        else:
            # XMage names an ordinary color choice; Vellum numbers it as CR 105.1 does.
            exporter.emit(f"setChoice({who}, {java_string(COLORS[color])});")
    elif (
        not offered and p.mana_choices_remaining == 1 and not exporter.mana_distribution
    ):
        exporter.emit(f"setManaColorChoice({who}, {color});")
    else:
        combination(exporter, who, p, offered or list(range(len(COLORS))), color)
