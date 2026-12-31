"""Counter mappings shared by the Forge and XMage scenario exporters."""

from __future__ import annotations

from collections.abc import Mapping

from .card_facts import Unsupported

# Vellum power/toughness CounterKind variants -> (Oracle text word, Forge/XMage enum name).
PT_COUNTERS: Mapping[str, tuple[str, str]] = {
    "PlusOne": ("+1/+1", "P1P1"),
    "MinusOne": ("-1/-1", "M1M1"),
    "PlusZeroPlusOne": ("+0/+1", "P0P1"),
    "PlusZeroPlusTwo": ("+0/+2", "P0P2"),
    "PlusOnePlusZero": ("+1/+0", "P1P0"),
    "PlusOnePlusTwo": ("+1/+2", "P1P2"),
    "PlusTwoPlusZero": ("+2/+0", "P2P0"),
    "PlusTwoPlusTwo": ("+2/+2", "P2P2"),
    "MinusZeroMinusOne": ("-0/-1", "M0M1"),
    "MinusZeroMinusTwo": ("-0/-2", "M0M2"),
    "MinusOneMinusZero": ("-1/-0", "M1M0"),
    "MinusTwoMinusOne": ("-2/-1", "M2M1"),
    "MinusTwoMinusTwo": ("-2/-2", "M2M2"),
}

# Vellum keyword CounterKind variants -> (Forge CounterKeywordType name, XMage CounterType name).
KEYWORD_COUNTERS: Mapping[str, tuple[str, str]] = {
    "Deathtouch": ("Deathtouch", "DEATHTOUCH"),
    "Decayed": ("Decayed", "DECAYED"),
    "DoubleStrike": ("Double Strike", "DOUBLE_STRIKE"),
    "Exalted": ("Exalted", "EXALTED"),
    "FirstStrike": ("First Strike", "FIRST_STRIKE"),
    "Flying": ("Flying", "FLYING"),
    "Haste": ("Haste", "HASTE"),
    "Hexproof": ("Hexproof", "HEXPROOF"),
    "Indestructible": ("Indestructible", "INDESTRUCTIBLE"),
    "Lifelink": ("Lifelink", "LIFELINK"),
    "Menace": ("Menace", "MENACE"),
    "Reach": ("Reach", "REACH"),
    "Shadow": ("Shadow", "SHADOW"),
    "Trample": ("Trample", "TRAMPLE"),
    "Vigilance": ("Vigilance", "VIGILANCE"),
}

_SHARED_WORD_COUNTERS: tuple[str, ...] = tuple("""
    Acorn Aegis Age Aim Arrow Arrowhead Awakening Bait Blaze Blessing Blight Blood Bloodline
    Bloodstain Bore Bounty Brain Bribery Brick Burden Cage Carrion Cell Charge Chorus Coin
    Collection Component Conqueror Contested Corpse Corruption Credit Croak Crystal Cube
    Currency Death Defense Delay Depletion Descent Despair Devotion Discovery Divinity Doom
    Dread Dream Echo Egg Elixir Ember Energy Eon Everything Experience Eyeball Fade Fate
    Feather Feeding Fellowship Fetch Filibuster Film Finality Fire Flame Flood Foreshadow
    Fungus Funk Fury Fuse Gem Ghostform Glyph Gold Growth Harmony Hatchling Healing Hit Hone
    Hoofprint Hope Hour Hourglass Hunger Ice Impostor Incarnation Incubation Infection
    Influence Ingenuity Intel Intervention Invasion Invitation Isolation Javelin Judgment Ki
    Ingredient Kick Knowledge Landmark Level Loot Loyalty Lore Luck Manifestation Mannequin Matrix Memory Mine Mining Mire
    Muster Music Necrodermis Nest Net Oil Omen Ore Page Pain Palliation Paralyzation Petal
    Petrification Phylactery Phyresis Pin Plague Plan Plot Point Poison Polyp Possession
    Pressure Prey Promotion Pupa Quest Rad Rally Rejection Reprieve Rev Revival Ribbon
    Ritual Rope Rust Scream Shell Shield Shred Silver Sin Skewer Sleep Slime Slumber
    Soot Soul Spite Spore Stash Storage Story Strife Study Stun Supply Takeover Task
    Theft Ticket Tide Time Tower Training Trap Treasure Unity Unlock Valor Velocity Verse
    Vitality Vortex Voyage Wage Winch Wind Wish
""".split())

_FORGE_ONLY_WORD_COUNTERS: tuple[str, ...] = (
    "Duty",
    "Hatching",
    "Magnet",
    "Peace",
    "Refine",
    "Saurian",
    "Sleight",
)

_XMAGE_ONLY_WORD_COUNTERS: tuple[str, ...] = (
    "Book",
    "Enlightened",
    "Night",
    "Suspect",
    "Vow",
)


def forge_counters() -> dict[str, str]:
    """Vellum CounterKind variants as Forge counter names."""
    out = {k: code for k, (_, code) in PT_COUNTERS.items()}
    out.update({k: name for k, (name, _) in KEYWORD_COUNTERS.items()})
    for kind in _SHARED_WORD_COUNTERS + _FORGE_ONLY_WORD_COUNTERS:
        out[kind] = kind.upper()
    # Custom counter type in Forge (`CounterCustomType`), not an enum constant.
    out["Void"] = "void"
    # Magnanimous Magistrate's script, the one user of these counters, names them `REPR`, which is
    # no enum constant's name, so Forge makes them a custom type of their own.
    out["Reprieve"] = "REPR"
    return out


# Forge `PlayerCounters` assertions call `CounterEnumType.valueOf`, which excludes keyword
# counters and custom counters such as `Void`.
FORGE_ENUM_COUNTERS: frozenset[str] = frozenset(
    {
        *(code for _, code in PT_COUNTERS.values()),
        *(kind.upper() for kind in _SHARED_WORD_COUNTERS + _FORGE_ONLY_WORD_COUNTERS),
    }
)


def xmage_counters() -> dict[str, str]:
    """Vellum CounterKind variants as XMage `CounterType` enum constant names."""
    out = {k: code for k, (_, code) in PT_COUNTERS.items()}
    out.update({k: name for k, (_, name) in KEYWORD_COUNTERS.items()})
    for kind in _SHARED_WORD_COUNTERS + _XMAGE_ONLY_WORD_COUNTERS + ("Void",):
        out[kind] = kind.upper()
    return out


def require_counter(
    counters: Mapping[str, str], kind: str, oracle: str, what: str
) -> str:
    """Look up `kind` in `counters`, raising `Unsupported` when `oracle` cannot name it."""
    mapped = counters.get(kind)
    if mapped is None:
        raise Unsupported(f"{oracle} has no {kind} counter ({what})")
    return mapped
