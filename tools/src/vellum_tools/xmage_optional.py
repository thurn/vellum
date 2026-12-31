"""Answers XMage asks only optionally: a question it skips where there is only one thing to
do, or a yes or no before a pick."""

from __future__ import annotations

import json
import re
from itertools import pairwise
from typing import TYPE_CHECKING, cast

from . import oracle_names, xmage_classes
from .card_facts import Cards, Json, Unsupported
from .xmage_card_bugs import CARD_BUGS
from .xmage_java import java_string, setup_cards
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def may_discard(cards: Cards, card: str | None) -> bool:
    """Whether `card` offers a discard: XMage asks nothing of a player with no card to
    discard, where Vellum still asks yes or no."""
    if card is None:
        return False
    return any(
        i["kind"] == "Discard" and i.get("may") for i in cards.instructions(card)
    )


def optional_object_cost(card: str) -> bool:
    """Whether XMage can skip a discard or blight offer when there is no object to choose."""
    return xmage_classes.uses(card, "new DoIfCostPaid(") and any(
        xmage_classes.uses(card, cost)
        for cost in ("new DiscardCardCost(", "new BlightCost(")
    )


def forced_to_discard_next(exporter: Exporter) -> bool:
    """Whether the picks to discard from here end in one Vellum made without asking. If they
    empty the hand, XMage discards it without asking for any of them."""
    i = exporter.index + 1
    while i < len(exporter.trace):
        if any(a.get("purpose") == "discard" for a in exporter.trace[i].forced):
            return True
        if exporter.trace[i].purpose != "discard":
            break
        i += 1
    return False


def discard_or_another(exporter: Exporter, card: str, name: str) -> str:
    """The Java choice that discards `name` to `card`, or another card where XMage's player no
    longer holds it: after "discards a card at random, then discards a card", each engine's
    random discard may have taken what the other's player then picks. Only where nothing but
    assertions follow, none counting `name`, so that no play or comparison depends on which
    card went. The final snapshot counts the cards a random discard could have taken without
    naming them."""
    text = exporter.faces.oracle.get(card, "").lower()
    later = exporter.actions[exporter.index + 1 :]
    asserted = [cast("Json", a["assertion"]) for a in later if a["action"] == "Assert"]
    depends = len(asserted) < len(later) or any(
        (a["assert"], a.get("card")) == ("Count", name) for a in asserted
    )
    if depends or not re.search(r"\bat random, then discards a card\b", text):
        return java_string(name)
    return java_string(f"vellum:or-another:{name}")


def optional_answer(exporter: Exporter, who: str, p: Position, choice: str) -> str:
    """`choice` for a question that XMage may skip."""
    return f"setOptionalChoice({who}, {exporter.at(p)}, {java_string(choice)});"


def pays_without_asking(card: str) -> bool:
    """Whether XMage may act on a "you may" cost of `card` with no question: its class pays in
    an effect of its own, as Lifesmith's does whenever it can, or its `DoIfCostPaid` asks
    nothing with nothing to sacrifice, where Vellum still asks."""
    if not card:
        return False
    if xmage_classes.uses(card, "DoIfCostPaid"):
        return xmage_classes.uses(card, "SacrificeTargetCost")
    return xmage_classes.uses(card, "cost.pay(") and not xmage_classes.uses(
        card, "chooseUse"
    )


def x_answer(exporter: Exporter, who: str, p: Position, x: int) -> str:
    """The number for X. XMage asks nothing where 0 is the only number, as with nothing to
    tap for X."""
    if x == 0:
        return optional_answer(exporter, who, p, "X=0")
    return f'setChoice({who}, "X={x}");'


# The queue of a `may_choose` whose yes or no already says which card: XMage takes no pick.
NO_PICK = ""


