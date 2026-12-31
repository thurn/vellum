"""Which of XMage's queues a choice as an effect resolves is answered through: whether the card's
class asks for a target, or for a choice."""

from __future__ import annotations

import re

from typing import TYPE_CHECKING

from . import xmage_classes
from .card_facts import Cards

if TYPE_CHECKING:
    from .xmage import Exporter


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
        or xmage_classes.voter_chooses_as_target(source)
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
        # Arcane Artisan's target player.
        or xmage_classes.uses(
            source, "player.chooseTarget(Outcome.Exile, player.getHand(),"
        )
    )


def chooses_put_back(source: str) -> bool:
    """Whether resolving `source` has its target opponent pick a card to put on their library
    with `choose`, from the choice queue, as Chimney Imp's own effect does, or has the player
    who shuffled pick one so, as Widespread Panic's does."""
    return bool(source) and (
        xmage_classes.uses(source, "targetOpponent.choose(")
        or xmage_classes.uses(source, "shuffler.choose(")
    )


def searches_a_target_library(exporter: Exporter, source: str) -> bool:
    """Whether resolving `source` searches a target player's library, which XMage asks as a
    target, as it asks a search of the player's own."""
    text = exporter.faces.oracle.get(source, "").lower()
    return bool(re.search(r"search (?:target \w+|that player)'s library for", text))


def chooses_for_each_player(source: str) -> bool:
    """Whether resolving `source` chooses up to one permanent for each player with `chooseTarget`,
    as Krenko's Buzzcrusher's effect does though nothing is targeted. Eye of Doom's has each
    player choose in turn with `chooseTarget`."""
    if not source:
        return False
    if xmage_classes.uses(source, "player.chooseTarget(") and xmage_classes.uses(
        source, "game.getPlayerList()"
    ):
        return xmage_classes.uses(source, "target.withNotTarget(true)")
    return (
        xmage_classes.uses(source, "getPlayersInRange(")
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
