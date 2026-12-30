"""XMage's answers to a card that takes some of the cards it looked at into the hand: the
hand pick, queued as one target list, and the pick of the bottom."""

from __future__ import annotations

import re

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import SEARCH_PURPOSES, Cards, Json, Unsupported
from .xmage_automatic import AutomaticTake
from .xmage_costs import puts_hand_card_by_choice
from .xmage_guards import is_random
from .payment_trace import TAPPED_AS_COST
from .xmage_java import java_string, permanent_target
from .xmage_optional import exiles_chosen_graveyard_card
from .xmage_trace import Position, cast_targets

if TYPE_CHECKING:
    from .xmage import Exporter


def taking_card(cards: Cards, resolving: str) -> str | None:
    """The card whose text says the look that `resolving` takes cards for a hand from: itself,
    or for an ability it was given, the one card that grants abilities."""
    names = [resolving]
    if not cards.abilities(resolving) and len(cards.grants) == 1:
        names.append(cards.grants[0][0])
    return next((name for name in names if cards.takes(name)), None)


def hidden_pick_directly(cards: Cards, source: str | None) -> bool:
    """Whether XMage asks for one optional choice with no confirmation first."""
    if source is None:
        return False
    if cards.puts_chosen_hand_card_onto_battlefield(source) and (
        xmage_classes.uses(
            source, "controller.choose(Outcome.PutLandInPlay, target, source, game)"
        )
        or (
            xmage_classes.uses(source, "new TargetCardInHand(0, 1,")
            and xmage_classes.uses(source, "player.choose(outcome, player.getHand(),")
            and not xmage_classes.uses(source, "chooseUse(")
        )
    ):
        # The optional TargetCardInHand takes the card or a skip from the choice queue.
        return True
    return any(
        # Aura swap's class asks for the Aura card itself (CR 702.65a).
        i["kind"] == "AuraSwap"
        or i["kind"] == "Choose"
        and i.get("optional")
        and i.get("hidden")
        and i.get("objects") in ("LookedAt", "HandOrGraveyard")
        for i in cards.instructions(source)
    )


def queue_hidden_pick(
    exporter: Exporter,
    who: str,
    action: Json,
    position: Position,
    card: str | None,
    source: str | None,
) -> bool:
    """Answer one optional pick from hidden cards, if this is how XMage asks for it."""
    purpose = action.get("purpose", position.purpose)
    if purpose == "look" and hidden_pick_directly(exporter.cards, source):
        if card is None:
            exporter.emit(
                f"setOptionalChoice({who}, {exporter.at(position)}, TestPlayer.CHOICE_SKIP);"
            )
        else:
            exporter.emit(
                f"setChoice({who}, {java_string(position.object_name(card))});"
            )
        return True
    if purpose in {
        *SEARCH_PURPOSES,
        "replace",
        "scry",
    } or not exporter.cards.hidden_pick(source):
        return False
    # XMage asks whether to put a card from the hand before asking which one.
    if card is None:
        exporter.emit(f"setChoice({who}, false);")
    else:
        exporter.emit(f"setChoice({who}, true);")
        cmd = (
            "setChoice"
            if puts_hand_card_by_choice(exporter.cards, source)
            else "addTarget"
        )
        exporter.emit(f"{cmd}({who}, {java_string(position.object_name(card))});")
    return True


def hidden_picks_as_one_choice(exporter: Exporter, card: str | None) -> bool:
    """Whether resolving `card` has a player pick cards of their hand one after another
    ("put up to two creature cards from your hand onto the battlefield" is one hidden pick
    of up to two cards, or a pick, its put, and the same again), which XMage asks as one
    choice of up to that many cards with no yes or no first."""
    picks = [
        i
        for i in (exporter.cards.instructions(card) if card else [])
        if i["kind"] == "Choose" and i.get("hidden")
    ]
    return len(picks) > 1 or any(
        isinstance(i.get("count"), int) and i["count"] > 1 for i in picks
    )


