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
    paying_objects: Sequence[bool] | None = None,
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
                    or (
                        actions[after]["kind"] == "ChooseObject"
                        and paying_objects is not None
                        and after < len(paying_objects)
                        and paying_objects[after]
                    )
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


def paying_position(
    actions: Sequence[Json], trace: Sequence[Json], index: int
) -> tuple[int, Json] | None:
    """`payment_position` of the cast or activation at `actions[index]`, and the trace position
    that says how it was paid.

    A waterbend cost (CR 701.67a: "you may tap an untapped artifact or creature you control
    rather than pay that mana.") is asked one permanent at a time, and each answer's trace position has only the taps made since the one before. So the
    position given for one joins the taps and mana of them all, less one tap for each permanent
    picked, which the harness taps as it answers that question.
    """
    taps = [cast(list[str], t.get("taps", [])) for t in trace]
    at = payment_position(
        actions,
        taps,
        index,
        paying_objects=[bool(t.get("paying_objects")) for t in trace],
    )
    if at is None:
        return None
    if trace[at].get("purpose") != "waterbend":
        return at, trace[at]
    end = at
    while (
        end + 1 < len(trace)
        and end < len(actions)
        and actions[end]["action"] == "Answer"
        and trace[end].get("purpose") == "waterbend"
    ):
        end += 1
    names: list[str] = []
    mana: list[Json] = []
    prices: list[Json] = []
    picked: list[object] = [
        cast(Json, actions[i]["pick"]).get("card") for i in range(at, end)
    ]
    for i in range(at, end + 1):
        offset = len(names)
        names += taps[i]
        for found, key in ((mana, "mana"), (prices, "tap_payments")):
            found += [
                {**m, "tap": cast(int, m["tap"]) + offset} if "tap" in m else m
                for m in cast(list[Json], trace[i].get(key, []))
            ]
        picked += [
            cast(Json, answer["pick"]).get("card")
            for answer in cast(list[Json], trace[i].get("forced", []))
            if answer.get("purpose") == "waterbend"
        ]
    produced = {m.get("tap") for m in mana}
    removed: set[int] = set()
    for card in picked:
        matching = [
            i for i, name in enumerate(names) if name == card and i not in removed
        ]
        if matching:
            removed.add(next((i for i in matching if i not in produced), matching[0]))
    kept = [i for i in range(len(names)) if i not in removed]
    for found in (mana, prices):
        found[:] = [
            {**m, "tap": kept.index(cast(int, m["tap"]))} if "tap" in m else m
            for m in found
            if "tap" not in m or m["tap"] in kept
        ]
    return at, {
        **trace[end],
        "taps": [names[i] for i in kept],
        "mana": mana,
        "tap_payments": prices,
    }


def turns_face_up(actions: Sequence[Json], index: int) -> bool:
    """Whether `actions[index]` answers the turning of a card face up. A manifested card with
    morph has two costs for it, and the plan chosen is by number, so it doesn't say which.
    """
    before = (a["action"] for a in reversed(actions[:index]) if a["action"] != "Assert")
    return next(before, None) == "TurnFaceUp"