def optional_pick(exporter: Exporter, card: str) -> tuple[bool, str] | None:
    """Whether XMage asks a yes or no before picking a card, and which queue it uses."""
    for ability in exporter.cards.abilities(card):
        instructions = cast(list[Json], ability.get("instructions", []))
        if any(
            i["kind"] == "Dig" and i.get("top") and i.get("optional")
            for i in instructions
        ):
            # "You may put one of those cards back on top of your library": XMage's look takes
            # up to one card as a target, with no yes or no. A card with a look of its own
            # (Thassa's Oracle) takes it from the choice queue instead.
            chooses = xmage_classes.uses(card, "player.choose(")
            return (False, "setChoice" if chooses else "addTarget")
        if any(
            i["kind"] == "Dig" and i.get("take") == "MayTakeRevealed"
            for i in instructions
        ) and xmage_classes.uses(card, "player.choose("):
            # A class of its own (Tajuru Paragon) takes up to one of the revealed cards
            # from the choice queue, with no yes or no first.
            return (False, "setChoice")
        if any(i["kind"] == "Champion" for i in instructions):
            # "Sacrifice it unless you exile another Goblin you control": XMage asks whether to
            # pay (`SacrificeSourceUnlessPaysEffect`), then takes the permanent as a cost.
            return (True, "setChoice")
        if (
            any(
                i["kind"] == "Dig"
                and isinstance(take := i.get("take"), dict)
                and take.get("up_to")
                and take.get("count") == 1
                for i in instructions
            )
            and xmage_classes.uses(card, "new TargetCardInLibrary(0, 1,")
            and xmage_classes.uses(card, "player.choose(outcome, cards, target,")
            and not xmage_classes.uses(card, "chooseUse")
        ):
            # The look offers a single optional card choice, with no separate yes or no.
            return (False, "setChoice")
        previous: Json | None = None
        for choose, move in pairwise(instructions):
            before, previous = previous, choose
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and choose.get("objects") == "InZoneOf Hand"
                and move["kind"] == "PutIntoLibrary"
                and move.get("objects") == "Those"
                and xmage_classes.uses(card, "chooseUse(")
                and xmage_classes.uses(card, "player.choose(outcome, player.getHand(),")
            ):
                # XMage asks whether to move a hand card to the library, then which card.
                return (True, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "PutOntoBattlefield"
                and before is not None
                and before["kind"] == "Exile"
                and before.get("objects") == "LibraryTop"
                and xmage_classes.uses(card, "chooseUse")
                and not xmage_classes.uses(card, "player.choose(")
            ):
                # "Exile the top card of your library. ... you may put it onto the
                # battlefield": XMage's yes or no is about that one card.
                return (True, NO_PICK)
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and choose.get("objects") == "All Command"
                and move["kind"] == "PutOntoBattlefield"
            ):
                # "You may put a commander you own from the command zone onto the battlefield"
                # (Hellkite Courser): the triggered ability is optional, which is a yes or no, and
                # its effect then takes up to one card from the choice queue.
                return (True, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and choose.get("objects") == "Carried"
                and move["kind"] == "PutOntoBattlefield"
                and xmage_classes.uses(card, "player.choose(")
            ):
                # Optional batched-dies return: the triggered ability asks yes or no, and its
                # effect then chooses one of the carried cards from the choice queue.
                return (True, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and choose.get("objects") == "InZoneOf Hand"
                and move["kind"] == "Exile"
                and move.get("objects") == "Those"
                and xmage_classes.uses(card, "chooseUse(")
                and xmage_classes.uses(card, "new TargetCard(0, 1, Zone.HAND,")
            ):
                # "You may choose a nonland card from it. If you do, that player exiles that
                # card" (Specter's Shriek): a yes or no comes before the choice of the card.
                return (True, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "ReturnToHand"
                and move.get("objects") == "Those"
            ):
                if before is not None and before["kind"] == "Mill":
                    # "Mill three cards. You may put a land card from among them into your
                    # hand": one optional choice among the milled cards, no yes or no.
                    return (False, "setChoice")
                # "Another permanent card" after a sacrifice (Deadly Brew) is a graveyard's too.
                if choose.get("objects") in ("InZoneOf Graveyard", "ExceptThoseOf"):
                    # XMage asks for up to one graveyard card in a single choice.
                    return (False, "setChoice")
                if (
                    xmage_classes.uses(card, "player.choose(outcome, target,")
                    and not xmage_classes.uses(card, "chooseUse")
                    and not xmage_classes.optional_trigger(card)
                ):
                    # A direct choice of up to one permanent combines the two prompts.
                    return (False, "setChoice")
                if (
                    xmage_classes.uses(card, "new TargetPermanent(0, 1,")
                    and xmage_classes.uses(card, ".chooseTarget(")
                    and not xmage_classes.uses(card, "chooseUse")
                ):
                    # A class of its own (Kaito, Dancing Shadow) asks once, for up to
                    # one permanent from the target queue, with no yes or no first.
                    return (False, "addTarget")
                # XMage asks whether to return a permanent. A return it pays as a cost,
                # as in "sacrifice it unless you return" (CR 118.12), comes from the
                # choice queue; any other comes from the target queue, without being a
                # target of the ability.
                paid = xmage_classes.uses(
                    card, "ReturnToHandChosenControlledPermanentCost"
                )
                return (True, "setChoice" if paid else "addTarget")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "AddCounters"
                and move.get("objects") == "Those"
                and xmage_classes.uses(card, "chooseUse(")
                and xmage_classes.uses(card, "player.choose(outcome, target,")
            ):
                # "Each player may put two +1/+1 counters on a creature they control" (Orzhov
                # Advokist): XMage asks each player whether to, then for the creature.
                return (True, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "TurnFaceUp"
                and move.get("objects") == "Those"
                and xmage_classes.uses(card, "new TargetPermanent(0, 1,")
                and xmage_classes.uses(card, "player.choose(outcome, target,")
                and not xmage_classes.uses(card, "chooseUse")
            ):
                # "You may turn a face-down creature you control face up" (Ugin's Mastery): one
                # choice of up to one permanent, with no yes or no first.
                return (False, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "BecomeCopy"
            ):
                # "You may have Lazav become a copy of a creature card exiled with it" asks a
                # yes or no first. "You may choose a creature card from among them" (Kaya,
                # Spirits' Justice) asks once, for up to one. Both take the card as a target.
                return (xmage_classes.uses(card, "chooseUse"), "addTarget")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "DiscardCards"
                and xmage_classes.uses(card, "chooseUse")
            ):
                # "Sacrifice it unless you discard a card" (Argentum Masticore) asks
                # "Discard a card?" (`chooseUse`) before picking the card to discard.
                return (True, "setChoice")
            if (
                choose["kind"] == "Choose"
                and choose.get("optional")
                and move["kind"] == "Tap"
                and move.get("objects") == "Those"
                and (
                    xmage_classes.uses(card, "DoWhenCostPaid")
                    or xmage_classes.uses(card, "DoIfCostPaid")
                )
                and xmage_classes.uses(card, "TapTargetCost")
            ):
                # "You may tap another untapped ... When/If you do, ..."
                # (Meanders Guide, Gravelgill Scoundrel): XMage asks yes or no
                # (`chooseUse`) before choosing the permanent to tap (`TapTargetCost`).
                return (True, "setChoice")
    if xmage_classes.uses(card, "MayExileCardFromHandPlottedEffect"):
        return (False, "addTarget")
    if any(i.get("optional") for i in exporter.cards.hand_exile_choices(card)):
        if xmage_classes.takes_up_to_one(card) or (
            xmage_classes.uses(card, "new TargetCardInHand(0, 1,")
            and not xmage_classes.uses(card, "chooseUse")
        ):
            # XMage can ask for up to one hand card in a single choice. The same
            # queue takes the card if Vellum picked it silently after a yes.
            return (False, "setChoice")
    if xmage_classes.uses(
        card, "new TargetCard(0, 1, Zone.HAND,"
    ) and not xmage_classes.uses(card, "chooseUse("):
        # "Look at defending player's hand. You may put a creature card from it onto the
        # battlefield" (Zara, Renegade Recruiter) asks once, for up to one card.
        return (False, "setChoice")
    return exporter.cards.may_choose(card)