def picks_hand_targets(
    exporter: Exporter,
    who: str,
    at: Position,
    card: str | None,
    source: str | None,
    action: Json | None = None,
) -> bool:
    """Answers a discard of any number of hand cards whose number the rest of the effect
    keeps ("discard any number of land cards. Put that many ..."), which XMage asks once,
    as targets from the hand with no yes or no, or a skip for none. Says whether this pick
    is one of those."""
    kinds = [
        (i["kind"], i.get("hidden"))
        for i in (exporter.cards.instructions(source) if source else [])
    ]
    purpose = action.get("purpose", at.purpose) if action is not None else at.purpose
    if not (
        ("Choose", True) in kinds
        and (
            (purpose == "discard" and any(k == "WithSavedCount" for k, _ in kinds))
            or (purpose == "choose" and any(k == "ShuffleTogether" for k, _ in kinds))
        )
    ):
        return False
    queued = exporter.discard_queued
    if card is not None:
        queue_discard(exporter, who, at.object_name(card))
    elif not (
        queued
        and queued[0] == who
        and exporter.lines
        and exporter.lines[-1] is queued[2]
    ):
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    return True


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


def discards_as_targets(card: str) -> bool:
    """Whether XMage's class for `card` has several players discard at once from the target queue:
    with its `DiscardEachPlayerEffect`, or with an effect of its own that asks each player for a
    `TargetDiscard` with `chooseTarget`, as Aclazotz, Deepest Betrayal's does."""
    return xmage_classes.uses(card, "DiscardEachPlayerEffect") or (
        xmage_classes.uses(card, "new TargetDiscard(")
        and xmage_classes.uses(card, ".chooseTarget(")
    )


def skip_absent_pick(exporter: Exporter, p: Position) -> None:
    """Declines the card XMage asks for from a look that found none to take. A "you may reveal
    a creature card from among them" that XMage writes itself (Break Out) asks even then,
    where Vellum asks nothing."""
    if not p.stack:
        return
    top = p.stack[-1]
    name = cast(str, top["name"])
    dig = exporter.cards.instruction(name, "Dig")
    take = dig.get("take") if dig is not None else None
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if (
        isinstance(take, dict)
        and take.get("up_to")
        and not (following and following[0].kind == "ChooseUpTo")
        and xmage_classes.uses(name, "new TargetCard(0, 1, Zone.LIBRARY")
        and xmage_classes.uses(name, "chooseTarget(outcome, cards, target,")
    ):
        who = exporter.player(top["controller"])
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")
    elif (
        "you may exile" in getattr(exporter, "activated_text", "").lower()
        and not (
            following and following[0].kind in ("ChooseObject", "ChooseUpTo", "YesNo")
        )
        and xmage_classes.uses(name, "MayExileCardFromHandPlottedEffect")
    ):
        who = exporter.player(top["controller"])
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")


CHOOSE_AS_TARGETS = ("Bolster", "Populate")


def choose_as_targets(cards: Cards, source: str) -> bool:
    """Whether XMage takes a `Purpose::Choose` pick resolving `source` from the target queue."""
    hand_exile = any(not i.get("optional") for i in cards.hand_exile_choices(source))
    if hand_exile and xmage_classes.uses(source, "controller.choose(Outcome.Exile,"):
        # A card-specific effect can take the pick with choose, even if the
        # opponent revealing their hand was a target.
        return False
    return (
        any(i["kind"] in CHOOSE_AS_TARGETS for i in cards.instructions(source))
        or hand_exile
        or chooses_destroyed(cards, source)
        or chooses_creature(source)
        or chooses_to_counter(cards, source)
        or chooses_to_exile(cards, source)
        or returns_as_target(source)
        or xmage_classes.returns_several_as_targets(source)
        or exiles_as_target(source)
        or chooses_for_each_player(source)
        or any(i.get("pick_limit") == "MostOfEach" for i in cards.instructions(source))
    )


