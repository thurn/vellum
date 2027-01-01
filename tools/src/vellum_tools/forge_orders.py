"""Changes `forge.py` makes to a whole script's actions where Forge offers something apart from
Vellum: an order chosen at once, or an ability it offers only sometimes."""

from __future__ import annotations

from typing import cast

from .card_facts import Unsupported
from .payment_trace import OFFER_TO_USE

JsonObject = dict[str, object]


def refuse_unequipped_tap(
    actions: list[JsonObject], setup: JsonObject, oracle: dict[str, str]
) -> None:
    """Forge offers "{3}: You may tap or untap equipped creature." (Sword of the Paruns, its third
    ability) only while the Equipment equips a creature, where the rules let it be activated at
    any time.
    """
    equipped: set[object] = {
        permanent["card"]
        for player in cast(list[JsonObject], setup["players"])
        for permanent in cast(list[JsonObject], player["battlefield"])
        if permanent.get("attached_to") is not None
    }
    for action in actions:
        if action["action"] != "Activate":
            continue
        card = cast(str, action["card"])
        if "You may tap or untap equipped creature." not in oracle.get(card, ""):
            continue
        if action["ability"] == {"Own": 3}:
            equipped.add(card)
        elif action["ability"] == {"Own": 2} and card not in equipped:
            raise Unsupported(f"{card}'s ability with nothing equipped")


def merge_type_orders(
    actions: list[JsonObject], trace: list[JsonObject], oracle: dict[str, str]
) -> set[int]:
    """ "Choose an order for artifacts, creatures, and lands" (Rite of Ruin) is two answers of a
    card type in Vellum and one choice of a whole order in Forge. Names the first answer after the
    order, in place, and returns the indexes of the second answers, which Forge is not told.
    """
    seconds: set[int] = set()
    for i in range(min(len(actions), len(trace)) - 1):
        stack = cast(list[JsonObject], trace[i].get("stack", []))
        if (
            i in seconds
            or actions[i]["action"] != "Answer"
            or trace[i].get("purpose") != "card-type"
            or not stack
            or not oracle.get(cast(str, stack[-1]["name"]), "").startswith(
                "Choose an order for artifacts, creatures, and lands."
            )
        ):
            continue
        first, second = (
            cast(str, cast(JsonObject, a["pick"])["name"]) for a in actions[i : i + 2]
        )
        (third,) = {"Artifact", "Creature", "Land"} - {first, second}
        order = f"{first}, {second}, {third}"
        actions[i] = dict(actions[i], pick={"pick": "Named", "name": order})
        seconds.add(i + 1)
    return seconds


def not_told(
    actions: list[JsonObject], trace: list[JsonObject], oracle: dict[str, str]
) -> set[int]:
    """The indexes of the answers that Forge is not told, as it never asks for them: those that
    `merge_type_orders` folds into another, and whose once-a-turn offer a cast uses up.
    """
    offers = {
        i
        for i, (action, position) in enumerate(zip(actions, trace))
        if action["action"] == "Answer" and position.get("purpose") == OFFER_TO_USE
    }
    return merge_type_orders(actions, trace, oracle) | offers
