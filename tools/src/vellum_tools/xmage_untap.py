"""XMage's answers to the untap step's questions of which permanents stay tapped (Vellum's
"keep-tapped") and, under "Players can't untap more than one nonbasic land during their untap
steps.", which untap (Vellum's "untap" in that step). CR 502.3: "the active player determines
which permanents they control will untap".

Vellum asks the active player once, before anything untaps: one pick of each permanent kept
tapped, then the end. XMage's `SkipUntapOptionalSourceEffect` asks of each such permanent
in turn, "Untap [it]?", a yes or no from the choice queue, in the order of its battlefield.
The answers agree where the question is about one permanent, or every one untaps.

A limit's pick is a target of XMage's `RestrictionUntapNotMoreThanEffect`, taken from the target
queue with no stack object to name."""

from __future__ import annotations

from .card_facts import Unsupported
from .xmage_java import java_string
from .xmage_trace import Position

KEEP_TAPPED = "keep-tapped"


def untap_step_answer(
    who: str, card: str | None, p: Position, purpose: object
) -> list[str] | None:
    """The commands that answer a question of the untap step as Vellum does at `p`, or None for
    an answer to anything else, such as a resolving "untap up to two lands"."""
    if purpose == KEEP_TAPPED:
        return keep_tapped_answer(who, card, p)
    if purpose == "untap" and p.step == "Untap" and card is not None:
        return [f"addTarget({who}, {java_string(p.object_name(card))});"]
    return None


def keep_tapped_answer(who: str, card: str | None, p: Position) -> list[str]:
    """The choices that answer XMage's "Untap [it]?" as Vellum's answer at `p` does: a pick
    keeps its permanent tapped, and the end untaps every permanent the question is about,
    since a pick of the last one ends it with no end asked."""
    about = p.keep_tapped or 0
    if card is not None:
        if about > 1:
            raise Unsupported(
                "keeping one of several permanents tapped, which XMage asks of each "
                "in its own order"
            )
        return [f"setChoice({who}, false);"]
    return [f"setChoice({who}, true);"] * about