def optional_graveyard_exile(
    exporter: Exporter, who: str, p: Position, source: str, answer: str
) -> bool:
    """XMage may skip the yes or no if there is no eligible card after milling."""
    if p.purpose != "choose" or not (
        xmage_classes.uses(source, "player.chooseUse(Outcome.Exile,")
        and xmage_classes.uses(source, "player.choose(outcome, player.getGraveyard(),")
    ):
        return False
    exporter.emit(f'setOptionalChoice({who}, {exporter.at(p)}, "{answer}");')
    if answer == "Yes":
        exporter.may_choose = "setChoice"
    return True


def answer_optional_pick(
    exporter: Exporter, who: str, p: Position, source: str, answer: str, purpose: object
) -> bool:
    """Scripts the prompt that XMage uses for Vellum's optional choice of a card."""
    # A card with an optional card choice may also have a separate yes-or-no ability.
    if purpose == "may":
        return False
    if optional_graveyard_exile(exporter, who, p, source, answer):
        return True
    if (choice := optional_pick(exporter, source)) is None:
        return False
    asks, command = choice
    if asks:
        exporter.emit(f"setChoice({who}, {'true' if answer == 'Yes' else 'false'});")
    if answer == "Yes":
        exporter.may_choose = command
    elif not asks:
        skip = "CHOICE_SKIP" if command == "setChoice" else "TARGET_SKIP"
        exporter.emit(f"{command}({who}, TestPlayer.{skip});")
    return True