def names_revealed_card(exporter: Exporter, source: str) -> bool:
    """Whether a `Purpose::Choose` pick as `source` resolves names a card revealed as a
    permanent enters, as Alhammarret, High Arbiter does: XMage asks which card with
    `chooseTarget`. The permanent may be `source`, or a card cast before that `source`, which
    chooses nothing itself, returns to the battlefield, as Cloudshift does.
    """
    cards = exporter.cards
    names = {source}
    if not any(i["kind"] == "Choose" for i in cards.instructions(source)):
        names |= {
            str(action["card"]) for action in exporter.actions if "card" in action
        }
    return any(
        re.search(
            r"choose the name of an? [^.]*card revealed this way",
            cards.oracle.get(name, ""),
        )
        for name in names
    )


def exiles_as_target(source: str) -> bool:
    """Whether resolving `source` has a player exile a card with XMage's
    `ExileFromZoneTargetEffect` ("target opponent exiles a card from their hand"), or with an
    effect of its own that does the same for each opponent, as Yarok's Fenlurker's does. Both
    ask that player with `chooseTarget` though the card is no target."""
    return bool(source) and (
        xmage_classes.uses(source, "ExileFromZoneTargetEffect")
        or xmage_classes.uses(source, "opponent.chooseTarget(Outcome.Exile, target,")
        or xmage_classes.uses(
            source, "targetPlayer.chooseTarget(Outcome.Exile, target,"
        )
    )


def chooses_put_back(source: str) -> bool:
    """Whether resolving `source` has its target opponent pick a card to put on their library
    with `choose`, from the choice queue, as Chimney Imp's own effect does."""
    return bool(source) and xmage_classes.uses(source, "targetOpponent.choose(")


def searches_a_target_library(exporter: Exporter, source: str) -> bool:
    """Whether resolving `source` searches a target player's library, which XMage asks as a
    target, as it asks a search of the player's own."""
    text = exporter.faces.oracle.get(source, "").lower()
    return bool(re.search(r"search (?:target \w+|that player)'s library for", text))


def chooses_for_each_player(source: str) -> bool:
    """Whether resolving `source` chooses up to one permanent for each player with `chooseTarget`,
    as Krenko's Buzzcrusher's effect does though nothing is targeted."""
    return (
        bool(source)
        and xmage_classes.uses(source, "getPlayersInRange(")
        and xmage_classes.uses(source, "controller.chooseTarget(")
        and xmage_classes.uses(source, "new TargetPermanent(0, 1,")
    )


def returns_as_target(source: str) -> bool:
    """Whether resolving `source` returns a permanent its controller chooses with XMage's
    `ReturnToHandChosenControlledPermanentEffect`, as a bounce land's enters trigger does: it
    asks with `chooseTarget` though nothing is targeted."""
    return bool(source) and xmage_classes.uses(
        source, "ReturnToHandChosenControlledPermanentEffect"
    )


def discards_together(exporter: Exporter, source: str) -> bool:
    """Whether resolving `source` has several players discard, XMage taking each one's cards
    from the target queue."""
    text = exporter.faces.oracle.get(source, "").lower()
    # A discard paid as a cost comes after the activation, and XMage takes it as a choice.
    paid = any(
        a["action"] in ("Activate", "Cast")
        for a in exporter.actions[exporter.index - 1 : exporter.index]
    )
    # "Each player draws a card, then discards a card" names the players once.
    return (
        not paid
        and bool(re.search(r"each (player|opponent)\b[^.]*\bdiscards", text))
        and discards_as_targets(exporter.cards.card_of(source))
    )


def queue_discard(exporter: Exporter, who: str, card: str) -> None:
    """Adds `card` to the cards `who` discards. XMage asks once for all of a player's cards
    (CR 701.9a), and its test player answers that from one command naming each, "A^B": a
    command of one card leaves the others in the hand."""
    last = exporter.discard_queued
    cards = [card]
    if last is not None and exporter.lines and exporter.lines[-1] is last[2]:
        if last[0] == who:
            cards = [*last[1], card]
            exporter.lines.pop()
    line = f"addTarget({who}, {java_string('^'.join(cards))});"
    exporter.emit(line)
    exporter.discard_queued = (who, cards, line)


