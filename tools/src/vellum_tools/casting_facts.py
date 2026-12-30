"""What the oracle exporters need to know of a face's casting options, read from the
description `vellum_scenario dump` gives of each card (each face's `casting`): which option
each bit of a `Cast`'s `costs` names, and the facts about each keyword the exporters read.

Each option's `keyword` is the name of Vellum's `OptionKind` for it.
"""

from __future__ import annotations

from typing import cast

Json = dict[str, object]

# Bits in a Cast's `costs` for a rule that waives its mana cost or grants escape. Both are
# alternative costs, so no cast has both, and both together are the retrace an effect grants.
FREE = 1 << 6
ESCAPE = 1 << 7
GRANTED_RETRACE: int = FREE | ESCAPE
# The mayhem an effect grants, whose cost is the card's mana cost.
GRANTED_MAYHEM = 1 << 5
# The harmonize an effect grants, whose cost is the card's mana cost too.
GRANTED_HARMONIZE = 1 << 4
# The bits of a cast for a keyword cost that a rule gives the spell, as Amazing Spider-Man gives
# web-slinging. A granted retrace may set its own bits too.
KEYED: int = FREE | GRANTED_MAYHEM
# The bits of a cast for the warp cost that a rule gives the card, as Tannuk gives it.
GIVEN_WARP: int = ESCAPE | GRANTED_MAYHEM
# The bits of a cast for a cost of mana that a rule gives the spell and no keyword names, as Leyline
# of Mutation gives it, and of one that it gives a spell cast from a named zone, as Warped Space
# does. A granted retrace may set its own bits beside the first.
GIVEN_COST: int = KEYED | GRANTED_HARMONIZE
GIVEN_COST_FROM: int = GIVEN_WARP | GRANTED_HARMONIZE
# The bits of a cast from a graveyard for what a rule asks beside the spell's other costs, by the
# way it is paid (`Castings::with_graveyard_way`): forage's exile and its sacrifice.
GRAVEYARD_WAYS: tuple[int, int] = (
    GRANTED_HARMONIZE | GRANTED_MAYHEM,
    GRANTED_HARMONIZE | ESCAPE,
)
# Every bit of a way of casting that no face lists.
UNLISTED_WAY = 0b1111_0000


def escape_threshold(costs: int) -> int:
    """The cards a graveyard must hold, the one cast among them, for a cast with escape that pays
    `costs`. The escape a rule gives for a number of its own exiles two other cards, and any
    other escape of the card pool that an effect gives exiles three."""
    return 3 if costs & UNLISTED_WAY == GIVEN_COST_FROM else 4


def without_graveyard_way(costs: int) -> int:
    """`costs` without the bits that name how a rule's added cost of a cast from a graveyard is
    paid. The oracles cast the card as any other from there, and the picks of the cards that
    paid say which way it was."""
    return costs & ~UNLISTED_WAY if costs & UNLISTED_WAY in GRAVEYARD_WAYS else costs


# The scenario wire value of Vellum's FaceIx::DOWN.
FACE_DOWN = 255
# Face down with ward {2}: a cloaked permanent, or a spell cast with disguise.
FACE_DOWN_WARD = 254

# Every keyword a casting option's description may have, in the order of `OptionKind`. A
# keyed option (`OptionKind::Keyed`) is named by its `CostKeyword`, and a rewritten one
# (`OptionKind::Rewritten`) by its `RewritingKeyword`.
OPTION_KEYWORDS: tuple[str, ...] = (
    "Kicker",
    "Offspring",
    "Impending",
    "Awaken",
    "Overload",
    "Evoke",
    "Alternative",
    "Escape",
    "Mutate",
    "Morph",
    "Fuse",
    "Prototype",
    "Dash",
    "Warp",
    "Miracle",
    "Flashback",
    "Replicate",
    "Madness",
    "Foretell",
    "Blitz",
    "Emerge",
    "Bestow",
    "Disturb",
    "Retrace",
    "Bargain",
    "Casualty",
    "Buyback",
    "Entwine",
    "Multikicker",
    "Aftermath",
    "Gift",
    "Megamorph",
    "Disguise",
    # `OptionKind::Keyed`, named by its `CostKeyword`.
    "Spectacle",
    "Surge",
    "WebSlinging",
    "Sneak",
    "JumpStart",
    "Mayhem",
    "Freerunning",
    "Prowl",
    "BeamMeUp",
    # `OptionKind::Rewritten` is named by its `RewritingKeyword`: overload above, cleave here.
    "Cleave",
    "Squad",
    # `OptionKind::Reduced` is named by its `ReducingKeyword`: emerge above, the others here.
    "Harmonize",
    "Offering",
    "Conspire",
    "Evidence",
    "Teamwork",
    "Additional",
    "AdditionalForFlash",
    "FlashUntilCleanup",
    # An ability of the card no keyword names (`CastingOption::FromGraveyard`).
    "FromGraveyard",
    "FromExile",
    "MoreThanMeetsTheEye",
)

# The options that cast a card from its owner's graveyard (`CastingOption::from_graveyard`).
GRAVEYARD_KEYWORDS: frozenset[str] = frozenset(
    {
        "Escape",
        "Flashback",
        "Disturb",
        "Retrace",
        "Aftermath",
        "JumpStart",
        "Mayhem",
        "BeamMeUp",
        "Harmonize",
        "FromGraveyard",
    }
)

# The options that cast a card face down, each turned face up for its cost.
FACE_DOWN_KEYWORDS = ("Morph", "Megamorph", "Disguise")

