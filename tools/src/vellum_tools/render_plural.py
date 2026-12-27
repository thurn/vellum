"""The step of the card text comparison (`render_diff.NORMALIZATIONS`) that writes "each" permanent
you control in the plural."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .render_diff import Context

# "Each creature you control with a +1/+1 counter on it has", at the start of an ability or of
# what follows its cost.
EACH_YOU_CONTROL: re.Pattern[str] = re.compile(
    r"(^|: )each ([^.,:\"\n]+?) you control((?: (?:with|named) [^.,\"\n]+?)?) "
    r"(has|gets|gains|can't) ",
    flags=re.M | re.I,
)


IRREGULAR: dict[str, str] = {
    "Fungus": "Fungi",
    "Hero": "Heroes",
    "Mouse": "Mice",
    "Ox": "Oxen",
}


def plural(noun: str) -> str:
    """The plural of a card type or subtype, formed as `words::plural` in the renderer does."""
    if noun in (
        "Equipment",
        "Fish",
        "Sheep",
        "Elk",
        "Plains",
        "Eldrazi",
        "Merfolk",
        "Kavu",
    ):
        return noun
    if noun in IRREGULAR:
        return IRREGULAR[noun]
    if noun in ("Elf", "Dwarf", "Wolf", "Werewolf"):
        return noun[:-1] + "ves"
    if re.search(r"[^aeiou]y$", noun, flags=re.I):
        return noun[:-1] + "ies"
    return noun + ("es" if re.search(r"(?:s|ch|sh)$", noun) else "s")


def pluralize_each(text: str, context: Context) -> str:
    """Writes "each" permanent you control in the plural: Oracle says both "Each land and Ally
    you control has" and "Creatures and enchantments you control have" of an ability it gives
    to every one of them, and the renderer says the second."""

    def several(match: re.Match[str]) -> str:
        lead, nouns, quality, verb = match.groups()
        nouns = " and ".join(plural(noun) for noun in nouns.split(" and "))
        quality = re.sub(r"\ban? (\S+ )?counter on it$", r"\1counters on them", quality)
        verb = {"has": "have", "gets": "get", "gains": "gain"}.get(verb, verb)
        return f"{lead}{nouns} you control{quality} {verb} "

    return EACH_YOU_CONTROL.sub(several, text)
