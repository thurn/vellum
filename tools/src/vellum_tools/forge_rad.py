"""The rad counters a scenario starts with, which Forge's harness gives after loading."""

from __future__ import annotations

from typing import cast

JsonObject = dict[str, object]


def rad_setup(setup: JsonObject) -> list[int] | None:
    """How many rad counters each seat starts with, or None when no player has one."""
    held = [
        sum(
            cast(int, entry["count"])
            for entry in cast(list[JsonObject], player.get("counters", []))
            if entry["kind"] == "Rad"
        )
        for player in cast(list[JsonObject], setup["players"])
    ]
    return held if any(held) else None
