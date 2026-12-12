"""Where each room of a dungeon card is on its scan, measured by hand in
`data/dungeon-rooms.json`, which `vl cards` writes into each dungeon's card store record so
that a room chooser can outline the room each option stands for on the shared dungeon card.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import cast

from . import paths

Json = dict[str, object]

DUNGEON_ROOMS: Path = paths.REPO / "data" / "dungeon-rooms.json"


def measured(path: Path = DUNGEON_ROOMS) -> dict[str, Json]:
    """Each measured dungeon by its first face's name: its scan's `scryfall_id` and its rooms'
    rectangles."""
    return cast(dict[str, Json], json.loads(path.read_text()))


def add_rooms(record: Json, rooms: dict[str, Json]) -> None:
    """Gives a dungeon's first face the rectangle each room takes up on its scan, as
    `[left, top, right, bottom]` in thousandths of the scan's width and height. A rectangle
    fits one scan, so a dungeon whose printing has changed fails until its rooms are measured
    again on the new scan."""
    face = cast(list[Json], record["faces"])[0]
    found = rooms.get(str(face["name"]))
    if found is None:
        return
    if found["scryfall_id"] != record["scryfall_id"]:
        raise LookupError(
            f"{face['name']}: {DUNGEON_ROOMS.name} measured the scan of "
            f"{found['scryfall_id']}, but the store shows {record['scryfall_id']}: "
            "measure its rooms on the new scan"
        )
    face["rooms"] = [
        {"name": name, "area": area}
        for name, area in cast(dict[str, list[int]], found["rooms"]).items()
    ]
