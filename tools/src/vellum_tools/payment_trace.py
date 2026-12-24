"""Where in a scenario's trace a cast or activation pays its mana cost, which both oracle
exporters read to say how the player paid."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

Json = dict[str, object]

# The kinds of answer a player gives while casting a spell or activating an ability, before
# paying for it (601.2b-601.2c): an X, the modes, the targets and the cards delve exiles (CR 702.66a, which
# applies once the total cost is known, before the mana is paid).
CAST_CHOICES = ("X", "Mode", "Target", "TargetCount", "ChooseUpTo")


# The purposes of the picks of creatures tapped as the cost of an ability, rather than for mana.
TAPPED_AS_COST = ("crew", "saddle", "station")


def mana_taps(position: Json) -> list[str]:
    """The permanents tapped for mana by the action before a trace's position. The trace's taps
    include a creature that Vellum tapped for crew, saddle or station without asking, as the
    only one that could be. If it has a mana ability, an exporter would tap it for mana, and
    then it couldn't be tapped for the cost."""
    taps = list(cast(list[str], position["taps"]))
    for answer in cast(list[Json], position.get("forced", [])):
        name = cast(Json, answer["pick"]).get("card")
        if answer.get("purpose") in TAPPED_AS_COST and name in taps:
            taps.remove(name)
    return taps


def payment_position(
    actions: Sequence[Json],
    taps: Sequence[Sequence[str]],
    index: int,
    source: str | None = None,
) -> int | None:
    """Finds the trace position where a cast or activation pays its mana cost.

    Announcement and payment-plan choices come before any tap. Continue past
    those answers so the exporter sees how the player paid, including for X.
    """
    after = index + 1
    # A cost of the ability chosen after `source` tapped itself, as a card to discard, comes
    # before the mana is paid (CR 601.2h: "Partial payments are not allowed", so the answer
    # is part of the same payment).
    while (
        source is not None
        and after + 1 < len(taps)
        and actions[after]["action"] == "Answer"
        and list(taps[after]) == [source]
    ):
        after += 1
    while (
        after < len(actions)
        and after + 1 < len(taps)
        and (
            # A scenario's assertion that a choice is open, which has no taps either.
            (
                actions[after]["action"] == "Assert"
                and cast(Json, actions[after]["assertion"])["assert"] == "Decision"
            )
            or (
                actions[after]["action"] == "Answer"
                and (
                    actions[after]["kind"] in (*CAST_CHOICES, "PaymentPlan")
                    # A waterbend cost left to mana (CR 701.67a): no permanent is tapped.
                    or actions[after]["kind"] == "ManaPayment"
                    and cast(Json, actions[after]["pick"])["pick"] == "Done"
                )
            )
        )
        and not taps[after]
    ):
        after += 1
    if after >= len(taps):
        return None
    return after


def turns_face_up(actions: Sequence[Json], index: int) -> bool:
    """Whether `actions[index]` answers the turning of a card face up. A manifested card with
    morph has two costs for it, and the plan chosen is by number, so it doesn't say which.
    """
    before = (a["action"] for a in reversed(actions[:index]) if a["action"] != "Assert")
    return next(before, None) == "TurnFaceUp"
