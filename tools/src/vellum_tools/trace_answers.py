"""How both oracle exporters read an answer a scenario's trace records."""

from __future__ import annotations

from collections.abc import Iterable
from typing import cast

from .oracle_errors import Unsupported

Json = dict[str, object]
COLOR_COUNT = 5


def color_set(picks: Iterable[Json]) -> tuple[list[int], int]:
    """Collect a color set in pick order and count the answers it used.

    Done ends the set unless picking all five colors already ended it.
    """
    colors: list[int] = []
    for used, pick in enumerate(picks, 1):
        if pick["pick"] == "Done":
            return colors, used
        colors.append(cast(int, pick["n"]))
        if len(colors) == COLOR_COUNT:
            return colors, used
    raise Unsupported("an unfinished choice of colors")


def printed_mode(answer: Json) -> int | None:
    """The zero-based printed index of a mode, even if earlier modes were unaffordable."""
    if answer.get("kind") != "Mode":
        return None
    pick = cast(Json, answer["pick"])
    return cast(int, pick["n"]) if pick["pick"] == "Number" else None


def as_their_own(action: Json, decides_for: object) -> Json:
    """`action` as the player it was decided for takes it (CR 724.5): neither oracle scripts
    a controlling player, so both play the decision as the controlled player's.

    A block stays the answer of the player who made it. Only the active player's turn is ever
    controlled, and that player never blocks, so another player who answers for a blocker's
    controller was told to choose how those creatures block, which both oracles ask of them.
    `chosen_for` then names the creatures' controller."""
    if decides_for is None or "player" not in action:
        return action
    if action.get("kind") in ("Blocker", "BlockTarget"):
        return {**action, "chosen_for": decides_for}
    return {**action, "player": decides_for}


_XMAGE_CONTROLLED_SEARCH = ("search", "search-pair", "search-different-names")


def _asks_controller(entry: Json) -> bool:
    """Whether XMage asks the controlling player: in a search that Opposition Agent controls, but
    not in one of a spell that Word of Command had the player cast."""
    controlled = entry.get("purpose") in _XMAGE_CONTROLLED_SEARCH
    return controlled and not entry.get("commanded")


def xmage_as_their_own(action: Json, entry: Json) -> Json:
    """Like `as_their_own`, but keeps controlled library-search picks on the controlling
    player, whom XMage asks directly during Opposition Agent searches."""
    if _asks_controller(entry):
        return action
    return as_their_own(action, entry.get("decides_for"))


def xmage_decider(entry: Json) -> object:
    """The seat XMage asks for `entry`, keeping controlled library searches on the controller."""
    if _asks_controller(entry):
        return entry["decider"]
    return entry.get("decides_for", entry["decider"])
