"""XMage's answers to devour (CR 702.82a), amplify (CR 702.38a), exploit (CR 702.110a) and the
exiled cards that a permanent puts into their owners' graveyards."""

from __future__ import annotations

import re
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


def grants_exploit(exporter: Exporter) -> bool:
    """Whether a card of the scenario gives creatures exploit, as Henry Wu gives it to other
    Humans, so that the card whose exploit ability resolves need not say the word."""
    return any(
        re.search(r"\bha(?:ve|s) exploit\b", exporter.faces.oracle.get(name, ""))
        for name, _ in exporter.cards.grants
    )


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
    move = exporter.cards.instruction(resolving, "PutOntoBattlefield")
    if move is not None and move.get("objects") == "Target 0":
        # A reanimation spell stays on the stack while its target chooses what to devour.
        entering = exporter.targeted.get(resolving, {}).get("card")
        if isinstance(entering, str):
            oracle = exporter.faces.oracle.get(entering, "").lower()
    if "devour" in oracle:
        # XMage's `DevourEffect` asks whether to devour, then takes one list of sacrifices.
        # Vellum picks them one at a time until Done or until there are no more candidates.
        if card is not None:
            if exporter.devour is None:
                exporter.devour = (who, [])
            exporter.devour[1].append(p.object_name(card))
        else:
            queue_devour(exporter, who)
        return True
    if "exploit" in oracle or grants_exploit(exporter):
        # XMage's `ExploitAbility` is an optional trigger: it asks whether to use it, then
        # (`ExploitEffect`) which creature to sacrifice. Vellum asks only for the creature,
        # and Done declines (CR 702.110a: "you may sacrifice a creature").
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
        return True
    return False


def start_scry(
    exporter: Exporter, who: str, resolving: str
) -> tuple[str, list[str], list[str]]:
    """The scry, or the fateseal of several cards, that `resolving` has `who` answer, with no
    card picked yet."""
    exporter.fateseals = exporter.cards.fateseals(resolving)
    return who, [], []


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


def queue_scry_bottom(exporter: Exporter, done: bool = False) -> None:
    """Queues XMage's one answer to the scry's bottom pick: the cards picked, or a skip for
    none, and forgets them so that a scry is answered once. A fateseal's pick is a choice that
    goes on until a skip or its last card, so one that ends `done` with cards left has both.
    """
    assert exporter.scry is not None
    who, picked, _ = exporter.scry
    # XMage also asks the bottom order. If Vellum picked copies of one card, their order
    # makes no difference and all but the final copy need an answer.
    if len(set(picked)) > 1 or (exporter.fateseals and len(picked) > 1):
        raise Unsupported("ordering a scry's cards on the bottom")
    bottom = "^".join(picked)
    command, skip = (
        ("setChoice", "TestPlayer.CHOICE_SKIP")
        if exporter.fateseals
        else ("addTarget", "TestPlayer.TARGET_SKIP")
    )
    exporter.emit(f"{command}({who}, {java_string(bottom) if bottom else skip});")
    if exporter.fateseals and done and picked:
        exporter.emit(f"{command}({who}, {skip});")
    for name in picked[1:]:
        exporter.emit(f"setChoice({who}, {java_string(name)});")
    picked.clear()


def picks_from(exporter: Exporter, action: Json, purpose: str) -> list[str]:
    """The cards that `action` and the answers right after it pick for `purpose`, one after
    another and then Done, which are marked taken: XMage takes them all as one target.
    """
    names: list[str] = []
    start = next(
        (i for i, a in enumerate(exporter.actions) if a is action), exporter.index
    )
    for i in range(start, len(exporter.actions)):
        later = exporter.actions[i]
        if later.get("action") != "Answer" or later.get("player") != action["player"]:
            break
        if later.get("purpose", exporter.trace[i].purpose) != purpose:
            break
        exporter.taken.add(id(later))
        card = cast("str | None", cast(Json, later["pick"]).get("card"))
        if card is None:
            break
        names.append(exporter.trace[i].object_name(card))
    return names


def amplify_answer(exporter: Exporter, who: str, action: Json) -> None:
    """Vellum's picks of cards to reveal for amplify (CR 702.38a). XMage's `AmplifyEffect` asks
    "Reveal cards to Amplify?" and then takes every card at once as one target, so the first pick
    answers for all of the amplify picks that follow it."""
    names = picks_from(exporter, action, "amplify")
    if not names:
        exporter.emit(f"setChoice({who}, false);")
        return
    exporter.emit(f"setChoice({who}, true);")
    exporter.emit(f"addTarget({who}, {java_string('^'.join(names))});")


