"""The mana a payment's trace records each permanent made."""

from __future__ import annotations

from .card_facts import Json, Unsupported


def made_by(name: str, mana: list[Json]) -> Json:
    """The first mana in `mana`, entries of the trace's `mana`, that the permanent `name`
    made, removed from the list so that a second permanent of the name finds its own."""
    for i, made in enumerate(mana):
        if made["source"] == name:
            return mana.pop(i)
    raise Unsupported(f"a payment tapping {name}, which the trace records no mana of")
