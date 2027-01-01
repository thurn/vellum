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

# The purpose of the choice whose once-a-turn offer of another cost a cast uses up. XMage and Forge
# don't ask for it where the test player casts the spell: each takes one of the permanents.
OFFER_TO_USE = "offer-to-use"


def announced_x(actions: Sequence[Json], index: int) -> int:
    """The X announced for this cast or activation, or zero when it was not asked."""
    for action in actions[index + 1 :]:
        if action["action"] not in ("Answer", "Assert"):
            break
        if action.get("kind") == "X":
            return cast(int, cast(Json, action["pick"])["n"])
    return 0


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
    actions: Sequence[Json], trace: Sequence[Json], index: int
) -> int | None:
    """Find the trace position where a cast or activation pays its mana cost."""
    activation = actions[index]
    source = activation.get("card") if activation["action"] == "Activate" else None
    after = index + 1
    while after < len(actions) and after + 1 < len(trace):
        action, position = actions[after], trace[after]
        taps = position.get("taps", [])
        # Paying an ability's own tap may open another choice, such as a discard or
        # payment plan. Keep looking for the mana payment through that choice.
        if (
            action["action"] == "Answer"
            and source is not None
            and taps == [source]
            and not position.get("mana")
        ):
            source = None
        elif taps or not before_mana_payment(action, position):
            break
        after += 1
    return after if after < len(trace) else None


def before_mana_payment(action: Json, position: Json) -> bool:
    """Whether this step can come before the mana payment without tapping anything."""
    if action["action"] == "Assert":
        return cast(Json, action["assertion"])["assert"] == "Decision"
    if action["action"] != "Answer":
        return False
    kind = action["kind"]
    return (
        kind in (*CAST_CHOICES, "PaymentPlan")
        or (
            kind == "ChooseObject"
            and bool(
                position.get("paying_objects")
                or position.get("dividing_before_payment")
            )
        )
        # The player who is to help with assist is chosen before any mana is made (CR 702.132a).
        or position.get("purpose") == "assist-helper"
        # A waterbend cost left to mana (CR 701.67a) does not tap a permanent.
        or (kind == "ManaPayment" and cast(Json, action["pick"])["pick"] == "Done")
    )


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
    at = payment_position(actions, trace, index)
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
        names += cast(list[str], trace[i].get("taps", []))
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
