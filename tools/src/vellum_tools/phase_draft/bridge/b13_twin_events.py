"""One printed trigger with several events, which Phase splits into a trigger for each.

"When ~ enters or dies, ..." comes as "When ~ enters, ..." and "When ~ dies, ...". Triggers
that differ only in their event are written as abilities that share one effect and one
paragraph, when a line of the Oracle text names their events in that order.
"""

from __future__ import annotations

import itertools
import json
from collections.abc import Iterator
from dataclasses import replace
from typing import cast

from ... import clause_text, render_diff
from .. import triggers
from ..build import Ability, Build
from ..node import Json, Node, Unsupported, tag
from ..registry import TRIGGER_LISTS
from .b13_words import PRINTED
from . import b14_words

# The fields that say when a trigger happens; every other field must be equal.
EVENT: frozenset[str] = frozenset(
    {
        "batched",
        "condition",
        "constraint",
        "damage_kind",
        "description",
        "destination",
        "limit_leader_offset",
        "mode",
        "origin",
        "phase",
        "secondary",
        "spell_cast_origin",
        "trigger_zones",
        "valid_card",
        "valid_source",
        "valid_target",
    }
)
# Which step a step trigger means, and so no limit on its uses.
WHOSE_STEP: dict[str, str] = {"type": "OnlyDuringYourTurn"}
# More triggers of one face with one effect than this are not searched.
MOST = 6


def joins(descriptions: list[str]) -> Iterator[str]:
    """The ways a card says the triggers of `descriptions`, in this order, as one."""
    first = descriptions[0]
    at = first.find(", ")
    while at >= 0 and not all(d.endswith(first[at:]) for d in descriptions):
        at = first.find(", ", at + 2)
    if at < 0:
        return
    tail = first[at:]
    heads = [d[: -len(tail)].split() for d in descriptions]
    if not all(heads) or len({" ".join(h) for h in heads}) != len(heads):
        return
    if len(heads) == 2:
        one, two = (" ".join(h) for h in heads)
        second = two[0].lower() + two[1:]
        yield f"{one} and {second}{tail}"
        if " ~ " in second:
            yield f"{one} and {second.replace(' ~ ', ' it ', 1)}{tail}"
    shortest = min(map(len, heads))
    shared = next(
        (i for i in range(shortest) if len({h[i] for h in heads}) > 1), shortest
    )
    # "Whenever a black spell or a Swamp ...": each later head drops what it repeats.
    for dropped in range(1, shared + 1):
        rest = [" ".join(h[dropped:]) for h in heads[1:]]
        if not all(rest):
            continue
        one = " ".join(heads[0])
        if len(rest) == 1:
            yield f"{one} or {rest[0]}{tail}"
        else:
            yield f"{one}, {', '.join(rest[:-1])}, or {rest[-1]}{tail}"
    # "When you cast or cycle ~": both ends are shared.
    ending = next(
        (i for i in range(shortest) if len({h[-1 - i] for h in heads}) > 1), shortest
    )
    if len(heads) == 2 and shared and ending and shared + ending < shortest:
        one, two = (" ".join(h[shared:-ending]) for h in heads)
        start, end = " ".join(heads[0][:shared]), " ".join(heads[0][-ending:])
        yield f"{start} {one} or {two} {end}{tail}"


def printed_as(descriptions: list[str], build: Build) -> str | None:
    """The joined sentence that is a line of the face, or None."""
    name = build.card_name
    context = render_diff.context_of(name, [name], build.is_spell)
    lines: list[str] = []
    for line in build.oracle_lines:
        word = PRINTED.match(line)
        lines.append(
            render_diff.normalize(line[word.end() :] if word else line, context)
        )
    for joined in joins(descriptions):
        said = render_diff.normalize(joined, context)
        if any(clause_text.same(line, said, name, False) for line in lines):
            return joined
    return None


def groups(nodes: list[Node]) -> Iterator[list[int]]:
    """The indexes of the triggers that are equal but for their event."""
    found: dict[str, list[int]] = {}
    for index, node in enumerate(nodes):
        description = node.fields.get("description")
        # Phase's own triggers of a keyword cite the rules instead of the card.
        if not isinstance(description, str) or description.startswith("CR "):
            continue
        rest = {k: v for k, v in node.fields.items() if k not in EVENT}
        found.setdefault(json.dumps(rest, sort_keys=True), []).append(index)
    yield from (group for group in found.values() if 1 < len(group) <= MOST)


