"""The names XMage gives the ability that casts a spell one way or another, and the special
action that turns a face-down permanent face up."""

from __future__ import annotations

import re
from dataclasses import dataclass
from typing import cast

from .card_facts import FACE_DOWN, FREE, Cards, Json, Unsupported
from .casting_facts import (
    FACE_DOWN_KEYWORDS,
    FACE_DOWN_WARD,
    GRANTED_HARMONIZE,
    GRANTED_MAYHEM,
    GRANTED_RETRACE,
    face_down_keyword,
    without_graveyard_way,
)
from .given_costs import IN_THE_COST_MENU, UNNAMED, given_keyed

# XMage selects these abilities in the cast command instead of asking which
# alternative cost to pay after the command starts.
SPELL_SUFFIX = {
    "Escape": " with Escape",
    "Overload": " with overload",
    "Awaken": " with awaken",
    "Emerge": " with emerge",
    "Mutate": " using Mutate",
    "Prototype": " using Prototype",
    "Morph": " using Morph",
    "Megamorph": " using Morph",
    "Disguise": " using Disguise",
    "Warp": " with Warp",
    "Blitz": " with Blitz",
    "Bestow": " using bestow",
    # The keyed ways (`CostKeyword`), each a spell ability of its own in XMage.
    "Spectacle": " with spectacle",
    "Surge": " with surge",
    "WebSlinging": " with Web-slinging",
    "Sneak": " with Sneak",
    "JumpStart": " with jump-start",
    "Mayhem": " with Mayhem",
    "Cleave": " with cleave",
    # Of the back face, whose name XMage gives this spell ability.
    "MoreThanMeetsTheEye": " using More than Meets the Eye",
}


@dataclass(frozen=True)
class SpellCast:
    command: str
    name: str
    # The face whose abilities the spell has. A fused spell has both faces' abilities.
    face: int | None
    costs: int


def spell_cast(cards: Cards, card: str, face: int, costs: int) -> SpellCast:
    """Select the XMage spell ability and leave the remaining costs to its choice queue."""
    name = cards.cast_face(card, face)
    costs = without_graveyard_way(costs)
    if face in (FACE_DOWN, FACE_DOWN_WARD):
        keyword = face_down_keyword(cards.casting(card))
        morph = cards.casting_bit(card, keyword, face)
        if costs and (morph is None or costs != 1 << morph):
            raise Unsupported(f"casting option {costs:#b} of face-down {card}")
        return SpellCast(name + SPELL_SUFFIX[keyword], name, face, 0)
    if (given := given_keyed(cards, card, costs)) is not None:
        keyword, _ = given
        if keyword in UNNAMED or keyword in IN_THE_COST_MENU:
            # The regular spell ability opens XMage's alternative-cost menu (`cast_choices`).
            return SpellCast(name, name, face, costs)
        if keyword == "Flashback":
            # `xmage_exile.own_ability_cast` activates the ability that casts it instead.
            return SpellCast(name, name, face, 0)
        if keyword not in SPELL_SUFFIX:
            raise Unsupported(f"casting {card} for a given {keyword} cost")
        return SpellCast(name + SPELL_SUFFIX[keyword], name, face, 0)
    if costs in (FREE, GRANTED_HARMONIZE):
        # The regular spell ability opens XMage's alternative-cost menu. `xmage_exile` casts a
        # card that has harmonize with that ability instead.
        return SpellCast(name, name, face, costs)
    if costs == GRANTED_MAYHEM:
        return SpellCast(name + SPELL_SUFFIX["Mayhem"], name, face, 0)
    if costs & GRANTED_RETRACE == GRANTED_RETRACE or any(
        costs & (1 << cast(int, o["bit"])) and o["keyword"] in ("Retrace", "Disturb")
        for o in cards.casting(card, face)
    ):
        # XMage casts with retrace or disturb through a spell ability of its own, which this
        # exporter does not select yet.
        raise Unsupported(f"casting {card} with retrace or disturb")
    # A card's own permission to cast it from its graveyard uses the regular spell
    # ability. Escape and other alternatives select a separate ability below.
    command, costs = cards.escape_spell(name, costs)
    for option in cards.casting(card, face):
        keyword = cast(str, option["keyword"])
        mask = 1 << cast(int, option["bit"])
        if not costs & mask or (keyword != "Fuse" and keyword not in SPELL_SUFFIX):
            continue
        if costs != mask:
            raise Unsupported(f"casting option {costs:#b} of {card}")
        if keyword == "Fuse":
            printed = cards.printed_name(card)
            return SpellCast(f"fused {printed}", printed, face, 0)
        selected = face
        if keyword in FACE_DOWN_KEYWORDS:
            selected = FACE_DOWN_WARD if keyword == "Disguise" else FACE_DOWN
        return SpellCast(name + SPELL_SUFFIX[keyword], name, selected, 0)
    return SpellCast(command, name, face, costs)


# "Morph—Reveal a white card in your hand."
REVEAL_TO_TURN_UP: re.Pattern[str] = re.compile(
    r"^Morph—(Reveal an? \w+ card in your hand)\.", re.M
)


def turn_face_up_rule(cards: Cards, card: str, printed: str, morphed: bool) -> str:
    """The special action XMage offers to turn a permanent face up."""
    if not morphed:
        return f"{printed}: Turn"
    for option in cards.casting(card):
        if option["keyword"] not in FACE_DOWN_KEYWORDS:
            continue
        cost = cast(Json, option.get("turn_up", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if not parts and "mana" in cost:
            return f"{cost['mana']}: Turn"
        if (
            len(parts) == 1
            and "mana" not in cost
            and parts[0]
            == {
                "action": "Discard",
                "of": "Chosen",
                "zone": "Hand",
                "count": 1,
            }
        ):
            return "Discard a card: Turn"
        # XMage names the ability with the cost as the card prints it.
        revealed = REVEAL_TO_TURN_UP.search(cards.oracle.get(card, ""))
        if (
            revealed is not None
            and len(parts) == 1
            and "mana" not in cost
            and parts[0].get("action") == "Reveal"
        ):
            return f"{revealed[1]}: Turn"
    raise Unsupported(f"paying {card}'s morph cost")
