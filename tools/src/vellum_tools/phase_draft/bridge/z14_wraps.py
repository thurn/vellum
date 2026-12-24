"""Puts the `b14_generic` readers around readers that other bridge
modules register or wrap.

Bridge modules are imported in the order of their names, and each wrapper goes around
whatever is registered when its module is imported. This module's name sorts after
them all, so importing them from here keeps their own order.
"""

from __future__ import annotations

from ..registry import EFFECTS, GENERIC_EFFECT_MODES
from .b14_generic import held_untap, lasting

GENERIC_EFFECT_MODES.readers["CantUntap"] = held_untap(
    GENERIC_EFFECT_MODES.reader("CantUntap")
)
EFFECTS.readers["GenericEffect"] = lasting(EFFECTS.reader("GenericEffect"))
