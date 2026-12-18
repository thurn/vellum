"""Readers of the `Drawn` and `TurnFaceUp` trigger modes.

`Drawn` is "Whenever you draw a card", "Whenever an opponent draws a card" and the "your
second card each turn" forms, built as `Trigger::draws(whose)` and `Trigger::draws_nth(whose,
n)`. Phase leaves `valid_target` (the player who draws) null for "you" and often for an
opponent, so the player is read from the description's first clause. When `valid_target` is
present it must be the opponent filter and the description must say "an opponent". The
`NthDrawThisTurn` constraint is read as `draws_nth`, and its `n` must be the ordinal the
description spells. Every other constraint (such as `OncePerTurn`) is rejected, because this
reader takes the constraint itself.

`TurnFaceUp` is "When this creature is turned face up" (`Trigger::TURNED_FACE_UP`) or
"Whenever [subject] is turned face up" with the subject of `trigger_events.subject`
(`TriggerEvent::TurnedFaceUp`).
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, node_kind, tag
from ..registry import TRIGGERS
from ..trigger_events import ATTACHED, subject
from .b7_triggers_events import constant, constructed, finish, opening, reject, typed

OPPONENT_FILTER: Json = {**typed([]), "controller": "Opponent"}
ORDINALS: dict[str, int] = {
    "first": 1,
    "second": 2,
    "third": 3,
    "fourth": 4,
    "fifth": 5,
    "sixth": 6,
    "seventh": 7,
    "eighth": 8,
    "ninth": 9,
    "tenth": 10,
}
DRAW_WORDING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (you draw|an opponent draws) "
    rf"(a card|(?:your|their) ({'|'.join(ORDINALS)}) card each turn), "
)
WHOSE: dict[str, tuple[str, str]] = {
    "you draw": ("Players::You", "your"),
    "an opponent draws": ("Players::EachOpponent", "their"),
}
FACE_UP_WORDING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) ([^,]+?) (?:is|are) turned face up, "
)
COMPOUND_SUBJECT: re.Pattern[str] = re.compile(r"\b(?:and|during|while|if|except)\b")


def drawn(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:Drawn"
    match = opening(DRAW_WORDING, build.description, node)
    whose, possessive = WHOSE[match[1]]
    target = node.take("valid_target")
    if target is not None and (
        target != OPPONENT_FILTER or match[1] != "an opponent draws"
    ):
        raise Unsupported(
            f"valid_target: unsupported player {target!r}",
            node_kind("trigger.valid_target", tag(target)),
        )
    constraint = node.take("constraint")
    if constraint is None:
        if match[3] is not None:
            raise reject(node, "constraint", "Phase dropped the ordinal")
        return finish(node, build, constructed(f"draws({whose})"), match)
    if tag(constraint) != "NthDrawThisTurn":
        raise Unsupported(
            f"trigger.constraint: unsupported value {constraint!r}",
            node_kind("constraint", tag(constraint)),
        )
    fields = Node(constraint, "constraint")
    fields.expect("type", "NthDrawThisTurn")
    count = fields.take("n")
    fields.finish()
    if (
        match[3] is None
        or ORDINALS[match[3]] != count
        or not match[2].startswith(possessive)
    ):
        raise reject(node, "constraint", "the ordinal differs from the description")
    return finish(node, build, constructed(f"draws_nth({whose}, {count})"), match)


def turned_face_up(node: Node, build: Build) -> list[Ability]:
    node.path = "triggers:TurnFaceUp"
    match = opening(FACE_UP_WORDING, build.description, node)
    if COMPOUND_SUBJECT.search(match[1]):
        raise reject(node, "description", "expected a single unrestricted subject")
    valid_card = node.take("valid_card")
    if valid_card == {"type": "SelfRef"}:
        builder = constant("TURNED_FACE_UP")
    else:
        code = subject(valid_card, build)
        builder = constructed(f"of(TriggerEvent::TurnedFaceUp, {code})")
    return finish(
        node,
        build,
        builder,
        match,
        zones="" if valid_card == ATTACHED else ".in_graveyard()",
    )


TRIGGERS.register("Drawn", drawn)
TRIGGERS.register("TurnFaceUp", turned_face_up)
