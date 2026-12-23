"""The colors a scenario chooses for a mana ability it activates, as XMage's test player takes
them."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from .card_facts import Json, Unsupported
from .mana_symbols import split_mana_ability
from .xmage_java import COLORS

if TYPE_CHECKING:
    from .xmage import Exporter


def split_mana_choice(exporter: Exporter, text: str) -> str:
    """Use explicit color answers to select XMage's corresponding fixed ability."""
    colors = [COLORS[n] for n in take_color_answers(exporter)]
    if not colors:
        raise Unsupported("a split mana ability without recorded color choices")
    return split_mana_ability(text, colors)


def take_color_answers(exporter: Exporter) -> list[int]:
    """The numbers of the colors that answer the mana ability being activated, in order. They
    are taken, not queued again."""
    colors: list[int] = []
    for action, position in zip(
        exporter.actions[exporter.index + 1 :],
        exporter.trace[exporter.index + 1 :],
    ):
        if position.purpose == "payment-plan":
            continue
        if position.purpose != "mana-color" or action["action"] != "Answer":
            break
        pick = cast(Json, action["pick"])
        if pick["pick"] != "Number":
            raise Unsupported("a mana color choice without a color number")
        colors.append(cast(int, pick["n"]))
        exporter.taken.add(id(action))
    return colors


COMBINATION = "in any combination of "


def combination_choice(exporter: Exporter, who: str, mana: str) -> str:
    """XMage asks once how much mana of each color a combination has, where Vellum asks for
    the color of each mana. `mana` is the ability's text, up to the colors it names: all five
    as "colors", or their symbols, as "{U} and/or {R}"."""
    colors = take_color_answers(exporter)
    if not colors:
        raise Unsupported("a combination of colors without recorded color choices")
    symbols = re.findall(r"\{([WUBRG])\}", mana.split(COMBINATION)[1])
    offered = ["WUBRG".index(s) for s in symbols] or list(range(len(COLORS)))
    amounts = ", ".join(str(colors.count(n)) for n in offered)
    return f"setChoiceAmount({who}, {amounts});"
