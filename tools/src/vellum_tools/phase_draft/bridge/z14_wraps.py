"""Puts the `b14_generic` and `b14_combat` readers around readers that other bridge
modules register or wrap.

Bridge modules are imported in the order of their names, and each wrapper goes around
whatever is registered when its module is imported. This module's name sorts after
them all, so importing them from here keeps their own order.
"""

from __future__ import annotations

from ..registry import EFFECTS, GENERIC_EFFECT_MODES, STATIC_MODES
from .b14_combat import attached_unblockable, names_this, up_to_one_fight
from .b14_generic import held_untap, lasting

GENERIC_EFFECT_MODES.readers["CantUntap"] = held_untap(
    GENERIC_EFFECT_MODES.reader("CantUntap")
)
EFFECTS.readers["GenericEffect"] = lasting(EFFECTS.reader("GenericEffect"))
EFFECTS.readers["Fight"] = up_to_one_fight(EFFECTS.reader("Fight"))
STATIC_MODES.readers["CantBeBlocked"] = attached_unblockable(
    names_this(STATIC_MODES.reader("CantBeBlocked"))
)
STATIC_MODES.readers["CantUntap"] = names_this(STATIC_MODES.reader("CantUntap"))
