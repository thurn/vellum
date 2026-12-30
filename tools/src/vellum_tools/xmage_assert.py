"""Where the XMage exporter (`xmage.py`) runs a scenario's assertions, and which it skips."""

from __future__ import annotations

import re

from typing import TYPE_CHECKING, cast

from . import xmage_guards, xmage_states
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
        if exporter.export.classify_failures:
            statements = " ".join(exporter.ending)
            exporter.ending = [
                f"VellumXmageRunner.checkpoint(() -> {{ {statements} }});"
            ]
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
        code = xmage_states.state_assertion(exporter, assertion)
        if code is None:
            return
    elif what == "SpellState":
        code = xmage_states.spell_assertion(assertion)
    else:
        code = assertion_code(assertion, exporter.player, exporter.cards)
    who = exporter.retargeted or exporter.player(p.decider)
    exporter.prepare(who, p)
    if p.stack and exporter.resolver is not None:
        resolved_spell = exporter.resolved_spell
        if exporter.resolver != who and resolved_spell is not None:
            # Wait for the spell the other player resolved to appear and resolve, even when
            # the stack held the same counts before it was cast.
            exporter.emit(
                f"resolveSpell({exporter.at(p)}, {who}, "
                f"{java_string(resolved_spell)});"
            )
        resolved_at = exporter.resolved_at
        if (
            exporter.resolver != who
            and resolved_spell is None
            and resolved_at is not None
            and exporter.passed != (who, resolved_at.stack)
        ):
            # The counts left after the other player's ability resolved can already hold before
            # it is activated, so first wait for the stack to hold it. Not after `who` passed on
            # that stack: the ability is gone when they next have priority.
            exporter.emit(resolved_at.stack_wait(exporter.at(p), who))
    if p.stack and (
        exporter.resolver is not None or exporter.assert_stack != (who, p.stack)
    ):
        # The player can have priority before the object finishes resolving. After choosing
        # new targets for a copy, the original copying spell and its resulting spell copy
        # occupy the same slot, so also wait for the copy's name.
        top = p.spell_on_top() if exporter.retargeted is not None else None
        exporter.emit(p.stack_wait(exporter.at(p), who, top=top))
        exporter.assert_stack = (who, p.stack)
    exporter.resolver = None
    exporter.resolved_spell = None
    if exporter.export.classify_failures:
        code = f"VellumXmageRunner.checkpoint(() -> {code})"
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
    leave_pending_target(exporter)
    last = exporter.trace[-1]
    if last.stack and last.kind == "YesNo" and last.purpose == "may-shuffle":
        # Keep the scripted library order. Finish by declining the unanswered shuffle.
        exporter.emit(f"setChoice({exporter.player(last.decider)}, false);")
        return
    if last.stack and last.kind not in ("Priority", "Target", "TargetCount"):
        leave_resolution(exporter)
        return
    if not last.stack or last.decider is None or last.kind != "Priority":
        return
    who = exporter.retargeted or exporter.player(last.decider)
    exporter.emit(f"leaveStackUnscripted({exporter.at(last)}, {who});")


def leave_resolution(exporter: Exporter) -> None:
    """Lets XMage choose for itself where the scenario ends with a question that an object asks
    as it resolves, as an ability does when it makes the opponent sacrifice a creature. The
    command runs at the last priority before that object resolves."""
    before = next((p for p in reversed(exporter.trace) if p.kind == "Priority"), None)
    if before is None or before.decider is None:
        return
    who = exporter.retargeted or exporter.player(before.decider)
    command = (
        f'runCode("leave the resolution to XMage", {exporter.at(before)}, {who}, '
        "(info, player, game) -> setStrictChooseMode(false));"
    )
    for index in range(len(exporter.lines) - 1, -1, -1):
        if exporter.lines[index].startswith("resolveTop("):
            exporter.lines.insert(index, command)
            return
        if re.match(r"(?:castSpell|activateAbility|playLand)\(", exporter.lines[index]):
            break
    exporter.emit(command)


def leave_pending_target(exporter: Exporter) -> None:
    """Lets XMage choose for itself where the scenario ends with a target still to be chosen,
    of the spell or ability last cast or of a trigger it set off. XMage asks during that
    command and cannot stop there. Vellum's assertions after it are not exported."""
    if exporter.trace[-1].kind not in ("Target", "TargetCount"):
        return
    if exporter.actions[len(exporter.trace) - 1]["action"] != "Assert":
        return
    for index in range(len(exporter.lines) - 1, -1, -1):
        command = re.match(
            r"(?:castSpell|activateAbility|playLand)\((\d+, [\w.]+, \w+),",
            exporter.lines[index],
        )
        if command:
            exporter.lines.insert(
                index,
                f'runCode("leave the target to XMage", {command[1]}, '
                "(info, player, game) -> setStrictChooseMode(false));",
            )
            return
        attack = re.match(r"attack\((\d+), (\w+),", exporter.lines[index])
        if attack:
            exporter.lines.insert(
                index,
                f'runCode("leave the target to XMage", {attack[1]}, '
                f"PhaseStep.BEGIN_COMBAT, {attack[2]}, "
                "(info, player, game) -> setStrictChooseMode(false));",
            )
            return
