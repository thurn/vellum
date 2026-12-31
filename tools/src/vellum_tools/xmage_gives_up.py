"""XMage's questions for "unless they sacrifice a nonland permanent or discard a card", which
Vellum asks as one pick of a permanent or a card, or none."""

from __future__ import annotations

import json
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json, Unsupported
from .xmage_java import java_string
from .xmage_choice_kinds import chooses_to_exile, exiles_as_target

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def queue_gives_up(
    exporter: Exporter,
    p: Position,
    action: Json,
    resolving: str,
    card: str | None,
    who: str,
) -> bool:
    """Queues XMage's answers to such a pick, and returns whether the action was one."""
    offers = p.gives_up
    if action.get("purpose", p.purpose) != "sacrifice-or-discard" or offers is None:
        return False
    permanents = cast("list[str]", offers["permanents"])
    cards = cast("list[str]", offers["cards"])
    left = cast(int, offers["left"])

    def says(yes: bool) -> None:
        exporter.emit(f"setChoice({who}, {'true' if yes else 'false'});")

    def names(name: str) -> None:
        exporter.emit(f"setChoice({who}, {java_string(p.object_name(name))});")

    sacrifices = card in permanents
    if discards_two(exporter, resolving):
        # `RemorselessPunishmentEffect` asks "Discard two cards?" of a player who can, and after
        # a no, "Sacrifice a creature or planeswalker?" of one who can.
        if card is None:
            for offered in (cards, permanents):
                if offered:
                    says(False)
        elif sacrifices:
            if cards:
                says(False)
            says(True)
            names(card)
        else:
            says(True)
            # A hand of two is discarded without asking which, and Vellum then asks for no
            # second card.
            if picks_another(exporter):
                names(card)
        return True
    if chooses_up_to_one_of_each(resolving):
        # `PolygraphOrbEffect` asks for up to one card to discard of a player with a hand, and
        # after a skip for up to one creature to sacrifice of a player with one.
        skip = f"setChoice({who}, TestPlayer.CHOICE_SKIP);"
        if cards and (card is None or sacrifices):
            exporter.emit(skip)
        if card is not None:
            names(card)
        elif permanents:
            exporter.emit(skip)
        return True
    if any(
        i["kind"] == "LoseLifeUnlessEach"
        for i in exporter.cards.instructions(resolving)
    ):
        # The effect's own class asks once for each pick left: "Sacrifice a permanent?" of a
        # player with one, and after a no, "Discard a card?" of a player with one.
        if card is None:
            for _ in range(left):
                for offered in (permanents, cards):
                    if offered:
                        says(False)
            return True
        if permanents:
            says(sacrifices)
        if not sacrifices:
            says(True)
        # XMage discards the only card of a hand without asking which.
        if sacrifices or len(cards) > 1:
            names(card)
        return True
    # `DoUnlessTargetPlayerOrTargetsControllerPaysEffect` asks whether to pay, and its `OrCost`
    # which of two costs the player could pay, yes for the first.
    says(card is not None)
    if card is not None:
        if permanents and cards:
            says(sacrifices != discard_first(exporter, resolving))
        names(card)
    return True


def queue_first_of_two(
    exporter: Exporter,
    p: Position,
    action: Json,
    resolving: str,
    card: str | None,
    who: str,
) -> bool:
    """Queues the yes or no `BarrinsSpiteEffect` asks in place of a pick between the spell's two
    targets, yes to sacrifice the first, and returns whether the action was such a pick.
    """
    if (
        action.get("purpose", p.purpose) != "sacrifice"
        or card is None
        or not xmage_classes.uses(resolving, '"Choose which permanent to sacrifice"')
    ):
        return False
    targets = [name for spell, name in exporter.card_targets if spell == resolving][-2:]
    if len(set(targets)) != 2:
        raise Unsupported("a pick between two targets of one name")
    first = p.object_name(card) == targets[0]
    exporter.emit(f"setChoice({who}, {'true' if first else 'false'});")
    return True


def chooses_up_to_one_of_each(card: str) -> bool:
    """Whether XMage's class for `card` offers the discard and then the sacrifice as choices of
    up to one object each, with no yes or no."""
    return (
        xmage_classes.uses(card, "new TargetDiscard(0, 1,")
        and xmage_classes.uses(card, "new TargetSacrifice(0, 1,")
        and not xmage_classes.uses(card, "chooseUse(")
    )


