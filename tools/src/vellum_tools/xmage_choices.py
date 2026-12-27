"""XMage's commands for choices made as an effect resolves."""

from __future__ import annotations

import json
from pathlib import Path
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json
from .keyword_bits import CHOSEN_KEYWORDS
from .xmage_java import COLORS, java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def choose_keyword(exporter: Exporter, who: str, bit: int) -> None:
    """XMage's `GainsChoiceOfAbilitiesEffect` offers each ability by its rules text."""
    exporter.emit(f"setChoice({who}, {java_string(CHOSEN_KEYWORDS[bit])});")


def counter_kind_name(kind: int) -> str:
    """The name of the counter at place `kind` of `CounterKind::ALL`, which is the catalog's
    kinds in the order of their names."""
    catalogs = Path(__file__).resolve().parents[3] / "data" / "catalogs.json"
    return sorted(json.loads(catalogs.read_text("utf-8"))["counter_kinds"])[kind]


def add_counter_kind(exporter: Exporter, who: str, kind: int) -> None:
    """XMage's `AddCounterChoiceSourceEffect` offers each kind of counter by its name,
    capitalized. `kind` is its place in Vellum's `CounterKind::ALL`."""
    name = counter_kind_name(kind)
    exporter.emit(f"setChoice({who}, {java_string(name[:1].upper() + name[1:])});")


def named_choice(exporter: Exporter, who: str, purpose: object, pick: Json) -> bool:
    """Answers a choice XMage offers by name, a kind of counter, a token, a card to
    copy or a keyword. Returns whether `purpose` is one of them."""
    if purpose == "add-counter-kind":
        add_counter_kind(exporter, who, cast(int, pick["n"]))
    elif purpose == "create-token-kind":
        # XMage offers each token by its subtype, without the word "Token".
        name = cast(str, pick["name"]).removesuffix(" Token")
        exporter.emit(f"setChoice({who}, {java_string(name)});")
    elif purpose == "card-to-copy":
        # XMage offers each card by its name.
        exporter.emit(f"setChoice({who}, {java_string(cast(str, pick['name']))});")
    elif purpose == "choose-keyword":
        choose_keyword(exporter, who, cast(int, pick["n"]))
    else:
        return False
    return True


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
    if p.purpose == "mana-color" and p.mana_choices_remaining in (None, 1):
        asked = xmage_classes.yes_no_colors(resolving) if resolving else None
        if asked is not None and COLORS[color] in asked:
            yes = "true" if COLORS[color] == asked[0] else "false"
            exporter.emit(f"setChoice({who}, {yes});")
            return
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