def graveyard_to_library_pick(
    exporter: Exporter, who: str, p: Position, source: str, card: str | None
) -> bool:
    """Queue the two XMage answers for one optional graveyard-to-library pick."""
    if not all(
        xmage_classes.uses(source, call)
        for call in (
            "new TargetCardInYourGraveyard(0, 1,",
            "player.chooseUse(",
            "player.choose(outcome, target,",
        )
    ):
        return False
    for ability in exporter.cards.abilities(source):
        instructions = cast(list[Json], ability.get("instructions", []))
        for choose, move in pairwise(instructions):
            if (
                choose["kind"] == "ChooseCards"
                and choose.get("objects") == "InZoneOf Graveyard"
                and choose.get("count") == 1
                and move["kind"] == "PutIntoLibrary"
                and move.get("objects") == "Those"
            ):
                exporter.emit(
                    f"setChoice({who}, {'false' if card is None else 'true'});"
                )
                if card is not None:
                    exporter.emit(
                        f"setChoice({who}, {java_string(p.object_name(card))});"
                    )
                return True
    return False


def cascade_land_pick(
    exporter: Exporter,
    who: str,
    p: Position,
    source: str | None,
    kind: str,
    card: str | None,
) -> bool:
    """Queues the land that "as you cascade, you may put a land card from among the exiled cards
    onto the battlefield tapped" lets a player pick, or the pick of none. Vellum asks once for each
    permanent that says so. XMage's `CascadeEffect` asks once for up to that many lands, and takes
    each name, or the skip that ends them, from the choice queue."""
    text = exporter.faces.oracle
    if (
        kind != "ChooseUpTo"
        or p.purpose != "look"
        or "cascade" not in text.get(source or "", "").lower()
        or not any("as you cascade" in oracle.lower() for oracle in text.values())
    ):
        return False
    name = (
        "TestPlayer.CHOICE_SKIP" if card is None else java_string(p.object_name(card))
    )
    exporter.emit(f"setChoice({who}, {name});")
    return True


def exiles_chosen_graveyard_card(exporter: Exporter, card: str) -> bool:
    """Whether the pick open now is the one of "exile a card from a graveyard", which XMage takes
    from its choice queue because the card is no target (Kaya, Spirits' Justice)."""
    return exporter.may_choose is None and any(
        choose["kind"] == "Choose"
        and choose.get("objects") == "All Graveyard"
        and exile["kind"] == "Exile"
        and exile.get("objects") == "Those"
        for ability in exporter.cards.abilities(card)
        for choose, exile in pairwise(cast(list[Json], ability.get("instructions", [])))
    )


def granted_hand_put(cards: Cards, source: str) -> str | None:
    """The card that gave `source` the ability to put a card from its controller's hand onto
    the battlefield, as Summoner's Grimoire gives the equipped creature, or None where
    `source` looks at cards with an ability of its own."""
    if cards.instruction(source, "Dig") is not None:
        return None
    return next(
        (
            name
            for name, granted in cards.grants
            for ability in granted
            if any(
                i["kind"] == "Choose" and i.get("hidden")
                for i in cast(list[Json], ability.get("instructions", []))
            )
        ),
        None,
    )


def pick_hand_put(
    exporter: Exporter, who: str, p: Position, card: str | None, granter: str
) -> None:
    """The pick of a card from hand to put onto the battlefield, or of none, for an ability
    `granter` gives. XMage's `PutCardFromHandOntoBattlefieldEffect` asks whether to and then
    which card; an effect of the card's own asks once, for up to one card."""
    asks = xmage_classes.uses(granter, "PutCardFromHandOntoBattlefieldEffect")
    if asks:
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
    if card is not None:
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    elif not asks:
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")


def skipped_zones(exporter: Exporter, who: str, source: str, p: Position) -> list[str]:
    """The skips after the first for a player who stops searching "graveyard, hand, and
    library", as Surgical Extraction says. Vellum offers the cards of the three zones at once,
    where XMage asks of each zone in turn, and only of one with a card to find."""
    text = exporter.faces.oracle.get(source, "")
    if "graveyard, hand, and library" not in text:
        return []
    skip = f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
    return [skip, skip]


