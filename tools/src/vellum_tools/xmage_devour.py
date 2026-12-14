"""XMage's answers to devour (CR 702.82a), amplify (CR 702.38a) and exploit (CR 702.110a)."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json, Unsupported
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def queue_devour(exporter: Exporter, who: str | None = None) -> None:
    """Queues XMage's answers to devour: yes and the creatures sacrificed together, or no for
    none, and forgets the picks so that a devour is answered once."""
    if exporter.devour is None:
        if who is not None:
            exporter.emit(f"setChoice({who}, false);")
        return
    player, names = exporter.devour
    exporter.devour = None
    exporter.emit(f"setChoice({player}, true);")
    exporter.emit(f"addTarget({player}, {java_string('^'.join(names))});")


def queue_entry_sacrifice(
    exporter: Exporter,
    p: Position,
    action: Json,
    resolving: str,
    kind: str,
    card: str | None,
    who: str,
) -> bool:
    """Queues XMage's answers to the optional sacrifice of a devour or an exploit that Vellum asks
    as a `ChooseUpTo`, and returns whether the pick was one of them."""
    if action.get("purpose", p.purpose) != "sacrifice" or kind != "ChooseUpTo":
        return False
    oracle = exporter.faces.oracle.get(resolving, "").lower()
    if "devour" in oracle:
        # XMage's `DevourEffect` asks whether to devour, then takes every creature as one
        # target list. Vellum picks the creatures one at a time and ends with Done, or ends
        # unasked once every creature is picked, so they are queued together.
        if card is not None:
            if exporter.devour is None:
                exporter.devour = (who, [])
            exporter.devour[1].append(p.object_name(card))
        else:
            queue_devour(exporter, who)
        return True
    if "exploit" in oracle:
        # XMage's `ExploitAbility` is an optional trigger: it asks whether to use it, then
        # (`ExploitEffect`) which creature to sacrifice. Vellum asks only for the creature,
        # and Done declines (CR 702.110a: "you may sacrifice a creature").
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return True
    return False


def end_scry(exporter: Exporter) -> None:
    """Ends a scry and a devour. XMage asks the order of two or more scry cards left on top
    bottom up, first the one Vellum puts in place unasked, so the scenario cannot name that
    answer. Vellum ends a devour unasked once every creature is picked, so no Done answer
    follows to queue XMage's one pick of them."""
    if exporter.scry is not None and exporter.scry[2]:
        raise Unsupported("ordering a scry's cards on top")
    if exporter.scry is not None and exporter.scry[1]:
        queue_scry_bottom(exporter)
    exporter.scry = None
    queue_devour(exporter)


def queue_scry_bottom(exporter: Exporter) -> None:
    """Queues XMage's one answer to the scry's bottom pick: the cards picked, or a skip for
    none, and forgets them so that a scry is answered once."""
    assert exporter.scry is not None
    who, picked, _ = exporter.scry
    # XMage also asks the order of two or more cards for the bottom, which Vellum sets unasked.
    if len(picked) > 1:
        raise Unsupported("ordering a scry's cards on the bottom")
    bottom = "^".join(picked)
    skip = "TestPlayer.TARGET_SKIP"
    exporter.emit(f"addTarget({who}, {java_string(bottom) if bottom else skip});")
    picked.clear()


def amplify_answer(exporter: Exporter, who: str, action: Json, p: Position) -> None:
    """Vellum's picks of cards to reveal for amplify, one after another and then Done (CR
    702.38a). XMage's `AmplifyEffect` asks "Reveal cards to Amplify?" and then takes every card
    at once as one target, so the first pick answers for all of the amplify picks that follow
    it, which are marked taken."""
    names: list[str] = []
    start = next(
        (i for i, a in enumerate(exporter.actions) if a is action), exporter.index
    )
    for i in range(start, len(exporter.actions)):
        later = exporter.actions[i]
        if later.get("action") != "Answer" or later.get("player") != action["player"]:
            break
        if later.get("purpose", exporter.trace[i].purpose) != "amplify":
            break
        exporter.taken.add(id(later))
        card = cast("str | None", cast(Json, later["pick"]).get("card"))
        if card is None:
            break
        names.append(exporter.trace[i].object_name(card))
    if not names:
        exporter.emit(f"setChoice({who}, false);")
        return
    exporter.emit(f"setChoice({who}, true);")
    exporter.emit(f"addTarget({who}, {java_string('^'.join(names))});")
