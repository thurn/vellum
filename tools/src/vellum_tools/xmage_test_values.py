"""The values that the arguments of XMage's test calls take, and their spelling in the
neutral test format.
"""

from __future__ import annotations

import re
from dataclasses import dataclass

from .xmage_test_format import (
    Answer,
    Single,
    Target,
    Time,
)


class Unsupported(Exception):
    """Why a statement is left out of the record."""


@dataclass(frozen=True)
class Player:
    seat: str


@dataclass(frozen=True)
class Constant:
    """A member of an enum or class of XMage that is not resolved to a value."""

    owner: str
    name: str


@dataclass(frozen=True)
class Keyword:
    """An ability object or class, by its class name."""

    name: str


@dataclass(frozen=True)
class Color:
    letters: str


Value = str | int | bool | None | Player | Constant | Keyword | Color

# The constants of `TestPlayer` that a test passes as a string.
TEST_PLAYER: dict[str, str] = {
    "TARGET_SKIP": "[target_skip]",
    "CHOICE_SKIP": "[choice_skip]",
    "MODE_SKIP": "[mode_skip]",
    "BLOCK_SKIP": "[block_skip]",
    "ATTACK_SKIP": "[attack_skip]",
    "NO_TARGET": "NO_TARGET",
}
_SKIPS = ("[target_skip]", "[choice_skip]", "[mode_skip]")

# `PhaseStep` of XMage to `TurnStep` of Vellum.
_STEPS = {
    "UNTAP": "Untap",
    "UPKEEP": "Upkeep",
    "DRAW": "Draw",
    "PRECOMBAT_MAIN": "PrecombatMain",
    "BEGIN_COMBAT": "BeginningOfCombat",
    "DECLARE_ATTACKERS": "DeclareAttackers",
    "DECLARE_BLOCKERS": "DeclareBlockers",
    "FIRST_COMBAT_DAMAGE": "FirstStrikeDamage",
    "COMBAT_DAMAGE": "CombatDamage",
    "END_COMBAT": "EndOfCombat",
    "POSTCOMBAT_MAIN": "PostcombatMain",
    "END_TURN": "End",
    "CLEANUP": "Cleanup",
}

# The keyword abilities that XMage's class names spell, with no argument that matters.
_KEYWORDS: frozenset[str] = frozenset(
    (
        "Banding Battlecry Cascade Changeling Convoke Deathtouch Decayed Defender Delve "
        "Devoid DoubleStrike Evolve Exalted Exploit Fear FirstStrike Flanking Flash "
        "Flying Haste Hexproof HexproofFromBlack HexproofFromBlue HexproofFromGreen "
        "HexproofFromRed HexproofFromWhite Horsemanship Indestructible Infect Intimidate "
        "Islandwalk Forestwalk Mountainwalk Plainswalk Swampwalk Lifelink Menace Myriad "
        "Persist Phasing Prowess Reach Rebound Shadow Shroud Skulk SplitSecond Storm "
        "Trample Undying Vigilance Wither"
    ).split()
)

# `CounterType` members whose counter is not named by the member's words.
_COUNTERS = {
    "M0M1": "-0/-1",
    "M0M2": "-0/-2",
    "M1M1": "-1/-1",
    "M1M0": "-1/-0",
    "M2M1": "-2/-1",
    "M2M2": "-2/-2",
    "P0P1": "+0/+1",
    "P1P0": "+1/+0",
    "P1P1": "+1/+1",
    "P1P2": "+1/+2",
    "P2P2": "+2/+2",
}

# `SubType` members printed with a hyphen between their words.
_HYPHENATED = (
    "ASSEMBLY_WORKER",
    "EL_AURIAN",
    "EXPANSION_SYMBOL",
    "MINDLESS_ONE",
    "OBI_WAN",
    "POWER_PLANT",
)

# The other `SubType` members whose printed name is not the member's words.
_SUBTYPES = {
    "URZAS": "Urza's",
    "ATAT": "AT-AT",
    "CTAN": "C'tan",
    "JEMHADAR": "Jem'Hadar",
    "KELDOR": "KelDor",
    "LADYOFPROPERETIQUETTE": "Lady of Proper Etiquette",
    "SHIAR": "Shi'ar",
    "TWILEK": "Twi'lek",
}

_COLOR_NAMES = {"WHITE": "W", "BLUE": "U", "BLACK": "B", "RED": "R", "GREEN": "G"}