# The options paid any number of times, whose count the cast asks after choosing them.
REPEATED_KEYWORDS: frozenset[str] = frozenset({"Replicate", "Multikicker", "Squad"})

# The option to exile any number of cards from the graveyard for a lower cost
# (`CastingOption::ReducingExileFromGraveyard`), whose caster picks the cards during the cast.
EXILES_FROM_GRAVEYARD = "ReducingExileFromGraveyard"
# "As an additional cost to cast this spell, you may sacrifice any number of creatures. This spell
# costs {2} less to cast for each creature sacrificed this way." (`CastingOption::ReducingSacrifice`).
SACRIFICES_ANY_NUMBER = "ReducingSacrifice"
# An additional cost that may sacrifice one or more permanents without changing the mana cost.
OPTIONAL_SACRIFICE_MANY = "OptionalSacrificeMany"

# The options whose mechanisms Vellum declares but does not play yet: no game offers them, so
# no scenario casts with one, and an exporter refuses a card that lists one.
UNBUILT_KEYWORDS: frozenset[str] = frozenset(
    {
        "Emerge",
        "Bargain",
        "Casualty",
    }
)


# The keywords of the special actions a scenario takes from the hand by activating an ability
# (an ability description's `special_action`): plot exiles the card, and foretell exiles it
# face down for {2}. The card is then cast from exile on a later turn, plotted for free or
# foretold for its `Foretell` casting option. Suspend exiles the card with time counters,
# which come off one each upkeep of its owner's; as the last comes off, its owner may cast it
# without paying its mana cost.
SPECIAL_ACTION_KEYWORDS: frozenset[str] = frozenset({"Plot", "Foretell", "Suspend"})


def casting_options(faces: list[Json], face: int = 0) -> list[Json]:
    """The casting options of `faces[face]`, in the order of Vellum's `costs` bits. A face-down
    spell uses the option its printed front face grants."""
    index = 0 if face in (FACE_DOWN, FACE_DOWN_WARD) else face
    options = (
        cast(list[Json], faces[index].get("casting", []))
        if 0 <= index < len(faces)
        else []
    )
    return sorted(options, key=lambda c: cast(int, c["bit"]))


def given_options(
    game: dict[str, list[Json]], card: str, face: int, listed: int, costs: int
) -> list[Json]:
    """The options past the `listed` ones of `card` that rules of the cards of `game` give the
    spell, as conspire or casualty, up to the last that `costs` pays for. The keywords of a game
    take those places in turn (`KeyedGrants::past_list_option`)."""
    last = (costs & ~UNLISTED_WAY).bit_length()
    if last <= listed or face in (FACE_DOWN, FACE_DOWN_WARD):
        return []
    kinds = {
        cast(int, added["rank"]): added
        for faces in game.values()
        for giver in faces
        for added in cast(list[Json], giver.get("gives_added", []))
    }
    faces = game.get(card, [])
    is_spell = 0 <= face < len(faces) and any(
        ability.get("kind") == "Spell"
        for ability in cast(list[Json], faces[face].get("abilities", []))
    )
    options = [
        cast(Json, added["option"])
        for _, added in sorted(kinds.items())
        if not (is_spell and added["permanent"])
    ]
    if not options:
        return []
    return [
        {**options[place % len(options)], "bit": listed + place}
        for place in range(last - listed)
    ]


def casting_bit(options: list[Json], keyword: str) -> int | None:
    """The bit of the first of `options` with `keyword`, or None."""
    return next(
        (cast(int, o["bit"]) for o in options if o["keyword"] == keyword),
        None,
    )


def face_down_keyword(options: list[Json]) -> str:
    """The keyword of `options` that casts the card face down: morph, megamorph or disguise."""
    for option in options:
        if option["keyword"] in FACE_DOWN_KEYWORDS:
            return cast(str, option["keyword"])
    return "Morph"


def cards_taken(dig: Json) -> int | None:
    """How many cards the look `dig` always takes into the hand, manifests or cloaks."""
    take = dig.get("take")
    if isinstance(take, dict):
        down = str(take.get("to")).startswith("BattlefieldFaceDown")
        return cast(int, take["count"]) if down and not take.get("up_to") else None
    return take if isinstance(take, int) and take > 0 else None


# The options for which XMage asks nothing: its cast command names the spell ability that pays
# them, or the option adds no optional cost.
NAMED_BY_THE_CAST: frozenset[str] = frozenset(
    {
        "Escape",
        "Overload",
        "Awaken",
        "Emerge",
        "Mutate",
        "Fuse",
        "Prototype",
        "Morph",
        "Megamorph",
        "Disguise",
        "Warp",
        # The aftermath half is cast by its name from the graveyard, and nothing is asked.
        "Aftermath",
        # These, as overload, are spell abilities that XMage's cast command selects.
        "Cleave",
        "Spectacle",
        "Surge",
        "WebSlinging",
        "Sneak",
        "JumpStart",
        "Mayhem",
        "Retrace",
        # XMage casts it with the card's regular spell ability and adds the discard.
        "FromGraveyard",
        # A printed permission to cast from exile adds no optional cost.
        "FromExile",
        # Harmonize is the card's own ability, activated by its cost (`xmage_exile`).
        "Harmonize",
        # Beam me up is the card's own ability too.
        "BeamMeUp",
        # A cost that buys flash is a second spell ability in XMage
        # (`PayMoreToCastAsThoughtItHadFlashAbility`), and the only one that can be cast
        # when Vellum pays the cost, so nothing is asked.
        "AdditionalForFlash",
        # The card's own text lets it be cast at any time for no cost.
        "FlashUntilCleanup",
    }
)