def chooses_to_counter(cards: Cards, source: str) -> bool:
    """Whether resolving `source` chooses the permanent it then puts counters on, "Put a +1/+1
    counter on a creature you control", in a class of XMage's that asks for it as a target.
    """
    kinds = [i["kind"] for i in cards.instructions(source)]
    return ("Choose", "AddCounters") in zip(kinds, kinds[1:]) and xmage_classes.uses(
        source, "controller.chooseTarget("
    )


def chooses_to_exile(cards: Cards, source: str) -> bool:
    """Whether resolving `source` chooses any number of permanents it then exiles, "Exile any
    number of creatures you control", in a class of XMage's that asks for them as targets, of
    its controller or, as Bane of Bala Ged's does, of the defending player.
    """
    kinds = [i["kind"] for i in cards.instructions(source)]
    return ("ChooseCards", "Exile") in zip(kinds, kinds[1:]) and any(
        xmage_classes.uses(source, f"{player}.chooseTarget(")
        for player in ("controller", "defendingPlayer")
    )


def chooses_destroyed(cards: Cards, source: str) -> bool:
    """Whether resolving `source` picks one of the cards it destroyed, which XMage takes from
    the target queue."""
    return any(
        i["kind"] == "Choose" and i.get("objects") == "DestroyedBySpell"
        for i in cards.instructions(source)
    )


def chooses_creature(source: str) -> bool:
    """Whether resolving `source` chooses a creature with XMage's `ChooseCreatureEffect` ("choose a
    creature an opponent controls"), which takes it from the target queue."""
    return bool(source) and xmage_classes.uses(source, "ChooseCreatureEffect")


def zone_pick(
    exporter: Exporter, source: str, p: Position, player: object
) -> str | None:
    """A single source can have its opponent choose a revealed card with
    `chooseTarget` and its controller choose a card in exile with `choose`.
    The latter uses XMage's choice queue even when both abilities are on the card."""
    cards = exporter.cards
    if p.purpose == "choose" and (
        names_revealed_card(exporter, source) or xmage_classes.returns_as_target(source)
    ):
        return "addTarget"
    if (
        p.purpose == "choose"
        and any(
            i["kind"] == "Choose" and i.get("player") == "Chosen"
            for i in cards.instructions(source)
        )
        and xmage_classes.uses(source, "opponent.chooseTarget(")
    ):
        return "addTarget"
    if p.purpose == "choose" and opponent_picks_revealed(cards, source, p, player):
        return "addTarget"
    # "Target opponent chooses X cards from their hand" asked with `choose` over the hand,
    # which reads the choice queue.
    if p.purpose == "choose" and xmage_classes.uses(
        source, "opponent.choose(Outcome.Detriment, opponent.getHand()"
    ):
        return "setChoice"
    if cards.chooses_exiled_card_with_counter(source) or (
        p.purpose == "choose" and exiles_chosen_graveyard_card(exporter, source)
    ):
        return "setChoice"
    return None


def opponent_picks_revealed(
    cards: Cards, source: str, p: Position, player: object
) -> bool:
    """Whether XMage takes this opponent's pick from the revealed cards as a target."""
    return (
        bool(p.stack)
        and player != p.stack[-1].get("controller")
        and any(
            i["kind"] == "Choose"
            and i.get("player") == "EachOpponent"
            and i.get("objects") == "RevealedBy"
            for i in cards.instructions(source)
        )
        and xmage_classes.uses(source, "opponent.chooseTarget(")
    )


def queue_sacrifice_target(
    exporter: Exporter, who: str, p: Position, card: str | None, source: str | None
) -> bool:
    """Some optional sacrifices ask directly for one target instead of a choice."""
    if not source or not xmage_classes.uses(
        source, "player.chooseTarget(Outcome.Sacrifice, target, source, game)"
    ):
        return False
    target = (
        "TestPlayer.TARGET_SKIP" if card is None else java_string(p.object_name(card))
    )
    exporter.emit(f"addTarget({who}, {target});")
    return True