def ungated(node: Node) -> None:
    """One event cannot have a condition, or a limit on its uses, of its own."""
    if node.fields.get("condition") is not None:
        path = "JoinedTrigger.condition"
        raise Unsupported(f"{path}: conditional triggers do not merge", path)
    constraint = node.fields.get("constraint")
    if constraint is not None and not (
        constraint == WHOSE_STEP and node.fields.get("mode") == "Phase"
    ):
        path = "JoinedTrigger.constraint"
        raise Unsupported(
            f"{path}: the events would each have their own limit",
            f"{path}:{tag(constraint)}",
        )


def offers_payment(node: Node) -> bool:
    """Whether the trigger and the payment that begins its effect are both optional."""
    execute = node.fields.get("execute")
    return (
        node.fields.get("optional") is True
        and isinstance(execute, dict)
        and cast(Json, execute).get("optional") is True
        and tag(cast(Json, execute).get("effect")) == "PayCost"
    )


def unpay(nodes: list[Node]) -> None:
    """Takes both "may" flags off two or more triggers that offer a payment, so that they
    can be joined: the payment is the "may", as `b5_may_pay.payment_triggers` reads one.
    """
    offering = [node for node in nodes if offers_payment(node)]
    if len(offering) < 2:
        return
    for node in offering:
        execute = cast(Json, node.fields["execute"])
        node.fields["optional"] = False
        node.fields["execute"] = {**execute, "optional": False}


def joins_payments(nodes: list[Node], build: Build) -> bool:
    """Whether `joined` reads two or more triggers of `nodes` that offer a payment, leaving
    `nodes` and `build` as they were."""
    if sum(map(offers_payment, nodes)) < 2:
        return False
    mark, uses = build.mark(), set(build.uses)
    try:
        return (
            joined([Node(node.fields, node.path) for node in nodes], build) is not None
        )
    except Unsupported:
        return False
    finally:
        build.rollback(mark, uses)


def joined(nodes: list[Node], build: Build) -> tuple[set[int], list[Ability]] | None:
    """The first printed trigger of the face that names two or more of its triggers."""
    unpay(nodes)
    for group in groups(nodes):
        for size in range(len(group), 1, -1):
            for order in itertools.permutations(group, size):
                found = [nodes[i] for i in order]
                said = printed_as([str(n.fields["description"]) for n in found], build)
                if said is None:
                    continue
                abilities = None
                if b14_words.shares_limit(found):
                    abilities = b14_words.also_events(found, build, once=True)
                else:
                    for node in found:
                        ungated(node)
                    if b14_words.AND_WHEN.search(said):
                        abilities = b14_words.also_events(found, build, once=False)
                    if abilities is None:
                        abilities = together(found, build)
                if abilities is None:
                    return None
                # `Reading.lists` takes the candidate's text from the consumed nodes.
                for node in found:
                    node.fields["description"] = said
                return set(order), abilities
    return None


def together(found: list[Node], build: Build) -> list[Ability] | None:
    """One ability for each trigger of `found`, sharing the first one's effect."""
    events: list[tuple[Ability, str]] = []
    for node in found:
        # A trigger with none is read alone, which reports why.
        one = b14_words.event_head(node, build)
        if one is None:
            return None
        events.append(one)
    first = events[0][0]
    if (
        not first.effects
        or any(e.relative_index is not None for e, _ in events)
        or any(
            (e.effects, e.targets) != (first.effects, first.targets) for e, _ in events
        )
        or len({head for _, head in events}) != len(events)
    ):
        return None
    # Draft the effect once more to keep the statics and tokens it needs.
    first = triggers.abilities(dict(found[0].fields), build)[0]
    shared = f"JOINED_EFFECT_{len(build.statics)}"
    build.statics.append(f"static {shared}: Effect = {first.effect_expression()};")
    halves = [replace(first, effects=(shared,))]
    for _, head in events[1:]:
        # A hoisted const would repeat the name of the first trigger's.
        if head.startswith(b14_words.HEAD) and "&[" in head:
            name = b14_words.shared_trigger(
                build, head.removeprefix(b14_words.HEAD)[:-1]
            )
            head = f"{b14_words.HEAD}{name})"
        halves.append(replace(first, builder=head, effects=(shared,)))
    return [
        halves[0],
        *(Ability(f"{h.expression()}.in_paragraph_before()") for h in halves[1:]),
    ]


TRIGGER_LISTS.add(joined)
