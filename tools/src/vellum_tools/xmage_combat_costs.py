"""The costs to attack and to block that XMage asks about, one yes or no at a time.

XMage asks whether to pay such a cost once for each attacker or blocker and each permanent that
makes one, then pays it from the sources it chooses."""

import re
from collections.abc import Mapping, Sequence
from typing import cast

from .card_facts import Json

ATTACK_COST: re.Pattern[str] = re.compile(
    r"can't attack you( or planeswalkers you control)? unless their controller pays",
    re.I,
)
WHILE_UNTAPPED: re.Pattern[str] = re.compile(
    r"as long as this creature is untapped, creatures can't attack", re.I
)
BLOCK_COST: re.Pattern[str] = re.compile(
    r"as long as this creature is attacking, creatures can't block unless their controller pays",
    re.I,
)


def attack_costs(
    oracle: Mapping[str, str], battlefield: Sequence[Json], planeswalker: bool
) -> int:
    """How many permanents of `battlefield`, the defending player's at the start, make attacking
    them cost something, as "Creatures can't attack you unless their controller pays {2} for each
    creature they control that's attacking you." does. For an attacked `planeswalker` of theirs,
    how many name those too."""
    count = 0
    for permanent in battlefield:
        text = oracle.get(cast(str, permanent["card"]), "")
        cost = ATTACK_COST.search(text)
        if cost is None or (planeswalker and cost.group(1) is None):
            continue
        if permanent.get("tapped") and WHILE_UNTAPPED.search(text):
            continue
        count += 1
    return count


def block_costs(oracle: Mapping[str, str], attackers: Sequence[str]) -> int:
    """How many of the creatures attacking make blocking cost something."""
    return sum(1 for card in attackers if BLOCK_COST.search(oracle.get(card, "")))
