"""XMage's vocabulary for Rooms, of the battlefield and of dungeons: the setup commands of a
Room that starts on the battlefield, and the answers to the questions about rooms and doors.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json, UNLOCKED_DOORS, Unsupported, setup_face

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

LAND_TYPE = "Plains|Island|Swamp|Mountain|Forest"
# How a class has "you and target opponent each secretly choose 1, 2, or 3" ask each of them. The
# answer is the number itself.
SECRET_NUMBER = 'getAmount(1, 3, "Choose a number", source, game)'
# "Roll two d12 and choose one result": a yes or no between the two results.
ONE_OF_TWO_RESULTS = '"" + firstResult, "" + secondResult, source, game'


def land_types(exporter: Exporter, source: str | None) -> tuple[str, ...]:
    """The two land types `source` chooses between, as Tundra Kavu does, or none."""
    if source is None:
        return ()
    text = exporter.cards.oracle.get(source, "")
    found = re.search(rf"becomes an? ({LAND_TYPE}) or an? ({LAND_TYPE})", text)
    return found.groups() if found else ()


def answered(
    exporter: Exporter,
    who: str,
    pick: Json,
    position: Position,
    purpose: object,
    source: str | None = None,
) -> bool:
    """Queue the answer to a prompt for `purpose`, if it is one of these."""
    from .xmage_choices import choose_player  # These import this module.
    from .xmage_java import dungeon_choice, java_string

    what = pick["pick"]
    if purpose in ("dungeon", "room") and what == "Named":
        exporter.emit(
            dungeon_choice(who, cast(str, pick["name"]), room=purpose == "room")
        )
        return True
    if purpose == "door" and what == "Door":
        card = cast(str, pick["card"])
        change, side = door_change(exporter, card, cast(str, pick["door"]), position)
        exporter.emit(
            f'setDoorChoice({who}, "{change}", "{side}", {java_string(card)});'
        )
        return True
    if (
        purpose in ("one-of", "vote")
        and position.offer
        and position.offer.get("optional")
    ):
        # XMage asks whether to act, or to use an additional vote, before asking which
        # instruction to follow or what to vote for.
        if what == "Done":
            exporter.emit(f"setChoice({who}, false);")
            return True
        exporter.emit(f"setChoice({who}, true);")
    if (
        purpose in ("choose", "choose-player")
        and what in ("Card", "Player")
        and source
        and xmage_classes.uses(source, "FaceVillainousChoice")
        and xmage_classes.uses(source, "withNotTarget(true)")
    ):
        # The creature an option acts on, or the opponent who faces the choice: these classes
        # call `chooseTarget` with a `Target` that they mark as no target.
        named = (
            exporter.player(cast(int, pick["player"]))
            if what == "Player"
            else java_string(position.object_name(cast(str, pick["card"])))
        )
        exporter.emit(f"addTarget({who}, {named});")
        return True
    if (
        purpose in ("choose", "choose-player")
        and position.kind == "ChooseUpTo"
        and source
        and xmage_classes.votes_for_one(source)
    ):
        # An additional vote for a player or an object: XMage asks whether to use it, and then
        # asks for the vote itself. The caller queues the name of an object.
        exporter.emit(f"setChoice({who}, {'false' if what == 'Done' else 'true'});")
        if what == "Player":
            choose_player(exporter, who, pick["player"])
        return what != "Card"
    if purpose == "one-of" and what == "Number":
        n = cast(int, pick["n"])
        offer = position.offer
        if source and xmage_classes.uses(source, SECRET_NUMBER):
            exporter.emit(f'setChoice({who}, "X={n}");')
            return True
        if source and xmage_classes.uses(source, ONE_OF_TWO_RESULTS):
            # Yes is the first die XMage kept, once it has ignored the lowest of the others.
            # The dice are in the trace of the first action after the spell began to resolve,
            # which is an earlier one where the scenario asserts something first.
            rolls = next(
                p.rolls for p in exporter.trace[exporter.index :: -1] if p.rolls
            )
            kept = [cast(int, roll["result"]) for roll in rolls]
            while len(kept) > 2:
                kept.remove(min(kept))
            exporter.emit(f"setChoice({who}, {'true' if n == kept[0] else 'false'});")
            return True
        if offer is None or offer["count"] != 2 or n > 1:
            raise Unsupported("a choice among more than two effects")
        if source and xmage_classes.uses(
            source, "PlayerCanOnlyAttackInDirectionRestrictionEffect.choiceEffect("
        ):
            # "Choose left or right" is a named choice (`ModeChoice`), left the first.
            exporter.emit(f'setChoice({who}, "{"left" if n == 0 else "right"}");')
            return True
        if source and any(
            xmage_classes.uses(source, labels)
            for labels in (
                '"Frog", "Octopus", source, game',
                '"4/1", "1/4", source, game',
                "FaceVillainousChoice",
                "otherwise on bottom)?",
                "Otherwise, untaps all tapped",
                '"Silence", "Snitch", source, game',
                "ChooseFriendsAndFoes",
                '"Tap", "Untap", source, game',
                "Set power? (otherwise toughness is set)",
            )
        ):
            # These implementations use yes for the first of two effects.
            exporter.emit(f"setChoice({who}, {'true' if n == 0 else 'false'});")
        elif types := land_types(exporter, source):
            # XMage asks which land type by name.
            exporter.emit(f'setChoice({who}, "{types[n]}");')
        else:
            exporter.emit(f"setBranchChoice({who}, {n});")
        return True
    if purpose == "vote" and what == "Number":
        # A vote between two words is a yes or no (`TwoChoiceVote`), yes for the first.
        if position.offer is None or position.offer["count"] != 2:
            raise Unsupported("a vote among more than two options")
        exporter.emit(f"setChoice({who}, {'true' if pick['n'] == 0 else 'false'});")
        return True
    return False


def door_change(
    exporter: Exporter, card: str, door: str, position: Position
) -> tuple[str, str]:
    """Whether the pick of `door` of the Room `card` locks or unlocks it, and on which side."""
    offered = (
        [] if position.offer is None else cast(list[Json], position.offer["doors"])
    )
    change = next(
        (
            "lock" if option["lock"] else "unlock"
            for option in offered
            if option["card"] == card and option["door"] == door
        ),
        None,
    )
    if change is None:
        raise Unsupported(
            f"a door {door} of {card} that Vellum's question does not offer"
        )
    left = cast(str, exporter.cards.faces[card][0]["name"])
    return change, "left" if door == left else "right"


def room_card(
    who: str, card: str, permanent: Json, step: str, alias: str | None = None
) -> list[str]:
    """The commands for the Room `card` of the player `who`, under `alias` where the scenario
    refers to it as a source, in a scenario that starts in `step`. XMage puts one onto the battlefield with both doors locked,
    and the test player unlocks those the scenario starts with, without events.
    """
    if permanent["tapped"] or permanent["counters"] is not None:
        raise Unsupported(f"{permanent['card']} starting tapped or with counters")
    left, right = UNLOCKED_DOORS[setup_face(permanent)]
    from .xmage_java import java_string  # It reads this module's names.

    name = java_string(card)
    placed = java_string(f"{card}@{alias}") if alias else name
    lines = [f"addCard(Zone.BATTLEFIELD, {who}, {placed}, 1, false);"]
    if left or right:
        doors = f"{str(left).lower()}, {str(right).lower()}"
        lines.append(
            f"doorsAtStart(playerA, {who}, PhaseStep.{step}, {name}, {doors});"
        )
    return lines


def chosen_name(setup: Json, seat: int, card: str) -> str:
    """The name XMage gives `card` on the battlefield when a player chooses it. A Room has the
    names of its unlocked doors alone (CR 709.5)."""
    permanents = cast(list[Json], setup["players"])[seat]["battlefield"]
    for permanent in cast(list[Json], permanents):
        if permanent["card"] == card and " // " in card:
            left, right = UNLOCKED_DOORS[setup_face(permanent)]
            if left != right:
                return card.split(" // ")[0 if left else 1]
    return card
