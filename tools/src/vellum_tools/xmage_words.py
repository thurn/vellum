"""Queuing the answers that name a word, a color or a way to do something (a card name, a creature
type, odd or even) for the XMage exporter (`xmage.py`)."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes, xmage_commander, xmage_guards
from .card_facts import Json
from .given_costs import refuse_madness_choice
from .xmage_choices import choose_player, color_choice
from .xmage_java import ANOTHER_CARD, creature_type, java_string, planeswalker_type
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter


def purpose_of(action: Json, p: Position) -> object:
    """The purpose of the decision an action answers."""
    return action.get("purpose", p.purpose)


def queue_word_answer(
    exporter: Exporter,
    action: Json,
    p: Position,
    source: str | None,
    resolving: str,
) -> bool:
    """Queues the answer to a decision that its purpose alone identifies. False if `action`
    answers another kind of decision, for which nothing is queued."""
    who = exporter.player(action["player"])
    kind = cast(str, action["kind"])
    pick = cast(Json, action["pick"])
    what = cast(str, pick["pick"])
    card = cast("str | None", pick.get("card"))
    if action.get("purpose", p.purpose) == "card-name":
        # XMage asks for a name (`ChooseACardNameEffect`); Vellum numbers the game's names.
        xmage_commander.queue_looked_at_opponent(exporter, who, source)
        exporter.emit(f"setChoice({who}, {java_string(card or ANOTHER_CARD)});")
    elif action.get("purpose", p.purpose) == "mana-color" and kind == "ChooseUpTo":
        # XMage asks whether to add mana before it asks for the color.
        exporter.emit(f"setChoice({who}, {'false' if what == 'Done' else 'true'});")
        if what == "Number":
            exporter.emit(f"setManaColorChoice({who}, {cast(int, pick['n'])});")
    elif (
        action.get("purpose", p.purpose) in ("color", "mana-color") and what == "Number"
    ):
        color_choice(exporter, who, p, resolving, cast(int, pick["n"]))
    elif action.get("purpose", p.purpose) == "choose-player" and what == "Player":
        if xmage_commander.opponent_chooses_target(source):
            exporter.emit(f"addTarget({who}, {exporter.player(pick['player'])});")
        elif not xmage_classes.targets_chosen_player(resolving):
            choose_player(exporter, who, pick["player"])
        elif "purpose" not in action:
            # The class chooses the player with `chooseTarget`, and only among several.
            exporter.emit(f"addTarget({who}, {exporter.player(pick['player'])});")
    elif purpose_of(action, p) == "choose-land-or-nonland" and what in ("Yes", "No"):
        # XMage asks "land or nonland" (`chooseUse`), yes for land, then which opponent
        # guesses, even where only one can, which Vellum does not ask.
        exporter.emit(f"setChoice({who}, {'true' if what == 'Yes' else 'false'});")
        other = "PlayerB" if who == "playerA" else "PlayerA"
        exporter.emit(f"setChoice({who}, {java_string(other)});")
    elif purpose_of(action, p) == "keep-flip":
        xmage_guards.keep_flip(what)
    elif purpose_of(action, p) == "guess-mana-value" and what == "Number":
        exporter.emit(f"setChoice({who}, {'true' if pick['n'] == 0 else 'false'});")
    elif purpose_of(action, p) == "parity" and what == "Named":
        # XMage asks "Odd or even?" (`chooseUse`), yes for odd, except as a permanent enters,
        # where the word itself is chosen (`ChooseModeEffect`).
        said = "true" if pick["name"] == "Odd" else "false"
        if xmage_classes.uses(resolving, "ModeChoice.ODD"):
            said = java_string(cast(str, pick["name"]).lower())
        exporter.emit(f"setChoice({who}, {said});")
    elif purpose_of(action, p) == "direction" and what == "Named":
        # XMage's `ModeChoice.LEFT` and `RIGHT` are chosen by their words (`ChooseModeEffect`).
        exporter.emit(
            f"setChoice({who}, {java_string(cast(str, pick['name']).lower())});"
        )
    elif (
        purpose_of(action, p)
        in ("basic-land-type", "nonbasic-land-type", "land-type", "card-type")
        and what == "Named"
    ):
        xmage_commander.queue_looked_at_opponent(exporter, who, source)
        name = cast(str, pick["name"])
        if xmage_classes.uses(resolving, 'choices.add("Lands")'):
            name += "s"
        exporter.emit(f"setChoice({who}, {java_string(name)});")
    elif (
        action.get("purpose", p.purpose) in ("creature-type", "replace-creature-type")
        and what == "Named"
    ):
        xmage_commander.queue_opponent_who_chooses(exporter, who, source)
        exporter.emit(f"setChoice({who}, {java_string(creature_type(pick['name']))});")
    elif purpose_of(action, p) == "planeswalker-type" and what == "Named":
        name = java_string(planeswalker_type(pick["name"]))
        exporter.emit(f"setChoice({who}, {name});")
    elif action.get("purpose", p.purpose) == "mutate" and what in ("Yes", "No"):
        # XMage asks "UNDER or OVER", yes for under (`PermanentImpl.mutate`). Vellum's is over.
        exporter.emit(f"setChoice({who}, {'true' if what == 'No' else 'false'});")
    elif action.get("purpose", p.purpose) == "wish":
        exporter.emit(f"setChoice({who}, {'false' if card is None else 'true'});")
        if card is not None:
            exporter.emit(f"setChoice({who}, {java_string(card)});")
    elif action.get("purpose", p.purpose) == "replace":
        refuse_madness_choice(exporter.cards)
        # Dredge's yes or no (`chooseUse`); mandatory effects' order by source name.
        yes = "false" if card is None else "true"
        name = java_string(p.object_name(card)) if card else yes
        exporter.emit(f"setChoice({who}, {name if kind == 'ChooseObject' else yes});")
    else:
        return False
    return True
