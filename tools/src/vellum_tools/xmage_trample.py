"""How the XMage exporter answers XMage's question of how a blocked trampler divides its
combat damage, which Vellum never asks when one creature blocks it."""

from __future__ import annotations

import re
from collections.abc import Sequence
from typing import TYPE_CHECKING, cast

from .card_facts import Cards, Json, Unsupported
from .xmage_java import ORDER

if TYPE_CHECKING:
    from .xmage_java import Faces
    from .xmage_trace import Position


def trample_amount(
    faces: Faces, attacker: str, blocker: str, combatants: list[Json] | None = None
) -> int | None:
    """The damage XMage's question gives `blocker`, the lone creature blocking `attacker`, if
    `attacker` has trample; None if it has not. XMage asks how a blocked trampler divides its
    damage even with one blocker, as amounts for its blockers with the rest trampling over.
    Vellum asks nothing there: the blocker gets lethal damage and the rest goes to what the
    trampler attacks. With two or more blockers Vellum's division is a decision of its own,
    which the exporter does not translate.

    `combatants` are the trace's creatures at the choice of blockers: an attacker another
    permanent gives trample has it there, and a blocker's lethal damage there counts its
    counters and the damage marked on it. Without them, the printed text and toughness.
    """
    facts = combatants or []
    text = re.sub(r"\([^)]*\)", "", faces.oracle.get(attacker, ""))
    lines = (line.split(",") for line in text.split("\n"))
    printed = any("trample" in (k.strip().lower() for k in line) for line in lines)
    granted = any(c.get("card") == attacker and c.get("trample") for c in facts)
    lost = any(c.get("card") == attacker and c.get("trample") is False for c in facts)
    if not granted and (lost or not printed):
        return None
    # CR 510.1a: "Each attacking creature and each blocking creature assigns combat damage
    # equal to its power." A trampler with no power has nothing to divide, so XMage asks nothing.
    if any(c.get("card") == attacker and c.get("power", 1) <= 0 for c in facts):
        return None
    lethal = {cast(int, c["lethal"]) for c in facts if c.get("card") == blocker}
    if len(lethal) > 1:
        raise Unsupported(
            f"a trampler blocked by one of several {blocker}s of different toughness"
        )
    if lethal:
        share = max(lethal.pop(), 0)
        # A trampler whose power is no more than lethal damage has one way to divide it, so
        # XMage asks nothing.
        if any(
            c.get("card") == attacker and cast(int, c.get("power", share + 1)) <= share
            for c in facts
        ):
            return None
        return share
    toughness = faces.toughness.get(blocker)
    if toughness is None:
        raise Unsupported(f"a trampler blocked by {blocker}, whose toughness varies")
    return toughness


def queued_amount(
    faces: Faces,
    attacker: str,
    blocker: str,
    position: Position,
    later: Sequence[Position],
) -> int | None:
    """The lone blocker's share, unless the trace divides the attacker's damage later."""
    for q in later:
        if q.turn != position.turn:
            continue
        forced = (cast(Json | None, f.get("damage_split")) for f in q.forced)
        choices = (q.damage_choice, q.damage_split, *forced)
        if any(choice and choice["source"] == attacker for choice in choices):
            return None
    return trample_amount(faces, attacker, blocker, position.combatants)


def reaches_damage(position: Position, later: Sequence[Position]) -> bool:
    """Whether the trace goes past the declaration of blockers at `position`. A scenario that
    stops there stops XMage there too, before it asks how any damage is divided."""
    declared = (position.turn, ORDER.index("DeclareBlockers"))
    return any((q.turn, ORDER.index(q.step)) > declared for q in later)


def division_amounts(
    split: Json, attackers: list[str], blocks: dict[str, str]
) -> list[int]:
    """XMage takes shares in the order the script declared the blockers."""
    source = split["source"]
    shares = cast(list[tuple[str, int]], split["shares"])
    by_name = dict(shares)
    ordered = [blocker for blocker, attacker in blocks.items() if attacker == source]
    if (
        attackers != [source]
        or len(ordered) < 2
        or len(ordered) != len(shares)
        or by_name.keys() != set(ordered)
    ):
        raise Unsupported(
            "a damage division without one attacker and distinct scripted blockers"
        )
    return [by_name[blocker] for blocker in ordered]


def attacker_now(cards: Cards, attacker: str, combatants: list[Json]) -> str:
    """The name, among the trace's creatures at the choice of blockers, of the creature that was
    declared as `attacker`. One that transformed after it attacked has its other face's name,
    and XMage finds no attacking creature with the old one."""
    now = {cast(str, c["card"]) for c in combatants}
    if not now or attacker in now:
        return attacker
    sides = cards.faces.get(cards.card_of(attacker), [])
    return next((cast(str, f["name"]) for f in sides if f["name"] in now), attacker)


def blocking_name(setup: Json, seat: int, card: str) -> str:
    """XMage blocks with the first of a name, even tapped (CR 509.1a): index past it."""
    tapped = [
        cast(bool, p["tapped"])
        for player in cast(list[Json], setup.get("players", []))[seat : seat + 1]
        for p in cast(list[Json], player["battlefield"])
        if p["card"] == card
    ]
    if not tapped or not tapped[0] or all(tapped):
        return card
    return f"{card}:{tapped.index(False)}"
