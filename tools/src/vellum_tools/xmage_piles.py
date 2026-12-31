"""XMage answers for a search of library and/or graveyard, a revealed pile taken from in
turns, a choice between two piles, and one target for each opponent."""

from __future__ import annotations

from itertools import takewhile
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Cards, Json, Unsupported
from .xmage_java import java_string
from .xmage_keep import queue_joined

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

# `Purpose::SEARCH_HAND_GRAVEYARD` and `Purpose::SEARCH_ALL`, of a search of three zones.
SEARCH_HAND_GRAVEYARD, SEARCH_ALL = 3, 4


# "You may search your library and/or graveyard" of an XMage class that only writes the "may": its
# effect asks of each zone in turn, and nothing before that.
SEARCHES_WITHOUT_MAY = "SearchLibraryGraveyardPutInHandEffect(filter, false, true)"

# "Search your library and graveyard" of an XMage class: the effect searches the library, and
# only when nothing is found there asks whether to search the graveyard.
SEARCHES_BOTH = "SearchLibraryGraveyardPutInHandEffect(filter, true)"

# A search of "your graveyard and/or library" of an XMage class that asks only whether to search
# the graveyard, and searches the library where it took nothing from there.
SEARCHES_GRAVEYARD_FIRST = 'chooseUse(Outcome.Neutral, "Search your graveyard for '


def _search_each_library(
    exporter: Exporter, who: str, p: Position, card: str | None
) -> bool:
    """Queue the preview answer and the per-player searches that use TargetCardInLibrary."""
    source = cast(str, p.stack[-1]["name"]) if p.stack else ""
    if not (
        xmage_classes.uses(source, "Look at all players' libraries before card select?")
        and xmage_classes.uses(source, "searchLibrary(target, source, game, playerId)")
    ):
        return False
    if exporter.index == 0 or exporter.trace[exporter.index - 1].purpose != "search":
        searches = takewhile(
            lambda position: position.purpose == "search",
            exporter.trace[exporter.index :],
        )
        if sum(1 for _ in searches) != len(exporter.names):
            raise Unsupported("matching skipped searches to individual libraries")
        exporter.emit(f"setChoice({who}, false);")
    name = "TestPlayer.TARGET_SKIP" if card is None else java_string(card)
    exporter.emit(f"addTarget({who}, {name});")
    return True


def one_card_from_pile(cards: Cards, source: str | None) -> bool:
    """Whether XMage asks for a single card from the chosen pile."""
    return (
        source is not None
        and any(
            effect["kind"] == "Dig"
            and effect.get("take") == "OneFromRevealedPileRestBottom"
            for effect in cards.instructions(source)
        )
        and xmage_classes.uses(source, "cards to put in the first pile")
    )


def first_pile(exporter: Exporter) -> list[Json]:
    """The scripted picks that put cards in the first revealed pile."""
    cards: list[Json] = []
    for index in range(exporter.index - 1, -1, -1):
        action = exporter.actions[index]
        if action["action"] == "Assert":
            continue
        if (
            action["action"] != "Answer"
            or exporter.trace[index].purpose != "separate-revealed"
        ):
            break
        if "card" in cast(Json, action["pick"]):
            cards.append(action)
    return cards


def _searches_one_pile(exporter: Exporter, resolving: str) -> bool:
    """Whether `resolving` exiles one of two face-down piles and searches the other."""
    dig = exporter.cards.instruction(resolving, "Dig")
    taken = None if dig is None else dig.get("take")
    return isinstance(taken, dict) and "search_one_of_two_piles" in taken