def offered_card(
    exporter: Exporter, who: str, p: Position, source: str | None, card: str
) -> str:
    """The card that an offer to cast one of several is answered with. XMage asks which card
    to cast first when two or more of the cards offered can be cast. With one, it asks nothing,
    so the pick is optional. A class of the card's own that takes the exiled card with
    `chooseTarget` always asks, and reads the target queue. Where two players own offered
    cards of one name, the answer says whose."""
    if p.cast_owner is not None:
        owner = exporter.player(p.cast_owner)
        card = f"owned\t{owner}\t{oracle_names.renamed('xmage').get(card, card)}"
    if (
        source is not None
        and xmage_classes.uses(source, "TargetCardInExile(")
        and xmage_classes.uses(source, "controller.chooseTarget(")
    ):
        return f"addTarget({who}, {java_string(card)});"
    return f"setOptionalChoice({who}, {exporter.at(p)}, {java_string(card)});"


def picks_exiled_cast(source: str | None) -> bool:
    """Whether XMage's class of `source` asks which of the cards it exiled to cast, one or none,
    and then casts it without asking whether to, as Nathan Drake's does. The Face of Boe's asks
    the same of the cards in a hand, and Sanwell's has a method of its own for it."""
    if source is None:
        return False
    if xmage_classes.uses(source, 'withChooseHint("to cast")') and xmage_classes.uses(
        source, "TargetCard(0, 1, Zone.ALL,"
    ):
        return True
    if not xmage_classes.uses(source, "CardUtil.castSingle("):
        return False
    return xmage_classes.uses(source, "TargetCardInHand(0, 1,") or (
        xmage_classes.uses(source, 'withChooseHint("to cast")')
        and xmage_classes.uses(source, "TargetCardInExile(0, 1,")
    )


def decline_offered_cast(
    exporter: Exporter, who: str, p: Position, source: str | None
) -> None:
    """Declines a cast that a resolving effect offers. XMage's `CardUtil` asks which card to
    cast first when two or more of those offered can be cast, and whether to cast it when one
    can, so both answers are optional."""
    if source and xmage_classes.uses(source, "castSpellWithAttributesForFree("):
        at = exporter.at(p)
        exporter.emit(f"setOptionalChoice({who}, {at}, TestPlayer.CHOICE_SKIP);")
        exporter.emit(f'setOptionalChoice({who}, {at}, "No");')
    elif picks_exiled_cast(source):
        exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
    else:
        exporter.emit(f"setChoice({who}, false);")


def emit_move_any_counters(
    exporter: Exporter, who: str, p: Position, of: str | None, n: int
) -> bool:
    """Emit XMage's yes/no answer before `put-counters` when moving any number of counters.

    Vellum skips the redundant yes/no before offering zero through the available counter count,
    while XMage asks whether to move any first and skips the amount prompt when declined.
    Returns True when zero was declined and no `X=` choice should follow.
    """
    resolving = of or (str(p.stack[-1]["name"]) if p.stack else None)
    if (
        "you may move any number of"
        not in exporter.faces.oracle.get(resolving or "", "").lower()
    ):
        return False
    if n == 0:
        exporter.emit(f"setChoice({who}, false);")
        return True
    exporter.emit(f"setChoice({who}, true);")
    return False


def leave_out_exile_offers(exporter: Exporter) -> None:
    """Leaves out each yes to exiling a spell as it resolves where a card in the setup has the
    bug `exiles_without_asking` (`data/oracle-xmage-card-bugs.json`): XMage's Forger's Foundry
    says "you may exile that spell" and always exiles it. A no is still queued, so a scenario
    that declines fails there and records its divergence."""
    bugs = cast(dict[str, Json], json.loads(CARD_BUGS.read_text(encoding="utf-8")))
    exiling = {card for card, bug in bugs.items() if bug.get("exiles_without_asking")}
    if exiling.isdisjoint(setup_cards({"setup": exporter.setup})):
        return
    trace = cast(list[Json], exporter.entry.get("trace", []))
    for action, position in zip(exporter.actions, trace, strict=False):
        if action["action"] != "Answer":
            continue
        asked = (action["kind"], action.get("purpose", position.get("purpose")))
        if asked == ("ChooseUpTo", "replace"):
            raise Unsupported("which of two cards that exile without asking applies")
        if asked == ("YesNo", "move") and cast(Json, action["pick"])["pick"] == "Yes":
            exporter.taken.add(id(action))
