"""The counters that "move one or more counters" moves, as the oracles ask for them.

Vellum asks for one counter at a time, by its kind, and asks nothing about a first counter that
can be of one kind alone. XMage and Forge ask how many of each kind to move. So the answers are
added up as the ability resolves, and are then not replayed one by one.
"""

from __future__ import annotations

from collections.abc import Sequence
from typing import TYPE_CHECKING, cast

from .card_facts import Json
from .oracle_counters import (
    KEYWORD_COUNTERS,
    PT_COUNTERS,
    forge_counters,
    require_counter,
)

if TYPE_CHECKING:
    from .card_facts import Cards
    from .xmage import Exporter
    from .xmage_trace import Position

INSTRUCTION = "MoveSomeCounters"
PURPOSE = "remove-counter-kind"


def answers(
    actions: Sequence[Json], trace: Sequence[Json], index: int
) -> list[tuple[Json, Json]]:
    """The answers about kinds of counter that follow the Resolve at `index`, each with the
    position it was given in."""
    found: list[tuple[Json, Json]] = []
    for action, position in zip(actions[index + 1 :], trace[index + 1 :]):
        if action["action"] == "Assert":
            continue
        if action["action"] != "Answer" or position.get("purpose") != PURPOSE:
            break
        found.append((action, position))
    return found


def moving(cards: Cards, actions: Sequence[Json], top: str) -> bool:
    """Whether the last ability of `top` activated in `actions` moves counters that a player
    chooses. The stack names the source of an ability and not which ability it is."""
    for action in reversed(actions):
        if action["action"] == "Activate" and action["card"] == top:
            written, how, number = cards.ability_card(top, action["ability"])
            ability = cards.ability(written, how, number) or {}
            instructions = cast("list[Json]", ability.get("instructions", []))
            return any(i["kind"] == INSTRUCTION for i in instructions)
    return False


def moved(
    cards: Cards, actions: Sequence[Json], trace: Sequence[Json], index: int
) -> list[tuple[str | None, int]] | None:
    """The kinds of counter on the source and how many of each the Resolve at `index` moves, or
    `None` if it moves none. The kind is `None` where the source has only one, which Vellum then
    never names."""
    stack = cast("list[Json]", trace[index].get("stack", []))
    if (
        not stack
        or stack[-1]["spell"]
        or not moving(cards, actions[:index], cast(str, stack[-1]["name"]))
    ):
        return None
    asked = answers(actions, trace, index)
    picks = [
        cast(int, cast(Json, action["pick"])["n"])
        for action, _ in asked
        if cast(Json, action["pick"])["pick"] == "Number"
    ]
    if asked and len(offered(asked[0][1])) > 1:
        return [(name, picks.count(n)) for n, name in offered(asked[0][1])]
    if asked:
        # The first counter was not asked about.
        return [(None, 1 + len(picks))]
    for position in trace[index + 1 :]:
        if position.get("counters"):
            return [(None, 1)]
        if position.get("kind") == "Priority":
            break
    return None


def offered(position: Json) -> list[tuple[int, str]]:
    return cast("list[tuple[int, str]]", position.get("counter_kinds", []))


def add_moved(
    step: Json,
    cards: Cards,
    actions: Sequence[Json],
    trace: Sequence[Json],
    index: int,
) -> None:
    """Gives a Resolve step for Forge how many counters of each kind its harness moves."""
    if step["op"] != "resolve" or index >= len(trace):
        return
    amounts = moved(cards, actions, trace, index)
    if amounts is None:
        return
    names = forge_counters()
    step["moved"] = [
        (
            {"n": n}
            if kind is None
            else {
                "counter": require_counter(names, kind, "Forge", "among those moved"),
                "n": n,
            }
        )
        for kind, n in amounts
    ]


def replays_move(steps: Sequence[Json], purpose: object) -> bool:
    """Whether an answer for `purpose` is one that the Resolve step before it holds."""
    last = next((s for s in reversed(steps) if s["op"] != "assert"), None)
    return purpose == PURPOSE and last is not None and "moved" in last


def xmage_name(kind: str) -> str:
    """What XMage calls a kind of counter, by which it sorts them."""
    if kind in PT_COUNTERS:
        return PT_COUNTERS[kind][0]
    if kind in KEYWORD_COUNTERS:
        return KEYWORD_COUNTERS[kind][0].lower()
    return kind.lower()


def resolving(exporter: Exporter, position: Position) -> None:
    """XMage's `getMultiAmountWithIndividualConstraints` asks for a number of each kind on the
    source, in the order of the kinds' names, even when there is one kind."""
    trace = cast("list[Json]", exporter.entry["trace"])
    if not position.stack or exporter.index >= len(trace):
        return
    amounts = moved(exporter.cards, exporter.actions, trace, exporter.index)
    if amounts is None:
        return
    numbers = [n for _, n in sorted(amounts, key=lambda a: xmage_name(a[0] or ""))]
    chooser = exporter.player(position.stack[-1]["controller"])
    exporter.emit(f"setChoiceAmount({chooser}, {', '.join(map(str, numbers))});")
    for action, _ in answers(exporter.actions, trace, exporter.index):
        exporter.taken.add(id(action))