def exiles_as_it_enters(exporter: Exporter, action: Json, p: Position) -> bool:
    """Whether `action` picks a card for "As Mimeoplasm enters, exile up to X creature cards
    from your graveyard" or "As this creature enters, exile an instant or sorcery card from your
    graveyard", of the spell that becomes the permanent."""
    if action.get("purpose", p.purpose) != "exile-cost" or not p.stack:
        return False
    text = exporter.faces.oracle.get(cast(str, p.stack[-1]["name"]), "")
    return re.search(r"\benters, exile (up to X|any number of|an?) ", text) is not None


def entry_exile_answer(exporter: Exporter, who: str, action: Json) -> None:
    """Vellum's picks of cards a permanent exiles as it enters, which XMage takes at once as one
    target."""
    names = picks_from(exporter, action, "exile-cost")
    target = java_string("^".join(names)) if names else "TestPlayer.TARGET_SKIP"
    exporter.emit(f"addTarget({who}, {target});")


def exiled_pair_answer(exporter: Exporter, who: str, action: Json) -> bool:
    """Queues XMage's answers to "As this enters, you may exile two creature cards from
    graveyards. If you do, it enters as a copy of one of those cards" where `action` is the first
    of the two picks, and returns whether it was. Vellum asks for the two cards and then which of
    them to copy. XMage's `TheMimeoplasmEffect` asks for the card to copy first and then for the
    other, so the three answers become two.
    """
    start = next((i for i, a in enumerate(exporter.actions) if a is action), None)
    if start is None:
        return False
    answers = list(enumerate(exporter.actions))[start : start + 3]
    purposes = [a.get("purpose", exporter.trace[i].purpose) for i, a in answers]
    if purposes != ["exile-cost", "exile-cost", "enter-as-copy"]:
        return False
    names = []
    for i, answer in answers:
        exporter.taken.add(id(answer))
        names.append(
            exporter.trace[i].object_name(cast(str, cast(Json, answer["pick"])["card"]))
        )
    copied = names.pop()
    names.remove(copied)
    for name in (copied, *names):
        exporter.emit(f"setChoice({who}, {java_string(name)});")
    return True


def processes_as_it_enters(exporter: Exporter, action: Json, p: Position) -> bool:
    """Whether `action` says yes or no to "As this creature enters, you may put two cards your
    opponents own from exile into their owners' graveyards", of the spell that becomes the
    permanent."""
    if action.get("purpose", p.purpose) != "may" or not p.stack:
        return False
    text = exporter.faces.oracle.get(cast(str, p.stack[-1]["name"]), "")
    return (
        re.search(r"\bAs [^.]* enters, you may put [^.]* from exile into", text)
        is not None
    )


def processed(exporter: Exporter, action: Json, p: Position) -> list[str]:
    """The exiled cards that `action` and the picks right after it put into their owners'
    graveyards, asked or answered without a question, which are marked taken."""
    names: list[str] = []
    at = next((i for i, a in enumerate(exporter.actions) if a is action), None)
    if at is None:
        start = next(i for i, answer in enumerate(p.forced) if answer is action)
        later = p.forced[start:]
    else:
        names = picks_from(exporter, action, "process")
        after = at + len(names)
        later = exporter.trace[after].forced if after < len(exporter.trace) else []
        p = exporter.trace[min(after, len(exporter.trace) - 1)]
    for answer in later:
        if answer.get("purpose") != "process":
            break
        exporter.taken.add(id(answer))
        names.append(p.object_name(cast(str, cast(Json, answer["pick"])["card"])))
    return names


def answered(exporter: Exporter, who: str, action: Json, p: Position) -> bool:
    """Queues the answer to a choice of cards made as a permanent enters, amplify's,
    Mimeoplasm's or Ulamog's Despoiler's, or to the pick of exiled cards that an ability puts into
    their owners' graveyards, and returns whether `action` was one."""
    if processes_as_it_enters(exporter, action, p):
        # XMage's `UlamogsDespoilerEffect` asks no yes or no: it takes its two cards as one
        # target, and its test player can't leave a target that asks for two without any.
        if cast(Json, action["pick"])["pick"] == "No":
            raise Unsupported("declining to put exiled cards into graveyards")
        return True
    if action.get("purpose", p.purpose) == "process":
        # XMage takes all the cards at once as one target, as a cost is paid after the targets of
        # its spell or ability (`ExileOpponentsCardFromExileToGraveyardCost`).
        names = processed(exporter, action, p)
        exporter.emit(f"addTarget({who}, {java_string('^'.join(names))});")
        return True
    if action.get("purpose", p.purpose) == "amplify":
        amplify_answer(exporter, who, action)
        return True
    if action.get("purpose", p.purpose) == "exile-cost" and exiled_pair_answer(
        exporter, who, action
    ):
        return True
    if exiles_as_it_enters(exporter, action, p):
        entry_exile_answer(exporter, who, action)
        return True
    return False
