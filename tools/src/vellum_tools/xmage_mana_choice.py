"""The colors a scenario chooses for a mana ability it activates, as XMage's test player takes
them."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from .card_facts import Json, Unsupported
from .mana_symbols import split_mana_ability
from .xmage_java import COLORS, java_string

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


def combination_amounts(who: str, name: str, text: str, mana: list[Json]) -> list[str]:
    """How much mana of each color XMage is to make with a combination ability that a payment
    taps, from the mana the payment says `name` made."""
    if COMBINATION not in text:
        return []
    symbols = re.findall(r"\{([WUBRG])\}", text.split(COMBINATION)[1].split(".")[0])
    offered = ["WUBRG".index(s) for s in symbols] or list(range(len(COLORS)))
    made = [m for m in mana if m["source"] == name]
    amounts = [
        sum(cast(int, m.get("amount", 1)) for m in made if m["color"] == COLORS[n])
        for n in offered
    ]
    return [f"setChoiceAmount({who}, {', '.join(map(str, amounts))});"]


def tapped_as_cost(
    exporter: Exporter, who: str, card: str, ability: tuple[str, str, int]
) -> list[str]:
    """Which permanents pay a mana ability's "Tap an untapped creature you control", which
    XMage asks even where only one can: the trace says what was tapped, the source among
    them where its own cost taps it."""
    described = exporter.cards.ability(*ability) or {}
    cost = cast(Json, described.get("cost", {}))
    parts = cast(list[Json], cost.get("parts", []))
    if not any(p["action"] == "Tap" and p.get("of") == "Chosen" for p in parts):
        return []
    at = exporter.index + 1
    while (
        at + 1 < len(exporter.trace)
        and not exporter.trace[at].taps
        and exporter.actions[at]["action"] == "Answer"
    ):
        if exporter.trace[at].purpose in ("choose", "tap-cost"):
            # The answer that picked one of them, which would queue it again.
            exporter.taken.add(id(exporter.actions[at]))
        at += 1
    tapped = list(exporter.trace[at].taps) if at < len(exporter.trace) else []
    if any(p["action"] == "Tap" and p.get("of") == "This" for p in parts):
        if card in tapped:
            tapped.remove(card)
    return [f"setChoice({who}, {java_string(name)});" for name in tapped]
