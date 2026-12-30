"""XMage's answers to time travel (CR 701.56a).

Vellum asks for the objects one at a time, then for each one whether to put a time counter on it
or remove one. XMage's `TimeTravelEffect` asks for every object that gets a counter, and then for
every object that loses one among the others. So the answers are read ahead and queued as those two
lists. XMage ends a list itself once nothing is left to choose, and otherwise has to be told.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

PURPOSE = "time-travel"
DIRECTION = "put-or-remove-counter"


def queue(exporter: Exporter, action: Json, p: Position) -> bool:
    """Queues XMage's two choices at the first pick, marks the answers they stand for as taken,
    and returns whether `action` was that pick."""
    if action.get("purpose", p.purpose) != PURPOSE or id(action) in exporter.taken:
        return False
    names: list[str] = []
    puts: list[bool] = []
    # Vellum offers an end only while there is an object left to pick.
    ended = False
    for later, position in zip(
        exporter.actions[exporter.index :], exporter.trace[exporter.index :]
    ):
        if later.get("action") == "Assert":
            continue
        if later.get("action") != "Answer" or later["player"] != action["player"]:
            break
        purpose = later.get("purpose", position.purpose)
        pick = cast(Json, later["pick"])
        if purpose == PURPOSE and not ended and not puts:
            card = cast("str | None", pick.get("card"))
            if card is None:
                ended = True
            else:
                names.append(position.object_name(card))
        elif purpose == DIRECTION and len(puts) < len(names):
            puts.append(pick["pick"] == "Yes")
        else:
            break
        exporter.taken.add(id(later))
    added = [name for name, put in zip(names, puts) if put]
    removed = [name for name, put in zip(names, puts) if not put]
    who = exporter.player(action["player"])
    for chosen, others in ((added, bool(removed) or ended), (removed, ended)):
        for name in chosen:
            exporter.emit(f"setChoice({who}, {java_string(name)});")
        if others:
            exporter.emit(f"setChoice({who}, TestPlayer.CHOICE_SKIP);")
    return True