def choice_command(
    exporter: Exporter, source: str | None, kind: str, purpose: object = None
) -> str:
    """The queue XMage takes a choice of a card from."""
    if purpose in TAPPED_AS_COST or purpose == "enchant":
        # A cost of the ability or choosing what an entering Aura attaches to
        # (CR 303.4f), whatever `source` searches for or chooses as it resolves.
        return "setChoice"
    if purpose == "choose" and xmage_classes.uses(
        source or "", "MayExileCardFromHandPlottedEffect"
    ):
        return "addTarget"
    if purpose == "exile-cost" and xmage_classes.exiles_spell_as_cost(source or ""):
        return "addTarget"
    if purpose == "choose" and not choose_as_targets(exporter.cards, source or ""):
        return "setChoice"
    if purpose == "put-back" and chooses_put_back(source or ""):
        return "setChoice"
    targets = kind in ("ChooseObject", "ChooseUpTo") and (
        exporter.cards.choices_as_targets(source or "")
        or chooses_destroyed(exporter.cards, source or "")
        or chooses_creature(source or "")
        or chooses_to_exile(exporter.cards, source or "")
        or returns_as_target(source or "")
        or exiles_as_target(source or "")
        or searches_a_target_library(exporter, source or "")
        or (
            purpose == "choose"
            and xmage_classes.returns_several_as_targets(source or "")
        )
        or (purpose == "choose" and chooses_for_each_player(source or ""))
        or (purpose == "choose" and chooses_to_counter(exporter.cards, source or ""))
        or (purpose == "arrange" and picks_by_look_effect(exporter.cards, source or ""))
    )
    return "addTarget" if targets else "setChoice"


def picks_by_look_effect(cards: Cards, source: str) -> bool:
    """Whether `source` must take all but one of the cards it looks at, the other staying on
    top, with XMage's `LookLibraryAndPickControllerEffect`, which asks with `chooseTarget`.
    Vellum asks that pick as arranging them, and has nothing left to order."""
    return any(
        i["kind"] == "Dig"
        and i.get("rest") == "Top"
        and isinstance(take := i.get("take"), dict)
        and not take.get("up_to")
        and i.get("count") == cast(int, take.get("count", 0)) + 1
        for i in cards.instructions(source)
    ) and xmage_classes.uses(source, "LookLibraryAndPickControllerEffect")


def decline(
    exporter: Exporter, who: str, source: str | None, kind: str, purpose: object
) -> str:
    """Ends a choice of cards, or declines it, in the queue its picks would go to
    (`choice_command`), which it returns. Where XMage takes one target for the whole choice
    (`chooses_to_exile`), a pick just made has ended it already."""
    command = choice_command(exporter, source, kind, purpose)
    last = exporter.lines[-1] if exporter.lines else ""
    picked = last.startswith(f"addTarget({who}, ") and "TARGET_SKIP" not in last
    if picked and chooses_to_exile(exporter.cards, source or ""):
        return command
    skip = "TARGET_SKIP" if command == "addTarget" else "CHOICE_SKIP"
    exporter.emit(f"{command}({who}, TestPlayer.{skip});")
    return command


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


def activated_take(exporter: Exporter, card: str, how: str, index: int) -> None:
    """Queues the picks of an activated ability that takes cards for a hand from a look at the
    top of a library as `take` queues a spell's. Where a die roll decides whether it looks at
    all, a scenario may end with no pick made, as XMage's game would too."""
    ability = exporter.cards.ability(card, how, index)
    instructions = cast(list[Json], (ability or {}).get("instructions", []))
    dig = next((i for i in instructions if i["kind"] == "Dig"), None)
    if dig is None or dig.get("top") or not isinstance(dig.get("take"), int):
        return
    exporter.take_pending = card
    if any(i["kind"] == "RollDie" for i in instructions):
        exporter.rolled_takes.add(card)


