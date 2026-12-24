"""Where the XMage exporter (`xmage.py`) runs a scenario's assertions, and which it skips."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_guards
from .card_facts import Json, Unsupported
from .xmage_java import assertion_code, java_string, outcome_lines

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def check(exporter: Exporter, assertion: Json, p: Position) -> None:
    """Queues `assertion` to run at `p`, or records why XMage cannot check it there."""
    what = cast(str, assertion["assert"])
    if what == "Decision":
        exporter.export.skipped.append("Decision: Vellum's decision surface")
        return
    if what == "Outcome":
        exporter.ending = outcome_lines(assertion, exporter.player)
        return
    if p.decider is None:
        raise Unsupported(f"a {what} assertion after the game is over")
    if p.kind != "Priority":
        exporter.export.skipped.append(f"{what}: in the middle of a {p.kind} decision")
        return
    if what in ("Tapped", "ManaPool") and exporter.payments.left_to_xmage:
        # XMage paid an earlier cost from sources of its own choosing, which may not be
        # the ones Vellum tapped (Urborg and a Plains where XMage taps a Swamp and a Plains),
        # so which permanents are tapped and how much they floated can differ.
        exporter.export.skipped.append(f"{what}: after XMage chose a payment's sources")
        return
    if what == "PermanentState":
        xmage_guards.refuse_copied_changeling(exporter, assertion)
    code = assertion_code(assertion, exporter.player, exporter.cards)
    who = exporter.retargeted or exporter.player(p.decider)
    exporter.prepare(who, p)
    if p.stack and exporter.resolver not in (None, who):
        # XMage would run this at the priority `who` had before the object resolved.
        exporter.emit(p.stack_wait(exporter.at(p), who))
    exporter.resolver = None
    exporter.emit(
        f"runCode({java_string(what)}, {exporter.at(p)}, {who}, "
        f"(info, player, game) -> {code});"
    )


def leave_stack_unscripted(exporter: Exporter) -> None:
    """Lets XMage answer for itself once the last assertion has run, where the scenario ends
    with something still on the stack. XMage cannot stop in the middle of a step, so it goes
    on to resolve the stack, and a choice made there (the land a search finds) has no answer
    from Vellum. Nothing is compared after this point."""
    if not exporter.trace or exporter.ending:
        return
    last = exporter.trace[-1]
    if not last.stack or last.decider is None or last.kind != "Priority":
        return
    who = exporter.retargeted or exporter.player(last.decider)
    exporter.emit(
        f'runCode("leave the stack to XMage", {exporter.at(last)}, {who}, '
        "(info, player, game) -> setStrictChooseMode(false));"
    )
