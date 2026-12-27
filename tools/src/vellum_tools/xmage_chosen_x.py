"""XMage's X for an activation cost paid with chosen objects. Its `VariableCostImpl` announces X
before the objects are chosen, and asks nothing where only one X can be."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string
from .xmage_optional import optional_answer

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def pays_with(exporter: Exporter, card: str | None, action: str, measure: str) -> bool:
    """Whether an activated ability of `card` has a cost part that does `action` to as many
    objects as `measure` says. Craft's materials are no such part (`xmage_craft`)."""
    return card is not None and any(
        part["action"] == action and part.get("of") != "Materials" and part.get(measure)
        for ability in exporter.cards.abilities(card)
        for part in cast(
            list[Json], cast(Json, ability.get("cost") or {}).get("parts", [])
        )
    )


def picks_card(exporter: Exporter, at: int) -> bool:
    """Whether the action at `at` picks a permanent to sacrifice."""
    action = exporter.actions[at]
    return (
        action["action"] == "Answer"
        and exporter.trace[at].purpose == "sacrifice"
        and cast(Json, action["pick"]).get("card") is not None
    )


def picked_from(exporter: Exporter, step: int) -> int:
    """How many picks of a permanent to sacrifice follow the current action, or with a `step` of
    -1 come right before it."""
    picks = 0
    at = exporter.index + step
    while 0 <= at < len(exporter.actions):
        if picks_card(exporter, at):
            picks += 1
        elif exporter.actions[at]["action"] != "Assert":
            break
        at += step
    return picks


def exile(exporter: Exporter, who: str, p: Position, card: str | None) -> None:
    """Queues one of Vellum's picks of artifacts with total mana value X or of one or more cards
    in a graveyard, or nothing for the Done that ends them. Vellum ends them itself where no other
    object could be added, so each pick
    is followed by an end that XMage may not ask for, in place of the one after the pick before.
    """
    if card is None:
        return
    end = f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
    if exporter.lines and exporter.lines[-1] == end:
        exporter.lines.pop()
    exporter.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    exporter.emit(end)


def answered(
    exporter: Exporter,
    who: str,
    action: Json,
    p: Position,
    source: str | None,
    purpose: object,
) -> bool:
    """Queues the X of a cost of any number of objects before the first of them, and says
    whether that is the whole answer. Vellum asks for "sacrifice one or more artifacts" one pick
    at a time and then for an end, where XMage takes X and that many picks. The X of "exile X
    artifact cards from your graveyard" is Vellum's own question, which it settles unasked where
    X can only be 0, as XMage does where the graveyard has no such card. So is the X of "remove X
    +1/+1 counters from among creatures you control", where no creature has a counter. XMage asks for no X of
    "exile one or more other artifacts you control with total mana value X": its cost takes
    artifacts until it is told to stop, and checks that they come to the target's mana value. It
    asks for no X of "exile one or more creature cards from your graveyard" either, a target of
    the cost that takes cards until it is told to stop.
    """
    pick = cast(Json, action["pick"])
    if (
        action["kind"] == "X"
        and "purpose" in action
        and (
            pays_with(exporter, source, "Exile", "exactly_x")
            or pays_with(exporter, source, "RemoveCounter", "exactly_x")
        )
    ):
        exporter.emit(optional_answer(exporter, who, p, f"X={pick['n']}"))
        return True
    if pays_with(exporter, source, "Exile", "total_mana_value_x"):
        if action["kind"] == "X":
            return True
        if purpose == "exile-cost":
            exile(exporter, who, p, cast("str | None", pick.get("card")))
            return True
    if purpose == "exile-cost" and pays_with(exporter, source, "Exile", "at_least"):
        exile(exporter, who, p, cast("str | None", pick.get("card")))
        return True
    if purpose != "sacrifice" or not pays_with(
        exporter, source, "Sacrifice", "at_least"
    ):
        return False
    if pick.get("card") is None:
        return True
    if "purpose" in action or not picked_from(exporter, -1):
        following = 0 if "purpose" in action else picked_from(exporter, 1)
        exporter.emit(optional_answer(exporter, who, p, f"X={1 + following}"))
    return False
