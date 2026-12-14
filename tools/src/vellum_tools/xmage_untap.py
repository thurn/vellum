"""XMage's answers to the untap step's question of which permanents stay tapped, Vellum's
"keep-tapped" (CR 502.3: "the active player determines which permanents they control will
untap").

Vellum asks the active player once, before anything untaps: one pick of each permanent kept
tapped, then the end. XMage's `SkipUntapOptionalSourceEffect` asks of each such permanent
in turn, "Untap [it]?", a yes or no from the choice queue, in the order of its battlefield.
The answers agree where the question is about one permanent, or every one untaps."""

from __future__ import annotations

from .card_facts import Unsupported
from .xmage_trace import Position

KEEP_TAPPED = "keep-tapped"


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
