"""Puts one continuous effect's modifications in the order its Oracle text says them.

Phase lists them in an order of its own, and a `Keywords` set has none at all, so a card that
says "gains haste and "{0}: ..."" or "has first strike, trample, and haste" would be worded
otherwise. The parts reordered here change different characteristics or only add to them, so
their order within one effect changes nothing in the game. Anything else, such as losing all
abilities, keeps Phase's order.
"""

from __future__ import annotations

import re

KEYWORDS: re.Pattern[str] = re.compile(
    r"Modification::AddKeywords\((Keywords::[\w.():]+)\)"
)
FLAG: re.Pattern[str] = re.compile(r"Keywords::([A-Z_]+)")
SUBTYPE: re.Pattern[str] = re.compile(
    r"Modification::AddSubtype(?:Word)?\(.*?Subtype::(\w+)\)+"
)
# Every `Keywords` flag in the order `characteristics.rs` writes them, which the renderer
# lists them in. A test holds this to the source.
DECLARED: tuple[str, ...] = tuple("""
    FIRST_STRIKE DOUBLE_STRIKE BANDING SHADOW ASCEND STORIED SPACE_SCULPTOR MENACE
    FLYING REACH VIGILANCE
    FLASH HASTE DELVE CONVOKE IMPROVISE TRAMPLE TRAMPLE_OVER_PLANESWALKERS LIFELINK
    DEATHTOUCH INDESTRUCTIBLE
    CHANGELING PHASING PLAINSWALK ISLANDWALK SWAMPWALK MOUNTAINWALK FORESTWALK PLAINS_MANA
    ISLAND_MANA SWAMP_MANA MOUNTAIN_MANA FOREST_MANA SHROUD HEXPROOF DEVOID
    HEXPROOF_FROM_WHITE HEXPROOF_FROM_BLUE HEXPROOF_FROM_BLACK HEXPROOF_FROM_RED
    HEXPROOF_FROM_GREEN HEXPROOF_FROM_MONOCOLORED HEXPROOF_FROM_INSTANTS
    HEXPROOF_FROM_ABILITIES HEXPROOF_FROM_MULTICOLORED
    HEXPROOF_FROM_PLANESWALKERS HEXPROOF_FROM_ARTIFACTS HEXPROOF_FROM_CREATURES
    HEXPROOF_FROM_ENCHANTMENTS FLANKING DEFENDER FEAR
    INTIMIDATE SKULK HORSEMANSHIP INFECT WITHER DECAYED CANT_BLOCK
    READ_AHEAD
    UNTARGETABLE_BY_NONGREEN
    """.split())
# The pairs the renderer swaps, and only when the set is exactly the pair
# (`words::keywords`).
PAIRS = (("TRAMPLE", "HASTE"), ("HEXPROOF", "MENACE"), ("DEATHTOUCH", "LIFELINK"))


def canonical(flags: list[str]) -> list[str]:
    """The order `words::keywords` says `flags` in."""
    rank = {"FLASH": 0, "FLYING": 1, "INDESTRUCTIBLE": 3}
    found = sorted(flags, key=DECLARED.index)
    found.sort(key=lambda flag: rank.get(flag, 2))
    for first, second in PAIRS:
        if found == [second, first]:
            found.reverse()
    return found


def _at(said: str, pattern: str) -> int | None:
    match = re.search(pattern, said)
    return match.start() if match else None


def oracle_order(parts: list[str], description: str) -> list[str]:
    """`parts` in the order `description` says them, each keyword on its own when the
    renderer would list the set otherwise. Unchanged when the place of any part is
    unknown."""
    # A quoted ability's words are its own; its opening quote is where it is said.
    said = re.sub(
        r'"[^"]*"', lambda m: '"' + " " * (len(m[0]) - 1), description.lower()
    )
    placed: list[tuple[int, str]] = []
    grants = 0
    split = False
    for part in parts:
        keywords = KEYWORDS.fullmatch(part)
        if keywords:
            flags = FLAG.findall(keywords[1])
            found = [
                (_at(said, rf"\b{flag.lower().replace('_', ' ')}\b"), flag)
                for flag in flags
            ]
            if any(at is None for at, _ in found):
                return parts
            ordered = [(at, flag) for at, flag in sorted(found) if at is not None]
            if [flag for _, flag in ordered] == canonical(flags):
                placed.append((ordered[0][0], part))
            else:
                split = True
                placed.extend(
                    (at, f"Modification::AddKeywords(Keywords::{flag})")
                    for at, flag in ordered
                )
            continue
        if part.startswith(("Modification::ModifyPt", "Modification::pt_by")):
            at = _at(said, r"\bgets?\b")
        elif part.startswith(("Modification::Grant(", "Modification::grant(")):
            quotes = [m.start() for m in re.finditer('"', said)]
            at = quotes[grants] if grants < len(quotes) else None
            grants += 1
        elif subtype := SUBTYPE.fullmatch(part):
            word = re.sub(r"(?<!^)(?=[A-Z])", " ", subtype[1]).lower()
            at = _at(said, rf"\b{word}\b")
        else:
            return parts
        if at is None:
            return parts
        placed.append((at, part))
    ordered_parts = [part for _, part in sorted(placed, key=lambda pair: pair[0])]
    return ordered_parts if split or ordered_parts != parts else parts