def queue_exiles_own(
    exporter: Exporter, p: Position, purpose: object, pick: Json, who: str
) -> bool:
    """Queues XMage's answers to "exile a permanent you control or a card from your hand or
    graveyard", which Vellum asks as one pick, and returns whether the pick was one.

    `LichsMasteryLoseLifeEffect` asks "Exile permanent you control?" of a player who has both a
    permanent and a card, and after a no "Exile a card from your hand?" of one with cards in both
    zones, then for the object."""
    offers = p.gives_up
    if purpose != "choose" or offers is None or pick["pick"] != "Card":
        return False
    card = cast(str, pick["card"])
    permanents, hand, graveyard = (
        cast("list[str]", offers.get(zone, []))
        for zone in ("permanents", "cards", "graveyard")
    )
    zone = cast("dict[str, str]", offers["picked_from"])[card]
    answers: list[bool] = []
    if permanents and (hand or graveyard):
        answers.append(zone == "permanents")
    if zone != "permanents" and hand and graveyard:
        answers.append(zone == "cards")
    for yes in answers:
        exporter.emit(f"setChoice({who}, {'true' if yes else 'false'});")
    exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    return True


def discard_first(exporter: Exporter, resolving: str) -> bool:
    """Whether the card offers the discard before the sacrifice, the order of XMage's costs."""
    for instruction in exporter.cards.instructions(resolving):
        cost = cast("Json | None", instruction.get("cost")) or {}
        for part in cast("list[Json]", cost.get("parts", [])):
            if part.get("action") == "OneOf":
                first = cast("list[Json]", part["one_of"])[0]
                return cast("list[Json]", first["parts"])[0]["action"] == "Discard"
    return False


def discards_two(exporter: Exporter, resolving: str) -> bool:
    """Whether the card's discard alternative takes two cards."""
    for instruction in exporter.cards.instructions(resolving):
        cost = cast("Json | None", instruction.get("cost")) or {}
        for part in cast("list[Json]", cost.get("parts", [])):
            for alternative in cast("list[Json]", part.get("one_of", [])):
                first = cast("list[Json]", alternative["parts"])[0]
                if first["action"] == "Discard" and first.get("count") == 2:
                    return True
    return False


def picks_another(exporter: Exporter) -> bool:
    """Whether the next answer picks another card to discard."""
    for at in range(exporter.index + 1, len(exporter.actions)):
        answer = exporter.actions[at]
        if answer["action"] != "Assert":
            return answer.get("purpose", exporter.trace[at].purpose) == "discard"
    return False


def begins_choice(exporter: Exporter) -> bool:
    """Whether the pick being answered opens a choice of its own, after one that was finished
    ("Done") or that ended with its last candidate, as each pass of "Then repeat this process X
    more times." does."""
    if exporter.index == 0:
        return True
    before = exporter.actions[exporter.index - 1]
    if before["action"] != "Answer" or before.get("kind") != "ChooseUpTo":
        return False
    if cast(Json, before["pick"])["pick"] == "Done":
        return True
    offered = exporter.trace[exporter.index].choice_size
    earlier = exporter.trace[exporter.index - 1].choice_size
    return offered is not None and earlier is not None and offered >= earlier


def emit_choice(
    exporter: Exporter,
    who: str,
    command: str,
    name: str,
    purpose: object,
    resolving: str,
) -> None:
    """Queues the pick `name`, a Java literal, in `command`'s queue. Where XMage takes several
    permanents or cards to exile as one target (`chooses_to_exile`, `exiles_as_target`), its test
    player reads them joined by "^", so a later pick of the same choice joins the line of the
    earlier ones."""
    queued = f"addTarget({who}, "
    last = exporter.lines[-1] if exporter.lines else ""
    if (
        purpose == "choose"
        and last.startswith(f'{queued}"')
        and (chooses_to_exile(exporter.cards, resolving) or exiles_as_target(resolving))
        and not begins_choice(exporter)
    ):
        exporter.lines.pop()
        earlier = json.loads(last.removeprefix(queued).removesuffix(");"))
        name = json.dumps(f"{earlier}^{json.loads(name)}", ensure_ascii=False)
    exporter.emit(f"{command}({who}, {name});")