def settle_unfinished(exporter: Exporter, trace: list[Position]) -> None:
    """Settles what XMage would still ask of a scenario that ends inside a decision, since its
    strict mode fails a question nothing answers. It refuses one that ends with a look at the
    top of a library unfinished (a die roll can skip the look altogether). A search, as a
    fetch land's where only its cost is checked, finds nothing, as CR 701.23b allows."""
    if exporter.take_pending not in (None, *exporter.rolled_takes):
        raise Unsupported(f"{exporter.take_pending} putting cards into a hand unasked")
    last = trace[-1] if trace else None
    if last is not None and last.kind == "ChooseObject" and last.purpose == "arrange":
        raise Unsupported("a look at the top of a library left unordered at the end")
    if last is not None and last.paying_objects and last.purpose == "discard":
        raise Unsupported("an activation whose cost is not fully paid at the end")
    # A random scenario stops wherever its seed does, even partway through a resolution or
    # with triggers to put on the stack, where XMage can't stop.
    if (
        last is not None
        and is_random(exporter)
        and (
            last.kind in ("Target", "TriggerOrder")
            or last.purpose in ("surveil", "discard")
        )
        and last.kind != "Priority"
    ):
        raise Unsupported(f"an unanswered {last.purpose} at the end of the scenario")
    if last is not None and last.kind == "ChooseUpTo" and last.purpose == "search":
        who = exporter.player(last.decider)
        exporter.emit(f"addTarget({who}, TestPlayer.TARGET_SKIP);")


def keep_up_to(exporter: Exporter, who: str, card: str | None, p: Position) -> None:
    """XMage asks once for up to N permanents to keep, and takes one command naming
    each, "A^B". The picks of one choice are merged into it, and a Done ends it with a
    skip. The test player answers `Player.choose` from its choices instead of its targets.
    """
    source = cast(str, p.stack[-1]["name"]) if p.stack else ""
    chooses = xmage_classes.uses(source, "player.choose(outcome, target, source, game)")
    command, skip = (
        ("setChoice", "CHOICE_SKIP") if chooses else ("addTarget", "TARGET_SKIP")
    )
    if card is None:
        exporter.emit(f"{command}({who}, TestPlayer.{skip});")
        return
    last = exporter.keep_queued
    cards = [p.object_name(card)]
    if last is not None and exporter.lines and exporter.lines[-1] == last[2]:
        if last[0] == who:
            cards = [*last[1], *cards]
            exporter.lines.pop()
    line = f"{command}({who}, {java_string('^'.join(cards))});"
    exporter.emit(line)
    exporter.keep_queued = (who, cards, line)


def keep_by_power(exporter: Exporter, who: str, card: str | None, p: Position) -> None:
    """XMage asks for an explicit stop if there are creatures left but none fit.
    Vellum ends the choice automatically there. Offer the stop only after the
    last pick, since a choice can include several creatures of the same name.
    """
    if card is None:
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
        return
    exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if not following or (following[0].purpose, following[0].decider) != (
        p.purpose,
        p.decider,
    ):
        exporter.emit(
            f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
        )


def take_targets(exporter: Exporter, seat: object) -> list[str]:
    """The cards the cast at hand targets (`cast_targets`); they are taken, not queued
    again."""
    names = []
    for target in cast_targets(exporter.actions, exporter.trace, exporter.index):
        answer = target.answer
        pick = cast(Json, answer["pick"])
        if answer["player"] != seat or (
            answer["kind"] == "Target" and "card" not in pick
        ):
            raise Unsupported("a target in the cast command that is not a card")
        if answer["kind"] == "Target":
            ref = target.target_ref
            names.append(
                cast(str, pick["card"])
                if ref is None
                else permanent_target(ref, exporter.player)
            )
        exporter.taken.add(id(answer))
    if not names:
        raise Unsupported("a cast command without its targets")
    return names


def take_leading_permanent(exporter: Exporter, seat: object) -> str | None:
    """The first target of a cast that targets a permanent and then a player, taken for
    the cast command. XMage's test player gives a queued player to whichever target it is
    asked for first, so both queued would swap them."""
    found = cast_targets(exporter.actions, exporter.trace, exporter.index)
    if len(found) != 2:
        return None
    first, second = (target.answer for target in found)
    pick = cast(Json, first["pick"])
    if first["player"] != seat or "card" not in pick:
        return None
    if cast(Json, second["pick"])["pick"] != "Player":
        return None
    exporter.taken.add(id(first))
    if (ref := found[0].target_ref) is not None:
        return permanent_target(ref, exporter.player)
    return cast(str, pick["card"])
