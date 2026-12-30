"""The answers to XMage's questions about cards looked at and taken from among them."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Cards, Json, Unsupported
from .xmage_automatic import AutomaticTake
from .xmage_java import java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def looks_else(cards: Cards, card: str) -> bool:
    """Whether resolving `card` looks at cards and picks one only if it took none of a
    first, optional pick (`Taken::ChooseElse`)."""
    return any(
        i["kind"] == "Dig"
        and isinstance(i.get("take"), dict)
        and "else" in cast(Json, i["take"])
        for i in cards.instructions(card)
    )


def conditionally_takes(exporter: Exporter, source: str) -> bool:
    """Whether a dig takes a number decided during resolution, then bottoms the rest."""
    dig = exporter.cards.instruction(source, "Dig")
    return (
        dig is not None
        and not dig.get("top")
        and dig.get("rest") == "Any"
        and isinstance(dig.get("take"), dict)
    )


# How such a class writes its target and its one question.
PUT_ONE_WITH_CHOOSE = (
    (
        "new TargetCard(Zone.LIBRARY, filter)",
        "choose(Outcome.PutCreatureInPlay, cards, target,",
    ),
    (
        "new TargetCard(0, 1, Zone.LIBRARY, filter)",
        "choose(Outcome.PutCardInPlay, cards, target1,",
    ),
    (
        "new TargetCardInLibrary(0, 1, filter)",
        "player.choose(outcome, cards, targetCard,",
    ),
)


def puts_one_looked_at(
    exporter: Exporter, who: str, source: str, pick: tuple[str, str], card: str | None
) -> bool:
    """Answers "you may put a creature card from among them onto the battlefield" for a class
    that asks once which card with `Player.choose` (Vivien's Invocation, Genesis Hydra), where
    Vellum asks whether to and then which. `pick` is the decision's kind and answer."""
    dig = exporter.cards.instruction(source, "Dig")
    take = dig.get("take") if dig is not None else None
    if not (
        isinstance(take, dict)
        and take.get("up_to")
        and take.get("count") == 1
        and any(
            xmage_classes.uses(source, target) and xmage_classes.uses(source, choose)
            for target, choose in PUT_ONE_WITH_CHOOSE
        )
    ):
        return False
    kind, what = pick
    if kind == "YesNo":
        if what == "No":
            exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
    elif card is not None:
        exporter.emit(f"setChoice({who}, {java_string(card)});")
    return True


def bottoms_second_pick(cards: Cards, source: str) -> bool:
    """Whether `source` looks at cards and picks one to put on the bottom of the library after
    another (`PutTo::LibraryBottom`), as Expressive Iteration does."""
    dig = cards.instruction(source, "Dig")
    take = dig.get("take") if dig is not None else None
    then = take.get("then") if isinstance(take, dict) else None
    return isinstance(then, dict) and then.get("to") == "LibraryBottom"


def pick_down_to_the_last(exporter: Exporter, who: str, source: str, card: str) -> None:
    """Queues a pick of a look that puts each card somewhere else (`bottoms_second_pick`), and after
    the player's last pick the one card left, which XMage asks for too and Vellum does not. The
    trace does not say which card that is, so it is read of the library the scenario starts with,
    and a scenario that did more than cast `source` before is refused."""
    exporter.emit(f"setChoice({who}, {java_string(card)});")
    i = exporter.index
    if i + 1 < len(exporter.trace) and exporter.trace[i + 1].purpose == "arrange":
        return
    first = i
    while first > 0 and exporter.trace[first - 1].purpose == "arrange":
        first -= 1
    if any(a["action"] not in ("Cast", "Resolve") for a in exporter.actions[:first]):
        raise Unsupported("the last card of a look at a library that may have changed")
    dig = cast(Json, exporter.cards.instruction(source, "Dig"))
    seat = cast(int, exporter.actions[i]["player"])
    players = cast(list[Json], exporter.setup["players"])
    library = cast(list[str], players[seat]["library"])
    left = library[: cast(int, dig["count"])]
    for answer in exporter.actions[first : i + 1]:
        left.remove(cast(str, cast(Json, answer["pick"])["card"]))
    for name in left:
        exporter.emit(f"setChoice({who}, {java_string(name)});")


def automatic_take(exporter: Exporter, take: AutomaticTake) -> None:
    """Queues the hand pick XMage asks for even when every card looked at goes to hand. It asks
    for none after the scripted pick of a card to exile (`exiles_one_looked_at`), and none of a
    class that moves the matching cards itself (`xmage_classes.moves_matches_unasked`).
    """
    source = take.source
    if xmage_classes.moves_matches_unasked(source):
        return
    i = exporter.index
    if (
        i > 0
        and exporter.trace[i - 1].purpose == "arrange"
        and exiles_one_looked_at(exporter.cards, source)
    ):
        return
    if exporter.cards.takes(source) is None and not conditionally_takes(
        exporter, source
    ):
        return
    if exporter.take_pending == source:
        exporter.take_pending = None
    queue_take(exporter, exporter.player(take.player), take.cards)


def queue_take(
    exporter: Exporter, who: str, cards: list[str], command: str = "addTarget"
) -> None:
    exporter.emit(f"{command}({who}, {java_string('^'.join(cards))});")


def flush_look_take(exporter: Exporter, stopped: bool = False) -> None:
    """Flushes a `Taken::Choose` look (`dig_choose`) queued across `ChooseUpTo` answers. Where the
    player `stopped` with cards left to pick, a pick from the choice queue is told so.
    """
    if exporter.look_take is None:
        return
    who, cards, command = exporter.look_take
    exporter.look_take = None
    last_source = exporter.last_answer[0]
    if command == "addTarget" and last_source is not None:
        if xmage_classes.reveal_pick_optional(
            last_source
        ) or xmage_classes.look_pick_optional(last_source):
            if cards:
                exporter.emit(f"setChoice({who}, true);")
            else:
                exporter.emit(f"setChoice({who}, false);")
                return
    if cards:
        queue_take(exporter, who, cards, command)
    if not cards or (stopped and command == "setChoice"):
        skip = "CHOICE_SKIP" if command == "setChoice" else "TARGET_SKIP"
        exporter.emit(f"{command}({who}, TestPlayer.{skip});")


def exiles_one_looked_at(cards: Cards, source: str) -> bool:
    """Whether `source` looks at cards and picks one of them to exile, where Vellum's second pick
    (`Taken::ChooseThen`) takes the other. XMage's `LookLibraryAndPickControllerEffect` asks for
    the first alone, as a target, and puts the others where the second would."""
    return cards.looks_twice(source) and xmage_classes.uses(
        source, "LookLibraryAndPickControllerEffect"
    )


def look_take(
    exporter: Exporter, who: str, p: Position, card: str | None, source: str | None
) -> None:
    """Queues or flushes one `ChooseUpTo` answer of a `Taken::Choose` look (`dig_choose`), or of
    the second pick of a `Taken::ChooseThen` look. XMage takes that pick, one from the cards an
    earlier instruction looked at (`Taken::ChooseLooked`), one of a look whose rest is shuffled, one among cards revealed first (Genesis Wave) and those for a face-down
    pile or the first of two revealed ones (Curator of Destinies, Intrude on the Mind) from the
    choice queue (`Player.choose`). A pick by another player, who may take one of the cards the
    first exiled (`Taken::ExileThenShare`), starts a list of its own."""
    if exporter.look_take is not None and exporter.look_take[0] != who:
        flush_look_take(exporter)
    if exporter.look_take is None:
        dig = exporter.cards.instruction(source or "", "Dig")
        shuffled = dig is not None and dig.get("rest") == "Shuffled"
        taken = None if dig is None else dig.get("take")
        shown = taken in (
            "FaceDownPile",
            "ExiledFaceDownPile",
            "RevealedPiles",
            "OneFromRevealedPileRestBottom",
            "SeparatedBy",
            "OpponentSeparatesPiles",
        ) or (
            isinstance(taken, dict)
            and bool(taken.get("revealed") or taken.get("looked"))
        )
        picks_target = source is not None and xmage_classes.uses(
            source, "RevealLibraryPickControllerEffect"
        )
        chooses_directly = (
            dig is None
            and source is not None
            and xmage_classes.uses(source, "player.choose(")
        )
        chosen = not picks_target and (
            shuffled
            or shown
            or chooses_directly
            or exporter.cards.looks_twice(source or "")
        )
        exporter.look_take = (who, [], "setChoice" if chosen else "addTarget")
    if card is not None:
        exporter.look_take[1].append(p.object_name(card))
    else:
        flush_look_take(exporter, stopped=True)


def take(
    exporter: Exporter, who: str, source: str, card: str, remaining: int | None = None
) -> None:
    """One pick of a `Cards.takes` card: for the hand, queued as one target list once all are
    chosen, then for the bottom, from the choice queue."""
    if exporter.take_pending == source or (
        remaining is not None and exporter.taking is None
    ):
        exporter.take_pending = None
        exporter.taking = []
    dig = exporter.cards.instruction(source, "Dig")
    if exporter.taking is None and dig is not None and dig.get("rest") == "Graveyard":
        # A triggered ability's look, whose rest goes to the graveyard with no order to pick.
        exporter.taking = []
    taking = exporter.taking
    if taking is None:
        exporter.emit(f"setChoice({who}, {java_string(card)});")
        return
    taking.append(card)
    complete = (
        remaining == 1
        if remaining is not None
        else len(taking) == exporter.cards.takes(source)
    )
    if complete:
        queue_take(exporter, who, taking)
        exporter.taking = None
        if exporter.copy_takes.get(source):
            # The copy resolves first and the original waits for its own pick.
            exporter.copy_takes[source] -= 1
            exporter.take_pending = source