def answered(
    exporter: Exporter,
    who: str,
    action: Json,
    p: Position,
    purpose: object,
) -> bool:
    """Queues the answer to a choice of where to search, or the pick that follows it, and
    names the opponent before their first pick of a pile. Returns whether nothing else is
    left to queue."""
    pick = cast(Json, action["pick"])
    card = cast("str | None", pick.get("card"))
    if (
        purpose == "search"
        and pick["pick"] in ("Card", "Done")
        and _search_each_library(exporter, who, p, card)
    ):
        return True
    if (
        purpose == "may-search"
        and p.stack
        and xmage_classes.search_put_in_play_skips_may(cast(str, p.stack[-1]["name"]))
    ):
        return True
    if (
        purpose == "may-search"
        and p.stack
        and xmage_classes.uses(cast(str, p.stack[-1]["name"]), SEARCHES_WITHOUT_MAY)
    ):
        if pick["pick"] == "No":
            exporter.emit(f"setChoice({who}, false);")
            exporter.emit(f"setChoice({who}, false);")
        return True
    if (
        purpose == "search"
        and card is not None
        and p.stack
        and p.decider is not None
        and only_in_graveyard(exporter, p.decider, card)
        and xmage_classes.uses(cast(str, p.stack[-1]["name"]), SEARCHES_BOTH)
    ):
        exporter.emit(f"setChoice({who}, true);")
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return True
    if purpose == "search-zone" and pick["pick"] == "Number":
        # XMage's `SearchLibraryGraveyardPutInHandEffect` asks whether to search the library,
        # and then, if nothing was found there, whether to search the graveyard.
        zone = cast(int, pick["n"])
        if zone == SEARCH_ALL:
            # `AgencyOutfitterEffect` takes a card found in the library from the target queue and
            # one of the hand or the graveyard from the choice queue.
            raise Unsupported("the zone each card of a search of three zones was in")
        if zone == SEARCH_HAND_GRAVEYARD:
            # It asks only whether to search the library, and then takes choices.
            exporter.emit(f"setChoice({who}, false);")
            return True
        exporter.searching_zones = zone
        if p.stack and xmage_classes.uses(
            cast(str, p.stack[-1]["name"]), SEARCHES_GRAVEYARD_FIRST
        ):
            exporter.emit(f"setChoice({who}, {'false' if zone == 0 else 'true'});")
            return True
        if zone == 1:
            exporter.emit(f"setChoice({who}, false);")
        exporter.emit(f"setChoice({who}, true);")
        return True
    if purpose == "choose-revealed-pile":
        resolving = cast(str, p.stack[-1]["name"]) if p.stack else None
        # `IntrudeOnTheMindEffect` asks with `choosePile`, which XMage's test player leaves to its
        # computer player, who always takes the first pile.
        if pick["n"] != 0:
            raise Unsupported("choosing the second of two revealed piles")
        if (
            one_card_from_pile(exporter.cards, resolving)
            and len(pile := first_pile(exporter)) == 1
        ):
            only = pile[0]
            chooser = exporter.player(only["player"])
            name = java_string(cast(str, cast(Json, only["pick"])["card"]))
            exporter.emit(f"setChoice({chooser}, {name});")
        return True
    if (
        purpose == "separate"
        and who == "playerB"
        and p.stack
        and not exporter.pile_opponent_named
    ):
        # `SauronsRansomEffect` has its controller choose the opponent who separates the
        # cards, before that player's first pick.
        resolving = cast(str, p.stack[-1]["name"])
        if "they look at the top" in exporter.faces.oracle.get(resolving, "").lower():
            exporter.pile_opponent_named = True
            exporter.emit('setChoice(playerA, "PlayerB");')
    if p.stack and _searches_one_pile(exporter, cast(str, p.stack[-1]["name"])):
        # `PhyrexianPortalEffect` asks which pile to search, where Vellum asks which to exile,
        # and takes the card searched for from the choice queue.
        if purpose == "choose-pile":
            search_first = pick["n"] == 1
            exporter.emit(f"setChoice({who}, {'true' if search_first else 'false'});")
            return True
        if purpose == "search" and card is not None:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
            return True
    if purpose == "choose-pile":
        # `CuratorOfDestiniesEffect` asks the opponent a yes or no, whose yes is the face-down pile.
        face_down = pick["n"] == 0
        exporter.emit(f"setChoice({who}, {'true' if face_down else 'false'});")
        return True
    if purpose == "choose" and pick["pick"] == "Player" and p.stack:
        # `CuratorOfDestiniesEffect` targets the opponent who chooses a pile once the cards are
        # separated.
        resolving = cast(str, p.stack[-1]["name"])
        text = exporter.faces.oracle.get(resolving, "").lower()
        if "an opponent chooses one of those piles" in text:
            exporter.emit(f"addTarget({who}, {exporter.player(pick['player'])});")
            return True
    if purpose == "search" and exporter.searching_zones is not None:
        # XMage takes a card searched for in a library from the target queue, and one
        # chosen in the graveyard from the choice queue.
        zone, exporter.searching_zones = exporter.searching_zones, None
        if zone != 1 and card is not None:
            exporter.emit(f"addTarget({who}, {java_string(p.object_name(card))});")
            return True
        if zone == 1 and card is not None:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
            return True
        if zone == 0:
            exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
            exporter.emit(f"setChoice({who}, false);")
            return True
    if (
        purpose == "dig-alternate"
        and who == "playerB"
        and not exporter.pile_opponent_named
    ):
        # `MemoriesReturningEffect` has its controller choose the opponent, after the first
        # card is taken. The pick itself goes to the choice queue, as any other card does.
        exporter.pile_opponent_named = True
        exporter.emit('setChoice(playerA, "PlayerB");')
    return False


