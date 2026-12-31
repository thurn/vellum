"""XMage answers for the modes of a spell or ability, which `Exporter.queue_modes` queues in
printed order once they are all chosen."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json, Unsupported, printed_mode

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def answered(exporter: Exporter, who: str, action: Json, p: Position) -> bool:
    """Keeps a mode chosen, or queues them all when the player chooses no more. Returns
    whether the action was either."""
    pick = cast(Json, action["pick"])
    mode = printed_mode(action)
    passes = action.get("kind") == "Mode" and pick["pick"] == "Pass"
    # The modes of a modal ability that triggered on a modal spell are asked for right after
    # the spell's, with one more object on the stack. XMage asks for each object's apart.
    another = bool(exporter.modes) and exporter.mode_depth != len(p.stack)
    if another and (mode is not None or passes):
        exporter.queue_modes()
    if mode is not None:
        exporter.mode_depth = len(p.stack)
        # XMage numbers only the modes that haven't been chosen, where the ability says so.
        gone = cast("list[int]", action.get("modes_gone", p.modes_gone))
        exporter.modes.append((who, mode - sum(1 for g in gone if g < mode)))
        max_modes = action.get("mode_max")
        if max_modes is None:
            max_modes = p.mode_max
        if isinstance(max_modes, int) and p.mode_pawprints:
            # XMage asks for modes until the budget of pawprints is spent, however many were
            # chosen, so count what is left of it as that many modes more.
            spent = sum(p.mode_pawprints[picked] for _, picked in exporter.modes)
            exporter.mode_max = len(exporter.modes) + max_modes - spent
        elif isinstance(max_modes, int):
            # XMage asks for a spree's modes until told to stop, even after the last one.
            exporter.mode_max = max(exporter.mode_max, max_modes + bool(p.mode_costs))
        return True
    if passes:
        if not exporter.modes:
            # Vellum passes unasked where no mode has a legal target, which "choose up to"
            # allows (CR 700.2). XMage can't cast such a spell (Call Damage Control).
            spell = cast(str, p.stack[-1]["name"]) if p.stack else ""
            if any(action is forced for forced in p.forced) and xmage_classes.uses(
                spell, "setMinModes(0)"
            ):
                raise Unsupported(f"XMage can't cast {spell} with no legal mode")
            # A budget of pawprints may be spent on no mode at all, and "choose up to X" may
            # choose none, which XMage asks about too.
            exporter.emit(f"setModeChoice({who}, TestPlayer.MODE_SKIP);")
        exporter.queue_modes(skip=True)
        return True
    return False
