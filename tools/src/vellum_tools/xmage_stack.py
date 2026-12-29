"""Commands made over an ability on the stack wait for the stack Vellum made them at."""

from __future__ import annotations

from collections.abc import Sequence
from typing import TYPE_CHECKING, cast

from .xmage_java import java_string, spell_cast
from .xmage_trace import Position

if TYPE_CHECKING:
    from .card_facts import Cards, Json
    from .xmage import Exporter

# The actions that are one command of their player's queue at a priority.
_COMMANDS = ("Cast", "Activate", "PlayLand", "TurnFaceUp")


def wait_for_top(
    exporter: Exporter, who: str, p: Position, *, missed_passes: Sequence[int] = ()
) -> None:
    """Before `who`'s cast or activation over an occupied stack. XMage runs a command (including
    `tapSource` for its payment) as soon as its player holds priority, and its stack clauses
    name only spells anywhere on the stack, so without a wait the command would run over an
    earlier object: a player answering a land's scry trigger would act while the fetch land
    before it was still waiting to resolve, or a Counterspell after Fork resolves would tap
    and cast while Fork is still on top. The wait is needed only if the stack was different at
    some position since the player's last command. A permanent spell and its own enters trigger
    share a name, so being a spell is part of the difference.
    """
    if not p.stack:
        return
    seat = exporter.actions[exporter.index].get("player")
    objects = [(item["name"], item["spell"]) for item in p.stack]
    cleared = False
    saw_other_pass = False
    reused = False
    passes_earlier_match = False
    for i in range(exporter.index - 1, -1, -1):
        q, action = exporter.trace[i], exporter.actions[i]
        if (q.turn, q.step) != (p.turn, p.step):
            return
        if action["action"] in _COMMANDS and action.get("player") == seat:
            return
        if (
            action["action"] == "Answer"
            and action.get("kind") == "Priority"
            and action.get("player") != seat
        ):
            saw_other_pass = True
        if not q.stack:
            cleared = True
        elif (
            cleared
            or (
                saw_other_pass
                and action["action"] == "Resolve"
                and q.decider != seat
            )
        ) and [(item["name"], item["spell"]) for item in q.stack] == objects:
            reused = True
            passes_earlier_match |= i in missed_passes
        if q.stack and [(item["name"], item["spell"]) for item in q.stack] != objects:
            break
    else:
        if not reused:
            return
    if reused and not passes_earlier_match:
        # If prepare already passes the earlier objects, an extra resolve would pass
        # over the ability this command is meant to answer.
        exporter.emit(f"resolveTop({exporter.at(p)}, {who});")
    exporter.emit(p.stack_wait(exporter.at(p), who, top=cast(str, p.stack[-1]["name"])))


def ward_triggers(cards: Cards, p: Position) -> list[Json]:
    """The ward triggers on the stack at `p`: abilities of cards with ward that wait with the
    opponent's spell or ability they ask about. Another trigger of such a card, as one at the
    beginning of the end step, waits with none."""
    return [
        item
        for item in p.stack
        if not item["spell"]
        and cards.has_ward(cast(str, item["name"]))
        and any(other["controller"] != item["controller"] for other in p.stack)
    ]


def resolve_cast_after_choice(
    exporter: Exporter, before: Position, after: Position
) -> None:
    """Pass to let the response resolve if Vellum is already back at the
    underlying stack. XMage must see the response on top before passing."""
    if (
        before.kept is None
        and (before.turn, before.step) == (after.turn, after.step)
        and after.kind == "Priority"
        and after.decider is not None
        and after.stack
        and before.stack[:-1] == after.stack
        and before.spell_on_top() is not None
    ):
        who = exporter.player(after.decider)
        name = java_string(cast(str, before.spell_on_top()))
        exporter.emit(f"resolveSpell({exporter.at(after)}, {who}, {name});")


def resolve_cast_without_choice(
    exporter: Exporter, action: Json, before: Position, after: Position
) -> None:
    """Pass to let a response cast with no choices resolve if Vellum is
    already back at the underlying stack."""
    if (
        (before.turn, before.step) == (after.turn, after.step)
        and after.kind == "Priority"
        and after.decider is not None
        and before.stack
        and before.stack == after.stack
    ):
        who = exporter.player(after.decider)
        card = cast(str, action["card"])
        face = cast(int, action["face"])
        chosen = spell_cast(
            exporter.cards, card, face, before.supported_castings(action)
        )
        exporter.emit(
            f"resolveSpell({exporter.at(after)}, {who}, {java_string(chosen.name)});"
        )