def only_in_graveyard(exporter: Exporter, seat: int, card: str) -> bool:
    """Whether the scenario starts with `card` in `seat`'s graveyard and not in their library."""
    player = cast("list[Json]", exporter.setup["players"])[seat]
    return card in cast("list[object]", player.get("graveyard", [])) and (
        card not in cast("list[object]", player.get("library", []))
    )


def one_per_opponent(
    exporter: Exporter, who: str, source: str | None, n: int, action: Json
) -> bool:
    """Whether a target count is that of "for each opponent" or "for each player" targets.
    XMage's targets, one for each of them, stop by themselves once each has one, and ask
    nothing where none of them has a candidate. Only a choice of none is told to it."""
    text = exporter.faces.oracle.get(source or "", "").lower()
    if (
        "for each opponent," not in text
        and "for each player," not in text
        and "for each other player," not in text
    ):
        return False
    if n == 0 and "purpose" not in action:
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    return True


def skip_empty_own_graveyard_target(
    exporter: Exporter, who: str, source: str | None, action: Json, card: str
) -> None:
    """For a "for each player" graveyard target (`ForEachPlayerTargetsAdjuster`), XMage asks
    the caster's own 0..1 graveyard target first even when it has no legal creature card. Under
    strict choose mode, an opponent's card queued without a leading `TARGET_SKIP` fails as
    unused, so emit `TARGET_SKIP` when the chosen card is not in the caster's graveyard.
    """
    text = exporter.faces.oracle.get(source or "", "").lower()
    if "for each player," not in text or "graveyard" not in text:
        return
    players = cast("list[Json]", exporter.setup.get("players", []))
    caster = cast(int, action["player"])
    if caster >= len(players):
        return
    own_graveyard = cast("list[object]", players[caster].get("graveyard", []))
    already_targeted = bool(
        exporter.lines and exporter.lines[-1].startswith(f"addTarget({who},")
    )
    if not already_targeted and card not in own_graveyard:
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")


def blocker_pile(exporter: Exporter, who: str, card: str | None, p: Position) -> None:
    """The picks of a pile of blockers that chance assigns to an attacker. XMage asks yes or
    no whether to make a pile, then its creatures as one target. A no leaves this pile and the
    rest empty, which Vellum says by ending a pile with nothing in it."""
    last = exporter.keep_queued
    started = (
        last is not None and bool(exporter.lines) and exporter.lines[-1] == last[2]
    )
    if not started:
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
    if card is None:
        # XMage takes the whole pile at once, so nothing ends it. The next pick starts another.
        exporter.keep_queued = None
    else:
        queue_joined(exporter, who, "addTarget", "TARGET_SKIP", card, p)


def moved_blocker(exporter: Exporter, who: str, card: str | None, p: Position) -> None:
    """The attacker that a creature removed from combat blocks next, if any. XMage asks yes or
    no, then which one as a target, where Vellum asks once and a Done declines."""
    exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
    if card is not None:
        exporter.emit(f"addTarget({who}, {java_string(p.object_name(card))});")
