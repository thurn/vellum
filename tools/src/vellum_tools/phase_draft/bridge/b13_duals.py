"""The "{T}: Add {R} or {W}." line of a land with basic land types.

A land has the mana ability of each of its basic land types (CR 305.6: "has the intrinsic
ability “{T}: Add [mana symbol],” even if the text box doesn't actually contain that
text"), and a card that has those types prints them as one line of reminder text. Phase
lists one `Mana` ability for each type, with no description. The draft writes them all, as
the hand-written dual lands do, because the renderer says only the abilities a face has.
"""

from __future__ import annotations

from ..build import Ability
from ..node import BASIC_LAND_COLORS, Unsupported

SYMBOLS: dict[str, str] = {
    "White": "{W}",
    "Blue": "{U}",
    "Black": "{B}",
    "Red": "{R}",
    "Green": "{G}",
}


def builders(land_types: set[str]) -> dict[str, str]:
    """The builder of each intrinsic mana ability of `land_types`, with its mana symbol."""
    return {
        f"Ability::tap_for_mana(ManaSet::one(ManaColor::{color}))": SYMBOLS[color]
        for subtype, color in BASIC_LAND_COLORS.items()
        if subtype in land_types
    }


def line(land_types: set[str], listed: list[Ability]) -> tuple[str, list[Ability]]:
    """The line that says `listed`, the intrinsic abilities Phase gave a face of
    `land_types`, and those abilities. Phase must list each type's ability exactly once:
    the line then names exactly the colors that the types give."""
    symbols = builders(land_types)
    said = [symbols[ability.builder] for ability in listed]
    if sorted(said) != sorted(symbols.values()):
        raise Unsupported(
            "land: Phase's mana abilities differ from the basic land types",
            "abilities:intrinsic_mana",
        )
    *others, last = said
    if not others:
        return f"{{T}}: Add {last}.", listed
    joined = ", ".join(others) + ("," if len(others) > 1 else "")
    return f"{{T}}: Add {joined} or {last}.", listed