def _untap_of_turn_2() -> Time:
    """Where XMage stops a test that never calls `setStopAt`."""
    return {"turn": 2, "step": "Untap"}


# Argument readers. Each gives the argument in the format's terms or raises.


def as_int(value: Value) -> int:
    if type(value) is int:
        return value
    raise Unsupported("unresolved number")


def as_bool(value: Value) -> bool:
    if isinstance(value, bool):
        return value
    raise Unsupported("unresolved boolean")


def as_text(value: Value) -> str:
    if isinstance(value, str):
        return value
    raise Unsupported("unresolved string")


def as_name(value: Value) -> str:
    """A card or permanent name, without the ways XMage picks one of several."""
    name = as_text(value)
    if "@" in name or re.search(r":\d+$", name):
        raise Unsupported("alias")
    if name.endswith(("[no copy]", "[only copy]")):
        raise Unsupported("copy mark")
    if "$" in name:
        raise Unsupported("inline command")
    if re.match(r"[A-Z0-9]{3}-|.+-[A-Z0-9]{3}$", name):
        raise Unsupported("set code")
    return name


def as_seat(value: Value) -> str:
    if isinstance(value, Player):
        return value.seat
    raise Unsupported("unresolved player")


def as_member(value: Value, owner: str) -> str:
    if isinstance(value, Constant) and value.owner == owner:
        return value.name
    raise Unsupported(f"unresolved {owner}")


def as_step(value: Value) -> str:
    name = as_member(value, "PhaseStep")
    if name in _STEPS:
        return _STEPS[name]
    raise Unsupported("unresolved PhaseStep")


def as_counter(value: Value) -> str:
    if isinstance(value, str):
        return value
    name = as_member(value, "CounterType")
    return _COUNTERS.get(name, name.lower().replace("_", " "))


def card_type(value: Value) -> str:
    return as_member(value, "CardType").lower()


def as_subtype(value: Value) -> str:
    name = as_member(value, "SubType")
    separator = "-" if name in _HYPHENATED else " "
    words = separator.join(word.capitalize() for word in name.split("_"))
    return _SUBTYPES.get(name, words)


def as_keyword(value: Value) -> str:
    if isinstance(value, Keyword):
        name = value.name.removesuffix("Ability")
        if name in _KEYWORDS:
            return re.sub(r"(?<=[a-z])(?=[A-Z])", " ", name).lower()
    raise Unsupported("ability that is not a keyword")


def as_colors(value: Value) -> str:
    if isinstance(value, Color):
        letters = value.letters
    elif isinstance(value, Constant) and value.owner == "ObjectColor":
        letters = _COLOR_NAMES.get(value.name, "")
    else:
        letters = as_text(value)
    if letters and set(letters) <= set("WUBRG"):
        return letters
    raise Unsupported("unresolved color")


def player_named(text: str) -> str | None:
    match = re.fullmatch(r"(?:targetPlayer=)?Player([A-D])", text)
    return match[1] if match else None


def as_targets(value: Value) -> list[Target]:
    """The targets of one string of `castSpell` or `activateAbility`."""
    if value is None:
        return []
    found: list[Target] = []
    for part in as_text(value).split("^"):
        part = part.removeprefix("target=")
        if part == "NO_TARGET":
            continue
        if part.startswith("mode="):
            raise Unsupported("mode target")
        if part in _SKIPS:
            raise Unsupported("skipped target")
        if part.startswith("targetPlayer="):
            seat = player_named(part)
            if seat is None:
                raise Unsupported("unresolved player")
            found.append({"player": seat})
        else:
            found.append(as_name(part))
    return found


def as_single(part: str) -> Single:
    """One entry of an answer queue."""
    if part in _SKIPS:
        return {"skip": True}
    if part in ("Yes", "No"):
        return part == "Yes"
    if match := re.fullmatch(r"X=(\d+)", part):
        return {"x": int(match[1])}
    if seat := player_named(part):
        return {"player": seat}
    if part.startswith("mode="):
        raise Unsupported("mode target")
    if "@" in part:
        raise Unsupported("alias")
    if part.endswith(("[no copy]", "[only copy]")):
        raise Unsupported("copy mark")
    return part


def as_answer(value: Value) -> Answer:
    parts = [as_single(part) for part in as_text(value).split("^")]
    return parts[0] if len(parts) == 1 else parts


def arity(args: list[Value], *counts: int) -> None:
    if len(args) not in counts:
        raise Unsupported("unknown overload")
